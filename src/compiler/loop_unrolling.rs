// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/loop-unrolling.cc, src/compiler/loop-unrolling.h

use crate::lib::unordered_set::UnorderedSetNodeZoneAllocator;
use crate::src::base::iterator::make_iterator_range;
use crate::src::base::logging::unreachable;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, loop_exit_value_representation_of};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::loop_analysis::NodeCopier;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{NodeVector, ZoneUnorderedSetNode};
use rt::{Place as _, Ptr, Text as _};

// Loop unrolling is an optimization that copies the body of a loop and creates
// a fresh loop, whose iteration corresponds to 2 or more iterations of the
// initial loop. For a high-level description of the algorithm see
// https://bit.ly/3G0VdWW.

pub const MAXIMUM_UNNESTED_SIZE: u32 = 50;

pub const MAXIMUM_UNROLLING_COUNT: u32 = 5;

/// A simple heuristic to decide how many times to unroll a loop. Favors small
/// and deeply nested loops.
/// TODO(manoskouk): Investigate how this can be improved.
#[inline(always)]
pub unsafe fn unrolling_count_heuristic(size: u32, depth: u32) -> u32 {
    rt::div(depth.wrapping_add(1).wrapping_mul(MAXIMUM_UNNESTED_SIZE), size).min(MAXIMUM_UNROLLING_COUNT)
}

pub unsafe fn unroll_loop(
    loop_node: Ptr<Node>,
    loop_: Ptr<ZoneUnorderedSetNode>,
    depth: u32,
    graph: Ptr<TFGraph>,
    common: Ptr<CommonOperatorBuilder>,
    tmp_zone: Ptr<Zone>,
    source_positions: Ptr<SourcePositionTable>,
    node_origins: Ptr<NodeOriginTable>,
) {
    rt::dcheck!(matches!(loop_node.opcode(), IrOpcodeValue::Loop));
    rt::dcheck!(!loop_.is_null());
    // No back-jump to the loop header means this is not really a loop.
    if loop_node.input_count() < 2 {
        return;
    }
    let unrolling_count = unrolling_count_heuristic(UnorderedSetNodeZoneAllocator::size(&*loop_) as u32, depth);
    if unrolling_count == 0 {
        return;
    }
    let iteration_count = unrolling_count.wrapping_add(1);
    let copied_size = (UnorderedSetNodeZoneAllocator::size(&*loop_) as u32).wrapping_mul(iteration_count);
    let mut copies = NodeVector::new(tmp_zone);
    rt::local!(copier = NodeCopier::construct(graph, copied_size, copies.p(), unrolling_count));
    source_positions.add_decorator();
    copier.copy_nodes_hash_node(
        graph,
        tmp_zone,
        graph.new_node_2(common.dead()),
        make_iterator_range(
            UnorderedSetNodeZoneAllocator::begin_mut(&*loop_),
            UnorderedSetNodeZoneAllocator::end_mut(&*loop_),
        ),
        source_positions,
        node_origins,
    );
    source_positions.remove_decorator();
    // The terminator nodes in the copies need to get connected to the graph's end
    // node, except Terminate nodes which will be deleted anyway.
    for node in rt::values(copies.begin_mut(), copies.end_mut()) {
        if IrOpcode::is_graph_terminator(node.opcode())
            && !matches!(node.opcode(), IrOpcodeValue::Terminate)
            && node.use_count() == 0
        {
            NodeProperties::merge_control_to_end(graph, common, node);
        }
    }
    let range = loop_node.uses();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let node = begin.deref();
        match node.opcode() {
            IrOpcodeValue::Branch => 'switch: {
                // Step 1: Remove stack checks from all but the first iteration of the
                // loop.
                let stack_check = node.input_at(0);
                if !matches!(stack_check.opcode(), IrOpcodeValue::StackPointerGreaterThan) {
                    break 'switch;
                }
                // Replace value uses of the stack check with {true}, and remove the
                // stack check from the effect chain.
                for i in 0..unrolling_count {
                    let range_2 = copier.map_with_copy_index(stack_check, i).use_edges();
                    let begin_2 = range_2.begin();
                    let end_2 = range_2.end();
                    while begin_2.ne(end_2) {
                        let use_edge = begin_2.deref();
                        if NodeProperties::is_value_edge(use_edge) {
                            use_edge.update_to(graph.new_node_2(common.int32_constant(1)));
                        } else if NodeProperties::is_effect_edge(use_edge) {
                            use_edge.update_to(NodeProperties::get_effect_input(
                                copier.map_with_copy_index(stack_check, i),
                                0,
                            ));
                        } else {
                            unreachable!();
                        }
                        begin_2.inc();
                    }
                }
            }
            IrOpcodeValue::LoopExit => {
                // Step 2: Create merges for loop exits.
                if node.input_at(1) == loop_node {
                    // Create a merge node from all iteration exits.
                    let merge_inputs = tmp_zone.allocate_array::<Ptr<Node>>(iteration_count as usize);
                    *merge_inputs.add(0).m() = node;
                    for i in 1..iteration_count {
                        *merge_inputs.offset(i as isize).m() = copier.map_with_copy_index(node, i - 1);
                    }
                    let merge_node = graph.new_node_with_input_count(
                        common.merge(iteration_count as i32),
                        iteration_count as i32,
                        merge_inputs,
                        false,
                    );
                    // Replace all uses of the loop exit with the merge node.
                    let range_2 = node.use_edges();
                    let begin_2 = range_2.begin();
                    let end_2 = range_2.end();
                    while begin_2.ne(end_2) {
                        let use_edge = begin_2.deref();
                        let use_ = use_edge.from();
                        if UnorderedSetNodeZoneAllocator::count(&*loop_, use_.p()) == 1 {
                            // Uses within the loop will be LoopExitEffects and
                            // LoopExitValues. We need to create a phi from all loop
                            // iterations. Its merge will be the merge node for LoopExits.
                            let phi_operator: Ptr<Operator> = if matches!(use_.opcode(), IrOpcodeValue::LoopExitEffect)
                            {
                                common.effect_phi(iteration_count as i32)
                            } else {
                                common.phi(loop_exit_value_representation_of(use_.op()), iteration_count as i32)
                            };
                            let phi_inputs =
                                tmp_zone.allocate_array::<Ptr<Node>>(iteration_count.wrapping_add(1) as usize);
                            *phi_inputs.add(0).m() = use_;
                            for i in 1..iteration_count {
                                *phi_inputs.offset(i as isize).m() = copier.map_with_copy_index(use_, i - 1);
                            }
                            *phi_inputs.offset(iteration_count as isize).m() = merge_node;
                            let phi = graph.new_node_with_input_count(
                                phi_operator,
                                iteration_count.wrapping_add(1) as i32,
                                phi_inputs,
                                false,
                            );
                            use_.replace_uses(phi);
                            // Repair phi which we just broke.
                            phi.replace_input(0, use_);
                        } else if use_ != merge_node {
                            // For uses outside the loop, simply redirect them to the merge.
                            use_.replace_input(use_edge.index(), merge_node);
                        }
                        begin_2.inc();
                    }
                }
            }
            IrOpcodeValue::Terminate => {
                // We only need to keep the Terminate node for the loop header of the
                // first iteration.
                for i in 0..unrolling_count {
                    copier.map_with_copy_index(node, i).kill();
                }
            }
            _ => {}
        }
        begin.inc();
    }
    // Step 3: Rewire the iterations of the loop. Each iteration should flow
    // into the next one, and the last should flow into the first.

    // 3a) Rewire control.

    // We start at index=1 assuming that index=0 is the (non-recursive) loop
    // entry.
    let mut input_index: i32 = 1;
    while input_index < loop_node.input_count() {
        let last_iteration_input = copier.map_with_copy_index(loop_node, unrolling_count - 1).input_at(input_index);
        let mut copy_index = unrolling_count - 1;
        while copy_index > 0 {
            copier.map_with_copy_index(loop_node, copy_index).replace_input(
                input_index,
                copier.map_with_copy_index(loop_node, copy_index - 1).input_at(input_index),
            );
            copy_index -= 1;
        }
        copier.map_with_copy_index(loop_node, 0).replace_input(input_index, loop_node.input_at(input_index));
        loop_node.replace_input(input_index, last_iteration_input);
        input_index += 1;
    }
    // The loop of each following iteration will become a merge. We need to remove
    // its non-recursive input.
    for i in 0..unrolling_count {
        copier.map_with_copy_index(loop_node, i).remove_input(0);
        NodeProperties::change_op(
            copier.map_with_copy_index(loop_node, i),
            common.merge(loop_node.input_count().wrapping_sub(1)),
        );
    }
    // 3b) Rewire phis and loop exits.
    let range_2 = loop_node.uses();
    let begin_2 = range_2.begin();
    let end_2 = range_2.end();
    while begin_2.ne(end_2) {
        let use_ = begin_2.deref();
        if NodeProperties::is_phi(use_) {
            let count: i32 = if matches!(use_.opcode(), IrOpcodeValue::Phi) {
                use_.op().value_input_count()
            } else {
                use_.op().effect_input_count()
            };
            // Phis depending on the loop header should take their input from the
            // previous iteration instead.
            for input_index in 1..count {
                let last_iteration_input = copier.map_with_copy_index(use_, unrolling_count - 1).input_at(input_index);
                let mut copy_index = unrolling_count - 1;
                while copy_index > 0 {
                    copier.map_with_copy_index(use_, copy_index).replace_input(
                        input_index,
                        copier.map_with_copy_index(use_, copy_index - 1).input_at(input_index),
                    );
                    copy_index -= 1;
                }
                copier.map_with_copy_index(use_, 0).replace_input(input_index, use_.input_at(input_index));
                use_.replace_input(input_index, last_iteration_input);
            }
            // Phis in each following iteration should not depend on the
            // (non-recursive) entry to the loop. Remove their first input.
            for i in 0..unrolling_count {
                copier.map_with_copy_index(use_, i).remove_input(0);
                NodeProperties::change_op(
                    copier.map_with_copy_index(use_, i),
                    common.resize_merge_or_phi(use_.op(), count.wrapping_sub(1)),
                );
            }
        }
        // Loop exits should point to the loop header.
        if matches!(use_.opcode(), IrOpcodeValue::LoopExit) {
            for i in 0..unrolling_count {
                copier.map_with_copy_index(use_, i).replace_input(1, loop_node);
            }
        }
        begin_2.inc();
    }
}
