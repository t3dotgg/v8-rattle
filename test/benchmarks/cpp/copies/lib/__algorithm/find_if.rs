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

use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::valid_range::__Cr___assume_valid_range_T_T_56_eac0f;
use crate::lib::__type_traits::invoke::__invoke___identity_ref;
use crate::test_::benchmarks::cpp::copies::lib::__type_traits::invoke::__invoke_Lambda_ref_Run_ref;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;
use crate::third_party::google_benchmark_chrome::src::src::statistics::ComputeStats_Lambda;

#[inline]
pub unsafe fn __find_if_d1c6(
    mut __first: __wrap_iter<*const BenchmarkReporter_Run>,
    mut __last: __wrap_iter<*const BenchmarkReporter_Run>,
    __pred: *mut ComputeStats_Lambda,
    __proj: __identity,
) -> __wrap_iter<*const BenchmarkReporter_Run> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*const BenchmarkReporter_Run>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_1f82b::<BenchmarkReporter_Run>(__first, __last) {
        if __invoke_Lambda_ref_Run_ref(
            __pred,
            __invoke___identity_ref::<*const BenchmarkReporter_Run>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*const BenchmarkReporter_Run>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn find_if___wrap_iter_const_Run_ptr_Lambda(
    __first: __wrap_iter<*const BenchmarkReporter_Run>,
    __last: __wrap_iter<*const BenchmarkReporter_Run>,
    mut __pred: ComputeStats_Lambda,
) -> __wrap_iter<*const BenchmarkReporter_Run> {
    __find_if_d1c6(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}
