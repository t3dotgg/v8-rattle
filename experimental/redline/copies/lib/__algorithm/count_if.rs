// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/count_if.h

use crate::experimental::redline::copies::lib::__type_traits::invoke::__Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_4ed18;
use crate::experimental::redline::engine::fuzzer::Worker_TargetFeatures_Lambda;
use crate::lib::__functional::identity::__identity;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_const_u32_ptr, op_eq___wrap_iter_const_u32_ptr_ref};
use crate::src::copies::lib::__type_traits::invoke::__Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_7eecb;

#[inline]
pub unsafe fn __count_if_12cf(
    mut __first: __wrap_iter_const_u32_ptr,
    __last: __wrap_iter_const_u32_ptr,
    __pred: *mut Worker_TargetFeatures_Lambda,
    __proj: __identity,
) -> isize {
    let mut counter: isize = 0;
    while !op_eq___wrap_iter_const_u32_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_4ed18(
            __pred,
            *__Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_7eecb(__proj, __first.op_deref()),
        ) {
            counter = counter.wrapping_add(1);
        }
        __wrap_iter_const_u32_ptr::op_inc(&raw mut __first);
    }
    counter
}

#[inline]
pub unsafe fn count_if___wrap_iter_const_u32_ptr_Lambda(
    __first: __wrap_iter_const_u32_ptr,
    __last: __wrap_iter_const_u32_ptr,
    mut __pred: Worker_TargetFeatures_Lambda,
) -> isize {
    let proj = rt::room!(__identity);
    __count_if_12cf(__first, __last, &raw mut __pred, proj)
}
