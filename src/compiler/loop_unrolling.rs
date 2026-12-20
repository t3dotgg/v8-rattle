// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/loop-unrolling.cc, src/compiler/loop-unrolling.h

use crate::lib::__hash_table::__hash_const_iterator_8a8b;
use crate::lib::unordered_set::unordered_set_Node_ptr_a740;
use crate::src::base::iterator::make_iterator_range;
use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, LoopExitValueRepresentationOf};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::loop_analysis::NodeCopier;
use crate::src::compiler::node::{Edge, Node, Node_UseEdges_iterator, Node_Uses_const_iterator};
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneUnorderedSet_Node_ptr, ZoneVector};

pub unsafe fn UnrollLoop(
    loop_node: *mut Node,
    loop_: *mut ZoneUnorderedSet_Node_ptr,
    depth: u32,
    graph: *mut TFGraph,
    common: *mut CommonOperatorBuilder,
    tmp_zone: *mut Zone,
    source_positions: *mut SourcePositionTable,
    node_origins: *mut NodeOriginTable,
) {
    // No back-jump to the loop header means this is not really a loop.
    if Node::InputCount(loop_node) < 2 {
        return;
    }
    let unrolling_count = unrolling_count_heuristic(
        unordered_set_Node_ptr_a740::__Cr_size_const_87a48(loop_ as *const unordered_set_Node_ptr_a740) as u32,
        depth,
    );
    if unrolling_count == 0 {
        return;
    }
    let iteration_count = unrolling_count.wrapping_add(1);
    let copied_size = (unordered_set_Node_ptr_a740::__Cr_size_const_87a48(loop_ as *const unordered_set_Node_ptr_a740)
        as u32)
        .wrapping_mul(iteration_count);
    let mut copies = ZoneVector::<*mut Node>::new(tmp_zone);
    rt::local!(copier, NodeCopier);
    NodeCopier::ctor(copier, graph, copied_size, &raw mut copies, unrolling_count);
    SourcePositionTable::AddDecorator(source_positions);
    NodeCopier::CopyNodes_026d(
        copier,
        graph,
        tmp_zone,
        TFGraph::NewNode(graph, CommonOperatorBuilder::Dead(common)),
        make_iterator_range::<__hash_const_iterator_8a8b>(
            unordered_set_Node_ptr_a740::__Cr_begin_cd7a7(loop_ as *mut unordered_set_Node_ptr_a740),
            unordered_set_Node_ptr_a740::__Cr_end_03469(loop_ as *mut unordered_set_Node_ptr_a740),
        ),
        source_positions,
        node_origins,
    );
    SourcePositionTable::RemoveDecorator(source_positions);
    // The terminator nodes in the copies need to get connected to the graph's end
    // node, except Terminate nodes which will be deleted anyway.
    for node in
        rt::values(ZoneVector::<*mut Node>::begin(&raw mut copies), ZoneVector::<*mut Node>::end(&raw mut copies))
    {
        if IrOpcode::IsGraphTerminator(Node::opcode(node))
            && Node::opcode(node) != IrOpcode::kTerminate
            && Node::UseCount(node) == 0
        {
            NodeProperties::MergeControlToEnd(graph, common, node);
        }
    }
    let range_2 = Node::uses(loop_node);
    let mut begin_2 = range_2.begin();
    let end_2 = range_2.end();
    while begin_2.op_ne(end_2) {
        let node = begin_2.op_deref();
        match Node::opcode(node) {
            IrOpcode::kBranch => 'switch: {
                // ** Step 1: Remove stack checks from all but the first iteration of the
                // loop. **
                let stack_check = Node::InputAt(node, 0);
                if Node::opcode(stack_check) != IrOpcode::kStackPointerGreaterThan {
                    break 'switch;
                }
                // Replace value uses of the stack check with {true}, and remove the
                // stack check from the effect chain.
                for i in 0..unrolling_count {
                    let range_3 = Node::use_edges(NodeCopier::map_u32(copier, stack_check, i));
                    let mut begin_3 = range_3.begin();
                    let end_3 = range_3.end();
                    while begin_3.op_ne(end_3) {
                        let mut use_edge = begin_3.op_deref();
                        if NodeProperties::IsValueEdge(use_edge) {
                            Edge::UpdateTo(
                                &raw mut use_edge,
                                TFGraph::NewNode(graph, CommonOperatorBuilder::Int32Constant(common, 1)),
                            );
                        } else if NodeProperties::IsEffectEdge(use_edge) {
                            Edge::UpdateTo(
                                &raw mut use_edge,
                                NodeProperties::GetEffectInput(NodeCopier::map_u32(copier, stack_check, i), 0),
                            );
                        } else {
                            rt::fatal!(V8_Fatal, c"unreachable code");
                        }
                        Node_UseEdges_iterator::op_inc(&raw mut begin_3);
                    }
                }
            }
            IrOpcode::kLoopExit => {
                // ** Step 2: Create merges for loop exits. **
                if Node::InputAt(node, 1) == loop_node {
                    // Create a merge node from all iteration exits.
                    let merge_inputs = Zone::AllocateArray::<*mut Node>(tmp_zone, iteration_count as usize);
                    *merge_inputs.add(0) = node;
                    for i in 1..iteration_count {
                        *merge_inputs.offset(i as isize) = NodeCopier::map_u32(copier, node, i.wrapping_sub(1));
                    }
                    let merge_node = TFGraph::NewNode_i32(
                        graph,
                        CommonOperatorBuilder::Merge(common, iteration_count as i32),
                        iteration_count as i32,
                        merge_inputs,
                        false,
                    );
                    // Replace all uses of the loop exit with the merge node.
                    let range_4 = Node::use_edges(node);
                    let mut begin_4 = range_4.begin();
                    let end_4 = range_4.end();
                    while begin_4.op_ne(end_4) {
                        let mut use_edge = begin_4.op_deref();
                        let use_ = use_edge.from();
                        if unordered_set_Node_ptr_a740::count_Node_ptr_ref(
                            loop_ as *const unordered_set_Node_ptr_a740,
                            &raw const use_,
                        ) == 1
                        {
                            // Uses within the loop will be LoopExitEffects and
                            // LoopExitValues. We need to create a phi from all loop
                            // iterations. Its merge will be the merge node for LoopExits.
                            let phi_operator: *const Operator = if Node::opcode(use_) == IrOpcode::kLoopExitEffect {
                                CommonOperatorBuilder::EffectPhi(common, iteration_count as i32)
                            } else {
                                CommonOperatorBuilder::Phi(
                                    common,
                                    LoopExitValueRepresentationOf(Node::op(use_)),
                                    iteration_count as i32,
                                )
                            };
                            let phi_inputs =
                                Zone::AllocateArray::<*mut Node>(tmp_zone, iteration_count.wrapping_add(1) as usize);
                            *phi_inputs.add(0) = use_;
                            for i in 1..iteration_count {
                                *phi_inputs.offset(i as isize) = NodeCopier::map_u32(copier, use_, i.wrapping_sub(1));
                            }
                            *phi_inputs.offset(iteration_count as isize) = merge_node;
                            let phi = TFGraph::NewNode_i32(
                                graph,
                                phi_operator,
                                iteration_count.wrapping_add(1) as i32,
                                phi_inputs,
                                false,
                            );
                            Node::ReplaceUses(use_, phi);
                            // Repair phi which we just broke.
                            Node::ReplaceInput(phi, 0, use_);
                        } else if use_ != merge_node {
                            // For uses outside the loop, simply redirect them to the merge.
                            Node::ReplaceInput(use_, use_edge.index(), merge_node);
                        }
                        Node_UseEdges_iterator::op_inc(&raw mut begin_4);
                    }
                }
            }
            IrOpcode::kTerminate => {
                // We only need to keep the Terminate node for the loop header of the
                // first iteration.
                for i in 0..unrolling_count {
                    Node::Kill(NodeCopier::map_u32(copier, node, i));
                }
            }
            _ => {}
        }
        Node_Uses_const_iterator::op_inc(&raw mut begin_2);
    }
    // ** Step 3: Rewire the iterations of the loop. Each iteration should flow
    // into the next one, and the last should flow into the first. **

    // 3a) Rewire control.

    // We start at index=1 assuming that index=0 is the (non-recursive) loop
    // entry.
    let mut input_index: i32 = 1;
    while input_index < Node::InputCount(loop_node) {
        let last_iteration_input =
            Node::InputAt(NodeCopier::map_u32(copier, loop_node, unrolling_count.wrapping_sub(1)), input_index);
        let mut copy_index = unrolling_count.wrapping_sub(1);
        while copy_index > 0 {
            Node::ReplaceInput(
                NodeCopier::map_u32(copier, loop_node, copy_index),
                input_index,
                Node::InputAt(NodeCopier::map_u32(copier, loop_node, copy_index.wrapping_sub(1)), input_index),
            );
            copy_index = copy_index.wrapping_sub(1);
        }
        Node::ReplaceInput(
            NodeCopier::map_u32(copier, loop_node, 0),
            input_index,
            Node::InputAt(loop_node, input_index),
        );
        Node::ReplaceInput(loop_node, input_index, last_iteration_input);
        input_index = input_index.wrapping_add(1);
    }
    // The loop of each following iteration will become a merge. We need to remove
    // its non-recursive input.
    for i in 0..unrolling_count {
        Node::RemoveInput(NodeCopier::map_u32(copier, loop_node, i), 0);
        NodeProperties::ChangeOp(
            NodeCopier::map_u32(copier, loop_node, i),
            CommonOperatorBuilder::Merge(common, Node::InputCount(loop_node).wrapping_sub(1)),
        );
    }
    // 3b) Rewire phis and loop exits.
    let range_5 = Node::uses(loop_node);
    let mut begin_5 = range_5.begin();
    let end_5 = range_5.end();
    while begin_5.op_ne(end_5) {
        let use_ = begin_5.op_deref();
        if NodeProperties::IsPhi(use_) {
            let count: i32 = if Node::opcode(use_) == IrOpcode::kPhi {
                Operator::ValueInputCount(Node::op(use_))
            } else {
                Operator::EffectInputCount(Node::op(use_))
            };
            // Phis depending on the loop header should take their input from the
            // previous iteration instead.
            for input_index in 1..count {
                let last_iteration_input =
                    Node::InputAt(NodeCopier::map_u32(copier, use_, unrolling_count.wrapping_sub(1)), input_index);
                let mut copy_index = unrolling_count.wrapping_sub(1);
                while copy_index > 0 {
                    Node::ReplaceInput(
                        NodeCopier::map_u32(copier, use_, copy_index),
                        input_index,
                        Node::InputAt(NodeCopier::map_u32(copier, use_, copy_index.wrapping_sub(1)), input_index),
                    );
                    copy_index = copy_index.wrapping_sub(1);
                }
                Node::ReplaceInput(NodeCopier::map_u32(copier, use_, 0), input_index, Node::InputAt(use_, input_index));
                Node::ReplaceInput(use_, input_index, last_iteration_input);
            }
            // Phis in each following iteration should not depend on the
            // (non-recursive) entry to the loop. Remove their first input.
            for i in 0..unrolling_count {
                Node::RemoveInput(NodeCopier::map_u32(copier, use_, i), 0);
                NodeProperties::ChangeOp(
                    NodeCopier::map_u32(copier, use_, i),
                    CommonOperatorBuilder::ResizeMergeOrPhi(common, Node::op(use_), count.wrapping_sub(1)),
                );
            }
        }
        // Loop exits should point to the loop header.
        if Node::opcode(use_) == IrOpcode::kLoopExit {
            for i in 0..unrolling_count {
                Node::ReplaceInput(NodeCopier::map_u32(copier, use_, i), 1, loop_node);
            }
        }
        Node_Uses_const_iterator::op_inc(&raw mut begin_5);
    }
}

// Loop unrolling is an optimization that copies the body of a loop and creates
// a fresh loop, whose iteration corresponds to 2 or more iterations of the
// initial loop. For a high-level description of the algorithm see
// https://bit.ly/3G0VdWW.

pub const kMaximumUnnestedSize: u32 = 50;

pub const kMaximumUnrollingCount: u32 = 5;

/// A simple heuristic to decide how many times to unroll a loop. Favors small
/// and deeply nested loops.
/// TODO(manoskouk): Investigate how this can be improved.
#[inline(always)]
pub unsafe fn unrolling_count_heuristic(size: u32, depth: u32) -> u32 {
    rt::div(depth.wrapping_add(1).wrapping_mul(kMaximumUnnestedSize), size).min(kMaximumUnrollingCount)
}
