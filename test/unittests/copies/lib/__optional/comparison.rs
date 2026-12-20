//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/comparison.h

use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::test_::unittests::objects::swiss_name_dictionary_infra::{FakeH1, FakeH2};

// [optional.relops] Relational operators

#[inline]
pub unsafe fn op_eq_usize_usize_0_optional_usize_ref(
    __x: *const __Cr_optional_15d95<usize>,
    __y: *const __Cr_optional_15d95<usize>,
) -> bool {
    if (*__x).__Cr_to_bool_const_b2e93() != (*__y).__Cr_to_bool_const_b2e93() {
        return false;
    }
    if !(*__x).__Cr_to_bool_const_b2e93() {
        return true;
    }
    *__Cr_optional_15d95::<usize>::__Cr_op_deref_const_d5249(__x)
        == *__Cr_optional_15d95::<usize>::__Cr_op_deref_const_d5249(__y)
}

#[inline]
pub unsafe fn op_eq_FakeH1_FakeH1_0(
    __x: *const __Cr_optional_15d95<FakeH1>,
    __y: *const __Cr_optional_15d95<FakeH1>,
) -> bool {
    if (*__x).__Cr_to_bool_const_b2e93() != (*__y).__Cr_to_bool_const_b2e93() {
        return false;
    }
    if !(*__x).__Cr_to_bool_const_b2e93() {
        return true;
    }
    (*__Cr_optional_15d95::<FakeH1>::__Cr_op_deref_const_d5249(__x))
        .op_eq(*__Cr_optional_15d95::<FakeH1>::__Cr_op_deref_const_d5249(__y))
}

#[inline]
pub unsafe fn op_eq_FakeH2_FakeH2_0(
    __x: *const __Cr_optional_15d95<FakeH2>,
    __y: *const __Cr_optional_15d95<FakeH2>,
) -> bool {
    if (*__x).__Cr_to_bool_const_b2e93() != (*__y).__Cr_to_bool_const_b2e93() {
        return false;
    }
    if !(*__x).__Cr_to_bool_const_b2e93() {
        return true;
    }
    (*__Cr_optional_15d95::<FakeH2>::__Cr_op_deref_const_d5249(__x))
        .op_eq(*__Cr_optional_15d95::<FakeH2>::__Cr_op_deref_const_d5249(__y))
}

// [optional.comp.with.t] Comparison with T

#[inline]
pub unsafe fn op_eq_usize_usize_0(__x: *const __Cr_optional_15d95<usize>, __v: *const usize) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_bef97() {
        return *__Cr_optional_15d95::<usize>::__Cr_op_deref_const_d5249(__x) == *__v;
    }
    false
}

#[inline]
pub unsafe fn op_eq_u32_usize_0(__v: *const u32, __x: *const __Cr_optional_15d95<usize>) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_bef97() {
        return *__v as usize == *__Cr_optional_15d95::<usize>::__Cr_op_deref_const_d5249(__x);
    }
    false
}
