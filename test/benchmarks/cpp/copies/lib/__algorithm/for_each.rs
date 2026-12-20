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
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__type_traits::invoke::__invoke___identity_ref;
use crate::test_::benchmarks::cpp::copies::lib::__type_traits::invoke::{
    __invoke_Lambda_ref_i32_ref, __invoke_Lambda_ref_isize_ref,
};
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::AddNegatedPowers_Lambda;

#[inline]
pub unsafe fn __for_each_ce43(
    mut __first: __wrap_iter<*mut i32>,
    __last: __wrap_iter<*mut i32>,
    __func: *mut AddNegatedPowers_Lambda<i32>,
    __proj: *mut __identity,
) -> __wrap_iter<*mut i32> {
    while !__Cr_op_eq_T_T_bc68b::<i32>(__first, __last) {
        __invoke_Lambda_ref_i32_ref(__func, __invoke___identity_ref::<*mut i32>(*__proj, __first.op_deref()));
        __wrap_iter::<*mut i32>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __for_each_b3e5(
    mut __first: __wrap_iter<*mut isize>,
    __last: __wrap_iter<*mut isize>,
    __func: *mut AddNegatedPowers_Lambda<isize>,
    __proj: *mut __identity,
) -> __wrap_iter<*mut isize> {
    while !__Cr_op_eq_T_T_bc68b::<isize>(__first, __last) {
        __invoke_Lambda_ref_isize_ref(__func, __invoke___identity_ref::<*mut isize>(*__proj, __first.op_deref()));
        __wrap_iter::<*mut isize>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn for_each___wrap_iter_i32_ptr_Lambda(
    __first: __wrap_iter<*mut i32>,
    __last: __wrap_iter<*mut i32>,
    mut __f: AddNegatedPowers_Lambda<i32>,
) -> AddNegatedPowers_Lambda<i32> {
    let mut proj = rt::room!(__identity);
    __for_each_ce43(__first, __last, &raw mut __f, &raw mut proj);
    __f
}

#[inline]
pub unsafe fn for_each___wrap_iter_isize_ptr_Lambda(
    __first: __wrap_iter<*mut isize>,
    __last: __wrap_iter<*mut isize>,
    mut __f: AddNegatedPowers_Lambda<isize>,
) -> AddNegatedPowers_Lambda<isize> {
    let mut proj = rt::room!(__identity);
    __for_each_b3e5(__first, __last, &raw mut __f, &raw mut proj);
    __f
}
