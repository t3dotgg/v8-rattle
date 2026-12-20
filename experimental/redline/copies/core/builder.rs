// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/builder.cc

use crate::experimental::redline::core_::builder::{
    Builder, Builder_ForEachStatementList_Lambda, Builder_InsertionSlots_Lambda, Builder_SlotOf_Lambda,
    Builder_StatementSlots_Lambda,
};
use crate::experimental::redline::fast::ast::{
    BlockStatement, Node, Program, StaticBlock, SwitchCase, fast_Walk_Node_ptr_Lambda_ref_752_3ec55,
    fast_Walk_Node_ptr_Lambda_ref_752_55b3b, fast_Walk_Node_ptr_Lambda_ref_752_751b3, node_kind,
};
use crate::experimental::redline::fast::tree::Tree;

impl Builder {
    pub unsafe fn redline_ForEachStatementList_Lambda_Lambda_ref_171_b05c5(
        this: *mut Self,
        f: *mut Builder_InsertionSlots_Lambda,
    ) {
        fast_Walk_Node_ptr_Lambda_ref_752_3ec55::<Builder_ForEachStatementList_Lambda<Builder_InsertionSlots_Lambda>>(
            Tree::root((*this).tree_) as *mut Node,
            &mut Builder_ForEachStatementList_Lambda::<Builder_InsertionSlots_Lambda> { f },
        );
    }

    pub unsafe fn redline_ForEachStatementList_Lambda_Lambda_ref_171_13c0d(
        this: *mut Self,
        f: *mut Builder_StatementSlots_Lambda,
    ) {
        fast_Walk_Node_ptr_Lambda_ref_752_751b3::<Builder_ForEachStatementList_Lambda<Builder_StatementSlots_Lambda>>(
            Tree::root((*this).tree_) as *mut Node,
            &mut Builder_ForEachStatementList_Lambda::<Builder_StatementSlots_Lambda> { f },
        );
    }

    pub unsafe fn redline_ForEachStatementList_Lambda_Lambda_ref_171_3015b(
        this: *mut Self,
        f: *mut Builder_SlotOf_Lambda,
    ) {
        fast_Walk_Node_ptr_Lambda_ref_752_55b3b::<Builder_ForEachStatementList_Lambda<Builder_SlotOf_Lambda>>(
            Tree::root((*this).tree_) as *mut Node,
            &mut Builder_ForEachStatementList_Lambda::<Builder_SlotOf_Lambda> { f },
        );
    }
}

impl Builder_ForEachStatementList_Lambda<Builder_InsertionSlots_Lambda> {
    #[inline]
    pub unsafe fn redline_call_Node_ptr_const_585b3(this: *const Self, node: *mut Node) -> bool {
        match (*node).kind {
            node_kind::kProgram => {
                Builder_InsertionSlots_Lambda::call((*this).f, &raw mut (*Node::Cast::<Program>(node)).body, node);
            }
            node_kind::kBlockStatement => {
                Builder_InsertionSlots_Lambda::call(
                    (*this).f,
                    &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                    node,
                );
            }
            node_kind::kSwitchCase => {
                Builder_InsertionSlots_Lambda::call(
                    (*this).f,
                    &raw mut (*Node::Cast::<SwitchCase>(node)).consequent,
                    node,
                );
            }
            node_kind::kStaticBlock => {
                Builder_InsertionSlots_Lambda::call((*this).f, &raw mut (*Node::Cast::<StaticBlock>(node)).body, node);
            }
            _ => {}
        }
        true
    }
}

impl Builder_ForEachStatementList_Lambda<Builder_StatementSlots_Lambda> {
    #[inline]
    pub unsafe fn redline_call_Node_ptr_const_87f7f(this: *const Self, node: *mut Node) -> bool {
        match (*node).kind {
            node_kind::kProgram => {
                Builder_StatementSlots_Lambda::call((*this).f, &raw mut (*Node::Cast::<Program>(node)).body, node);
            }
            node_kind::kBlockStatement => {
                Builder_StatementSlots_Lambda::call(
                    (*this).f,
                    &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                    node,
                );
            }
            node_kind::kSwitchCase => {
                Builder_StatementSlots_Lambda::call(
                    (*this).f,
                    &raw mut (*Node::Cast::<SwitchCase>(node)).consequent,
                    node,
                );
            }
            node_kind::kStaticBlock => {
                Builder_StatementSlots_Lambda::call((*this).f, &raw mut (*Node::Cast::<StaticBlock>(node)).body, node);
            }
            _ => {}
        }
        true
    }
}

impl Builder_ForEachStatementList_Lambda<Builder_SlotOf_Lambda> {
    #[inline]
    pub unsafe fn redline_call_Node_ptr_const_cfc2a(this: *const Self, node: *mut Node) -> bool {
        match (*node).kind {
            node_kind::kProgram => {
                Builder_SlotOf_Lambda::call((*this).f, &raw mut (*Node::Cast::<Program>(node)).body, node);
            }
            node_kind::kBlockStatement => {
                Builder_SlotOf_Lambda::call((*this).f, &raw mut (*Node::Cast::<BlockStatement>(node)).body, node);
            }
            node_kind::kSwitchCase => {
                Builder_SlotOf_Lambda::call((*this).f, &raw mut (*Node::Cast::<SwitchCase>(node)).consequent, node);
            }
            node_kind::kStaticBlock => {
                Builder_SlotOf_Lambda::call((*this).f, &raw mut (*Node::Cast::<StaticBlock>(node)).body, node);
            }
            _ => {}
        }
        true
    }
}
