// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/ast-function-literal-id-reindexer.cc, src/ast/ast-function-literal-id-reindexer.h

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::src::ast::ast::{
    AstNode, Call, ClassLiteral, ClassLiteralProperty, ClassLiteralPropertyKind, Expression, FunctionLiteral,
};
use crate::src::ast::ast_traversal_visitor::AstTraversalVisitor;
use crate::src::zone::zone_list::ZoneList;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowReindexScope {
    pub counter: *mut i32,
}

impl AllowReindexScope {
    #[inline]
    pub unsafe fn new(counter: *mut i32) -> Self {
        let this = Self { counter };
        if !this.counter.is_null() {
            *this.counter = (*this.counter).wrapping_add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).counter.is_null() {
            *(*this).counter = (*(*this).counter).wrapping_sub(1);
        }
    }
}

impl rt::Destroy for AllowReindexScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllowReindexScope) { AllowReindexScope::destroy(this) }
}

impl New<*mut i32, false, (), (), (), false> for AllowReindexScope {
    #[inline(always)]
    unsafe fn new(counter: *mut i32) -> Self { AllowReindexScope::new(counter) }
}

impl Destroy<(), (), (), 0, 0, 0> for AllowReindexScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { AllowReindexScope::destroy(this) }
}

/// Changes the ID of all FunctionLiterals in the given Expression by adding the
/// given delta.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstFunctionLiteralIdReindexer {
    pub stack_limit: usize,
    pub stack_overflow: bool,
    pub root: *mut AstNode,
    pub depth: i32,
    pub delta: i32,
}

impl rt::Destroy for AstFunctionLiteralIdReindexer {
    #[inline(always)]
    unsafe fn destroy(this: *mut AstFunctionLiteralIdReindexer) { AstFunctionLiteralIdReindexer::destroy(this) }
}

impl AstFunctionLiteralIdReindexer {
    pub unsafe fn construct(this: *mut Self, stack_limit: usize, delta: i32) {
        *(this as *mut AstTraversalVisitor<Self>) =
            AstTraversalVisitor::<Self>::new(stack_limit, std::ptr::null_mut::<AstNode>());
        (*this).delta = delta;
    }

    pub unsafe fn destroy(this: *mut Self) {
        AstTraversalVisitor::<Self>::destroy(this as *mut AstTraversalVisitor<Self>);
    }

    pub unsafe fn reindex(this: *mut Self, pattern: *mut Expression, scope: *const AllowReindexScope) {
        AstTraversalVisitor::<Self>::visit(this as *mut AstTraversalVisitor<Self>, pattern as *mut AstNode);
        if !AstTraversalVisitor::<Self>::check_stack_overflow(this as *mut AstTraversalVisitor<Self>) {}
    }

    /// AstTraversalVisitor implementation.
    pub unsafe fn visit_function_literal(this: *mut Self, lit: *mut FunctionLiteral) {
        // Make sure we're not already in the visited set.
        AstTraversalVisitor::<Self>::visit_function_literal(this as *mut AstTraversalVisitor<Self>, lit);
        FunctionLiteral::set_function_literal_id(
            lit,
            FunctionLiteral::function_literal_id(lit).wrapping_add((*this).delta),
        );
    }

    pub unsafe fn visit_call(this: *mut Self, expr: *mut Call) {
        AstTraversalVisitor::<Self>::visit_call(this as *mut AstTraversalVisitor<Self>, expr);
        if Call::is_possibly_eval(expr) {
            Call::adjust_eval_scope_info_index(expr, (*this).delta);
        }
    }

    pub unsafe fn visit_class_literal(this: *mut Self, expr: *mut ClassLiteral) {
        // Manually visit the class literal so that we can change the property walk.
        // This should be kept in-sync with AstTraversalVisitor::visit_class_literal.

        if !ClassLiteral::extends(expr).is_null() {
            AstTraversalVisitor::<Self>::visit(
                this as *mut AstTraversalVisitor<Self>,
                ClassLiteral::extends(expr) as *mut AstNode,
            );
        }
        AstTraversalVisitor::<Self>::visit(
            this as *mut AstTraversalVisitor<Self>,
            ClassLiteral::constructor(expr) as *mut AstNode,
        );
        if !ClassLiteral::static_initializer(expr).is_null() {
            AstTraversalVisitor::<Self>::visit(
                this as *mut AstTraversalVisitor<Self>,
                ClassLiteral::static_initializer(expr) as *mut AstNode,
            );
        }
        if !ClassLiteral::instance_members_initializer_function(expr).is_null() {
            AstTraversalVisitor::<Self>::visit(
                this as *mut AstTraversalVisitor<Self>,
                ClassLiteral::instance_members_initializer_function(expr) as *mut AstNode,
            );
        }
        let private_members = ClassLiteral::private_members(expr);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralProperty>::length(private_members) {
            let prop = *ZoneList::<*mut ClassLiteralProperty>::at(private_members, i);
            // Private fields and auto-accessors have their key and value present in
            // instance_members_initializer_function, so they will
            // already have been visited.
            if !(matches!(ClassLiteralProperty::kind(prop), ClassLiteralPropertyKind::FIELD)
                || matches!(ClassLiteralProperty::kind(prop), ClassLiteralPropertyKind::AUTO_ACCESSOR))
            {
                AstTraversalVisitor::<Self>::visit(
                    this as *mut AstTraversalVisitor<Self>,
                    (*prop).base.value() as *mut AstNode,
                );
            }
            i += 1;
        }
        let props = ClassLiteral::public_members(expr);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralProperty>::length(props) {
            let prop = *ZoneList::<*mut ClassLiteralProperty>::at(props, i);
            // Public fields and auto-accessors with computed names have their key and
            // value present in instance_members_initializer_function, so they will
            // already have been visited.
            // The value of auto-accessors is always present in
            // instance_members_initializer_function.
            if ((*prop).base.is_computed_name()
                && matches!(ClassLiteralProperty::kind(prop), ClassLiteralPropertyKind::FIELD))
                || matches!(ClassLiteralProperty::kind(prop), ClassLiteralPropertyKind::AUTO_ACCESSOR)
            {
                if !(*(*prop).base.key()).base.is_literal() {}
            } else {
                if !(*(*prop).base.key()).base.is_literal() {
                    AstTraversalVisitor::<Self>::visit(
                        this as *mut AstTraversalVisitor<Self>,
                        (*prop).base.key() as *mut AstNode,
                    );
                }
                AstTraversalVisitor::<Self>::visit(
                    this as *mut AstTraversalVisitor<Self>,
                    (*prop).base.value() as *mut AstNode,
                );
            }
            i += 1;
        }
    }
}
