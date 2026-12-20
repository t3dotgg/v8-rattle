//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/swap.h

use crate::lib::__functional::function::__policy_storage;
use crate::src::copies::lib::__vector::vector::vector_isize;
use crate::test_::benchmarks::cpp::copies::lib::__memory::unique_ptr::unique_ptr_Benchmark;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::Statistics;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CPUInfo_CacheInfo;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;

#[inline]
pub unsafe fn swap_Run_ptr(__x: *mut *mut BenchmarkReporter_Run, __y: *mut *mut BenchmarkReporter_Run) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CacheInfo_ptr(__x: *mut *mut CPUInfo_CacheInfo, __y: *mut *mut CPUInfo_CacheInfo) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BenchmarkInstance_ptr(__x: *mut *mut BenchmarkInstance, __y: *mut *mut BenchmarkInstance) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BenchmarkRunner_ptr(__x: *mut *mut BenchmarkRunner, __y: *mut *mut BenchmarkRunner) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Statistics_ptr(__x: *mut *mut Statistics, __y: *mut *mut Statistics) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_Benchmark_ptr(__x: *mut *mut unique_ptr_Benchmark, __y: *mut *mut unique_ptr_Benchmark) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_vector_isize_ptr(__x: *mut *mut vector_isize, __y: *mut *mut vector_isize) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_fn(
    __x: *mut Option<unsafe fn(*const __policy_storage, *const State)>,
    __y: *mut Option<unsafe fn(*const __policy_storage, *const State)>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}
