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

use crate::include::v8_persistent_handle::Global_Context;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{
    __wrap_iter_const_i8_ptr, __wrap_iter_const_string_ptr, op_eq___wrap_iter_const_i8_ptr_ref,
};
use crate::lib::__memory::valid_range::__assume_valid_range_750e;
use crate::lib::__type_traits::invoke::__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2;
use crate::lib::string::string;
use crate::src::copies::lib::__iterator::wrap_iter::op_eq___wrap_iter_const_string_ptr_ref;
use crate::src::copies::lib::__memory::valid_range::{
    __Cr___assume_valid_range_string_ptr_ref_string_ptr_ref_string_ptr_ref_string_ptr_ref_56_406c9,
    __assume_valid_range_5d03,
};
use crate::src::copies::lib::__type_traits::invoke::__Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_08364;
use crate::test_::common::copies::lib::__algorithm::find::{
    __find_generic_2fd1_Lambda, __find_generic_const_string_ptr_6678_Lambda,
};
use crate::test_::common::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_TestProperty_ptr, op_eq___wrap_iter_TestProperty_ptr_ref,
};
use crate::test_::common::copies::lib::__memory::valid_range::{__assume_valid_range_29f7, __assume_valid_range_7e11};
use crate::test_::common::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_17a74,
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_53507, __invoke_Lambda_ref_Global_Context_ref,
    __invoke_Lambda_ref_i8_ref, __invoke___identity_ref_TestProperty_ref, __invoke___identity_ref_c13d, __invoke_c433,
};
use crate::third_party::googletest::src::googletest::src::gtest::{IsGlobPattern_Lambda, UnitTestFilter_MatchesName_Lambda};
use crate::third_party::googletest::src::googletest::src::gtest_internal::TestPropertyKeyIs;

#[inline]
pub unsafe fn __find_if_const_string_ptr_d895(
    mut __first: *const string,
    mut __last: *const string,
    __pred: *mut __find_generic_const_string_ptr_6678_Lambda,
    __proj: *mut __identity,
) -> *const string {
    __Cr___assume_valid_range_string_ptr_ref_string_ptr_ref_string_ptr_ref_string_ptr_ref_56_406c9(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_17a74(
            __pred,
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_08364(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_2a8d(
    mut __first: __wrap_iter_const_i8_ptr,
    mut __last: __wrap_iter_const_i8_ptr,
    __pred: *mut IsGlobPattern_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_i8_ptr {
    __assume_valid_range_750e(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_const_i8_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_i8_ref(
            __pred,
            *__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2(
                *__proj,
                __first.__Cr_op_deref_const_ec9da(),
            ),
        ) {
            break;
        }
        __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_2774(
    mut __first: __wrap_iter_const_string_ptr,
    mut __last: __wrap_iter_const_string_ptr,
    __pred: *mut UnitTestFilter_MatchesName_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_string_ptr {
    __assume_valid_range_5d03(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_const_string_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_53507(
            __pred,
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_08364(
                *__proj,
                __first.__Cr_op_deref_const_9c544(),
            ),
        ) {
            break;
        }
        __wrap_iter_const_string_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_fb33(
    mut __first: __wrap_iter_TestProperty_ptr,
    mut __last: __wrap_iter_TestProperty_ptr,
    __pred: *mut TestPropertyKeyIs,
    __proj: *mut __identity,
) -> __wrap_iter_TestProperty_ptr {
    __assume_valid_range_7e11(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_TestProperty_ptr_ref(__first, __last) {
        if __invoke_c433(__pred, __invoke___identity_ref_TestProperty_ref(*__proj, __first.op_deref())) {
            break;
        }
        __wrap_iter_TestProperty_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_0b99(
    mut __first: *mut Global_Context,
    mut __last: *mut Global_Context,
    __pred: *mut __find_generic_2fd1_Lambda,
    __proj: *mut __identity,
) -> *mut Global_Context {
    __assume_valid_range_29f7(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_Global_Context_ref(__pred, __invoke___identity_ref_c13d(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn find_if_ee65(
    __first: __wrap_iter_TestProperty_ptr,
    __last: __wrap_iter_TestProperty_ptr,
    __pred: *mut TestPropertyKeyIs,
) -> __wrap_iter_TestProperty_ptr {
    __find_if_fb33(__first, __last, __pred, &mut rt::zeroed!(__identity))
}
