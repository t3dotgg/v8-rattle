// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/parser/scope-test-helper.h

use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::ast::scopes::Scope;
use crate::src::ast::variables::Variable;
use crate::src::base::logging::{check_eq, check_implies, check_not_null, check_null, v8_fatal};
use crate::src::common::globals::{MaybeAssignedFlag, VariableMode};
use crate::src::parsing::preparse_data::PreparseDataBuilder;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeTestHelper {
    pub _empty: u8,
}

impl ScopeTestHelper {
    #[inline]
    pub unsafe fn must_allocate_in_context(var: Ptr<Variable>) -> bool { var.scope().must_allocate_in_context(var) }

    #[inline]
    pub unsafe fn compare_scopes(baseline: Ptr<Scope>, scope: Ptr<Scope>, precise_maybe_assigned: bool) {
        check_eq!(baseline.scope_type(), scope.scope_type(), c"baseline->scope_type() == scope->scope_type()");
        check_implies!(baseline.is_declaration_scope(), baseline.as_declaration_scope_mut().function_kind() == scope.as_declaration_scope_mut().function_kind(), c"baseline->is_declaration_scope() implies baseline->AsDeclarationScope()->function_kind() == scope->AsDeclarationScope()->function_kind()");
        if !PreparseDataBuilder::scope_needs_data(baseline) {
            return;
        }
        if scope.is_declaration_scope() && scope.as_declaration_scope_mut().is_skipped_function() {
            return;
        }
        if baseline.is_function_scope() {
            let function = baseline.as_declaration_scope_mut().function_var();
            if !function.is_null() {
                Self::compare_variables(
                    function,
                    scope.as_declaration_scope_mut().function_var(),
                    precise_maybe_assigned,
                );
            } else {
                check_null!(
                    scope.as_declaration_scope_mut().function_var(),
                    c"(scope->AsDeclarationScope()->function_var()) == nullptr"
                );
            }
        }
        let baseline_local = baseline.locals().begin_mut();
        let scope_local = scope.locals().begin_mut();
        while !{
            let a = baseline.locals().end_mut();
            baseline_local.eq(a)
        } {
            if matches!(scope_local.arrow().mode(), VariableMode::Var)
                || matches!(scope_local.arrow().mode(), VariableMode::Let)
                || matches!(scope_local.arrow().mode(), VariableMode::Const)
            {
                Self::compare_variables(*baseline_local.deref(), *scope_local.deref(), precise_maybe_assigned);
            }
            baseline_local.inc();
            scope_local.inc();
        }
        let mut baseline_inner = baseline.inner_scope();
        let mut scope_inner = scope.inner_scope();
        while !scope_inner.is_null() {
            Self::compare_scopes(baseline_inner, scope_inner, precise_maybe_assigned);
            scope_inner = scope_inner.sibling();
            baseline_inner = baseline_inner.sibling();
        }
    }

    #[inline]
    pub unsafe fn compare_variables(
        baseline_local: Ptr<Variable>,
        scope_local: Ptr<Variable>,
        precise_maybe_assigned: bool,
    ) {
        // Sanity check the variable name. If this fails, the variable order
        // is not deterministic.
        check_eq!(
            scope_local.raw_name().length(),
            baseline_local.raw_name().length(),
            c"scope_local->raw_name()->length() == baseline_local->raw_name()->length()"
        );
        for i in 0..scope_local.raw_name().length() {
            check_eq!(
                *scope_local.raw_name().raw_data().offset(i as isize),
                *baseline_local.raw_name().raw_data().offset(i as isize),
                c"scope_local->raw_name()->raw_data()[i] == baseline_local->raw_name()->raw_data()[i]"
            );
        }
        check_eq!(
            scope_local.location(),
            baseline_local.location(),
            c"scope_local->location() == baseline_local->location()"
        );
        if precise_maybe_assigned {
            check_eq!(
                scope_local.maybe_assigned(),
                baseline_local.maybe_assigned(),
                c"scope_local->maybe_assigned() == baseline_local->maybe_assigned()"
            );
        } else {
            const { assert!(MaybeAssignedFlag::MaybeAssigned as i32 > MaybeAssignedFlag::NotAssigned as i32) };
            let _cmp = scope_local.maybe_assigned() as u8 >= baseline_local.maybe_assigned() as u8;
            rt::check!(_cmp, v8_fatal, c"scope_local->maybe_assigned() >= baseline_local->maybe_assigned()");
        }
    }

    /// Finds a scope given a start point and directions to it (which inner scope
    /// to pick).
    #[inline]
    pub unsafe fn find_scope(mut scope: Ptr<Scope>, location: Ptr<vector<u32, allocator<u32>>>) -> Ptr<Scope> {
        for mut n in rt::values(location.begin().__i, location.end().__i) {
            scope = scope.inner_scope();
            check_not_null!(scope, c"(scope) != nullptr");
            while {
                let v = n;
                n = v.wrapping_sub(1);
                v
            } > 0
            {
                scope = scope.sibling();
                check_not_null!(scope, c"(scope) != nullptr");
            }
        }
        scope
    }

    #[inline]
    pub unsafe fn has_skipped_function_inside(scope: Ptr<Scope>) -> bool {
        if scope.is_function_scope() && scope.as_declaration_scope_mut().is_skipped_function() {
            return true;
        }
        let mut inner = scope.inner_scope();
        while !inner.is_null() {
            if Self::has_skipped_function_inside(inner) {
                return true;
            }
            inner = inner.sibling();
        }
        false
    }
}
