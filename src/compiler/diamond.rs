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
        this.branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            this.graph,
            CommonOperatorBuilder::Branch(this.common, hint, semantics),
            cond,
            TFGraph::start(this.graph),
        );
        this.if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            this.graph,
            CommonOperatorBuilder::IfTrue(this.common),
            this.branch,
        );
        this.if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            this.graph,
            CommonOperatorBuilder::IfFalse(this.common),
            this.branch,
        );
        this.merge = TFGraph::NewNode_Node_ptr_Node_ptr(
            this.graph,
            CommonOperatorBuilder::Merge(this.common, 2),
            this.if_true,
            this.if_false,
        );
        this
    }

    /// Place {this} after {that} in control flow order.
    #[inline]
    pub unsafe fn Chain_Diamond_ref(this: *mut Self, that: *const Self) {
        Node::ReplaceInput((*this).branch, 1, (*that).merge);
    }

    /// Place {this} after {that} in control flow order.
    #[inline]
    pub unsafe fn Chain(this: *mut Self, that: *mut Node) { Node::ReplaceInput((*this).branch, 1, that); }

    /// Nest {this} into either the if_true or if_false branch of {that}.
    #[inline]
    pub unsafe fn Nest(this: *mut Self, that: *const Self, cond: bool) {
        if cond {
            Node::ReplaceInput((*this).branch, 1, (*that).if_true);
            Node::ReplaceInput((*that).merge, 0, (*this).merge);
        } else {
            Node::ReplaceInput((*this).branch, 1, (*that).if_false);
            Node::ReplaceInput((*that).merge, 1, (*this).merge);
        }
    }

    #[inline]
    pub unsafe fn Phi(this: *mut Self, rep: MachineRepresentation, tv: *mut Node, fv: *mut Node) -> *mut Node {
        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            (*this).graph,
            CommonOperatorBuilder::Phi((*this).common, rep, 2),
            tv,
            fv,
            (*this).merge,
        )
    }

    #[inline]
    pub unsafe fn EffectPhi(this: *mut Self, tv: *mut Node, fv: *mut Node) -> *mut Node {
        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            (*this).graph,
            CommonOperatorBuilder::EffectPhi((*this).common, 2),
            tv,
            fv,
            (*this).merge,
        )
    }
}
