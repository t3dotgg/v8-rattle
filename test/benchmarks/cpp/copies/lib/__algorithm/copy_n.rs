//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_n.h

use crate::test_::benchmarks::cpp::copies::lib::__algorithm::copy::__copy_e175;
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::in_out_result::__in_out_result___wrap_iter_Run_ptr_Run_ptr;
use crate::test_::benchmarks::cpp::copies::lib::__iterator::wrap_iter::__wrap_iter_Run_ptr;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;

#[inline]
pub unsafe fn __copy_n_3ccb(
    __first: __wrap_iter_Run_ptr,
    __n: isize,
    __result: *mut BenchmarkReporter_Run,
) -> __in_out_result___wrap_iter_Run_ptr_Run_ptr {
    if __n <= 0 {
        return __in_out_result___wrap_iter_Run_ptr_Run_ptr { __in_: __first, __out_: __result };
    }
    __copy_e175(__first, __first.op_add(__n), __result)
}
