// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/loop-peeling.cc, src/compiler/loop-peeling.h

use crate::src::compiler::common_operator::{CommonOperatorBuilder, loop_exit_value_representation_of};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::loop_analysis::{ASSUMED_LOOP_ENTRY_INDEX, LoopFinder, LoopTree, LoopTreeLoop, NodeCopier};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::flags::flags::FlagValues;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::utils::printf;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{NodeVector, ZoneQueue};
use rt::{Place as _, Ptr, Text as _};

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
    pub graph: Ptr<TFGraph>,
    pub common: Ptr<CommonOperatorBuilder>,
    pub loop_tree: Ptr<LoopTree>,
    pub tmp_zone: Ptr<Zone>,
    pub source_positions: Ptr<SourcePositionTable>,
    pub node_origins: Ptr<NodeOriginTable>,
}

impl LoopPeeler {
    #[inline]
    pub unsafe fn new(
        graph: Ptr<TFGraph>,
        common: Ptr<CommonOperatorBuilder>,
        loop_tree: Ptr<LoopTree>,
        tmp_zone: Ptr<Zone>,
        source_positions: Ptr<SourcePositionTable>,
        node_origins: Ptr<NodeOriginTable>,
    ) -> Self {
        Self { graph, common, loop_tree, tmp_zone, source_positions, node_origins }
    }

    #[inline]
    pub unsafe fn can_peel(&self, loop_: Ptr<LoopTreeLoop>) -> bool {
        LoopFinder::has_marked_exits(self.loop_tree, loop_)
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
    pub node_pairs: NodeVector,
}

impl PeeledIterationImpl {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self { Self { node_pairs: NodeVector::new(zone) } }
}

impl PeeledIteration {
    /// Maps {node} to its corresponding copy in the peeled iteration, if
    /// the node was part of the body of the loop. Returns {node} otherwise.
    pub unsafe fn map(&self, node: Ptr<Node>) -> Ptr<Node> {
        // TODO(turbofan): we use a simple linear search, since the peeled iteration
        // is really only used in testing.
        let impl_ = self.p().cast::<PeeledIterationImpl>();
        let mut i: usize = 0;
        while i < impl_.node_pairs.size() {
            if *impl_.node_pairs.index_mut(i) == node {
                return *impl_.node_pairs.index_mut(i + 1);
            }
            i = i.wrapping_add(2);
        }
        node
    }
}

impl LoopPeeler {
    pub unsafe fn peel(&self, loop_: Ptr<LoopTreeLoop>) -> Ptr<PeeledIteration> {
        if !self.can_peel(loop_) {
            return Ptr::null();
        }
        // ============================================================================
        // Construct the peeled iteration.
        // ============================================================================
        let iter = self.tmp_zone.make(PeeledIterationImpl::new(self.tmp_zone));
        let estimated_peeled_size: u32 = 5u32.wrapping_add(loop_.total_size().wrapping_mul(2));
        rt::local!(copier = NodeCopier::construct(self.graph, estimated_peeled_size, iter.node_pairs.p(), 1));
        let dead = self.graph.new_node_2(self.common.dead());
        // Map the loop header nodes to their entry values.
        let range = self.loop_tree.header_nodes(loop_);
        for node in rt::values(range.begin_2(), range.end_2()) {
            copier.insert_node(node, node.input_at(ASSUMED_LOOP_ENTRY_INDEX));
        }
        // Copy all the nodes of loop body for the peeled iteration.
        copier.copy_nodes_ptr(
            self.graph,
            self.tmp_zone,
            dead,
            self.loop_tree.body_nodes(loop_),
            self.source_positions,
            self.node_origins,
        );
        // ============================================================================
        // Replace the entry to the loop with the output of the peeled iteration.
        // ============================================================================
        let loop_node = self.loop_tree.get_loop_control(loop_);
        let backedges = loop_node.input_count().wrapping_sub(1);
        let new_entry: Ptr<Node> = if backedges > 1 {
            // Multiple backedges from original loop, therefore multiple output edges
            // from the peeled iteration.
            let inputs = NodeVector::new(self.tmp_zone);
            let mut i: i32 = 1;
            while i < loop_node.input_count() {
                inputs.push_back(Ptr::to(&mut copier.map(loop_node.input_at(i))));
                i += 1;
            }
            let merge = self.graph.new_node_with_input_count(
                self.common.merge(backedges),
                backedges,
                inputs.index_mut(0),
                false,
            );
            // Merge values from the multiple output edges of the peeled iteration.
            let range_2 = self.loop_tree.header_nodes(loop_);
            for node in rt::values(range_2.begin_2(), range_2.end_2()) {
                if matches!(node.opcode(), IrOpcodeValue::Loop) {
                    // already done.
                    continue;
                }
                inputs.clear();
                for i in 0..backedges {
                    inputs.push_back(Ptr::to(&mut copier.map(node.input_at(1 + i))));
                }
                for input in rt::values(inputs.begin_mut(), inputs.end_mut()) {
                    if input != *inputs.index_mut(0) {
                        // Non-redundant phi.
                        inputs.push_back_copy(merge.p());
                        let op = self.common.resize_merge_or_phi(node.op(), backedges);
                        let phi = self.graph.new_node_with_input_count(
                            op,
                            backedges.wrapping_add(1),
                            inputs.index_mut(0),
                            false,
                        );
                        node.replace_input(0, phi);
                        break;
                    }
                }
            }
            merge
        } else {
            // Only one backedge, simply replace the input to loop with output of
            // peeling.
            let range_2 = self.loop_tree.header_nodes(loop_);
            for node in rt::values(range_2.begin_2(), range_2.end_2()) {
                node.replace_input(0, copier.map(node.input_at(1)));
            }
            copier.map(loop_node.input_at(1))
        };
        loop_node.replace_input(0, new_entry);
        // ============================================================================
        // Change the exit and exit markers to merge/phi/effect-phi.
        // ============================================================================
        let range_2 = self.loop_tree.exit_nodes(loop_);
        for exit in rt::values(range_2.begin_2(), range_2.end_2()) {
            match exit.opcode() {
                IrOpcodeValue::LoopExit => {
                    // Change the loop exit node to a merge node.
                    exit.replace_input(1, copier.map(exit.input_at(0)));
                    NodeProperties::change_op(exit, self.common.merge(2));
                }
                IrOpcodeValue::LoopExitValue => {
                    // Change exit marker to phi.
                    exit.insert_input(self.graph.zone(), 1, copier.map(exit.input_at(0)));
                    NodeProperties::change_op(exit, self.common.phi(loop_exit_value_representation_of(exit.op()), 2));
                }
                IrOpcodeValue::LoopExitEffect => {
                    // Change effect exit marker to effect phi.
                    exit.insert_input(self.graph.zone(), 1, copier.map(exit.input_at(0)));
                    NodeProperties::change_op(exit, self.common.effect_phi(2));
                }
                _ => {}
            }
        }
        iter.cast()
    }

    pub unsafe fn peel_inner_loops(&self, loop_: Ptr<LoopTreeLoop>) {
        // If the loop has nested loops, peel inside those.
        if !loop_.children().empty() {
            let range = loop_.children();
            for inner_loop in rt::values(range.begin(), range.end()) {
                self.peel_inner_loops(inner_loop);
            }
            return;
        }
        // Only peel small-enough loops.
        if loop_.total_size() as usize > Self::MAX_PEELED_NODES {
            return;
        }
        if FlagValues::TRACE_TURBO_LOOP.to_value() {
            printf(c"Peeling loop with header: ".p(), rt::va!());
            let range = self.loop_tree.header_nodes(loop_);
            for node in rt::values(range.begin_2(), range.end_2()) {
                printf(c"%i ".p(), rt::va!(node.id()));
            }
            printf(c"\n".p(), rt::va!());
        }
        self.peel(loop_);
    }

    pub unsafe fn eliminate_loop_exit(node: Ptr<Node>) {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::LoopExit));
        // The exit markers take the loop exit as input. We iterate over uses
        // and remove all the markers from the graph.
        let range = node.use_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let edge = begin.deref();
            if NodeProperties::is_control_edge(edge) {
                let marker = edge.from();
                if matches!(marker.opcode(), IrOpcodeValue::LoopExitValue) {
                    NodeProperties::replace_uses(marker, marker.input_at(0), Ptr::null(), Ptr::null(), Ptr::null());
                    marker.kill();
                } else if matches!(marker.opcode(), IrOpcodeValue::LoopExitEffect) {
                    NodeProperties::replace_uses(
                        marker,
                        Ptr::null(),
                        NodeProperties::get_effect_input(marker, 0),
                        Ptr::null(),
                        Ptr::null(),
                    );
                    marker.kill();
                }
            }
            begin.inc();
        }
        NodeProperties::replace_uses(
            node,
            Ptr::null(),
            Ptr::null(),
            NodeProperties::get_control_input(node, 0),
            Ptr::null(),
        );
        node.kill();
    }

    pub unsafe fn peel_inner_loops_of_tree(&self) {
        let range = self.loop_tree.outer_loops();
        for loop_ in rt::values(range.begin(), range.end()) {
            self.peel_inner_loops(loop_);
        }
        Self::eliminate_loop_exits(self.graph, self.tmp_zone);
    }

    pub unsafe fn eliminate_loop_exits(graph: Ptr<TFGraph>, tmp_zone: Ptr<Zone>) {
        rt::scoped!(ZoneQueue<Ptr<Node>>, queue = ZoneQueue::<Ptr<Node>>::new(tmp_zone));
        rt::local!(visited = BitVector::construct_with_length(graph.node_count() as i32, tmp_zone));
        queue.push(Ptr::to(&mut graph.end()));
        while !queue.empty() {
            let node = *queue.front();
            queue.pop();
            if matches!(node.opcode(), IrOpcodeValue::LoopExit) {
                let control = NodeProperties::get_control_input(node, 0);
                Self::eliminate_loop_exit(node);
                if !visited.contains(control.id() as i32) {
                    (*visited).add(control.id() as i32);
                    queue.push_copy(control.p());
                }
            } else {
                let mut i: i32 = 0;
                while i < node.op().control_input_count() {
                    let control = NodeProperties::get_control_input(node, i);
                    if !visited.contains(control.id() as i32) {
                        (*visited).add(control.id() as i32);
                        queue.push_copy(control.p());
                    }
                    i += 1;
                }
            }
        }
    }
}
