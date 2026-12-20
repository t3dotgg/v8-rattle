// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-marker.cc, src/compiler/node-marker.h

use std::marker::PhantomData;
use crate::src::compiler::escape_analysis::EffectGraphReducerState;
use crate::src::compiler::graph_reducer::GraphReducerState;
use crate::src::compiler::node::Node;
use crate::src::compiler::turbofan_graph::TFGraph;

/// Base class for templatized NodeMarkers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMarkerBase {
    pub mark_min: u32,
    pub mark_max: u32,
}

impl NodeMarkerBase {
    #[inline(always)]
    pub unsafe fn get(this: *mut Self, node: *const Node) -> u32 {
        let mark = Node::mark(node);
        if mark < (*this).mark_min {
            return 0;
        }
        rt::dcheck!(mark < (*this).mark_max);
        mark.wrapping_sub((*this).mark_min)
    }

    #[inline(always)]
    pub unsafe fn set(this: *mut Self, node: *mut Node, mark: u32) {
        rt::dcheck!(mark < (*this).mark_max.wrapping_sub((*this).mark_min));
        rt::dcheck!(Node::mark(node) < (*this).mark_max);
        Node::set_mark(node, mark.wrapping_add((*this).mark_min));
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
    pub _of: PhantomData<State>,
}

impl<State: Copy> NodeMarker<State> {
    #[inline(always)]
    pub unsafe fn construct(this: *mut Self, graph: *mut TFGraph, num_states: u32) {
        NodeMarkerBase::construct(this as *mut NodeMarkerBase, graph, num_states);
    }
}

impl NodeMarker<bool> {
    #[inline(always)]
    pub unsafe fn get(this: *mut Self, node: *const Node) -> bool {
        NodeMarkerBase::get(this as *mut NodeMarkerBase, node) != 0
    }

    #[inline(always)]
    pub unsafe fn set(this: *mut Self, node: *mut Node, state: bool) {
        NodeMarkerBase::set(this as *mut NodeMarkerBase, node, state as u32);
    }
}

impl NodeMarker<usize> {
    #[inline(always)]
    pub unsafe fn get(this: *mut Self, node: *const Node) -> usize {
        NodeMarkerBase::get(this as *mut NodeMarkerBase, node) as usize
    }

    #[inline(always)]
    pub unsafe fn set(this: *mut Self, node: *mut Node, state: usize) {
        NodeMarkerBase::set(this as *mut NodeMarkerBase, node, state as u32);
    }
}

impl NodeMarker<EffectGraphReducerState> {
    #[inline(always)]
    pub unsafe fn get(this: *mut Self, node: *const Node) -> EffectGraphReducerState {
        EffectGraphReducerState::from_raw(NodeMarkerBase::get(this as *mut NodeMarkerBase, node) as u8)
    }

    #[inline(always)]
    pub unsafe fn set(this: *mut Self, node: *mut Node, state: EffectGraphReducerState) {
        NodeMarkerBase::set(this as *mut NodeMarkerBase, node, state as u32);
    }
}

impl NodeMarker<GraphReducerState> {
    #[inline(always)]
    pub unsafe fn get(this: *mut Self, node: *const Node) -> GraphReducerState {
        GraphReducerState::from_raw(NodeMarkerBase::get(this as *mut NodeMarkerBase, node) as u8)
    }

    #[inline(always)]
    pub unsafe fn set(this: *mut Self, node: *mut Node, state: GraphReducerState) {
        NodeMarkerBase::set(this as *mut NodeMarkerBase, node, state as u32);
    }
}

impl NodeMarkerBase {
    pub unsafe fn construct(this: *mut Self, graph: *mut TFGraph, num_states: u32) {
        (*this).mark_min = (*graph).mark_max;
        (*graph).mark_max = (*graph).mark_max.wrapping_add(num_states);
        (*this).mark_max = (*graph).mark_max;
        rt::dcheck!(0 != num_states); // user error!
        rt::dcheck!((*this).mark_min < (*this).mark_max); // check for wraparound.
    }
}
