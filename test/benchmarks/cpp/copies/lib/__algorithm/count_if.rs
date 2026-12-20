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

use crate::lib::__functional::identity::__identity;
use crate::test_::benchmarks::cpp::copies::lib::__iterator::wrap_iter::{__wrap_iter_const_Run_ptr, op_eq};
use crate::test_::benchmarks::cpp::copies::lib::__type_traits::invoke::{
    __invoke_Lambda_ref_Run_ref, __invoke___identity_ref_Run_ref,
};
use crate::third_party::google_benchmark_chrome::src::src::statistics::ComputeStats_Lambda;

#[inline]
pub unsafe fn __count_if_e824(
    mut __first: __wrap_iter_const_Run_ptr,
    __last: __wrap_iter_const_Run_ptr,
    __pred: *mut ComputeStats_Lambda,
    __proj: __identity,
) -> isize {
    let mut counter: isize = 0;
    while !op_eq(__first, __last) {
        if __invoke_Lambda_ref_Run_ref(__pred, __invoke___identity_ref_Run_ref(__proj, __first.op_deref())) {
            counter = counter.wrapping_add(1);
        }
        __wrap_iter_const_Run_ptr::op_inc(&raw mut __first);
    }
    counter
}

#[inline]
pub unsafe fn count_if___wrap_iter_const_Run_ptr_Lambda(
    __first: __wrap_iter_const_Run_ptr,
    __last: __wrap_iter_const_Run_ptr,
    mut __pred: ComputeStats_Lambda,
) -> isize {
    let proj = rt::room!(__identity);
    __count_if_e824(__first, __last, &raw mut __pred, proj)
}
