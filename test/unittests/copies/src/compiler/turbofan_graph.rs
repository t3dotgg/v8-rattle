// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turbofan-graph.h

use crate::lib::array::array;
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;

impl TFGraph {
    /// Factory template for nodes with static input counts.
    /// Note: Template magic below is used to ensure this method is only considered
    /// for argument types convertible to Node* during overload resolution.
    #[inline]
    pub unsafe fn new_node_node_node_node_11(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
        nodes_7: *mut Node,
        nodes_8: *mut Node,
        nodes_9: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 9> {
            __elems: [nodes, nodes_2, nodes_3, nodes_4, nodes_5, nodes_6, nodes_7, nodes_8, nodes_9],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 9>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 9>::data_mut(&raw mut nodes_arr),
            false,
        )
    }
}
