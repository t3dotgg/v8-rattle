// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/parser/scope-test-helper.h

use crate::lib::vector::VectorU32Allocator;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::logging::{check_eq, check_implies, check_not_null, check_null, cmp_eq_impl_2, v8_fatal};
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator};
use crate::src::common::globals::{MaybeAssignedFlag, VariableMode};
use crate::src::copies::base::logging::cmp_eq_impl_scope_type;
use crate::src::parsing::preparse_data::PreparseDataBuilder;
use crate::test_::unittests::copies::src::base::logging::{
    cmp_eq_impl_maybe_assigned_flag, cmp_eq_impl_variable_location, cmp_ge_impl_maybe_assigned_flag,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeTestHelper {
    pub _empty: u8,
}

impl ScopeTestHelper {
    #[inline]
    pub unsafe fn must_allocate_in_context(var: *mut Variable) -> bool {
        Scope::must_allocate_in_context(Variable::scope(var), var)
    }

    #[inline]
    pub unsafe fn compare_scopes(baseline: *mut Scope, scope: *mut Scope, precise_maybe_assigned: bool) {
        let _cmp = cmp_eq_impl_scope_type(Scope::scope_type(baseline), Scope::scope_type(scope));
        rt::check!(_cmp, v8_fatal, c"baseline->scope_type() == scope->scope_type()");
        check_implies!(Scope::is_declaration_scope(baseline), DeclarationScope::function_kind(Scope::as_declaration_scope(baseline)) == DeclarationScope::function_kind(Scope::as_declaration_scope(scope)), c"baseline->is_declaration_scope() implies baseline->AsDeclarationScope()->function_kind() == scope->AsDeclarationScope()->function_kind()");
        if !PreparseDataBuilder::scope_needs_data(baseline) {
            return;
        }
        if Scope::is_declaration_scope(scope)
            && DeclarationScope::is_skipped_function(Scope::as_declaration_scope(scope))
        {
            return;
        }
        if Scope::is_function_scope(baseline) {
            let function = DeclarationScope::function_var(Scope::as_declaration_scope(baseline));
            if !function.is_null() {
                Self::compare_variables(
                    function,
                    DeclarationScope::function_var(Scope::as_declaration_scope(scope)),
                    precise_maybe_assigned,
                );
            } else {
                check_null!(
                    DeclarationScope::function_var(Scope::as_declaration_scope(scope)),
                    c"(scope->AsDeclarationScope()->function_var()) == nullptr"
                );
            }
        }
        let mut baseline_local = <ThreadedListBase<Variable>>::begin(Scope::locals(baseline));
        let mut scope_local = <ThreadedListBase<Variable>>::begin(Scope::locals(scope));
        while !{
            let a = <ThreadedListBase<Variable>>::end(Scope::locals(baseline));
            baseline_local.eq(a)
        } {
            if matches!(
                Variable::mode(<ThreadedListBaseIterator<Variable>>::arrow(&raw mut scope_local)),
                VariableMode::Var
            ) || matches!(
                Variable::mode(<ThreadedListBaseIterator<Variable>>::arrow(&raw mut scope_local)),
                VariableMode::Let
            ) || matches!(
                Variable::mode(<ThreadedListBaseIterator<Variable>>::arrow(&raw mut scope_local)),
                VariableMode::Const
            ) {
                Self::compare_variables(
                    *<ThreadedListBaseIterator<Variable>>::deref(&raw mut baseline_local),
                    *<ThreadedListBaseIterator<Variable>>::deref(&raw mut scope_local),
                    precise_maybe_assigned,
                );
            }
            <ThreadedListBaseIterator<Variable>>::inc(&raw mut baseline_local);
            <ThreadedListBaseIterator<Variable>>::inc(&raw mut scope_local);
        }
        let mut baseline_inner = Scope::inner_scope(baseline);
        let mut scope_inner = Scope::inner_scope(scope);
        while !scope_inner.is_null() {
            Self::compare_scopes(baseline_inner, scope_inner, precise_maybe_assigned);
            scope_inner = Scope::sibling(scope_inner);
            baseline_inner = Scope::sibling(baseline_inner);
        }
    }

    #[inline]
    pub unsafe fn compare_variables(
        baseline_local: *mut Variable,
        scope_local: *mut Variable,
        precise_maybe_assigned: bool,
    ) {
        // Sanity check the variable name. If this fails, the variable order
        // is not deterministic.
        check_eq!(
            AstRawString::length(Variable::raw_name(scope_local)),
            AstRawString::length(Variable::raw_name(baseline_local)),
            c"scope_local->raw_name()->length() == baseline_local->raw_name()->length()"
        );
        for i in 0..AstRawString::length(Variable::raw_name(scope_local)) {
            let _cmp = cmp_eq_impl_2(
                *AstRawString::raw_data(Variable::raw_name(scope_local)).offset(i as isize),
                *AstRawString::raw_data(Variable::raw_name(baseline_local)).offset(i as isize),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"scope_local->raw_name()->raw_data()[i] == baseline_local->raw_name()->raw_data()[i]"
            );
        }
        let _cmp = cmp_eq_impl_variable_location(Variable::location(scope_local), Variable::location(baseline_local));
        rt::check!(_cmp, v8_fatal, c"scope_local->location() == baseline_local->location()");
        if precise_maybe_assigned {
            let _cmp = cmp_eq_impl_maybe_assigned_flag(
                Variable::maybe_assigned(scope_local),
                Variable::maybe_assigned(baseline_local),
            );
            rt::check!(_cmp, v8_fatal, c"scope_local->maybe_assigned() == baseline_local->maybe_assigned()");
        } else {
            const { assert!(MaybeAssignedFlag::MaybeAssigned as i32 > MaybeAssignedFlag::NotAssigned as i32) };
            let _cmp = cmp_ge_impl_maybe_assigned_flag(
                Variable::maybe_assigned(scope_local),
                Variable::maybe_assigned(baseline_local),
            );
            rt::check!(_cmp, v8_fatal, c"scope_local->maybe_assigned() >= baseline_local->maybe_assigned()");
        }
    }

    /// Finds a scope given a start point and directions to it (which inner scope
    /// to pick).
    #[inline]
    pub unsafe fn find_scope(mut scope: *mut Scope, location: *const VectorU32Allocator) -> *mut Scope {
        for mut n in
            rt::values(VectorU32Allocator::begin_const(location).__i, VectorU32Allocator::end_const(location).__i)
        {
            scope = Scope::inner_scope(scope);
            check_not_null!(scope, c"(scope) != nullptr");
            while {
                let v = n;
                n = v.wrapping_sub(1);
                v
            } > 0
            {
                scope = Scope::sibling(scope);
                check_not_null!(scope, c"(scope) != nullptr");
            }
        }
        scope
    }

    #[inline]
    pub unsafe fn has_skipped_function_inside(scope: *mut Scope) -> bool {
        if Scope::is_function_scope(scope) && DeclarationScope::is_skipped_function(Scope::as_declaration_scope(scope))
        {
            return true;
        }
        let mut inner = Scope::inner_scope(scope);
        while !inner.is_null() {
            if Self::has_skipped_function_inside(inner) {
                return true;
            }
            inner = Scope::sibling(inner);
        }
        false
    }
}
