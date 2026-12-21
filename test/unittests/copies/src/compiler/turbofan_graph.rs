// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turbofan-graph.h

use crate::lib::array::array;
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;
use rt::{Place as _, Ptr, Text as _};

impl TFGraph {
    /// Factory template for nodes with static input counts.
    /// Note: Template magic below is used to ensure this method is only considered
    /// for argument types convertible to Node* during overload resolution.
    #[inline]
    pub unsafe fn new_node_with_9_nodes(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: Ptr<Node>,
        nodes_5: Ptr<Node>,
        nodes_6: Ptr<Node>,
        nodes_7: Ptr<Node>,
        nodes_8: Ptr<Node>,
        nodes_9: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 9> {
            __elems: [nodes, nodes_2, nodes_3, nodes_4, nodes_5, nodes_6, nodes_7, nodes_8, nodes_9],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }
}
