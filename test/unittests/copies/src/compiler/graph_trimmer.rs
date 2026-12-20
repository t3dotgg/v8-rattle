// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/graph-trimmer.h

use crate::src::compiler::graph_trimmer::GraphTrimmer;
use crate::src::compiler::node::Node;

impl GraphTrimmer {
    /// Trim nodes in the {graph} that are not reachable from either {graph->end()}
    /// or any of the roots in the sequence [{begin},{end}[.
    #[inline]
    pub unsafe fn TrimGraph_const_Node_ptr_ptr(this: *mut Self, mut begin: *const *mut Node, end: *const *mut Node) {
        while begin != end {
            let node = *begin;
            begin = begin.add(1);
            if !Node::IsDead(node) {
                Self::MarkAsLive(this, node);
            }
        }
        Self::TrimGraph(this);
    }
}
