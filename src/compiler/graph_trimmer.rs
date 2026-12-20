// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/graph-trimmer.cc, src/compiler/graph-trimmer.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__ostream::basic_ostream::{
    endl_i8_char_traits_i8, op_shl_StdoutStream_Node_0, op_shl_StdoutStream_i32_0, op_shl_i8_array_ref,
};
use crate::src::compiler::node::{Edge, Node, Node_Inputs_const_iterator, Node_UseEdges_iterator};
use crate::src::compiler::node_marker::NodeMarker;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::flags::flags::FlagValues;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

impl GraphTrimmer {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, graph: *mut TFGraph) {
        (*this).graph_ = graph;
        NodeMarker::<bool>::ctor(&raw mut (*this).is_live_, graph, 2);
        (*this).live_ = ZoneVector::<*mut Node>::new(zone);
        ZoneVector::<*mut Node>::internal_reserve_usize_5e1d3(&raw mut (*this).live_, TFGraph::NodeCount(graph));
    }

    pub unsafe fn dtor(this: *mut Self) {}

    /// Trim nodes in the {graph} that are not reachable from {graph->end()}.
    pub unsafe fn TrimGraph(this: *mut Self) {
        // Mark end node as live.
        Self::MarkAsLive(this, TFGraph::end(Self::graph(this)));
        // Compute transitive closure of live nodes.
        let mut i: usize = 0;
        while i < ZoneVector::<*mut Node>::size(&raw const (*this).live_) {
            let live = *ZoneVector::<*mut Node>::op_index(&raw mut (*this).live_, i);
            let range_1 = Node::inputs(live);
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.end();
            while begin_1.op_ne(end_1) {
                let input = begin_1.op_deref();
                Self::MarkAsLive(this, input);
                Node_Inputs_const_iterator::op_inc(&raw mut begin_1);
            }
            i = i.wrapping_add(1);
        }
        // Remove dead->live edges.
        for live in rt::values(
            ZoneVector::<*mut Node>::begin(&raw mut (*this).live_),
            ZoneVector::<*mut Node>::end(&raw mut (*this).live_),
        ) {
            let range_3 = Node::use_edges(live);
            let mut begin_3 = range_3.begin();
            let end_3 = range_3.end();
            while begin_3.op_ne(end_3) {
                let mut edge = begin_3.op_deref();
                let user = edge.from();
                if !Self::IsLive(this, user) {
                    if FlagValues::trace_turbo_trimming.to_bool() {
                        {
                            rt::temp!(t_1, StdoutStream);
                            StdoutStream::ctor(t_1.p());
                            ostream::__Cr_op_shl_fn_54236(
                                op_shl_StdoutStream_Node_0(
                                    op_shl_i8_array_ref::<StdoutStream, 6>(
                                        op_shl_StdoutStream_i32_0(
                                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                                op_shl_StdoutStream_Node_0(
                                                    op_shl_i8_array_ref::<StdoutStream, 11>(
                                                        t_1.live(),
                                                        c"DeadLink: ".as_ptr() as *const [i8; 11],
                                                    ),
                                                    user,
                                                ),
                                                c"(".as_ptr() as *const [i8; 2],
                                            ),
                                            edge.index(),
                                        ),
                                        c") -> ".as_ptr() as *const [i8; 6],
                                    ),
                                    live,
                                ) as *mut ostream,
                                Some(endl_i8_char_traits_i8),
                            );
                        }
                    }
                    Edge::UpdateTo(&raw mut edge, std::ptr::null_mut::<Node>());
                }
                Node_UseEdges_iterator::op_inc(&raw mut begin_3);
            }
        }
    }
}

/// Trims dead nodes from the node graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmer {
    pub graph_: *mut TFGraph,
    pub is_live_: NodeMarker<bool>,
    pub live_: ZoneVector<*mut Node>,
}

impl rt::Destroy for GraphTrimmer {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphTrimmer) { GraphTrimmer::dtor(this) }
}

impl GraphTrimmer {
    /// Trim nodes in the {graph} that are not reachable from either {graph->end()}
    /// or any of the roots in the sequence [{begin},{end}[.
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
        NodeMarker::<bool>::compiler_Get_Node_ptr_4777c(&raw mut (*this).is_live_, node)
    }

    #[inline(always)]
    pub unsafe fn MarkAsLive(this: *mut Self, node: *mut Node) {
        if !Self::IsLive(this, node) {
            NodeMarker::<bool>::Set(&raw mut (*this).is_live_, node, true);
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut (*this).live_, &raw const node);
        }
    }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { (*this).graph_ }
}
