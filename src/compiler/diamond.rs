// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/diamond.h

use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::turbofan_graph::TFGraph;

/// A helper to make it easier to build diamond-shaped control patterns.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Diamond {
    pub graph: *mut TFGraph,
    pub common: *mut CommonOperatorBuilder,
    pub branch: *mut Node,
    pub if_true: *mut Node,
    pub if_false: *mut Node,
    pub merge: *mut Node,
}

impl Diamond {
    #[inline]
    pub unsafe fn new(
        g: *mut TFGraph,
        b: *mut CommonOperatorBuilder,
        cond: *mut Node,
        hint: BranchHint,
        semantics: BranchSemantics,
    ) -> Self {
        let mut this = Self {
            graph: g,
            common: b,
            branch: std::ptr::null_mut::<Node>(),
            if_true: std::ptr::null_mut::<Node>(),
            if_false: std::ptr::null_mut::<Node>(),
            merge: std::ptr::null_mut::<Node>(),
        };
        this.branch = TFGraph::new_node_node_operator_node(
            this.graph,
            CommonOperatorBuilder::branch(this.common, hint, semantics),
            cond,
            TFGraph::start(this.graph),
        );
        this.if_true =
            TFGraph::new_node_operator_node(this.graph, CommonOperatorBuilder::if_true(this.common), this.branch);
        this.if_false =
            TFGraph::new_node_operator_node(this.graph, CommonOperatorBuilder::if_false(this.common), this.branch);
        this.merge = TFGraph::new_node_node_operator_node(
            this.graph,
            CommonOperatorBuilder::merge(this.common, 2),
            this.if_true,
            this.if_false,
        );
        this
    }

    /// Place {this} after {that} in control flow order.
    #[inline]
    pub unsafe fn chain(this: *mut Self, that: *const Self) { Node::replace_input((*this).branch, 1, (*that).merge); }

    /// Place {this} after {that} in control flow order.
    #[inline]
    pub unsafe fn chain_node(this: *mut Self, that: *mut Node) { Node::replace_input((*this).branch, 1, that); }

    /// Nest {this} into either the if_true or if_false branch of {that}.
    #[inline]
    pub unsafe fn nest(this: *mut Self, that: *const Self, cond: bool) {
        if cond {
            Node::replace_input((*this).branch, 1, (*that).if_true);
            Node::replace_input((*that).merge, 0, (*this).merge);
        } else {
            Node::replace_input((*this).branch, 1, (*that).if_false);
            Node::replace_input((*that).merge, 1, (*this).merge);
        }
    }

    #[inline]
    pub unsafe fn phi(this: *mut Self, rep: MachineRepresentation, tv: *mut Node, fv: *mut Node) -> *mut Node {
        TFGraph::new_node_node_node_operator_3(
            (*this).graph,
            CommonOperatorBuilder::phi((*this).common, rep, 2),
            tv,
            fv,
            (*this).merge,
        )
    }

    #[inline]
    pub unsafe fn effect_phi(this: *mut Self, tv: *mut Node, fv: *mut Node) -> *mut Node {
        TFGraph::new_node_node_node_operator_3(
            (*this).graph,
            CommonOperatorBuilder::effect_phi((*this).common, 2),
            tv,
            fv,
            (*this).merge,
        )
    }
}
