//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/exchange.h

use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;

#[inline(always)]
pub unsafe fn __exchange_Run_ptr_mutrtcvoid(
    __obj: *mut *mut BenchmarkReporter_Run,
    __new_value: *mut *mut rt::c_void,
) -> *mut BenchmarkReporter_Run {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<BenchmarkReporter_Run>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_isize_ptr_mutrtcvoid(__obj: *mut *mut isize, __new_value: *mut *mut rt::c_void) -> *mut isize {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<isize>();
    old_value
}
