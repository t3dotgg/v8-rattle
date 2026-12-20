// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/any_of.h

use crate::experimental::redline::commands::selftest_command::RunD8FlagProfileChecks_Lambda_call_Lambda;
use crate::experimental::redline::commands::selftest_selection::{RunNodeKindChecks_Lambda_1144, UngeneratedKind};
use crate::experimental::redline::copies::lib::__algorithm::all_of::__all_of_4965_Lambda;
use crate::experimental::redline::copies::lib::__algorithm::find_if::{
    __find_if_07b2, __find_if_1dc0, __find_if_3720, __find_if_4c55, __find_if_5309, __find_if_7d4d, __find_if_7dc8,
    __find_if_8ba7, __find_if_90f2, __find_if_9351, __find_if_const_i8_ptr_ptr_4c83, __find_if_d34f, __find_if_e859,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_KnownKey_ptr, __wrap_iter_PrivateName_ptr, __wrap_iter_const_Member_ptr,
    __wrap_iter_const_ParamSpec_ptr, __wrap_iter_const_PrivateName_ptr, op_eq___wrap_iter_KnownKey_ptr_ref,
    op_eq___wrap_iter_PrivateName_ptr_ref, op_eq___wrap_iter_const_Member_ptr_ref,
    op_eq___wrap_iter_const_ParamSpec_ptr_ref, op_eq___wrap_iter_const_PrivateName_ptr_ref,
};
use crate::experimental::redline::engine::amplifier::FlagsStrategy_Read_Lambda;
use crate::experimental::redline::engine::d8_flags::{ContainsFlag_Lambda, SanitizeD8Flags_Lambda_477};
use crate::experimental::redline::generators::members::{
    FreePrivateName_4_Lambda, FreePrivateName_6_Lambda, GenClassMember_Lambda_1120, OwnPrivateField_Lambda,
    RecordClassKeys_Lambda, ScopedPrivateNames_ctor_Lambda, ThisStore_Lambda,
};
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{
    __wrap_iter_const_i8_ptr, __wrap_iter_const_string_ptr, __wrap_iter_string_ptr, op_eq___wrap_iter_const_i8_ptr_ref,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    op_eq___wrap_iter_const_string_ptr_ref, op_eq___wrap_iter_string_ptr_ref,
};

#[inline]
pub unsafe fn __any_of_const_i8_ptr_ptr_54a3(
    __first: *const *const i8,
    __last: *const *const i8,
    __pred: *mut RunD8FlagProfileChecks_Lambda_call_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_i8_ptr_ptr_4c83(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_b566(
    __first: *const UngeneratedKind,
    __last: *const UngeneratedKind,
    __pred: *mut RunNodeKindChecks_Lambda_1144,
    __proj: *mut __identity,
) -> bool {
    __find_if_4c55(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_fa85(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
    __pred: *mut __all_of_4965_Lambda,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_const_i8_ptr_ref(__find_if_3720(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_c292(
    __first: __wrap_iter_const_Member_ptr,
    __last: __wrap_iter_const_Member_ptr,
    __pred: *mut OwnPrivateField_Lambda,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_const_Member_ptr_ref(__find_if_7dc8(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_4274(
    __first: __wrap_iter_const_Member_ptr,
    __last: __wrap_iter_const_Member_ptr,
    __pred: *mut ThisStore_Lambda,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_const_Member_ptr_ref(__find_if_07b2(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_b625(
    __first: __wrap_iter_const_ParamSpec_ptr,
    __last: __wrap_iter_const_ParamSpec_ptr,
    __pred: *mut FlagsStrategy_Read_Lambda,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_const_ParamSpec_ptr_ref(__find_if_1dc0(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_1dce(
    __first: __wrap_iter_const_PrivateName_ptr,
    __last: __wrap_iter_const_PrivateName_ptr,
    __pred: *mut FreePrivateName_6_Lambda,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_const_PrivateName_ptr_ref(__find_if_e859(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_ddcf(
    __first: __wrap_iter_const_PrivateName_ptr,
    __last: __wrap_iter_const_PrivateName_ptr,
    __pred: *mut FreePrivateName_4_Lambda,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_const_PrivateName_ptr_ref(__find_if_d34f(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_4052(
    __first: __wrap_iter_const_PrivateName_ptr,
    __last: __wrap_iter_const_PrivateName_ptr,
    __pred: *mut ScopedPrivateNames_ctor_Lambda,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_const_PrivateName_ptr_ref(__find_if_5309(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_47a3(
    __first: __wrap_iter_const_string_ptr,
    __last: __wrap_iter_const_string_ptr,
    __pred: *mut ContainsFlag_Lambda,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_const_string_ptr_ref(__find_if_7d4d(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_54e7(
    __first: __wrap_iter_KnownKey_ptr,
    __last: __wrap_iter_KnownKey_ptr,
    __pred: *mut RecordClassKeys_Lambda,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_KnownKey_ptr_ref(__find_if_9351(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_ba8d(
    __first: __wrap_iter_PrivateName_ptr,
    __last: __wrap_iter_PrivateName_ptr,
    __pred: *mut GenClassMember_Lambda_1120,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_PrivateName_ptr_ref(__find_if_8ba7(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_399c(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __pred: *mut SanitizeD8Flags_Lambda_477,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_string_ptr_ref(__find_if_90f2(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn any_of_const_i8_ptr_ptr_Lambda(
    __first: *const *const i8,
    __last: *const *const i8,
    mut __pred: RunD8FlagProfileChecks_Lambda_call_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_const_i8_ptr_ptr_54a3(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn any_of_const_UngeneratedKind_ptr_Lambda(
    __first: *const UngeneratedKind,
    __last: *const UngeneratedKind,
    mut __pred: RunNodeKindChecks_Lambda_1144,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_b566(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn any_of_adce(
    __first: __wrap_iter_const_Member_ptr,
    __last: __wrap_iter_const_Member_ptr,
    mut __pred: OwnPrivateField_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_c292(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn any_of_33c8(
    __first: __wrap_iter_const_Member_ptr,
    __last: __wrap_iter_const_Member_ptr,
    mut __pred: ThisStore_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_4274(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn any_of_ce63(
    __first: __wrap_iter_const_string_ptr,
    __last: __wrap_iter_const_string_ptr,
    mut __pred: ContainsFlag_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_47a3(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn any_of_166b(
    __first: __wrap_iter_PrivateName_ptr,
    __last: __wrap_iter_PrivateName_ptr,
    mut __pred: GenClassMember_Lambda_1120,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_ba8d(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn any_of___wrap_iter_string_ptr_Lambda(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    mut __pred: SanitizeD8Flags_Lambda_477,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_399c(__first, __last, &raw mut __pred, &raw mut proj)
}
