// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turbofan-graph.h

use crate::src::compiler::node::Node;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::lib::array::array_Node_ptr_9;

impl TFGraph {
    // Factory template for nodes with static input counts.
    // Note: Template magic below is used to ensure this method is only considered
    // for argument types convertible to Node* during overload resolution.
    #[inline]
    pub unsafe fn NewNode_Node_ptr_f492(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
        nodes_7: *mut Node,
        nodes_8: *mut Node,
        nodes_9: *mut Node,
        nodes_10: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_9 {
            __elems_: [nodes, nodes_3, nodes_4, nodes_5, nodes_6, nodes_7, nodes_8, nodes_9, nodes_10],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_9::size(&raw const nodes_arr) as i32,
            array_Node_ptr_9::data(&raw mut nodes_arr),
            false,
        )
    }
}
