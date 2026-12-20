// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/all-nodes.cc, src/compiler/all-nodes.h

use crate::src::base::logging::check;
use crate::src::compiler::node::{InputsConstIterator, Node, UsesConstIterator};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::utils::bit_vector::BitVector;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

/// A helper utility that traverses the graph and gathers all nodes reachable
/// from end.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllNodes {
    /// Nodes reachable from end.
    pub reachable: ZoneVector<*mut Node>,
    pub is_reachable: BitVector,
    pub only_inputs: bool,
}

impl AllNodes {
    #[inline]
    pub unsafe fn is_live(this: *const Self, node: *const Node) -> bool {
        check!((*this).only_inputs, c"only_inputs_");
        Self::is_reachable(this, node)
    }

    #[inline]
    pub unsafe fn is_reachable(this: *const Self, node: *const Node) -> bool {
        if node.is_null() {
            return false;
        }
        let id = Node::id(node) as i32;
        id < BitVector::length(&raw const (*this).is_reachable)
            && BitVector::contains(&raw const (*this).is_reachable, id)
    }

    /// Constructor. Traverses the graph and builds the {reachable} set of nodes
    /// reachable from the End node.
    pub unsafe fn construct(this: *mut Self, local_zone: *mut Zone, graph: *const TFGraph, only_inputs: bool) {
        (*this).reachable = ZoneVector::<*mut Node>::new(local_zone);
        BitVector::construct_with_length(&raw mut (*this).is_reachable, TFGraph::node_count(graph) as i32, local_zone);
        (*this).only_inputs = only_inputs;
        Self::mark(this, local_zone, TFGraph::end(graph), graph);
    }

    /// Constructor. Traverses the graph and builds the {reachable} set of nodes
    /// reachable from {end}. When {only_inputs} is true, find the nodes
    /// reachable through input edges; these are all live nodes.
    pub unsafe fn construct_with_end(
        this: *mut Self,
        local_zone: *mut Zone,
        end: *mut Node,
        graph: *const TFGraph,
        only_inputs: bool,
    ) {
        (*this).reachable = ZoneVector::<*mut Node>::new(local_zone);
        BitVector::construct_with_length(&raw mut (*this).is_reachable, TFGraph::node_count(graph) as i32, local_zone);
        (*this).only_inputs = only_inputs;
        Self::mark(this, local_zone, end, graph);
    }

    pub unsafe fn mark(this: *mut Self, local_zone: *mut Zone, end: *mut Node, graph: *const TFGraph) {
        BitVector::add(&raw mut (*this).is_reachable, Node::id(end) as i32);
        ZoneVector::<*mut Node>::push_back(&raw mut (*this).reachable, &raw const end);
        // Find all nodes reachable from {end}.
        let mut i: usize = 0;
        while i < ZoneVector::<*mut Node>::size(&raw const (*this).reachable) {
            let range = Node::inputs(*ZoneVector::<*mut Node>::index(&raw mut (*this).reachable, i));
            let mut begin = range.begin();
            let end_2 = range.end();
            while begin.ne(end_2) {
                'next: {
                    let input = begin.deref();
                    if input.is_null() {
                        // TODO(titzer): print a warning.
                        break 'next;
                    }
                    if !BitVector::contains(&raw const (*this).is_reachable, Node::id(input) as i32) {
                        BitVector::add(&raw mut (*this).is_reachable, Node::id(input) as i32);
                        ZoneVector::<*mut Node>::push_back(&raw mut (*this).reachable, &raw const input);
                    }
                }
                InputsConstIterator::inc(&raw mut begin);
            }
            if !(*this).only_inputs {
                let range_2 = Node::uses(*ZoneVector::<*mut Node>::index(&raw mut (*this).reachable, i));
                let mut begin_2 = range_2.begin();
                let end_3 = range_2.end();
                while begin_2.ne(end_3) {
                    'next: {
                        let use_ = begin_2.deref();
                        if use_.is_null() || Node::id(use_) as usize >= TFGraph::node_count(graph) {
                            break 'next;
                        }
                        if !BitVector::contains(&raw const (*this).is_reachable, Node::id(use_) as i32) {
                            BitVector::add(&raw mut (*this).is_reachable, Node::id(use_) as i32);
                            ZoneVector::<*mut Node>::push_back(&raw mut (*this).reachable, &raw const use_);
                        }
                    }
                    UsesConstIterator::inc(&raw mut begin_2);
                }
            }
            i += 1;
        }
    }
}
