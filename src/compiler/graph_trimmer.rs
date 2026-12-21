// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/graph-trimmer.cc, src/compiler/graph-trimmer.h

use crate::lib::ostream::{ostream, shl, shl_2, shl_3};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_marker::NodeMarker;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::flags::flags::FlagValues;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::NodeVector;
use rt::{Place as _, Ptr, Text as _};

/// Trims dead nodes from the node graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmer {
    pub graph: Ptr<TFGraph>,
    pub is_live: NodeMarker<bool>,
    pub live: NodeVector,
}

impl GraphTrimmer {
    /// Trim nodes in the {graph} that are not reachable from either {graph->end()}
    /// or any of the roots in the sequence [{begin},{end}[.
    #[inline]
    pub unsafe fn trim_graph_with_begin(&self, mut begin: Ptr<Ptr<Node>>, end: Ptr<Ptr<Node>>) {
        while begin != end {
            let node = *begin;
            begin = begin.add(1);
            if !node.is_dead() {
                self.mark_as_live(node);
            }
        }
        self.trim_graph();
    }

    #[inline(always)]
    pub unsafe fn is_live(&self, node: Ptr<Node>) -> bool { self.is_live.get(node) }

    #[inline(always)]
    pub unsafe fn mark_as_live(&self, node: Ptr<Node>) {
        rt::dcheck!(!node.is_dead());
        if !self.is_live(node) {
            self.is_live.set(node, true);
            self.live.push_back_copy(node.p());
        }
    }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.graph }
}

impl rt::Destroy for GraphTrimmer {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphTrimmer) { GraphTrimmer::destroy(&*this) }
}

impl GraphTrimmer {
    pub unsafe fn construct(&self, zone: Ptr<Zone>, graph: Ptr<TFGraph>) {
        self.m().graph = graph;
        self.is_live.construct(graph, 2);
        self.m().live = NodeVector::new(zone);
        self.live.reserve(graph.node_count());
    }

    pub unsafe fn destroy(&self) {}

    /// Trim nodes in the {graph} that are not reachable from {graph->end()}.
    pub unsafe fn trim_graph(&self) {
        // Mark end node as live.
        self.mark_as_live(self.graph().end());
        // Compute transitive closure of live nodes.
        let mut i: usize = 0;
        while i < self.live.size() {
            let live = *self.live.index_mut(i);
            let range = live.inputs();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let input = begin.deref();
                self.mark_as_live(input);
                begin.inc();
            }
            i += 1;
        }
        // Remove dead->live edges.
        for live in rt::values(self.live.begin_mut(), self.live.end_mut()) {
            rt::dcheck!(self.is_live(live));
            let range = live.use_edges();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let edge = begin.deref();
                let user = edge.from();
                if !self.is_live(user) {
                    if FlagValues::TRACE_TURBO_TRIMMING.to_value() {
                        rt::object!(t = StdoutStream::construct());
                        shl_3(
                            shl::<_, 6>(
                                shl_2(
                                    shl::<_, 2>(
                                        shl_3(shl::<_, 11>(t, Ptr::new(rt::literal(b"DeadLink: \0"))), user),
                                        Ptr::new(rt::literal(b"(\0")),
                                    ),
                                    edge.index(),
                                ),
                                Ptr::new(rt::literal(b") -> \0")),
                            ),
                            live,
                        )
                        .cast::<ostream>()
                        .shl(Some(endl_plain));
                    }
                    edge.update_to(Ptr::null());
                }
                begin.inc();
            }
        }
    }
}
