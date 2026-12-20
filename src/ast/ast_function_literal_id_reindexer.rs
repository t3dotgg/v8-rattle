// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/ast-function-literal-id-reindexer.cc, src/ast/ast-function-literal-id-reindexer.h

use crate::src::ast::ast::{AstNode, Call, ClassLiteral, ClassLiteralProperty, Expression, FunctionLiteral};
use crate::src::ast::ast_traversal_visitor::AstTraversalVisitor;
use crate::src::zone::zone_list::ZoneList;

impl AstFunctionLiteralIdReindexer {
    pub unsafe fn ctor(this: *mut Self, stack_limit: usize, delta: i32) {
        *(this as *mut AstTraversalVisitor<Self>) =
            AstTraversalVisitor::<Self>::new(stack_limit, std::ptr::null_mut::<AstNode>());
        (*this).delta_ = delta;
    }

    pub unsafe fn dtor(this: *mut Self) { AstTraversalVisitor::<Self>::dtor(this as *mut AstTraversalVisitor<Self>); }

    pub unsafe fn Reindex(this: *mut Self, pattern: *mut Expression, scope: *const AllowReindexScope) {
        AstTraversalVisitor::<Self>::internal_Visit_AstNode_ptr_3db46(
            this as *mut AstTraversalVisitor<Self>,
            pattern as *mut AstNode,
        );
        if !AstTraversalVisitor::<Self>::CheckStackOverflow(this as *mut AstTraversalVisitor<Self>) {}
    }

    /// AstTraversalVisitor implementation.
    pub unsafe fn VisitFunctionLiteral(this: *mut Self, lit: *mut FunctionLiteral) {
        // Make sure we're not already in the visited set.
        AstTraversalVisitor::<Self>::internal_VisitFunctionLiteral_FunctionLiteral_ptr_fa202(
            this as *mut AstTraversalVisitor<Self>,
            lit,
        );
        FunctionLiteral::set_function_literal_id(
            lit,
            FunctionLiteral::function_literal_id(lit).wrapping_add((*this).delta_),
        );
    }

    pub unsafe fn VisitCall(this: *mut Self, expr: *mut Call) {
        AstTraversalVisitor::<Self>::internal_VisitCall_Call_ptr_58089(this as *mut AstTraversalVisitor<Self>, expr);
        if Call::is_possibly_eval(expr) {
            Call::adjust_eval_scope_info_index(expr, (*this).delta_);
        }
    }

    pub unsafe fn VisitClassLiteral(this: *mut Self, expr: *mut ClassLiteral) {
        // Manually visit the class literal so that we can change the property walk.
        // This should be kept in-sync with AstTraversalVisitor::VisitClassLiteral.

        if !ClassLiteral::extends(expr).is_null() {
            AstTraversalVisitor::<Self>::internal_Visit_AstNode_ptr_3db46(
                this as *mut AstTraversalVisitor<Self>,
                ClassLiteral::extends(expr) as *mut AstNode,
            );
        }
        AstTraversalVisitor::<Self>::internal_Visit_AstNode_ptr_3db46(
            this as *mut AstTraversalVisitor<Self>,
            ClassLiteral::constructor(expr) as *mut AstNode,
        );
        if !ClassLiteral::static_initializer(expr).is_null() {
            AstTraversalVisitor::<Self>::internal_Visit_AstNode_ptr_3db46(
                this as *mut AstTraversalVisitor<Self>,
                ClassLiteral::static_initializer(expr) as *mut AstNode,
            );
        }
        if !ClassLiteral::instance_members_initializer_function(expr).is_null() {
            AstTraversalVisitor::<Self>::internal_Visit_AstNode_ptr_3db46(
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
            if !(ClassLiteralProperty::kind(prop) == ClassLiteralProperty::FIELD
                || ClassLiteralProperty::kind(prop) == ClassLiteralProperty::AUTO_ACCESSOR)
            {
                AstTraversalVisitor::<Self>::internal_Visit_AstNode_ptr_3db46(
                    this as *mut AstTraversalVisitor<Self>,
                    (*prop).base.value() as *mut AstNode,
                );
            }
            i = i.wrapping_add(1);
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
            if ((*prop).base.is_computed_name() && ClassLiteralProperty::kind(prop) == ClassLiteralProperty::FIELD)
                || ClassLiteralProperty::kind(prop) == ClassLiteralProperty::AUTO_ACCESSOR
            {
                if !(*(*prop).base.key()).base.IsLiteral() {}
            } else {
                if !(*(*prop).base.key()).base.IsLiteral() {
                    AstTraversalVisitor::<Self>::internal_Visit_AstNode_ptr_3db46(
                        this as *mut AstTraversalVisitor<Self>,
                        (*prop).base.key() as *mut AstNode,
                    );
                }
                AstTraversalVisitor::<Self>::internal_Visit_AstNode_ptr_3db46(
                    this as *mut AstTraversalVisitor<Self>,
                    (*prop).base.value() as *mut AstNode,
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowReindexScope {
    pub counter_: *mut i32,
}

impl rt::Destroy for AllowReindexScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllowReindexScope) { AllowReindexScope::dtor(this) }
}

impl AllowReindexScope {
    #[inline]
    pub unsafe fn new(counter: *mut i32) -> Self {
        let this = Self { counter_: counter };
        if !this.counter_.is_null() {
            *this.counter_ = (*this.counter_).wrapping_add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).counter_.is_null() {
            *(*this).counter_ = (*(*this).counter_).wrapping_sub(1);
        }
    }
}

/// Changes the ID of all FunctionLiterals in the given Expression by adding the
/// given delta.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstFunctionLiteralIdReindexer {
    pub stack_limit_: usize,
    pub stack_overflow_: bool,
    pub root_: *mut AstNode,
    pub depth_: i32,
    pub delta_: i32,
}

impl rt::Destroy for AstFunctionLiteralIdReindexer {
    #[inline(always)]
    unsafe fn destroy(this: *mut AstFunctionLiteralIdReindexer) { AstFunctionLiteralIdReindexer::dtor(this) }
}
