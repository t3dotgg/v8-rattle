// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-marker.cc, src/compiler/node-marker.h

use crate::src::compiler::node::Node;
use crate::src::compiler::turbofan_graph::TFGraph;

impl NodeMarkerBase {
    pub unsafe fn ctor(this: *mut Self, graph: *mut TFGraph, num_states: u32) {
        (*this).mark_min_ = (*graph).mark_max_;
        (*graph).mark_max_ = (*graph).mark_max_.wrapping_add(num_states);
        (*this).mark_max_ = (*graph).mark_max_;
    }
}

/// Base class for templatized NodeMarkers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMarkerBase {
    pub mark_min_: u32,
    pub mark_max_: u32,
}

impl NodeMarkerBase {
    #[inline(always)]
    pub unsafe fn Get(this: *mut Self, node: *const Node) -> u32 {
        let mark = Node::mark(node);
        if mark < (*this).mark_min_ {
            return 0;
        }
        mark.wrapping_sub((*this).mark_min_)
    }

    #[inline(always)]
    pub unsafe fn Set(this: *mut Self, node: *mut Node, mark: u32) {
        Node::set_mark(node, mark.wrapping_add((*this).mark_min_));
    }
}

/// A NodeMarker assigns a local "state" to every node of a graph in constant
/// memory. Only one NodeMarker per graph is valid at a given time, that is,
/// after you create a NodeMarker you should no longer use NodeMarkers that
/// were created earlier. Internally, the local state is stored in the Node
/// structure.
///
/// When you initialize a NodeMarker, all the local states are conceptually
/// set to State(0) in constant time.
///
/// In its current implementation, in debug mode NodeMarker will try to
/// (efficiently) detect invalid use of an older NodeMarker. Namely, if you set a
/// node with a NodeMarker, and then get or set that node with an older
/// NodeMarker you will get a crash.
///
/// GraphReducer uses a NodeMarker, so individual Reducers cannot use a
/// NodeMarker.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMarker<State> {
    pub base: NodeMarkerBase,
    pub _of: std::marker::PhantomData<State>,
}

impl<State: Copy> NodeMarker<State> {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, graph: *mut TFGraph, num_states: u32) {
        NodeMarkerBase::ctor(this as *mut NodeMarkerBase, graph, num_states);
    }
}

impl NodeMarker<bool> {
    #[inline(always)]
    pub unsafe fn compiler_Get_Node_ptr_4777c(this: *mut Self, node: *const Node) -> bool {
        NodeMarkerBase::Get(this as *mut NodeMarkerBase, node) != 0
    }

    #[inline(always)]
    pub unsafe fn Set(this: *mut Self, node: *mut Node, state: bool) {
        NodeMarkerBase::Set(this as *mut NodeMarkerBase, node, state as u32);
    }
}

impl NodeMarker<usize> {
    #[inline(always)]
    pub unsafe fn compiler_Get_Node_ptr_33fb6(this: *mut Self, node: *const Node) -> usize {
        NodeMarkerBase::Get(this as *mut NodeMarkerBase, node) as usize
    }

    #[inline(always)]
    pub unsafe fn Set_usize(this: *mut Self, node: *mut Node, state: usize) {
        NodeMarkerBase::Set(this as *mut NodeMarkerBase, node, state as u32);
    }
}

impl NodeMarker<u8> {
    #[inline(always)]
    pub unsafe fn compiler_Get_Node_ptr_55569(this: *mut Self, node: *const Node) -> u8 {
        NodeMarkerBase::Get(this as *mut NodeMarkerBase, node) as u8
    }

    #[inline(always)]
    pub unsafe fn Set_State(this: *mut Self, node: *mut Node, state: u8) {
        NodeMarkerBase::Set(this as *mut NodeMarkerBase, node, state as u32);
    }
}
