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
use rt::{Place as _, Ptr, Text as _};

/// A helper to make it easier to build diamond-shaped control patterns.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Diamond {
    pub graph: Ptr<TFGraph>,
    pub common: Ptr<CommonOperatorBuilder>,
    pub branch: Ptr<Node>,
    pub if_true: Ptr<Node>,
    pub if_false: Ptr<Node>,
    pub merge: Ptr<Node>,
}

impl Diamond {
    #[inline]
    pub unsafe fn new(
        g: Ptr<TFGraph>,
        b: Ptr<CommonOperatorBuilder>,
        cond: Ptr<Node>,
        hint: BranchHint,
        semantics: BranchSemantics,
    ) -> Self {
        let mut this = Self {
            graph: g,
            common: b,
            branch: Ptr::null(),
            if_true: Ptr::null(),
            if_false: Ptr::null(),
            merge: Ptr::null(),
        };
        this.branch = this.graph.new_node_with_2_nodes(this.common.branch(hint, semantics), cond, this.graph.start());
        this.if_true = this.graph.new_node_with_node(this.common.if_true(), this.branch);
        this.if_false = this.graph.new_node_with_node(this.common.if_false(), this.branch);
        this.merge = this.graph.new_node_with_2_nodes(this.common.merge(2), this.if_true, this.if_false);
        this
    }

    /// Place {this} after {that} in control flow order.
    #[inline]
    pub unsafe fn chain(&self, that: Ptr<Self>) { self.branch.replace_input(1, that.merge); }

    /// Place {this} after {that} in control flow order.
    #[inline]
    pub unsafe fn chain_node(&self, that: Ptr<Node>) { self.branch.replace_input(1, that); }

    /// Nest {this} into either the if_true or if_false branch of {that}.
    #[inline]
    pub unsafe fn nest(&self, that: Ptr<Self>, cond: bool) {
        if cond {
            self.branch.replace_input(1, that.if_true);
            that.merge.replace_input(0, self.merge);
        } else {
            self.branch.replace_input(1, that.if_false);
            that.merge.replace_input(1, self.merge);
        }
    }

    #[inline]
    pub unsafe fn phi(&self, rep: MachineRepresentation, tv: Ptr<Node>, fv: Ptr<Node>) -> Ptr<Node> {
        self.graph.new_node_with_3_nodes(self.common.phi(rep, 2), tv, fv, self.merge)
    }

    #[inline]
    pub unsafe fn effect_phi(&self, tv: Ptr<Node>, fv: Ptr<Node>) -> Ptr<Node> {
        self.graph.new_node_with_3_nodes(self.common.effect_phi(2), tv, fv, self.merge)
    }
}
