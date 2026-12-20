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
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__type_traits::invoke::__invoke___identity_ref;
use crate::test_::benchmarks::cpp::copies::lib::__type_traits::invoke::__invoke_Lambda_ref_Run_ref;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;
use crate::third_party::google_benchmark_chrome::src::src::statistics::ComputeStats_Lambda;

#[inline]
pub unsafe fn __count_if_e824(
    mut __first: __wrap_iter<*const BenchmarkReporter_Run>,
    __last: __wrap_iter<*const BenchmarkReporter_Run>,
    __pred: *mut ComputeStats_Lambda,
    __proj: __identity,
) -> isize {
    let mut counter: isize = 0;
    while !__Cr_op_eq_T_T_1f82b::<BenchmarkReporter_Run>(__first, __last) {
        if __invoke_Lambda_ref_Run_ref(
            __pred,
            __invoke___identity_ref::<*const BenchmarkReporter_Run>(__proj, __first.op_deref()),
        ) {
            counter = counter.wrapping_add(1);
        }
        __wrap_iter::<*const BenchmarkReporter_Run>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    counter
}

#[inline]
pub unsafe fn count_if___wrap_iter_const_Run_ptr_Lambda(
    __first: __wrap_iter<*const BenchmarkReporter_Run>,
    __last: __wrap_iter<*const BenchmarkReporter_Run>,
    mut __pred: ComputeStats_Lambda,
) -> isize {
    let proj = rt::room!(__identity);
    __count_if_e824(__first, __last, &raw mut __pred, proj)
}
