// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/all-nodes.cc, src/compiler/all-nodes.h

use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::node::{Node, Node_Inputs_const_iterator, Node_Uses_const_iterator};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::utils::bit_vector::BitVector;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

impl AllNodes {
    /// Constructor. Traverses the graph and builds the {reachable} set of nodes
    /// reachable from the End node.
    pub unsafe fn ctor(this: *mut Self, local_zone: *mut Zone, graph: *const TFGraph, only_inputs: bool) {
        (*this).reachable = ZoneVector::<*mut Node>::new(local_zone);
        BitVector::ctor_i32(&raw mut (*this).is_reachable_, TFGraph::NodeCount(graph) as i32, local_zone);
        (*this).only_inputs_ = only_inputs;
        Self::Mark(this, local_zone, TFGraph::end(graph), graph);
    }

    /// Constructor. Traverses the graph and builds the {reachable} set of nodes
    /// reachable from {end}. When {only_inputs} is true, find the nodes
    /// reachable through input edges; these are all live nodes.
    pub unsafe fn ctor_Node_ptr(
        this: *mut Self,
        local_zone: *mut Zone,
        end: *mut Node,
        graph: *const TFGraph,
        only_inputs: bool,
    ) {
        (*this).reachable = ZoneVector::<*mut Node>::new(local_zone);
        BitVector::ctor_i32(&raw mut (*this).is_reachable_, TFGraph::NodeCount(graph) as i32, local_zone);
        (*this).only_inputs_ = only_inputs;
        Self::Mark(this, local_zone, end, graph);
    }

    pub unsafe fn Mark(this: *mut Self, local_zone: *mut Zone, end: *mut Node, graph: *const TFGraph) {
        BitVector::Add(&raw mut (*this).is_reachable_, Node::id(end) as i32);
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut (*this).reachable, &raw const end);
        // Find all nodes reachable from {end}.
        let mut i: usize = 0;
        while i < ZoneVector::<*mut Node>::size(&raw const (*this).reachable) {
            let range_1 = Node::inputs(*ZoneVector::<*mut Node>::op_index(&raw mut (*this).reachable, i));
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.end();
            while begin_1.op_ne(end_1) {
                'next: {
                    let input = begin_1.op_deref();
                    if input.is_null() {
                        // TODO(titzer): print a warning.
                        break 'next;
                    }
                    if !BitVector::Contains(&raw const (*this).is_reachable_, Node::id(input) as i32) {
                        BitVector::Add(&raw mut (*this).is_reachable_, Node::id(input) as i32);
                        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(
                            &raw mut (*this).reachable,
                            &raw const input,
                        );
                    }
                }
                Node_Inputs_const_iterator::op_inc(&raw mut begin_1);
            }
            if !(*this).only_inputs_ {
                let range_2 = Node::uses(*ZoneVector::<*mut Node>::op_index(&raw mut (*this).reachable, i));
                let mut begin_2 = range_2.begin();
                let end_2 = range_2.end();
                while begin_2.op_ne(end_2) {
                    'next: {
                        let use_ = begin_2.op_deref();
                        if use_.is_null() || Node::id(use_) as usize >= TFGraph::NodeCount(graph) {
                            break 'next;
                        }
                        if !BitVector::Contains(&raw const (*this).is_reachable_, Node::id(use_) as i32) {
                            BitVector::Add(&raw mut (*this).is_reachable_, Node::id(use_) as i32);
                            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(
                                &raw mut (*this).reachable,
                                &raw const use_,
                            );
                        }
                    }
                    Node_Uses_const_iterator::op_inc(&raw mut begin_2);
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

/// A helper utility that traverses the graph and gathers all nodes reachable
/// from end.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllNodes {
    /// Nodes reachable from end.
    pub reachable: ZoneVector<*mut Node>,
    pub is_reachable_: BitVector,
    pub only_inputs_: bool,
}

impl AllNodes {
    #[inline]
    pub unsafe fn IsLive(this: *const Self, node: *const Node) -> bool {
        rt::check!((*this).only_inputs_, V8_Fatal, c"only_inputs_");
        Self::IsReachable(this, node)
    }

    #[inline]
    pub unsafe fn IsReachable(this: *const Self, node: *const Node) -> bool {
        if node.is_null() {
            return false;
        }
        let id = Node::id(node) as i32;
        id < BitVector::length(&raw const (*this).is_reachable_)
            && BitVector::Contains(&raw const (*this).is_reachable_, id)
    }
}
