// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/graph-trimmer.cc, src/compiler/graph-trimmer.h

use crate::lib::__ostream::basic_ostream::ostream;
use crate::src::compiler::node::{Edge, Node, Node_Inputs_const_iterator, Node_UseEdges_iterator};
use crate::src::compiler::node_marker::NodeMarker_bool;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::lib::__ostream::basic_ostream::{
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_44d40,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_db6b9, endl_i8_char_traits_i8,
    op_shl_StdoutStream_Node_0, op_shl_StdoutStream_i32_0,
};
use crate::src::flags::flags::FlagValues;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::internal_ZoneVector_Node_ptr_45226;

impl GraphTrimmer {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, graph: *mut TFGraph) {
        (*this).graph_ = graph;
        NodeMarker_bool::ctor(&raw mut (*this).is_live_, graph, 2);
        (*this).live_ = internal_ZoneVector_Node_ptr_45226::new(zone);
        internal_ZoneVector_Node_ptr_45226::reserve(&raw mut (*this).live_, TFGraph::NodeCount(graph));
    }

    pub unsafe fn dtor(this: *mut Self) {}

    pub unsafe fn TrimGraph(this: *mut Self) {
        // Mark end node as live.
        Self::MarkAsLive(this, TFGraph::end(Self::graph(this)));
        // Compute transitive closure of live nodes.
        let mut i: usize = 0;
        while i < internal_ZoneVector_Node_ptr_45226::size(&raw const (*this).live_) {
            let live = *internal_ZoneVector_Node_ptr_45226::op_index(&raw mut (*this).live_, i);
            let range_1 = Node::inputs(live);
            let mut begin_1: Node_Inputs_const_iterator = range_1.begin();
            let end_1: Node_Inputs_const_iterator = range_1.end();
            while begin_1.op_ne(end_1) {
                let input: *mut Node = begin_1.op_deref();
                Self::MarkAsLive(this, input);
                Node_Inputs_const_iterator::op_inc(&raw mut begin_1);
            }
            i = i.wrapping_add(1);
        }
        // Remove dead->live edges.
        for live in rt::values(
            internal_ZoneVector_Node_ptr_45226::begin(&raw mut (*this).live_),
            internal_ZoneVector_Node_ptr_45226::end(&raw mut (*this).live_),
        ) {
            let range_3 = Node::use_edges(live);
            let mut begin_3: Node_UseEdges_iterator = range_3.begin();
            let end_3: Node_UseEdges_iterator = range_3.end();
            while begin_3.op_ne(end_3) {
                let mut edge: Edge = begin_3.op_deref();
                let user: *mut Node = edge.from();
                if !Self::IsLive(this, user) {
                    if FlagValues::trace_turbo_trimming.to_bool() {
                        {
                            rt::large_temp!(t_1, StdoutStream);
                            StdoutStream::ctor(t_1.p());
                            ostream::__Cr_op_shl_fn_54236(op_shl_StdoutStream_Node_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_db6b9(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_Node_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_44d40(t_1.live(), c"DeadLink: ".as_ptr() as *const [i8; 11]), user), c"(".as_ptr() as *const [i8; 2]), edge.index()), c") -> ".as_ptr() as *const [i8; 6]), live) as *mut ostream, Some(endl_i8_char_traits_i8))
                        };
                    }
                    Edge::UpdateTo(&raw mut edge, std::ptr::null_mut::<Node>());
                }
                Node_UseEdges_iterator::op_inc(&raw mut begin_3);
            }
        }
    }
}

// Trims dead nodes from the node graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmer {
    pub graph_: *mut TFGraph,
    pub is_live_: NodeMarker_bool,
    pub live_: internal_ZoneVector_Node_ptr_45226,
}

impl rt::Destroy for GraphTrimmer {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphTrimmer) { GraphTrimmer::dtor(this) }
}

impl GraphTrimmer {
    // Trim nodes in the {graph} that are not reachable from either {graph->end()}
    // or any of the roots in the sequence [{begin},{end}[.
    #[inline]
    pub unsafe fn TrimGraph_Node_ptr_ptr(this: *mut Self, mut begin: *mut *mut Node, end: *mut *mut Node) {
        while begin != end {
            let node = *begin;
            begin = begin.add(1);
            if !Node::IsDead(node) {
                Self::MarkAsLive(this, node);
            }
        }
        Self::TrimGraph(this);
    }

    #[inline(always)]
    pub unsafe fn IsLive(this: *mut Self, node: *mut Node) -> bool {
        NodeMarker_bool::Get(&raw mut (*this).is_live_, node)
    }

    #[inline(always)]
    pub unsafe fn MarkAsLive(this: *mut Self, node: *mut Node) {
        if !Self::IsLive(this, node) {
            NodeMarker_bool::Set(&raw mut (*this).is_live_, node, true);
            internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
                &raw mut (*this).live_,
                &raw const node,
            );
        }
    }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { (*this).graph_ }
}
