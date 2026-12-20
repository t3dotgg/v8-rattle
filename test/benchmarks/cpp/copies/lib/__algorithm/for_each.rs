// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/for_each.h

use crate::lib::__functional::identity::__identity;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_i32_ptr, __wrap_iter_isize_ptr, op_eq___wrap_iter_i32_ptr_ref,
};
use crate::src::copies::lib::__type_traits::invoke::__Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_ec429;
use crate::test_::benchmarks::cpp::copies::lib::__type_traits::invoke::{
    __invoke_Lambda_ref_i32_ref, __invoke_Lambda_ref_isize_ref, __invoke___identity_ref_isize_ref,
};
use crate::test_::common::copies::lib::__iterator::wrap_iter::op_eq;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::{
    AddNegatedPowers_i32_Lambda, AddNegatedPowers_isize_Lambda,
};

#[inline]
pub unsafe fn __for_each_ce43(
    mut __first: __wrap_iter_i32_ptr,
    __last: __wrap_iter_i32_ptr,
    __func: *mut AddNegatedPowers_i32_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_i32_ptr {
    while !op_eq___wrap_iter_i32_ptr_ref(__first, __last) {
        __invoke_Lambda_ref_i32_ref(
            __func,
            __Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_ec429(*__proj, __first.op_deref()),
        );
        __wrap_iter_i32_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __for_each_b3e5(
    mut __first: __wrap_iter_isize_ptr,
    __last: __wrap_iter_isize_ptr,
    __func: *mut AddNegatedPowers_isize_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_isize_ptr {
    while !op_eq(__first, __last) {
        __invoke_Lambda_ref_isize_ref(__func, __invoke___identity_ref_isize_ref(*__proj, __first.op_deref()));
        __wrap_iter_isize_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn for_each___wrap_iter_i32_ptr_Lambda(
    __first: __wrap_iter_i32_ptr,
    __last: __wrap_iter_i32_ptr,
    mut __f: AddNegatedPowers_i32_Lambda,
) -> AddNegatedPowers_i32_Lambda {
    let mut proj = rt::room!(__identity);
    __for_each_ce43(__first, __last, &raw mut __f, &raw mut proj);
    __f
}

#[inline]
pub unsafe fn for_each___wrap_iter_isize_ptr_Lambda(
    __first: __wrap_iter_isize_ptr,
    __last: __wrap_iter_isize_ptr,
    mut __f: AddNegatedPowers_isize_Lambda,
) -> AddNegatedPowers_isize_Lambda {
    let mut proj = rt::room!(__identity);
    __for_each_b3e5(__first, __last, &raw mut __f, &raw mut proj);
    __f
}
