// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/loop-peeling.cc, src/compiler/loop-peeling.h

use crate::src::compiler::common_operator::{CommonOperatorBuilder, LoopExitValueRepresentationOf};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::loop_analysis::{LoopFinder, LoopTree, LoopTree_Loop, NodeCopier, kAssumedLoopEntryIndex};
use crate::src::compiler::node::{Edge, Node, Node_UseEdges_iterator};
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::lib::queue::queue_Node_ptr_ZoneDeque_Node_ptr;
use crate::src::flags::flags::FlagValues;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneQueue_Node_ptr, ZoneVector_Loop_ptr, internal_ZoneVector_Node_ptr_45226};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PeeledIterationImpl {
    pub node_pairs_: internal_ZoneVector_Node_ptr_45226,
}

impl PeeledIterationImpl {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { node_pairs_: internal_ZoneVector_Node_ptr_45226::new(zone) } }
}

impl PeeledIteration {
    pub unsafe fn map(this: *mut Self, node: *mut Node) -> *mut Node {
        // TODO(turbofan): we use a simple linear search, since the peeled iteration
        // is really only used in testing.
        let impl_ = this as *mut PeeledIterationImpl;
        let mut i: usize = 0;
        while i < internal_ZoneVector_Node_ptr_45226::size(&raw const (*impl_).node_pairs_) {
            if *internal_ZoneVector_Node_ptr_45226::op_index(&raw mut (*impl_).node_pairs_, i) == node {
                return *internal_ZoneVector_Node_ptr_45226::op_index(&raw mut (*impl_).node_pairs_, i.wrapping_add(1));
            }
            i = i.wrapping_add(2);
        }
        node
    }
}

impl LoopPeeler {
    pub unsafe fn Peel(this: *mut Self, loop_: *mut LoopTree_Loop) -> *mut PeeledIteration {
        if !Self::CanPeel(this, loop_) {
            return std::ptr::null_mut::<PeeledIteration>();
        }
        // ============================================================================
        // Construct the peeled iteration.
        // ============================================================================
        let iter = Zone::New_PeeledIterationImpl_Zone_ptr_ref((*this).tmp_zone_, &raw const (*this).tmp_zone_);
        let estimated_peeled_size: u32 = 5u32.wrapping_add(LoopTree_Loop::TotalSize(loop_).wrapping_mul(2));
        let mut copier = rt::room!(NodeCopier);
        NodeCopier::ctor(&raw mut copier, (*this).graph_, estimated_peeled_size, &raw mut (*iter).node_pairs_, 1);
        let dead = TFGraph::NewNode((*this).graph_, CommonOperatorBuilder::Dead((*this).common_));
        // Map the loop header nodes to their entry values.
        let range_1 = LoopTree::HeaderNodes((*this).loop_tree_, loop_);
        for node in rt::values(range_1.begin(), range_1.end()) {
            NodeCopier::Insert(&raw mut copier, node, Node::InputAt(node, kAssumedLoopEntryIndex));
        }
        // Copy all the nodes of loop body for the peeled iteration.
        NodeCopier::CopyNodes_Node_ptr_ptr(
            &raw mut copier,
            (*this).graph_,
            (*this).tmp_zone_,
            dead,
            LoopTree::BodyNodes((*this).loop_tree_, loop_),
            (*this).source_positions_,
            (*this).node_origins_,
        );
        // ============================================================================
        // Replace the entry to the loop with the output of the peeled iteration.
        // ============================================================================
        let loop_node = LoopTree::GetLoopControl((*this).loop_tree_, loop_);
        let mut new_entry = std::ptr::null_mut::<Node>();
        let backedges: i32 = Node::InputCount(loop_node).wrapping_sub(1);
        if backedges > 1 {
            // Multiple backedges from original loop, therefore multiple output edges
            // from the peeled iteration.
            let mut inputs = internal_ZoneVector_Node_ptr_45226::new((*this).tmp_zone_);
            let mut i: i32 = 1;
            while i < Node::InputCount(loop_node) {
                internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_4fc4d(
                    &raw mut inputs,
                    &mut NodeCopier::map(&raw mut copier, Node::InputAt(loop_node, i)),
                );
                i = i.wrapping_add(1);
            }
            let merge = TFGraph::NewNode_i32(
                (*this).graph_,
                CommonOperatorBuilder::Merge((*this).common_, backedges),
                backedges,
                internal_ZoneVector_Node_ptr_45226::op_index(&raw mut inputs, 0),
                false,
            );
            // Merge values from the multiple output edges of the peeled iteration.
            let range_2 = LoopTree::HeaderNodes((*this).loop_tree_, loop_);
            for node in rt::values(range_2.begin(), range_2.end()) {
                if Node::opcode(node) as i32 == IrOpcode::kLoop as i32 {
                    continue;
                }
                internal_ZoneVector_Node_ptr_45226::clear(&raw mut inputs);
                for i in 0..backedges {
                    internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_4fc4d(
                        &raw mut inputs,
                        &mut NodeCopier::map(&raw mut copier, Node::InputAt(node, 1i32.wrapping_add(i))),
                    );
                }
                for input in rt::values(
                    internal_ZoneVector_Node_ptr_45226::begin(&raw mut inputs),
                    internal_ZoneVector_Node_ptr_45226::end(&raw mut inputs),
                ) {
                    if input != *internal_ZoneVector_Node_ptr_45226::op_index(&raw mut inputs, 0) {
                        internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
                            &raw mut inputs,
                            &raw const merge,
                        );
                        let op = CommonOperatorBuilder::ResizeMergeOrPhi((*this).common_, Node::op(node), backedges);
                        let phi = TFGraph::NewNode_i32(
                            (*this).graph_,
                            op,
                            backedges.wrapping_add(1),
                            internal_ZoneVector_Node_ptr_45226::op_index(&raw mut inputs, 0),
                            false,
                        );
                        Node::ReplaceInput(node, 0, phi);
                        break;
                    }
                }
            }
            new_entry = merge;
        } else {
            // Only one backedge, simply replace the input to loop with output of
            // peeling.
            let range_4 = LoopTree::HeaderNodes((*this).loop_tree_, loop_);
            for node in rt::values(range_4.begin(), range_4.end()) {
                Node::ReplaceInput(node, 0, NodeCopier::map(&raw mut copier, Node::InputAt(node, 1)));
            }
            new_entry = NodeCopier::map(&raw mut copier, Node::InputAt(loop_node, 1));
        }
        Node::ReplaceInput(loop_node, 0, new_entry);
        // ============================================================================
        // Change the exit and exit markers to merge/phi/effect-phi.
        // ============================================================================
        let range_5 = LoopTree::ExitNodes((*this).loop_tree_, loop_);
        for exit in rt::values(range_5.begin(), range_5.end()) {
            match Node::opcode(exit) {
                IrOpcode::kLoopExit => {
                    // Change the loop exit node to a merge node.
                    Node::ReplaceInput(exit, 1, NodeCopier::map(&raw mut copier, Node::InputAt(exit, 0)));
                    NodeProperties::ChangeOp(exit, CommonOperatorBuilder::Merge((*this).common_, 2));
                }
                IrOpcode::kLoopExitValue => {
                    // Change exit marker to phi.
                    Node::InsertInput(
                        exit,
                        TFGraph::zone((*this).graph_),
                        1,
                        NodeCopier::map(&raw mut copier, Node::InputAt(exit, 0)),
                    );
                    NodeProperties::ChangeOp(
                        exit,
                        CommonOperatorBuilder::Phi((*this).common_, LoopExitValueRepresentationOf(Node::op(exit)), 2),
                    );
                }
                IrOpcode::kLoopExitEffect => {
                    // Change effect exit marker to effect phi.
                    Node::InsertInput(
                        exit,
                        TFGraph::zone((*this).graph_),
                        1,
                        NodeCopier::map(&raw mut copier, Node::InputAt(exit, 0)),
                    );
                    NodeProperties::ChangeOp(exit, CommonOperatorBuilder::EffectPhi((*this).common_, 2));
                }
                _ => {}
            }
        }
        iter as *mut PeeledIteration
    }

    pub unsafe fn PeelInnerLoops(this: *mut Self, loop_: *mut LoopTree_Loop) {
        // If the loop has nested loops, peel inside those.
        if !ZoneVector_Loop_ptr::empty(LoopTree_Loop::children(loop_)) {
            let range_1: *const ZoneVector_Loop_ptr = LoopTree_Loop::children(loop_);
            for inner_loop in
                rt::values(ZoneVector_Loop_ptr::begin_const(range_1), ZoneVector_Loop_ptr::end_const(range_1))
            {
                Self::PeelInnerLoops(this, inner_loop);
            }
            return;
        }
        // Only peel small-enough loops.
        if LoopTree_Loop::TotalSize(loop_) as usize > Self::kMaxPeeledNodes {
            return;
        }
        if FlagValues::trace_turbo_loop.to_bool() {
            PrintF(c"Peeling loop with header: ".as_ptr(), rt::va!());
            let range_2 = LoopTree::HeaderNodes((*this).loop_tree_, loop_);
            for node in rt::values(range_2.begin(), range_2.end()) {
                PrintF(c"%i ".as_ptr(), rt::va!(Node::id(node)));
            }
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::Peel(this, loop_);
    }

    pub unsafe fn EliminateLoopExit(node: *mut Node) {
        // The exit markers take the loop exit as input. We iterate over uses
        // and remove all the markers from the graph.
        let range_1 = Node::use_edges(node);
        let mut begin_1: Node_UseEdges_iterator = range_1.begin();
        let end_1: Node_UseEdges_iterator = range_1.end();
        while begin_1.op_ne(end_1) {
            let edge: Edge = begin_1.op_deref();
            if NodeProperties::IsControlEdge(edge) {
                let marker: *mut Node = edge.from();
                if Node::opcode(marker) as i32 == IrOpcode::kLoopExitValue as i32 {
                    NodeProperties::ReplaceUses(
                        marker,
                        Node::InputAt(marker, 0),
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>(),
                    );
                    Node::Kill(marker);
                } else if Node::opcode(marker) as i32 == IrOpcode::kLoopExitEffect as i32 {
                    NodeProperties::ReplaceUses(
                        marker,
                        std::ptr::null_mut::<Node>(),
                        NodeProperties::GetEffectInput(marker, 0),
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>(),
                    );
                    Node::Kill(marker);
                }
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_1);
        }
        NodeProperties::ReplaceUses(
            node,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
            NodeProperties::GetControlInput(node, 0),
            std::ptr::null_mut::<Node>(),
        );
        Node::Kill(node);
    }

    pub unsafe fn PeelInnerLoopsOfTree(this: *mut Self) {
        let range_1: *const ZoneVector_Loop_ptr = LoopTree::outer_loops((*this).loop_tree_);
        for loop_ in rt::values(ZoneVector_Loop_ptr::begin_const(range_1), ZoneVector_Loop_ptr::end_const(range_1)) {
            Self::PeelInnerLoops(this, loop_);
        }
        Self::EliminateLoopExits((*this).graph_, (*this).tmp_zone_);
    }

    // static
    pub unsafe fn EliminateLoopExits(graph: *mut TFGraph, tmp_zone: *mut Zone) {
        let mut queue = ZoneQueue_Node_ptr::new(tmp_zone);
        let _queue = rt::guard(&raw mut queue);
        let mut visited = rt::room!(BitVector);
        BitVector::ctor_i32(&raw mut visited, TFGraph::NodeCount(graph) as i32, tmp_zone);
        queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_Node_ptr_ref_a1875(&raw mut queue.base, &mut TFGraph::end(graph));
        while !queue_Node_ptr_ZoneDeque_Node_ptr::empty(&raw const queue.base) {
            let node = *queue_Node_ptr_ZoneDeque_Node_ptr::front(&raw mut queue.base);
            queue_Node_ptr_ZoneDeque_Node_ptr::pop(&raw mut queue.base);
            if Node::opcode(node) as i32 == IrOpcode::kLoopExit as i32 {
                let control = NodeProperties::GetControlInput(node, 0);
                Self::EliminateLoopExit(node);
                if !BitVector::Contains(&raw const visited, Node::id(control) as i32) {
                    BitVector::Add(&raw mut visited, Node::id(control) as i32);
                    queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_Node_ptr_ref_877c5(
                        &raw mut queue.base,
                        &raw const control,
                    );
                }
            } else {
                let mut i: i32 = 0;
                while i < Operator::ControlInputCount(Node::op(node)) {
                    let control = NodeProperties::GetControlInput(node, i);
                    if !BitVector::Contains(&raw const visited, Node::id(control) as i32) {
                        BitVector::Add(&raw mut visited, Node::id(control) as i32);
                        queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_Node_ptr_ref_877c5(
                            &raw mut queue.base,
                            &raw const control,
                        );
                    }
                    i = i.wrapping_add(1);
                }
            }
        }
    }
}

// Represents the output of peeling a loop, which is basically the mapping
// from the body of the loop to the corresponding nodes in the peeled
// iteration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PeeledIteration {
    pub _empty: u8,
}

// Implements loop peeling.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeeler {
    pub graph_: *mut TFGraph,
    pub common_: *mut CommonOperatorBuilder,
    pub loop_tree_: *mut LoopTree,
    pub tmp_zone_: *mut Zone,
    pub source_positions_: *mut SourcePositionTable,
    pub node_origins_: *mut NodeOriginTable,
}

impl LoopPeeler {
    #[inline]
    pub unsafe fn new(
        graph: *mut TFGraph,
        common: *mut CommonOperatorBuilder,
        loop_tree: *mut LoopTree,
        tmp_zone: *mut Zone,
        source_positions: *mut SourcePositionTable,
        node_origins: *mut NodeOriginTable,
    ) -> Self {
        Self {
            graph_: graph,
            common_: common,
            loop_tree_: loop_tree,
            tmp_zone_: tmp_zone,
            source_positions_: source_positions,
            node_origins_: node_origins,
        }
    }

    #[inline]
    pub unsafe fn CanPeel(this: *mut Self, loop_: *mut LoopTree_Loop) -> bool {
        LoopFinder::HasMarkedExits((*this).loop_tree_, loop_)
    }

    pub const kMaxPeeledNodes: usize = 1000;
}
