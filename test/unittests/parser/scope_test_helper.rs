// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/parser/scope-test-helper.h

use crate::lib::__vector::vector::vector_BigO;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::logging::{
    CmpGEImpl, V8_Fatal, base_CmpEQImpl_T_T_424_16181, base_CmpEQImpl_T_T_424_2e9a3, base_CmpEQImpl_T_T_424_3247d,
    base_CmpEQImpl_T_T_424_52daf,
};
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBase_Iterator_};
use crate::src::common::globals::{kMaybeAssigned, kNotAssigned, variable_mode};
use crate::src::parsing::preparse_data::PreparseDataBuilder;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeTestHelper {
    pub _empty: u8,
}

impl ScopeTestHelper {
    #[inline]
    pub unsafe fn MustAllocateInContext(var: *mut Variable) -> bool {
        Scope::MustAllocateInContext(Variable::scope(var), var)
    }

    #[inline]
    pub unsafe fn CompareScopes(baseline: *mut Scope, scope: *mut Scope, precise_maybe_assigned: bool) {
        let _cmp = base_CmpEQImpl_T_T_424_3247d(Scope::scope_type(baseline), Scope::scope_type(scope));
        rt::check!(_cmp, V8_Fatal, c"baseline->scope_type() == scope->scope_type()");
        rt::check!(!Scope::is_declaration_scope(baseline) || DeclarationScope::function_kind(Scope::AsDeclarationScope(baseline)) == DeclarationScope::function_kind(Scope::AsDeclarationScope(scope)), V8_Fatal, c"baseline->is_declaration_scope() implies baseline->AsDeclarationScope()->function_kind() == scope->AsDeclarationScope()->function_kind()");
        if !PreparseDataBuilder::ScopeNeedsData(baseline) {
            return;
        }
        if Scope::is_declaration_scope(scope) && DeclarationScope::is_skipped_function(Scope::AsDeclarationScope(scope))
        {
            return;
        }
        if Scope::is_function_scope(baseline) {
            let function = DeclarationScope::function_var(Scope::AsDeclarationScope(baseline));
            if !function.is_null() {
                Self::CompareVariables(
                    function,
                    DeclarationScope::function_var(Scope::AsDeclarationScope(scope)),
                    precise_maybe_assigned,
                );
            } else {
                rt::check!(
                    DeclarationScope::function_var(Scope::AsDeclarationScope(scope)).is_null(),
                    V8_Fatal,
                    c"(scope->AsDeclarationScope()->function_var()) == nullptr"
                );
            }
        }
        let mut baseline_local = <ThreadedListBase<Variable>>::base_begin_1acd5(Scope::locals(baseline));
        let mut scope_local = <ThreadedListBase<Variable>>::base_begin_1acd5(Scope::locals(scope));
        while !{
            let a_1 = <ThreadedListBase<Variable>>::end(Scope::locals(baseline));
            baseline_local.op_eq(a_1)
        } {
            if Variable::mode(<ThreadedListBase_Iterator_<Variable>>::op_arrow(&raw mut scope_local))
                == variable_mode::kVar
                || Variable::mode(<ThreadedListBase_Iterator_<Variable>>::op_arrow(&raw mut scope_local))
                    == variable_mode::kLet
                || Variable::mode(<ThreadedListBase_Iterator_<Variable>>::op_arrow(&raw mut scope_local))
                    == variable_mode::kConst
            {
                Self::CompareVariables(
                    *<ThreadedListBase_Iterator_<Variable>>::op_deref(&raw mut baseline_local),
                    *<ThreadedListBase_Iterator_<Variable>>::op_deref(&raw mut scope_local),
                    precise_maybe_assigned,
                );
            }
            <ThreadedListBase_Iterator_<Variable>>::base_op_inc_b3c1c(&raw mut baseline_local);
            <ThreadedListBase_Iterator_<Variable>>::base_op_inc_b3c1c(&raw mut scope_local);
        }
        let mut baseline_inner = Scope::inner_scope(baseline);
        let mut scope_inner = Scope::inner_scope(scope);
        while !scope_inner.is_null() {
            Self::CompareScopes(baseline_inner, scope_inner, precise_maybe_assigned);
            scope_inner = Scope::sibling(scope_inner);
            baseline_inner = Scope::sibling(baseline_inner);
        }
    }

    #[inline]
    pub unsafe fn CompareVariables(
        baseline_local: *mut Variable,
        scope_local: *mut Variable,
        precise_maybe_assigned: bool,
    ) {
        // Sanity check the variable name. If this fails, the variable order
        // is not deterministic.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            AstRawString::length(Variable::raw_name(scope_local)),
            AstRawString::length(Variable::raw_name(baseline_local)),
        );
        rt::check!(_cmp, V8_Fatal, c"scope_local->raw_name()->length() == baseline_local->raw_name()->length()");
        for i in 0..AstRawString::length(Variable::raw_name(scope_local)) {
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                *AstRawString::raw_data(Variable::raw_name(scope_local)).offset(i as isize),
                *AstRawString::raw_data(Variable::raw_name(baseline_local)).offset(i as isize),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"scope_local->raw_name()->raw_data()[i] == baseline_local->raw_name()->raw_data()[i]"
            );
        }
        let _cmp = base_CmpEQImpl_T_T_424_2e9a3(Variable::location(scope_local), Variable::location(baseline_local));
        rt::check!(_cmp, V8_Fatal, c"scope_local->location() == baseline_local->location()");
        if precise_maybe_assigned {
            let _cmp = base_CmpEQImpl_T_T_424_2e9a3(
                Variable::maybe_assigned(scope_local),
                Variable::maybe_assigned(baseline_local),
            );
            rt::check!(_cmp, V8_Fatal, c"scope_local->maybe_assigned() == baseline_local->maybe_assigned()");
        } else {
            const { assert!(kMaybeAssigned as i32 > kNotAssigned as i32) };
            let _cmp = CmpGEImpl(Variable::maybe_assigned(scope_local), Variable::maybe_assigned(baseline_local));
            rt::check!(_cmp, V8_Fatal, c"scope_local->maybe_assigned() >= baseline_local->maybe_assigned()");
        }
    }

    /// Finds a scope given a start point and directions to it (which inner scope
    /// to pick).
    #[inline]
    pub unsafe fn FindScope(mut scope: *mut Scope, location: *const vector_BigO) -> *mut Scope {
        for mut n in rt::values(vector_BigO::begin_const(location).__i_, vector_BigO::end_const(location).__i_) {
            scope = Scope::inner_scope(scope);
            rt::check!(!scope.is_null(), V8_Fatal, c"(scope) != nullptr");
            while {
                let v_1 = n;
                n = v_1.wrapping_sub(1);
                v_1
            } > 0
            {
                scope = Scope::sibling(scope);
                rt::check!(!scope.is_null(), V8_Fatal, c"(scope) != nullptr");
            }
        }
        scope
    }

    #[inline]
    pub unsafe fn HasSkippedFunctionInside(scope: *mut Scope) -> bool {
        if Scope::is_function_scope(scope) && DeclarationScope::is_skipped_function(Scope::AsDeclarationScope(scope)) {
            return true;
        }
        let mut inner = Scope::inner_scope(scope);
        while !inner.is_null() {
            if Self::HasSkippedFunctionInside(inner) {
                return true;
            }
            inner = Scope::sibling(inner);
        }
        false
    }
}
