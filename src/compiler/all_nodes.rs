// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/all-nodes.cc, src/compiler/all-nodes.h

use crate::src::base::logging::check;
use crate::src::compiler::node::Node;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::utils::bit_vector::BitVector;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::NodeVector;
use rt::{Place as _, Ptr, Text as _};

/// A helper utility that traverses the graph and gathers all nodes reachable
/// from end.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllNodes {
    /// Nodes reachable from end.
    pub reachable: NodeVector,
    pub is_reachable: BitVector,
    pub only_inputs: bool,
}

impl AllNodes {
    #[inline]
    pub unsafe fn is_live(&self, node: Ptr<Node>) -> bool {
        check!(self.only_inputs, c"only_inputs_");
        self.is_reachable(node)
    }

    #[inline]
    pub unsafe fn is_reachable(&self, node: Ptr<Node>) -> bool {
        if node.is_null() {
            return false;
        }
        let id = node.id() as i32;
        id < self.is_reachable.length() && self.is_reachable.contains(id)
    }

    /// Constructor. Traverses the graph and builds the {reachable} set of nodes
    /// reachable from the End node.
    pub unsafe fn construct(&self, local_zone: Ptr<Zone>, graph: Ptr<TFGraph>, only_inputs: bool) {
        self.m().reachable = NodeVector::new(local_zone);
        self.is_reachable.construct_with_length(graph.node_count() as i32, local_zone);
        self.m().only_inputs = only_inputs;
        self.mark(local_zone, graph.end(), graph);
    }

    /// Constructor. Traverses the graph and builds the {reachable} set of nodes
    /// reachable from {end}. When {only_inputs} is true, find the nodes
    /// reachable through input edges; these are all live nodes.
    pub unsafe fn construct_with_end(
        &self,
        local_zone: Ptr<Zone>,
        end: Ptr<Node>,
        graph: Ptr<TFGraph>,
        only_inputs: bool,
    ) {
        self.m().reachable = NodeVector::new(local_zone);
        self.is_reachable.construct_with_length(graph.node_count() as i32, local_zone);
        self.m().only_inputs = only_inputs;
        self.mark(local_zone, end, graph);
    }

    pub unsafe fn mark(&self, local_zone: Ptr<Zone>, end: Ptr<Node>, graph: Ptr<TFGraph>) {
        rt::dcheck!((end.id() as usize) < graph.node_count());
        self.is_reachable.add(end.id() as i32);
        self.reachable.push_back_copy(end.p());
        // Find all nodes reachable from {end}.
        let mut i: usize = 0;
        while i < self.reachable.size() {
            let range = (*self.reachable.index_mut(i)).inputs();
            let begin = range.begin();
            let end_2 = range.end();
            while begin.ne(end_2) {
                'next: {
                    let input = begin.deref();
                    if input.is_null() {
                        // TODO(titzer): print a warning.
                        break 'next;
                    }
                    if !self.is_reachable.contains(input.id() as i32) {
                        self.is_reachable.add(input.id() as i32);
                        self.reachable.push_back_copy(input.p());
                    }
                }
                begin.inc();
            }
            if !self.only_inputs {
                let range_2 = (*self.reachable.index_mut(i)).uses();
                let begin_2 = range_2.begin();
                let end_3 = range_2.end();
                while begin_2.ne(end_3) {
                    'next: {
                        let use_ = begin_2.deref();
                        if use_.is_null() || use_.id() as usize >= graph.node_count() {
                            break 'next;
                        }
                        if !self.is_reachable.contains(use_.id() as i32) {
                            self.is_reachable.add(use_.id() as i32);
                            self.reachable.push_back_copy(use_.p());
                        }
                    }
                    begin_2.inc();
                }
            }
            i += 1;
        }
    }
}
