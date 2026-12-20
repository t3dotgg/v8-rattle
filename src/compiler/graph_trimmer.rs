// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/graph-trimmer.cc, src/compiler/graph-trimmer.h

use crate::lib::ostream::{basic_ostream, shl, shl_3, shl_4};
use crate::src::compiler::node::{Edge, InputsConstIterator, Node, UseEdgesIterator};
use crate::src::compiler::node_marker::NodeMarker;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::lib::ostream::endl;
use crate::src::flags::flags::FlagValues;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

/// Trims dead nodes from the node graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmer {
    pub graph: *mut TFGraph,
    pub is_live: NodeMarker<bool>,
    pub live: ZoneVector<*mut Node>,
}

impl GraphTrimmer {
    /// Trim nodes in the {graph} that are not reachable from either {graph->end()}
    /// or any of the roots in the sequence [{begin},{end}[.
    #[inline]
    pub unsafe fn trim_graph_with_begin(this: *mut Self, mut begin: *mut *mut Node, end: *mut *mut Node) {
        while begin != end {
            let node = *begin;
            begin = begin.add(1);
            if !Node::is_dead(node) {
                Self::mark_as_live(this, node);
            }
        }
        Self::trim_graph(this);
    }

    #[inline(always)]
    pub unsafe fn is_live(this: *mut Self, node: *mut Node) -> bool {
        NodeMarker::<bool>::get(&raw mut (*this).is_live, node)
    }

    #[inline(always)]
    pub unsafe fn mark_as_live(this: *mut Self, node: *mut Node) {
        if !Self::is_live(this, node) {
            NodeMarker::<bool>::set(&raw mut (*this).is_live, node, true);
            ZoneVector::<*mut Node>::push_back(&raw mut (*this).live, &raw const node);
        }
    }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { (*this).graph }
}

impl rt::Destroy for GraphTrimmer {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphTrimmer) { GraphTrimmer::destroy(this) }
}

impl GraphTrimmer {
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, graph: *mut TFGraph) {
        (*this).graph = graph;
        NodeMarker::<bool>::construct(&raw mut (*this).is_live, graph, 2);
        (*this).live = ZoneVector::<*mut Node>::new(zone);
        ZoneVector::<*mut Node>::reserve(&raw mut (*this).live, TFGraph::node_count(graph));
    }

    pub unsafe fn destroy(this: *mut Self) {}

    /// Trim nodes in the {graph} that are not reachable from {graph->end()}.
    pub unsafe fn trim_graph(this: *mut Self) {
        // Mark end node as live.
        Self::mark_as_live(this, TFGraph::end(Self::graph(this)));
        // Compute transitive closure of live nodes.
        let mut i: usize = 0;
        while i < ZoneVector::<*mut Node>::size(&raw const (*this).live) {
            let live = *ZoneVector::<*mut Node>::index(&raw mut (*this).live, i);
            let range = Node::inputs(live);
            let mut begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let input = begin.deref();
                Self::mark_as_live(this, input);
                InputsConstIterator::inc(&raw mut begin);
            }
            i += 1;
        }
        // Remove dead->live edges.
        for live in rt::values(
            ZoneVector::<*mut Node>::begin(&raw mut (*this).live),
            ZoneVector::<*mut Node>::end(&raw mut (*this).live),
        ) {
            let range = Node::use_edges(live);
            let mut begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let mut edge = begin.deref();
                let user = edge.from();
                if !Self::is_live(this, user) {
                    if FlagValues::TRACE_TURBO_TRIMMING.to_bool() {
                        {
                            rt::temp!(t, StdoutStream);
                            StdoutStream::construct(t.p());
                            basic_ostream::shl(
                                shl_4::<StdoutStream, *const Node>(
                                    shl::<StdoutStream, 6>(
                                        shl_3::<StdoutStream, i32>(
                                            shl::<StdoutStream, 2>(
                                                shl_4::<StdoutStream, *const Node>(
                                                    shl::<StdoutStream, 11>(t.live(), rt::literal(b"DeadLink: \0")),
                                                    user,
                                                ),
                                                rt::literal(b"(\0"),
                                            ),
                                            edge.index(),
                                        ),
                                        rt::literal(b") -> \0"),
                                    ),
                                    live,
                                ) as *mut basic_ostream,
                                Some(endl),
                            );
                        }
                    }
                    Edge::update_to(&raw mut edge, std::ptr::null_mut::<Node>());
                }
                UseEdgesIterator::inc(&raw mut begin);
            }
        }
    }
}
