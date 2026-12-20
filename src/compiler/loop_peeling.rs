// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/loop-peeling.cc, src/compiler/loop-peeling.h

use crate::lib::queue::QueueNodePtrZoneDeque;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, loop_exit_value_representation_of};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::loop_analysis::{ASSUMED_LOOP_ENTRY_INDEX, LoopFinder, LoopTree, LoopTreeLoop, NodeCopier};
use crate::src::compiler::node::{Node, UseEdgesIterator};
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::flags::flags::FlagValues;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::utils::print_f;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneQueue, ZoneVector};

/// Represents the output of peeling a loop, which is basically the mapping
/// from the body of the loop to the corresponding nodes in the peeled
/// iteration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PeeledIteration {
    pub _empty: u8,
}

/// Implements loop peeling.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeeler {
    pub graph: *mut TFGraph,
    pub common: *mut CommonOperatorBuilder,
    pub loop_tree: *mut LoopTree,
    pub tmp_zone: *mut Zone,
    pub source_positions: *mut SourcePositionTable,
    pub node_origins: *mut NodeOriginTable,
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
        Self { graph, common, loop_tree, tmp_zone, source_positions, node_origins }
    }

    #[inline]
    pub unsafe fn can_peel(this: *mut Self, loop_: *mut LoopTreeLoop) -> bool {
        LoopFinder::has_marked_exits((*this).loop_tree, loop_)
    }

    pub const MAX_PEELED_NODES: usize = 1000;
}

// Loop peeling is an optimization that copies the body of a loop, creating
// a new copy of the body called the "peeled iteration" that represents the
// first iteration. Beginning with a loop as follows:

//             E
//             |                 A
//             |                 |                     (backedges)
//             | +---------------|---------------------------------+
//             | | +-------------|-------------------------------+ |
//             | | |             | +--------+                    | |
//             | | |             | | +----+ |                    | |
//             | | |             | | |    | |                    | |
//           ( Loop )<-------- ( phiA )   | |                    | |
//              |                 |       | |                    | |
//      ((======P=================U=======|=|=====))             | |
//      ((                                | |     ))             | |
//      ((        X <---------------------+ |     ))             | |
//      ((                                  |     ))             | |
//      ((     body                         |     ))             | |
//      ((                                  |     ))             | |
//      ((        Y <-----------------------+     ))             | |
//      ((                                        ))             | |
//      ((===K====L====M==========================))             | |
//           |    |    |                                         | |
//           |    |    +-----------------------------------------+ |
//           |    +------------------------------------------------+
//           |
//          exit

// The body of the loop is duplicated so that all nodes considered "inside"
// the loop (e.g. {P, U, X, Y, K, L, M}) have a corresponding copies in the
// peeled iteration (e.g. {P', U', X', Y', K', L', M'}). What were considered
// backedges of the loop correspond to edges from the peeled iteration to
// the main loop body, with multiple backedges requiring a merge.

// Similarly, any exits from the loop body need to be merged with "exits"
// from the peeled iteration, resulting in the graph as follows:

//             E
//             |                 A
//             |                 |
//      ((=====P'================U'===============))
//      ((                                        ))
//      ((        X'<-------------+               ))
//      ((                        |               ))
//      ((   peeled iteration     |               ))
//      ((                        |               ))
//      ((        Y'<-----------+ |               ))
//      ((                      | |               ))
//      ((===K'===L'====M'======|=|===============))
//           |    |     |       | |
//  +--------+    +-+ +-+       | |
//  |               | |         | |
//  |              Merge <------phi
//  |                |           |
//  |          +-----+           |
//  |          |                 |                     (backedges)
//  |          | +---------------|---------------------------------+
//  |          | | +-------------|-------------------------------+ |
//  |          | | |             | +--------+                    | |
//  |          | | |             | | +----+ |                    | |
//  |          | | |             | | |    | |                    | |
//  |        ( Loop )<-------- ( phiA )   | |                    | |
//  |           |                 |       | |                    | |
//  |   ((======P=================U=======|=|=====))             | |
//  |   ((                                | |     ))             | |
//  |   ((        X <---------------------+ |     ))             | |
//  |   ((                                  |     ))             | |
//  |   ((     body                         |     ))             | |
//  |   ((                                  |     ))             | |
//  |   ((        Y <-----------------------+     ))             | |
//  |   ((                                        ))             | |
//  |   ((===K====L====M==========================))             | |
//  |        |    |    |                                         | |
//  |        |    |    +-----------------------------------------+ |
//  |        |    +------------------------------------------------+
//  |        |
//  |        |
//  +----+ +-+
//       | |
//      Merge
//        |
//      exit

// Note that the boxes ((===)) above are not explicitly represented in the
// graph, but are instead computed by the {LoopFinder}.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PeeledIterationImpl {
    pub node_pairs: ZoneVector<*mut Node>,
}

impl PeeledIterationImpl {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { node_pairs: ZoneVector::<*mut Node>::new(zone) } }
}

impl PeeledIteration {
    /// Maps {node} to its corresponding copy in the peeled iteration, if
    /// the node was part of the body of the loop. Returns {node} otherwise.
    pub unsafe fn map(this: *mut Self, node: *mut Node) -> *mut Node {
        // TODO(turbofan): we use a simple linear search, since the peeled iteration
        // is really only used in testing.
        let impl_ = this as *mut PeeledIterationImpl;
        let mut i: usize = 0;
        while i < ZoneVector::<*mut Node>::size(&raw const (*impl_).node_pairs) {
            if *ZoneVector::<*mut Node>::index(&raw mut (*impl_).node_pairs, i) == node {
                return *ZoneVector::<*mut Node>::index(&raw mut (*impl_).node_pairs, i + 1);
            }
            i = i.wrapping_add(2);
        }
        node
    }
}

impl LoopPeeler {
    pub unsafe fn peel(this: *mut Self, loop_: *mut LoopTreeLoop) -> *mut PeeledIteration {
        if !Self::can_peel(this, loop_) {
            return std::ptr::null_mut::<PeeledIteration>();
        }
        // ============================================================================
        // Construct the peeled iteration.
        // ============================================================================
        let iter = Zone::make::<PeeledIterationImpl>((*this).tmp_zone, PeeledIterationImpl::new((*this).tmp_zone));
        let estimated_peeled_size: u32 = 5u32.wrapping_add(LoopTreeLoop::total_size(loop_).wrapping_mul(2));
        rt::local!(
            copier = NodeCopier::construct((*this).graph, estimated_peeled_size, &raw mut (*iter).node_pairs, 1)
        );
        let dead = TFGraph::new_node_2((*this).graph, CommonOperatorBuilder::dead((*this).common));
        // Map the loop header nodes to their entry values.
        let range = LoopTree::header_nodes((*this).loop_tree, loop_);
        for node in rt::values(range.begin(), range.end()) {
            NodeCopier::insert_node(copier, node, Node::input_at(node, ASSUMED_LOOP_ENTRY_INDEX));
        }
        // Copy all the nodes of loop body for the peeled iteration.
        NodeCopier::copy_nodes_node_ptr_ptr(
            copier,
            (*this).graph,
            (*this).tmp_zone,
            dead,
            LoopTree::body_nodes((*this).loop_tree, loop_),
            (*this).source_positions,
            (*this).node_origins,
        );
        // ============================================================================
        // Replace the entry to the loop with the output of the peeled iteration.
        // ============================================================================
        let loop_node = LoopTree::get_loop_control((*this).loop_tree, loop_);
        let backedges = Node::input_count(loop_node).wrapping_sub(1);
        let new_entry: *mut Node = if backedges > 1 {
            // Multiple backedges from original loop, therefore multiple output edges
            // from the peeled iteration.
            let mut inputs = ZoneVector::<*mut Node>::new((*this).tmp_zone);
            let mut i: i32 = 1;
            while i < Node::input_count(loop_node) {
                ZoneVector::<*mut Node>::push_back_move(
                    &raw mut inputs,
                    &mut NodeCopier::map(copier, Node::input_at(loop_node, i)),
                );
                i += 1;
            }
            let merge = TFGraph::new_node_with_input_count(
                (*this).graph,
                CommonOperatorBuilder::merge((*this).common, backedges),
                backedges,
                ZoneVector::<*mut Node>::index(&raw mut inputs, 0),
                false,
            );
            // Merge values from the multiple output edges of the peeled iteration.
            let range_2 = LoopTree::header_nodes((*this).loop_tree, loop_);
            for node in rt::values(range_2.begin(), range_2.end()) {
                if matches!(Node::opcode(node), IrOpcodeValue::Loop) {
                    // already done.
                    continue;
                }
                ZoneVector::<*mut Node>::clear(&raw mut inputs);
                for i in 0..backedges {
                    ZoneVector::<*mut Node>::push_back_move(
                        &raw mut inputs,
                        &mut NodeCopier::map(copier, Node::input_at(node, 1 + i)),
                    );
                }
                for input in rt::values(
                    ZoneVector::<*mut Node>::begin(&raw mut inputs),
                    ZoneVector::<*mut Node>::end(&raw mut inputs),
                ) {
                    if input != *ZoneVector::<*mut Node>::index(&raw mut inputs, 0) {
                        // Non-redundant phi.
                        ZoneVector::<*mut Node>::push_back(&raw mut inputs, &raw const merge);
                        let op = CommonOperatorBuilder::resize_merge_or_phi((*this).common, Node::op(node), backedges);
                        let phi = TFGraph::new_node_with_input_count(
                            (*this).graph,
                            op,
                            backedges.wrapping_add(1),
                            ZoneVector::<*mut Node>::index(&raw mut inputs, 0),
                            false,
                        );
                        Node::replace_input(node, 0, phi);
                        break;
                    }
                }
            }
            merge
        } else {
            // Only one backedge, simply replace the input to loop with output of
            // peeling.
            let range_2 = LoopTree::header_nodes((*this).loop_tree, loop_);
            for node in rt::values(range_2.begin(), range_2.end()) {
                Node::replace_input(node, 0, NodeCopier::map(copier, Node::input_at(node, 1)));
            }
            NodeCopier::map(copier, Node::input_at(loop_node, 1))
        };
        Node::replace_input(loop_node, 0, new_entry);
        // ============================================================================
        // Change the exit and exit markers to merge/phi/effect-phi.
        // ============================================================================
        let range_2 = LoopTree::exit_nodes((*this).loop_tree, loop_);
        for exit in rt::values(range_2.begin(), range_2.end()) {
            match Node::opcode(exit) {
                IrOpcodeValue::LoopExit => {
                    // Change the loop exit node to a merge node.
                    Node::replace_input(exit, 1, NodeCopier::map(copier, Node::input_at(exit, 0)));
                    NodeProperties::change_op(exit, CommonOperatorBuilder::merge((*this).common, 2));
                }
                IrOpcodeValue::LoopExitValue => {
                    // Change exit marker to phi.
                    Node::insert_input(
                        exit,
                        TFGraph::zone((*this).graph),
                        1,
                        NodeCopier::map(copier, Node::input_at(exit, 0)),
                    );
                    NodeProperties::change_op(
                        exit,
                        CommonOperatorBuilder::phi(
                            (*this).common,
                            loop_exit_value_representation_of(Node::op(exit)),
                            2,
                        ),
                    );
                }
                IrOpcodeValue::LoopExitEffect => {
                    // Change effect exit marker to effect phi.
                    Node::insert_input(
                        exit,
                        TFGraph::zone((*this).graph),
                        1,
                        NodeCopier::map(copier, Node::input_at(exit, 0)),
                    );
                    NodeProperties::change_op(exit, CommonOperatorBuilder::effect_phi((*this).common, 2));
                }
                _ => {}
            }
        }
        iter as *mut PeeledIteration
    }

    pub unsafe fn peel_inner_loops(this: *mut Self, loop_: *mut LoopTreeLoop) {
        // If the loop has nested loops, peel inside those.
        if !ZoneVector::<*mut LoopTreeLoop>::empty(LoopTreeLoop::children(loop_)) {
            let range = LoopTreeLoop::children(loop_);
            for inner_loop in rt::values(
                ZoneVector::<*mut LoopTreeLoop>::begin_const(range),
                ZoneVector::<*mut LoopTreeLoop>::end_const(range),
            ) {
                Self::peel_inner_loops(this, inner_loop);
            }
            return;
        }
        // Only peel small-enough loops.
        if LoopTreeLoop::total_size(loop_) as usize > Self::MAX_PEELED_NODES {
            return;
        }
        if FlagValues::TRACE_TURBO_LOOP.to_bool() {
            print_f(c"Peeling loop with header: ".as_ptr(), rt::va!());
            let range = LoopTree::header_nodes((*this).loop_tree, loop_);
            for node in rt::values(range.begin(), range.end()) {
                print_f(c"%i ".as_ptr(), rt::va!(Node::id(node)));
            }
            print_f(c"\n".as_ptr(), rt::va!());
        }
        Self::peel(this, loop_);
    }

    pub unsafe fn eliminate_loop_exit(node: *mut Node) {
        // The exit markers take the loop exit as input. We iterate over uses
        // and remove all the markers from the graph.
        let range = Node::use_edges(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let edge = begin.deref();
            if NodeProperties::is_control_edge(edge) {
                let marker = edge.from();
                if matches!(Node::opcode(marker), IrOpcodeValue::LoopExitValue) {
                    NodeProperties::replace_uses(
                        marker,
                        Node::input_at(marker, 0),
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>(),
                    );
                    Node::kill(marker);
                } else if matches!(Node::opcode(marker), IrOpcodeValue::LoopExitEffect) {
                    NodeProperties::replace_uses(
                        marker,
                        std::ptr::null_mut::<Node>(),
                        NodeProperties::get_effect_input(marker, 0),
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>(),
                    );
                    Node::kill(marker);
                }
            }
            UseEdgesIterator::inc(&raw mut begin);
        }
        NodeProperties::replace_uses(
            node,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
            NodeProperties::get_control_input(node, 0),
            std::ptr::null_mut::<Node>(),
        );
        Node::kill(node);
    }

    pub unsafe fn peel_inner_loops_of_tree(this: *mut Self) {
        let range = LoopTree::outer_loops((*this).loop_tree);
        for loop_ in rt::values(
            ZoneVector::<*mut LoopTreeLoop>::begin_const(range),
            ZoneVector::<*mut LoopTreeLoop>::end_const(range),
        ) {
            Self::peel_inner_loops(this, loop_);
        }
        Self::eliminate_loop_exits((*this).graph, (*this).tmp_zone);
    }

    pub unsafe fn eliminate_loop_exits(graph: *mut TFGraph, tmp_zone: *mut Zone) {
        rt::scoped!(ZoneQueue<*mut Node>, queue = ZoneQueue::<*mut Node>::new(tmp_zone));
        rt::local!(visited = BitVector::construct_with_length(TFGraph::node_count(graph) as i32, tmp_zone));
        QueueNodePtrZoneDeque::push_move_move::<64>(&raw mut queue.base, &mut TFGraph::end(graph));
        while !QueueNodePtrZoneDeque::empty_2(&raw const queue.base) {
            let node = *QueueNodePtrZoneDeque::front_2(&raw mut queue.base);
            QueueNodePtrZoneDeque::pop::<64>(&raw mut queue.base);
            if matches!(Node::opcode(node), IrOpcodeValue::LoopExit) {
                let control = NodeProperties::get_control_input(node, 0);
                Self::eliminate_loop_exit(node);
                if !BitVector::contains(visited, Node::id(control) as i32) {
                    BitVector::add(visited, Node::id(control) as i32);
                    QueueNodePtrZoneDeque::push(&raw mut queue.base, &raw const control);
                }
            } else {
                let mut i: i32 = 0;
                while i < Operator::control_input_count(Node::op(node)) {
                    let control = NodeProperties::get_control_input(node, i);
                    if !BitVector::contains(visited, Node::id(control) as i32) {
                        BitVector::add(visited, Node::id(control) as i32);
                        QueueNodePtrZoneDeque::push(&raw mut queue.base, &raw const control);
                    }
                    i += 1;
                }
            }
        }
    }
}
