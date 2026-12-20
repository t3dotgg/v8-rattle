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

use crate::lib::__algorithm::find::__find_generic_const_string_ptr_6678_Lambda;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::valid_range::{__Cr___assume_valid_range_T_T_56_04ffb, __Cr___assume_valid_range_T_T_56_eac0f};
use crate::lib::__type_traits::invoke::__invoke___identity_ref;
use crate::lib::string::basic_string;
use crate::test_::common::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_17a74,
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_53507, __invoke_Lambda_ref_i8_ref, __invoke_c433,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestProperty;
use crate::third_party::googletest::src::googletest::src::gtest::{IsGlobPattern_Lambda, UnitTestFilter_MatchesName_Lambda};
use crate::third_party::googletest::src::googletest::src::gtest_internal::TestPropertyKeyIs;

#[inline]
pub unsafe fn __find_if_const_string_ptr_d895(
    mut __first: *const basic_string<i8>,
    mut __last: *const basic_string<i8>,
    __pred: *mut __find_generic_const_string_ptr_6678_Lambda,
    __proj: __identity,
) -> *const basic_string<i8> {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const basic_string<i8>>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_17a74(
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
pub unsafe fn __find_if_2a8d(
    mut __first: __wrap_iter<*const i8>,
    mut __last: __wrap_iter<*const i8>,
    __pred: *mut IsGlobPattern_Lambda,
    __proj: __identity,
) -> __wrap_iter<*const i8> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*const i8>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
        if __invoke_Lambda_ref_i8_ref(__pred, *__invoke___identity_ref::<*const i8>(__proj, __first.op_deref())) {
            break;
        }
        __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_2774(
    mut __first: __wrap_iter<*const basic_string<i8>>,
    mut __last: __wrap_iter<*const basic_string<i8>>,
    __pred: *mut UnitTestFilter_MatchesName_Lambda,
    __proj: __identity,
) -> __wrap_iter<*const basic_string<i8>> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*const basic_string<i8>>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_1f82b::<basic_string<i8>>(__first, __last) {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_53507(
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
pub unsafe fn __find_if_fb33(
    mut __first: __wrap_iter<*mut TestProperty>,
    mut __last: __wrap_iter<*mut TestProperty>,
    __pred: *mut TestPropertyKeyIs,
    __proj: __identity,
) -> __wrap_iter<*mut TestProperty> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut TestProperty>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<TestProperty>(__first, __last) {
        if __invoke_c433(__pred, __invoke___identity_ref::<*mut TestProperty>(__proj, __first.op_deref())) {
            break;
        }
        __wrap_iter::<*mut TestProperty>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn find_if_ee65(
    __first: __wrap_iter<*mut TestProperty>,
    __last: __wrap_iter<*mut TestProperty>,
    __pred: *mut TestPropertyKeyIs,
) -> __wrap_iter<*mut TestProperty> {
    __find_if_fb33(__first, __last, __pred, rt::zeroed!(__identity))
}
