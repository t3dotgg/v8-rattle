// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/find_if.h

use crate::experimental::redline::commands::selftest_command::RunD8FlagProfileChecks_Lambda_call_Lambda;
use crate::experimental::redline::commands::selftest_selection::{RunNodeKindChecks_Lambda_1144, UngeneratedKind};
use crate::experimental::redline::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_Member_ref_Lambda_ref_Member_ref_88_66957,
    __Cr___invoke_Lambda_ref_Member_ref_Lambda_ref_Member_ref_88_a9d76,
    __Cr___invoke_Lambda_ref_PrivateName_ref_Lambda_ref_PrivateName_ref_88_326c7,
    __Cr___invoke_Lambda_ref_PrivateName_ref_Lambda_ref_PrivateName_ref_88_7a9d0,
    __Cr___invoke_Lambda_ref_PrivateName_ref_Lambda_ref_PrivateName_ref_88_ae41b,
    __Cr___invoke_Lambda_ref_PrivateName_ref_Lambda_ref_PrivateName_ref_88_d8e53,
    __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_08ac6,
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_328fc,
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_652f3,
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_6951d,
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_6b1b8,
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_7c615,
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_c55db,
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_ca84b,
    __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_50969, __invoke_Lambda_ref_Binding_ptr_ref,
    __invoke_Lambda_ref_BuiltinFunction_ref, __invoke_Lambda_ref_KnownKey_ref, __invoke_Lambda_ref_ParamSpec_ref,
    __invoke_Lambda_ref_Statement_ptr_ref, __invoke_Lambda_ref_UngeneratedKind_ref, __invoke_Lambda_ref_Variable_ref,
    __invoke_Lambda_ref_i8_ptr_ref, __invoke_Lambda_ref_string_view_ref, __invoke_Lambda_ref_usize_ref,
};
use crate::experimental::redline::core_::builder::{AddPrivateNames_Lambda, KnownKey, PrivateName, Variable};
use crate::experimental::redline::core_::environment::BuiltinFunction;
use crate::experimental::redline::core_::environment_typed::Environment_AddTypedModel_Lambda_707;
use crate::experimental::redline::core_::selection::ParamSpec;
use crate::experimental::redline::corpus::corpus::RarityState_AddFavored_Lambda;
use crate::experimental::redline::engine::amplifier::FlagsStrategy_Read_Lambda;
use crate::experimental::redline::engine::d8_flags::{
    ContainsFlag_Lambda, SanitizeD8Flags_Lambda_477, SanitizeD8Flags_Lambda_582, SanitizeD8Flags_Lambda_586,
    SanitizeD8Flags_Lambda_call_Lambda_495, SanitizeD8Flags_Lambda_call_Lambda_500,
};
use crate::experimental::redline::engine::fuzzer::Fuzzer_KeepFocused_Lambda;
use crate::experimental::redline::fast::ast::Statement;
use crate::experimental::redline::fast::scope::{Binding, ScopeAnalysis_VisibleAt_Lambda};
use crate::experimental::redline::generators::api_generators::HideEnclosingFunctions_Lambda;
use crate::experimental::redline::generators::members::{
    ClassMemberPlan_Member, GenClassMember_Lambda_1120, GenClassMember_Lambda_1125, OwnPrivateField_Lambda,
    RecordClassKeys_Lambda, ScopedPrivateNames_ctor_Lambda, ThisStore_Lambda,
};
use crate::experimental::redline::minimizer::minimizer::RemoveEmptyStatements_Lambda;
use crate::lib::__algorithm::all_of::__all_of_4965_Lambda;
use crate::lib::__algorithm::find::{
    __find_generic_6c43_Lambda, __find_generic_a23b_Lambda, __find_generic_const_string_ptr_7c73_Lambda,
    __find_generic_string_view_ptr_1e0d_Lambda,
};
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::valid_range::{__Cr___assume_valid_range_T_T_56_04ffb, __Cr___assume_valid_range_T_T_56_eac0f};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::invoke::{__invoke_Lambda_ref_string_view_ref_88, __invoke___identity_ref};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;

#[inline]
pub unsafe fn __find_if_const_i8_ptr_ptr_4c83(
    mut __first: *const *const i8,
    mut __last: *const *const i8,
    __pred: *mut RunD8FlagProfileChecks_Lambda_call_Lambda,
    __proj: __identity,
) -> *const *const i8 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const *const i8>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_i8_ptr_ref(__pred, *__invoke___identity_ref::<*const *const i8>(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_4c55(
    mut __first: *const UngeneratedKind,
    mut __last: *const UngeneratedKind,
    __pred: *mut RunNodeKindChecks_Lambda_1144,
    __proj: *mut __identity,
) -> *const UngeneratedKind {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const UngeneratedKind>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_UngeneratedKind_ref(
            __pred,
            *__invoke___identity_ref::<*const UngeneratedKind>(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_string_ptr_9544(
    mut __first: *const basic_string<i8>,
    mut __last: *const basic_string<i8>,
    __pred: *mut __find_generic_const_string_ptr_7c73_Lambda,
    __proj: __identity,
) -> *const basic_string<i8> {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const basic_string<i8>>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_c55db(
            __pred,
            __invoke___identity_ref::<*const basic_string<i8>>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_c006(
    mut __first: *const basic_string_view<i8, char_traits_i8>,
    mut __last: *const basic_string_view<i8, char_traits_i8>,
    __pred: *mut __find_generic_6c43_Lambda,
    __proj: __identity,
) -> *const basic_string_view<i8, char_traits_i8> {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const basic_string_view<i8, char_traits_i8>>(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __invoke_Lambda_ref_string_view_ref(
            __pred,
            *__invoke___identity_ref::<*const basic_string_view<i8, char_traits_i8>>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_8350(
    mut __first: *const basic_string_view<i8, char_traits_i8>,
    mut __last: *const basic_string_view<i8, char_traits_i8>,
    __pred: *mut __find_generic_a23b_Lambda,
    __proj: __identity,
) -> *const basic_string_view<i8, char_traits_i8> {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const basic_string_view<i8, char_traits_i8>>(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __invoke_Lambda_ref_string_view_ref_88::<*const basic_string_view<i8, char_traits_i8>>(
            __pred,
            *__invoke___identity_ref::<*const basic_string_view<i8, char_traits_i8>>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_3720(
    mut __first: __wrap_iter<*const i8>,
    mut __last: __wrap_iter<*const i8>,
    __pred: *mut __all_of_4965_Lambda,
    __proj: __identity,
) -> __wrap_iter<*const i8> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*const i8>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
        if __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_08ac6(
            __pred,
            *__invoke___identity_ref::<*const i8>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_7dc8(
    mut __first: __wrap_iter<*const ClassMemberPlan_Member>,
    mut __last: __wrap_iter<*const ClassMemberPlan_Member>,
    __pred: *mut OwnPrivateField_Lambda,
    __proj: __identity,
) -> __wrap_iter<*const ClassMemberPlan_Member> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*const ClassMemberPlan_Member>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_1f82b::<ClassMemberPlan_Member>(__first, __last) {
        if __Cr___invoke_Lambda_ref_Member_ref_Lambda_ref_Member_ref_88_a9d76(
            __pred,
            __invoke___identity_ref::<*const ClassMemberPlan_Member>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*const ClassMemberPlan_Member>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_07b2(
    mut __first: __wrap_iter<*const ClassMemberPlan_Member>,
    mut __last: __wrap_iter<*const ClassMemberPlan_Member>,
    __pred: *mut ThisStore_Lambda,
    __proj: __identity,
) -> __wrap_iter<*const ClassMemberPlan_Member> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*const ClassMemberPlan_Member>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_1f82b::<ClassMemberPlan_Member>(__first, __last) {
        if __Cr___invoke_Lambda_ref_Member_ref_Lambda_ref_Member_ref_88_66957(
            __pred,
            __invoke___identity_ref::<*const ClassMemberPlan_Member>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*const ClassMemberPlan_Member>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_1dc0(
    mut __first: __wrap_iter<*const ParamSpec>,
    mut __last: __wrap_iter<*const ParamSpec>,
    __pred: *mut FlagsStrategy_Read_Lambda,
    __proj: __identity,
) -> __wrap_iter<*const ParamSpec> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*const ParamSpec>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_1f82b::<ParamSpec>(__first, __last) {
        if __invoke_Lambda_ref_ParamSpec_ref(
            __pred,
            __invoke___identity_ref::<*const ParamSpec>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*const ParamSpec>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_5309(
    mut __first: __wrap_iter<*const PrivateName>,
    mut __last: __wrap_iter<*const PrivateName>,
    __pred: *mut ScopedPrivateNames_ctor_Lambda,
    __proj: __identity,
) -> __wrap_iter<*const PrivateName> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*const PrivateName>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_1f82b::<PrivateName>(__first, __last) {
        if __Cr___invoke_Lambda_ref_PrivateName_ref_Lambda_ref_PrivateName_ref_88_7a9d0(
            __pred,
            __invoke___identity_ref::<*const PrivateName>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*const PrivateName>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_7d4d(
    mut __first: __wrap_iter<*const basic_string<i8>>,
    mut __last: __wrap_iter<*const basic_string<i8>>,
    __pred: *mut ContainsFlag_Lambda,
    __proj: __identity,
) -> __wrap_iter<*const basic_string<i8>> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*const basic_string<i8>>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_1f82b::<basic_string<i8>>(__first, __last) {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_7c615(
            __pred,
            __invoke___identity_ref::<*const basic_string<i8>>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*const basic_string<i8>>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_7dbd(
    mut __first: __wrap_iter<*mut BuiltinFunction>,
    mut __last: __wrap_iter<*mut BuiltinFunction>,
    __pred: *mut Environment_AddTypedModel_Lambda_707,
    __proj: __identity,
) -> __wrap_iter<*mut BuiltinFunction> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut BuiltinFunction>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<BuiltinFunction>(__first, __last) {
        if __invoke_Lambda_ref_BuiltinFunction_ref(
            __pred,
            __invoke___identity_ref::<*mut BuiltinFunction>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut BuiltinFunction>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_9351(
    mut __first: __wrap_iter<*mut KnownKey>,
    mut __last: __wrap_iter<*mut KnownKey>,
    __pred: *mut RecordClassKeys_Lambda,
    __proj: __identity,
) -> __wrap_iter<*mut KnownKey> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut KnownKey>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<KnownKey>(__first, __last) {
        if __invoke_Lambda_ref_KnownKey_ref(
            __pred,
            __invoke___identity_ref::<*mut KnownKey>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut KnownKey>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_97e7(
    mut __first: __wrap_iter<*mut PrivateName>,
    mut __last: __wrap_iter<*mut PrivateName>,
    __pred: *mut AddPrivateNames_Lambda,
    __proj: __identity,
) -> __wrap_iter<*mut PrivateName> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut PrivateName>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<PrivateName>(__first, __last) {
        if __Cr___invoke_Lambda_ref_PrivateName_ref_Lambda_ref_PrivateName_ref_88_d8e53(
            __pred,
            __invoke___identity_ref::<*mut PrivateName>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut PrivateName>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_8ba7(
    mut __first: __wrap_iter<*mut PrivateName>,
    mut __last: __wrap_iter<*mut PrivateName>,
    __pred: *mut GenClassMember_Lambda_1120,
    __proj: __identity,
) -> __wrap_iter<*mut PrivateName> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut PrivateName>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<PrivateName>(__first, __last) {
        if __Cr___invoke_Lambda_ref_PrivateName_ref_Lambda_ref_PrivateName_ref_88_326c7(
            __pred,
            __invoke___identity_ref::<*mut PrivateName>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut PrivateName>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_d15b(
    mut __first: __wrap_iter<*mut PrivateName>,
    mut __last: __wrap_iter<*mut PrivateName>,
    __pred: *mut GenClassMember_Lambda_1125,
    __proj: __identity,
) -> __wrap_iter<*mut PrivateName> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut PrivateName>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<PrivateName>(__first, __last) {
        if __Cr___invoke_Lambda_ref_PrivateName_ref_Lambda_ref_PrivateName_ref_88_ae41b(
            __pred,
            __invoke___identity_ref::<*mut PrivateName>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut PrivateName>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_3e27(
    mut __first: __wrap_iter<*mut Variable>,
    mut __last: __wrap_iter<*mut Variable>,
    __pred: *mut HideEnclosingFunctions_Lambda,
    __proj: __identity,
) -> __wrap_iter<*mut Variable> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut Variable>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<Variable>(__first, __last) {
        if __invoke_Lambda_ref_Variable_ref(
            __pred,
            __invoke___identity_ref::<*mut Variable>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut Variable>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_039d(
    mut __first: __wrap_iter<*mut *mut Binding>,
    mut __last: __wrap_iter<*mut *mut Binding>,
    __pred: *mut ScopeAnalysis_VisibleAt_Lambda,
    __proj: __identity,
) -> __wrap_iter<*mut *mut Binding> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut *mut Binding>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<*mut Binding>(__first, __last) {
        if __invoke_Lambda_ref_Binding_ptr_ref(
            __pred,
            *__invoke___identity_ref::<*mut *mut Binding>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut *mut Binding>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_8e3b(
    mut __first: __wrap_iter<*mut *mut Statement>,
    mut __last: __wrap_iter<*mut *mut Statement>,
    __pred: *mut RemoveEmptyStatements_Lambda,
    __proj: __identity,
) -> __wrap_iter<*mut *mut Statement> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut *mut Statement>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<*mut Statement>(__first, __last) {
        if __invoke_Lambda_ref_Statement_ptr_ref(
            __pred,
            *__invoke___identity_ref::<*mut *mut Statement>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut *mut Statement>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_90f2(
    mut __first: __wrap_iter<*mut basic_string<i8>>,
    mut __last: __wrap_iter<*mut basic_string<i8>>,
    __pred: *mut SanitizeD8Flags_Lambda_477,
    __proj: *mut __identity,
) -> __wrap_iter<*mut basic_string<i8>> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut basic_string<i8>>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<basic_string<i8>>(__first, __last) {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_6951d(
            __pred,
            __invoke___identity_ref::<*mut basic_string<i8>>(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut basic_string<i8>>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_3e0b(
    mut __first: __wrap_iter<*mut basic_string<i8>>,
    mut __last: __wrap_iter<*mut basic_string<i8>>,
    __pred: *mut SanitizeD8Flags_Lambda_call_Lambda_495,
    __proj: __identity,
) -> __wrap_iter<*mut basic_string<i8>> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut basic_string<i8>>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<basic_string<i8>>(__first, __last) {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_328fc(
            __pred,
            __invoke___identity_ref::<*mut basic_string<i8>>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut basic_string<i8>>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ccd6(
    mut __first: __wrap_iter<*mut basic_string<i8>>,
    mut __last: __wrap_iter<*mut basic_string<i8>>,
    __pred: *mut SanitizeD8Flags_Lambda_call_Lambda_500,
    __proj: *mut __identity,
) -> __wrap_iter<*mut basic_string<i8>> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut basic_string<i8>>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<basic_string<i8>>(__first, __last) {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_ca84b(
            __pred,
            __invoke___identity_ref::<*mut basic_string<i8>>(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut basic_string<i8>>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ed06(
    mut __first: __wrap_iter<*mut basic_string<i8>>,
    mut __last: __wrap_iter<*mut basic_string<i8>>,
    __pred: *mut SanitizeD8Flags_Lambda_582,
    __proj: *mut __identity,
) -> __wrap_iter<*mut basic_string<i8>> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut basic_string<i8>>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<basic_string<i8>>(__first, __last) {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_6b1b8(
            __pred,
            __invoke___identity_ref::<*mut basic_string<i8>>(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut basic_string<i8>>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_2e33(
    mut __first: __wrap_iter<*mut basic_string<i8>>,
    mut __last: __wrap_iter<*mut basic_string<i8>>,
    __pred: *mut SanitizeD8Flags_Lambda_586,
    __proj: *mut __identity,
) -> __wrap_iter<*mut basic_string<i8>> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut basic_string<i8>>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<basic_string<i8>>(__first, __last) {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_652f3(
            __pred,
            __invoke___identity_ref::<*mut basic_string<i8>>(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut basic_string<i8>>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_c717(
    mut __first: __wrap_iter<*mut u32>,
    mut __last: __wrap_iter<*mut u32>,
    __pred: *mut Fuzzer_KeepFocused_Lambda,
    __proj: __identity,
) -> __wrap_iter<*mut u32> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut u32>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<u32>(__first, __last) {
        if __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_50969(
            __pred,
            *__invoke___identity_ref::<*mut u32>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_64c4(
    mut __first: __wrap_iter<*mut usize>,
    mut __last: __wrap_iter<*mut usize>,
    __pred: *mut RarityState_AddFavored_Lambda,
    __proj: __identity,
) -> __wrap_iter<*mut usize> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut usize>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<usize>(__first, __last) {
        if __invoke_Lambda_ref_usize_ref(__pred, *__invoke___identity_ref::<*mut usize>(__proj, __first.op_deref())) {
            break;
        }
        __wrap_iter::<*mut usize>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_string_view_ptr_d956(
    mut __first: *mut basic_string_view<i8, char_traits_i8>,
    mut __last: *mut basic_string_view<i8, char_traits_i8>,
    __pred: *mut __find_generic_string_view_ptr_1e0d_Lambda,
    __proj: __identity,
) -> *mut basic_string_view<i8, char_traits_i8> {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut basic_string_view<i8, char_traits_i8>>(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __invoke_Lambda_ref_string_view_ref_88::<*mut basic_string_view<i8, char_traits_i8>>(
            __pred,
            *__invoke___identity_ref::<*mut basic_string_view<i8, char_traits_i8>>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn find_if_6722(
    __first: __wrap_iter<*mut BuiltinFunction>,
    __last: __wrap_iter<*mut BuiltinFunction>,
    __pred: *mut Environment_AddTypedModel_Lambda_707,
) -> __wrap_iter<*mut BuiltinFunction> {
    __find_if_7dbd(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_307e(
    __first: __wrap_iter<*mut PrivateName>,
    __last: __wrap_iter<*mut PrivateName>,
    mut __pred: AddPrivateNames_Lambda,
) -> __wrap_iter<*mut PrivateName> {
    __find_if_97e7(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_ec07(
    __first: __wrap_iter<*mut PrivateName>,
    __last: __wrap_iter<*mut PrivateName>,
    __pred: *mut GenClassMember_Lambda_1125,
) -> __wrap_iter<*mut PrivateName> {
    __find_if_d15b(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_13c1(
    __first: __wrap_iter<*mut Variable>,
    __last: __wrap_iter<*mut Variable>,
    __pred: *mut HideEnclosingFunctions_Lambda,
) -> __wrap_iter<*mut Variable> {
    __find_if_3e27(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_b44f(
    __first: __wrap_iter<*mut *mut Binding>,
    __last: __wrap_iter<*mut *mut Binding>,
    __pred: *mut ScopeAnalysis_VisibleAt_Lambda,
) -> __wrap_iter<*mut *mut Binding> {
    __find_if_039d(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_be8c(
    __first: __wrap_iter<*mut *mut Statement>,
    __last: __wrap_iter<*mut *mut Statement>,
    __pred: *mut RemoveEmptyStatements_Lambda,
) -> __wrap_iter<*mut *mut Statement> {
    __find_if_8e3b(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_bad4(
    __first: __wrap_iter<*mut basic_string<i8>>,
    __last: __wrap_iter<*mut basic_string<i8>>,
    __pred: *mut SanitizeD8Flags_Lambda_call_Lambda_495,
) -> __wrap_iter<*mut basic_string<i8>> {
    __find_if_3e0b(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_9435(
    __first: __wrap_iter<*mut basic_string<i8>>,
    __last: __wrap_iter<*mut basic_string<i8>>,
    __pred: *mut SanitizeD8Flags_Lambda_call_Lambda_500,
) -> __wrap_iter<*mut basic_string<i8>> {
    __find_if_ccd6(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if___wrap_iter_string_ptr_Lambda___wrap_iter_string_ptr___wrap_iter_string_ptr_L_a7fe5(
    __first: __wrap_iter<*mut basic_string<i8>>,
    __last: __wrap_iter<*mut basic_string<i8>>,
    mut __pred: SanitizeD8Flags_Lambda_582,
) -> __wrap_iter<*mut basic_string<i8>> {
    __find_if_ed06(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if___wrap_iter_string_ptr_Lambda___wrap_iter_string_ptr___wrap_iter_string_ptr_L_9f9e0(
    __first: __wrap_iter<*mut basic_string<i8>>,
    __last: __wrap_iter<*mut basic_string<i8>>,
    mut __pred: SanitizeD8Flags_Lambda_586,
) -> __wrap_iter<*mut basic_string<i8>> {
    __find_if_2e33(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if___wrap_iter_u32_ptr_Lambda_ref(
    __first: __wrap_iter<*mut u32>,
    __last: __wrap_iter<*mut u32>,
    __pred: *mut Fuzzer_KeepFocused_Lambda,
) -> __wrap_iter<*mut u32> {
    __find_if_c717(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if___wrap_iter_usize_ptr_Lambda(
    __first: __wrap_iter<*mut usize>,
    __last: __wrap_iter<*mut usize>,
    mut __pred: RarityState_AddFavored_Lambda,
) -> __wrap_iter<*mut usize> {
    __find_if_64c4(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}
