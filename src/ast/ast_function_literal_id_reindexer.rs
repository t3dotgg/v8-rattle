// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/ast-function-literal-id-reindexer.cc, src/ast/ast-function-literal-id-reindexer.h

use crate::include::v8_maybe::NewWithZone;
use crate::src::ast::ast::{AstNode, Call, ClassLiteral, ClassLiteralPropertyKind, Expression, FunctionLiteral};
use crate::src::ast::ast_traversal_visitor::AstTraversalVisitor;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowReindexScope {
    pub counter: Ptr<i32>,
}

impl AllowReindexScope {
    #[inline]
    pub unsafe fn new(counter: Ptr<i32>) -> Self {
        let this = Self { counter };
        if !this.counter.is_null() {
            *this.counter.m() = (*this.counter).wrapping_add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.counter.is_null() {
            *self.counter.m() = (*self.counter).wrapping_sub(1);
        }
    }
}

impl rt::Destroy for AllowReindexScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllowReindexScope) { AllowReindexScope::destroy(&*this) }
}

rt::forward!(AllowReindexScope as NewWithZone<Ptr<i32>, false, (), (), (), false>: new(counter: Ptr<i32>) -> Self = Self::new);

/// Changes the ID of all FunctionLiterals in the given Expression by adding the
/// given delta.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstFunctionLiteralIdReindexer {
    pub stack_limit: usize,
    pub stack_overflow: bool,
    pub root: Ptr<AstNode>,
    pub depth: i32,
    pub delta: i32,
}

impl rt::Destroy for AstFunctionLiteralIdReindexer {
    #[inline(always)]
    unsafe fn destroy(this: *mut AstFunctionLiteralIdReindexer) { AstFunctionLiteralIdReindexer::destroy(&*this) }
}

rt::derives!(AstFunctionLiteralIdReindexer as AstTraversalVisitor<AstFunctionLiteralIdReindexer>);

impl AstFunctionLiteralIdReindexer {
    pub unsafe fn construct(&self, stack_limit: usize, delta: i32) {
        *self.p().cast::<AstTraversalVisitor<Self>>().m() = AstTraversalVisitor::new(stack_limit, Ptr::null());
        self.m().delta = delta;
    }

    pub unsafe fn destroy(&self) { AstTraversalVisitor::<Self>::destroy(self); }

    pub unsafe fn reindex(&self, pattern: Ptr<Expression>, scope: Ptr<AllowReindexScope>) {
        self.visit(pattern.cast());
        if !self.check_stack_overflow() {}
    }

    /// AstTraversalVisitor implementation.
    pub unsafe fn visit_function_literal(&self, lit: Ptr<FunctionLiteral>) {
        // Make sure we're not already in the visited set.
        // DCHECK(visited.insert(lit).second);
        AstTraversalVisitor::<Self>::visit_function_literal(self, lit);
        lit.set_function_literal_id(lit.function_literal_id().wrapping_add(self.delta));
    }

    pub unsafe fn visit_call(&self, expr: Ptr<Call>) {
        AstTraversalVisitor::<Self>::visit_call(self, expr);
        if expr.is_possibly_eval() {
            expr.adjust_eval_scope_info_index(self.delta);
        }
    }

    pub unsafe fn visit_class_literal(&self, expr: Ptr<ClassLiteral>) {
        // Manually visit the class literal so that we can change the property walk.
        // This should be kept in-sync with AstTraversalVisitor::visit_class_literal.

        if !expr.extends().is_null() {
            self.visit(expr.extends().cast());
        }
        self.visit(expr.constructor().cast());
        if !expr.static_initializer().is_null() {
            self.visit(expr.static_initializer().cast());
        }
        if !expr.instance_members_initializer_function().is_null() {
            self.visit(expr.instance_members_initializer_function().cast());
        }
        let private_members = expr.private_members();
        let mut i: i32 = 0;
        while i < private_members.length() {
            let prop = *private_members.at(i);
            // Private fields and auto-accessors have their key and value present in
            // instance_members_initializer_function, so they will
            // already have been visited.
            if !(matches!(prop.kind(), ClassLiteralPropertyKind::FIELD)
                || matches!(prop.kind(), ClassLiteralPropertyKind::AUTO_ACCESSOR))
            {
                self.visit(prop.value().cast());
            }
            i += 1;
        }
        let props = expr.public_members();
        let mut i: i32 = 0;
        while i < props.length() {
            let prop = *props.at(i);
            // Public fields and auto-accessors with computed names have their key and
            // value present in instance_members_initializer_function, so they will
            // already have been visited.
            // The value of auto-accessors is always present in
            // instance_members_initializer_function.
            if (prop.is_computed_name() && matches!(prop.kind(), ClassLiteralPropertyKind::FIELD))
                || matches!(prop.kind(), ClassLiteralPropertyKind::AUTO_ACCESSOR)
            {
                if !prop.key().is_literal() {}
            } else {
                if !prop.key().is_literal() {
                    self.visit(prop.key().cast());
                }
                self.visit(prop.value().cast());
            }
            i += 1;
        }
    }
}
