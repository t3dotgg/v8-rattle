//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy.h

use crate::lib::__algorithm::copy::__copy_impl;
use crate::lib::__algorithm::in_out_result::{__in_out_result, __in_out_result___wrap_iter_Run_ptr_Run_ptr};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::copy_move_common::__copy_move_unwrap_iters___copy_impl_ed9c;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;

impl __copy_impl {
    #[inline]
    pub unsafe fn call_Run_ptr_Run_ptr_Run_ptr_0(
        self,
        mut __first: *mut BenchmarkReporter_Run,
        __last: *mut BenchmarkReporter_Run,
        mut __result: *mut BenchmarkReporter_Run,
    ) -> __in_out_result<*mut BenchmarkReporter_Run, *mut BenchmarkReporter_Run> {
        while __first != __last {
            BenchmarkReporter_Run::benchmark_op_assign_Run_ref_a6317(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut BenchmarkReporter_Run, *mut BenchmarkReporter_Run> { __in_: __first, __out_: __result }
    }
}

#[inline]
pub unsafe fn __copy_e175(
    __first: __wrap_iter<*mut BenchmarkReporter_Run>,
    __last: __wrap_iter<*mut BenchmarkReporter_Run>,
    __result: *mut BenchmarkReporter_Run,
) -> __in_out_result___wrap_iter_Run_ptr_Run_ptr {
    __copy_move_unwrap_iters___copy_impl_ed9c(__first, __last, __result)
}
