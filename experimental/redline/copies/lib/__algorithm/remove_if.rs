//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/remove_if.h

use crate::experimental::redline::copies::lib::__algorithm::find_if::{
    find_if_13c1, find_if_6722, find_if_9435, find_if___wrap_iter_u32_ptr_Lambda_ref, find_if_b44f, find_if_bad4,
    find_if_be8c, find_if_ec07,
};
use crate::experimental::redline::core_::builder::{PrivateName, Variable};
use crate::experimental::redline::core_::environment::BuiltinFunction;
use crate::experimental::redline::core_::environment_typed::Environment_AddTypedModel_Lambda_707;
use crate::experimental::redline::engine::d8_flags::{
    SanitizeD8Flags_Lambda_call_Lambda_495, SanitizeD8Flags_Lambda_call_Lambda_500,
};
use crate::experimental::redline::engine::fuzzer::Fuzzer_KeepFocused_Lambda;
use crate::experimental::redline::fast::ast::Statement;
use crate::experimental::redline::fast::scope::{Binding, ScopeAnalysis_VisibleAt_Lambda};
use crate::experimental::redline::generators::api_generators::HideEnclosingFunctions_Lambda;
use crate::experimental::redline::generators::members::GenClassMember_Lambda_1125;
use crate::experimental::redline::minimizer::minimizer::RemoveEmptyStatements_Lambda;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::string::string;

#[inline]
pub unsafe fn remove_if_3d8e(
    mut __first: __wrap_iter<*mut BuiltinFunction>,
    __last: __wrap_iter<*mut BuiltinFunction>,
    mut __pred: Environment_AddTypedModel_Lambda_707,
) -> __wrap_iter<*mut BuiltinFunction> {
    __first = find_if_6722(__first, __last, &raw mut __pred);
    if !__Cr_op_eq_T_T_bc68b::<BuiltinFunction>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut BuiltinFunction>::__Cr_op_inc_0be8d(&raw mut i)
                as *const __wrap_iter<*mut BuiltinFunction>;
            __Cr_op_eq_T_T_bc68b::<BuiltinFunction>(*p_1, __last)
        } {
            if !Environment_AddTypedModel_Lambda_707::call(&raw const __pred, i.op_deref()) {
                *__first.op_deref() = *i.op_deref();
                __wrap_iter::<*mut BuiltinFunction>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_e55b(
    mut __first: __wrap_iter<*mut PrivateName>,
    __last: __wrap_iter<*mut PrivateName>,
    mut __pred: GenClassMember_Lambda_1125,
) -> __wrap_iter<*mut PrivateName> {
    __first = find_if_ec07(__first, __last, &raw mut __pred);
    if !__Cr_op_eq_T_T_bc68b::<PrivateName>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 =
                __wrap_iter::<*mut PrivateName>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut PrivateName>;
            __Cr_op_eq_T_T_bc68b::<PrivateName>(*p_1, __last)
        } {
            if !GenClassMember_Lambda_1125::call(&raw const __pred, i.op_deref()) {
                PrivateName::op_assign(__first.op_deref(), i.op_deref());
                __wrap_iter::<*mut PrivateName>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if___wrap_iter_Variable_ptr_Lambda(
    mut __first: __wrap_iter<*mut Variable>,
    __last: __wrap_iter<*mut Variable>,
    mut __pred: HideEnclosingFunctions_Lambda,
) -> __wrap_iter<*mut Variable> {
    __first = find_if_13c1(__first, __last, &raw mut __pred);
    if !__Cr_op_eq_T_T_bc68b::<Variable>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut Variable>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut Variable>;
            __Cr_op_eq_T_T_bc68b::<Variable>(*p_1, __last)
        } {
            if !HideEnclosingFunctions_Lambda::call(&raw const __pred, i.op_deref()) {
                Variable::op_assign(__first.op_deref(), i.op_deref());
                __wrap_iter::<*mut Variable>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_37d3(
    mut __first: __wrap_iter<*mut *mut Binding>,
    __last: __wrap_iter<*mut *mut Binding>,
    mut __pred: ScopeAnalysis_VisibleAt_Lambda,
) -> __wrap_iter<*mut *mut Binding> {
    __first = find_if_b44f(__first, __last, &raw mut __pred);
    if !__Cr_op_eq_T_T_bc68b::<*mut Binding>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut *mut Binding>::__Cr_op_inc_0be8d(&raw mut i)
                as *const __wrap_iter<*mut *mut Binding>;
            __Cr_op_eq_T_T_bc68b::<*mut Binding>(*p_1, __last)
        } {
            if !ScopeAnalysis_VisibleAt_Lambda::call(&raw const __pred, *i.op_deref()) {
                *__first.op_deref() = *i.op_deref();
                __wrap_iter::<*mut *mut Binding>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_24bf(
    mut __first: __wrap_iter<*mut *mut Statement>,
    __last: __wrap_iter<*mut *mut Statement>,
    mut __pred: RemoveEmptyStatements_Lambda,
) -> __wrap_iter<*mut *mut Statement> {
    __first = find_if_be8c(__first, __last, &raw mut __pred);
    if !__Cr_op_eq_T_T_bc68b::<*mut Statement>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut *mut Statement>::__Cr_op_inc_0be8d(&raw mut i)
                as *const __wrap_iter<*mut *mut Statement>;
            __Cr_op_eq_T_T_bc68b::<*mut Statement>(*p_1, __last)
        } {
            if !RemoveEmptyStatements_Lambda::call(&raw const __pred, *i.op_deref()) {
                *__first.op_deref() = *i.op_deref();
                __wrap_iter::<*mut *mut Statement>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn __Cr_remove_if___wrap_iter_string_ptr_Lambda___wrap_iter_string_ptr___wrap_iter_string_ptr_L_bfb2f(
    mut __first: __wrap_iter<*mut string>,
    __last: __wrap_iter<*mut string>,
    mut __pred: SanitizeD8Flags_Lambda_call_Lambda_495,
) -> __wrap_iter<*mut string> {
    __first = find_if_bad4(__first, __last, &raw mut __pred);
    if !__Cr_op_eq_T_T_bc68b::<string>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut string>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut string>;
            __Cr_op_eq_T_T_bc68b::<string>(*p_1, __last)
        } {
            if !SanitizeD8Flags_Lambda_call_Lambda_495::call(&raw const __pred, i.op_deref()) {
                string::__Cr_op_assign_string_ref_7549b(__first.op_deref(), i.op_deref());
                __wrap_iter::<*mut string>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn __Cr_remove_if___wrap_iter_string_ptr_Lambda___wrap_iter_string_ptr___wrap_iter_string_ptr_L_d5cbc(
    mut __first: __wrap_iter<*mut string>,
    __last: __wrap_iter<*mut string>,
    mut __pred: SanitizeD8Flags_Lambda_call_Lambda_500,
) -> __wrap_iter<*mut string> {
    __first = find_if_9435(__first, __last, &raw mut __pred);
    if !__Cr_op_eq_T_T_bc68b::<string>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut string>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut string>;
            __Cr_op_eq_T_T_bc68b::<string>(*p_1, __last)
        } {
            if !SanitizeD8Flags_Lambda_call_Lambda_500::call(&raw const __pred, i.op_deref()) {
                string::__Cr_op_assign_string_ref_7549b(__first.op_deref(), i.op_deref());
                __wrap_iter::<*mut string>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if___wrap_iter_u32_ptr_Lambda(
    mut __first: __wrap_iter<*mut u32>,
    __last: __wrap_iter<*mut u32>,
    mut __pred: Fuzzer_KeepFocused_Lambda,
) -> __wrap_iter<*mut u32> {
    __first = find_if___wrap_iter_u32_ptr_Lambda_ref(__first, __last, &raw mut __pred);
    if !__Cr_op_eq_T_T_bc68b::<u32>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut u32>;
            __Cr_op_eq_T_T_bc68b::<u32>(*p_1, __last)
        } {
            if !Fuzzer_KeepFocused_Lambda::call(&raw const __pred, *i.op_deref()) {
                *__first.op_deref() = *i.op_deref();
                __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}
