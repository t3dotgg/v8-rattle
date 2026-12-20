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
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__type_traits::invoke::__invoke___identity_ref;

#[inline]
pub unsafe fn __count_if_12cf(
    mut __first: __wrap_iter<*const u32>,
    __last: __wrap_iter<*const u32>,
    __pred: *mut Worker_TargetFeatures_Lambda,
    __proj: __identity,
) -> isize {
    let mut counter: isize = 0;
    while !__Cr_op_eq_T_T_1f82b::<u32>(__first, __last) {
        if __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_4ed18(
            __pred,
            *__invoke___identity_ref::<*const u32>(__proj, __first.op_deref()),
        ) {
            counter = counter.wrapping_add(1);
        }
        __wrap_iter::<*const u32>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    counter
}

#[inline]
pub unsafe fn count_if___wrap_iter_const_u32_ptr_Lambda(
    __first: __wrap_iter<*const u32>,
    __last: __wrap_iter<*const u32>,
    mut __pred: Worker_TargetFeatures_Lambda,
) -> isize {
    let proj = rt::room!(__identity);
    __count_if_12cf(__first, __last, &raw mut __pred, proj)
}
