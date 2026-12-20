// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/loop-unrolling.cc, src/compiler/loop-unrolling.h

use crate::lib::hash_table::HashConstIteratorNodePtrHashNodePtr;
use crate::lib::unordered_set::UnorderedSetNodeNodePtrZoneAllocator;
use crate::src::base::iterator::make_iterator_range;
use crate::src::base::logging::unreachable;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, loop_exit_value_representation_of};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::loop_analysis::NodeCopier;
use crate::src::compiler::node::{Edge, Node, UseEdgesIterator, UsesConstIterator};
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneUnorderedSetNode, ZoneVector};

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
    loop_node: *mut Node,
    loop_: *mut ZoneUnorderedSetNode,
    depth: u32,
    graph: *mut TFGraph,
    common: *mut CommonOperatorBuilder,
    tmp_zone: *mut Zone,
    source_positions: *mut SourcePositionTable,
    node_origins: *mut NodeOriginTable,
) {
    // No back-jump to the loop header means this is not really a loop.
    if Node::input_count(loop_node) < 2 {
        return;
    }
    let unrolling_count = unrolling_count_heuristic(
        UnorderedSetNodeNodePtrZoneAllocator::size(loop_ as *const UnorderedSetNodeNodePtrZoneAllocator) as u32,
        depth,
    );
    if unrolling_count == 0 {
        return;
    }
    let iteration_count = unrolling_count.wrapping_add(1);
    let copied_size = (UnorderedSetNodeNodePtrZoneAllocator::size(loop_ as *const UnorderedSetNodeNodePtrZoneAllocator)
        as u32)
        .wrapping_mul(iteration_count);
    let mut copies = ZoneVector::<*mut Node>::new(tmp_zone);
    rt::local!(copier = NodeCopier::construct(graph, copied_size, &raw mut copies, unrolling_count));
    SourcePositionTable::add_decorator(source_positions);
    NodeCopier::copy_nodes_node_ptr_hash_node_ptr_hash_const_iterator(
        copier,
        graph,
        tmp_zone,
        TFGraph::new_node_2(graph, CommonOperatorBuilder::dead(common)),
        make_iterator_range::<HashConstIteratorNodePtrHashNodePtr>(
            UnorderedSetNodeNodePtrZoneAllocator::begin(loop_ as *mut UnorderedSetNodeNodePtrZoneAllocator),
            UnorderedSetNodeNodePtrZoneAllocator::end(loop_ as *mut UnorderedSetNodeNodePtrZoneAllocator),
        ),
        source_positions,
        node_origins,
    );
    SourcePositionTable::remove_decorator(source_positions);
    // The terminator nodes in the copies need to get connected to the graph's end
    // node, except Terminate nodes which will be deleted anyway.
    for node in
        rt::values(ZoneVector::<*mut Node>::begin(&raw mut copies), ZoneVector::<*mut Node>::end(&raw mut copies))
    {
        if IrOpcode::is_graph_terminator(Node::opcode(node))
            && !matches!(Node::opcode(node), IrOpcodeValue::Terminate)
            && Node::use_count(node) == 0
        {
            NodeProperties::merge_control_to_end(graph, common, node);
        }
    }
    let range = Node::uses(loop_node);
    let mut begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let node = begin.deref();
        match Node::opcode(node) {
            IrOpcodeValue::Branch => 'switch: {
                // ** Step 1: Remove stack checks from all but the first iteration of the
                // loop. **
                let stack_check = Node::input_at(node, 0);
                if !matches!(Node::opcode(stack_check), IrOpcodeValue::StackPointerGreaterThan) {
                    break 'switch;
                }
                // Replace value uses of the stack check with {true}, and remove the
                // stack check from the effect chain.
                for i in 0..unrolling_count {
                    let range_2 = Node::use_edges(NodeCopier::map_with_copy_index(copier, stack_check, i));
                    let mut begin_2 = range_2.begin();
                    let end_2 = range_2.end();
                    while begin_2.ne(end_2) {
                        let mut use_edge = begin_2.deref();
                        if NodeProperties::is_value_edge(use_edge) {
                            Edge::update_to(
                                &raw mut use_edge,
                                TFGraph::new_node_2(graph, CommonOperatorBuilder::int32_constant(common, 1)),
                            );
                        } else if NodeProperties::is_effect_edge(use_edge) {
                            Edge::update_to(
                                &raw mut use_edge,
                                NodeProperties::get_effect_input(
                                    NodeCopier::map_with_copy_index(copier, stack_check, i),
                                    0,
                                ),
                            );
                        } else {
                            unreachable!();
                        }
                        UseEdgesIterator::inc(&raw mut begin_2);
                    }
                }
            }
            IrOpcodeValue::LoopExit => {
                // ** Step 2: Create merges for loop exits. **
                if Node::input_at(node, 1) == loop_node {
                    // Create a merge node from all iteration exits.
                    let merge_inputs = Zone::allocate_array::<*mut Node>(tmp_zone, iteration_count as usize);
                    *merge_inputs.add(0) = node;
                    for i in 1..iteration_count {
                        *merge_inputs.offset(i as isize) = NodeCopier::map_with_copy_index(copier, node, i - 1);
                    }
                    let merge_node = TFGraph::new_node_with_input_count(
                        graph,
                        CommonOperatorBuilder::merge(common, iteration_count as i32),
                        iteration_count as i32,
                        merge_inputs,
                        false,
                    );
                    // Replace all uses of the loop exit with the merge node.
                    let range_2 = Node::use_edges(node);
                    let mut begin_2 = range_2.begin();
                    let end_2 = range_2.end();
                    while begin_2.ne(end_2) {
                        let mut use_edge = begin_2.deref();
                        let use_ = use_edge.from();
                        if UnorderedSetNodeNodePtrZoneAllocator::count(
                            loop_ as *const UnorderedSetNodeNodePtrZoneAllocator,
                            &raw const use_,
                        ) == 1
                        {
                            // Uses within the loop will be LoopExitEffects and
                            // LoopExitValues. We need to create a phi from all loop
                            // iterations. Its merge will be the merge node for LoopExits.
                            let phi_operator: *const Operator =
                                if matches!(Node::opcode(use_), IrOpcodeValue::LoopExitEffect) {
                                    CommonOperatorBuilder::effect_phi(common, iteration_count as i32)
                                } else {
                                    CommonOperatorBuilder::phi(
                                        common,
                                        loop_exit_value_representation_of(Node::op(use_)),
                                        iteration_count as i32,
                                    )
                                };
                            let phi_inputs =
                                Zone::allocate_array::<*mut Node>(tmp_zone, iteration_count.wrapping_add(1) as usize);
                            *phi_inputs.add(0) = use_;
                            for i in 1..iteration_count {
                                *phi_inputs.offset(i as isize) = NodeCopier::map_with_copy_index(copier, use_, i - 1);
                            }
                            *phi_inputs.offset(iteration_count as isize) = merge_node;
                            let phi = TFGraph::new_node_with_input_count(
                                graph,
                                phi_operator,
                                iteration_count.wrapping_add(1) as i32,
                                phi_inputs,
                                false,
                            );
                            Node::replace_uses(use_, phi);
                            // Repair phi which we just broke.
                            Node::replace_input(phi, 0, use_);
                        } else if use_ != merge_node {
                            // For uses outside the loop, simply redirect them to the merge.
                            Node::replace_input(use_, use_edge.index(), merge_node);
                        }
                        UseEdgesIterator::inc(&raw mut begin_2);
                    }
                }
            }
            IrOpcodeValue::Terminate => {
                // We only need to keep the Terminate node for the loop header of the
                // first iteration.
                for i in 0..unrolling_count {
                    Node::kill(NodeCopier::map_with_copy_index(copier, node, i));
                }
            }
            _ => {}
        }
        UsesConstIterator::inc(&raw mut begin);
    }
    // ** Step 3: Rewire the iterations of the loop. Each iteration should flow
    // into the next one, and the last should flow into the first. **

    // 3a) Rewire control.

    // We start at index=1 assuming that index=0 is the (non-recursive) loop
    // entry.
    let mut input_index: i32 = 1;
    while input_index < Node::input_count(loop_node) {
        let last_iteration_input =
            Node::input_at(NodeCopier::map_with_copy_index(copier, loop_node, unrolling_count - 1), input_index);
        let mut copy_index = unrolling_count - 1;
        while copy_index > 0 {
            Node::replace_input(
                NodeCopier::map_with_copy_index(copier, loop_node, copy_index),
                input_index,
                Node::input_at(NodeCopier::map_with_copy_index(copier, loop_node, copy_index - 1), input_index),
            );
            copy_index -= 1;
        }
        Node::replace_input(
            NodeCopier::map_with_copy_index(copier, loop_node, 0),
            input_index,
            Node::input_at(loop_node, input_index),
        );
        Node::replace_input(loop_node, input_index, last_iteration_input);
        input_index += 1;
    }
    // The loop of each following iteration will become a merge. We need to remove
    // its non-recursive input.
    for i in 0..unrolling_count {
        Node::remove_input(NodeCopier::map_with_copy_index(copier, loop_node, i), 0);
        NodeProperties::change_op(
            NodeCopier::map_with_copy_index(copier, loop_node, i),
            CommonOperatorBuilder::merge(common, Node::input_count(loop_node).wrapping_sub(1)),
        );
    }
    // 3b) Rewire phis and loop exits.
    let range_2 = Node::uses(loop_node);
    let mut begin_2 = range_2.begin();
    let end_2 = range_2.end();
    while begin_2.ne(end_2) {
        let use_ = begin_2.deref();
        if NodeProperties::is_phi(use_) {
            let count: i32 = if matches!(Node::opcode(use_), IrOpcodeValue::Phi) {
                Operator::value_input_count(Node::op(use_))
            } else {
                Operator::effect_input_count(Node::op(use_))
            };
            // Phis depending on the loop header should take their input from the
            // previous iteration instead.
            for input_index in 1..count {
                let last_iteration_input =
                    Node::input_at(NodeCopier::map_with_copy_index(copier, use_, unrolling_count - 1), input_index);
                let mut copy_index = unrolling_count - 1;
                while copy_index > 0 {
                    Node::replace_input(
                        NodeCopier::map_with_copy_index(copier, use_, copy_index),
                        input_index,
                        Node::input_at(NodeCopier::map_with_copy_index(copier, use_, copy_index - 1), input_index),
                    );
                    copy_index -= 1;
                }
                Node::replace_input(
                    NodeCopier::map_with_copy_index(copier, use_, 0),
                    input_index,
                    Node::input_at(use_, input_index),
                );
                Node::replace_input(use_, input_index, last_iteration_input);
            }
            // Phis in each following iteration should not depend on the
            // (non-recursive) entry to the loop. Remove their first input.
            for i in 0..unrolling_count {
                Node::remove_input(NodeCopier::map_with_copy_index(copier, use_, i), 0);
                NodeProperties::change_op(
                    NodeCopier::map_with_copy_index(copier, use_, i),
                    CommonOperatorBuilder::resize_merge_or_phi(common, Node::op(use_), count.wrapping_sub(1)),
                );
            }
        }
        // Loop exits should point to the loop header.
        if matches!(Node::opcode(use_), IrOpcodeValue::LoopExit) {
            for i in 0..unrolling_count {
                Node::replace_input(NodeCopier::map_with_copy_index(copier, use_, i), 1, loop_node);
            }
        }
        UsesConstIterator::inc(&raw mut begin_2);
    }
}
