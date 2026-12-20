// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/invoke.h

use crate::lib::algorithm::LessVoid;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporterRun;

#[inline]
pub unsafe fn __invoke_benchmark_reporter_run(
    __args: impl Fn(*const BenchmarkReporterRun) -> bool + Copy,
    __args_2: *const BenchmarkReporterRun,
) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_i8(__args: impl Fn(i8, i8) -> bool + Copy, __args_2: i8, __args_3: i8) -> bool {
    __args(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_void(__args: LessVoid, __args_2: f64, __args_3: f64) -> bool {
    __args.call_f64_f64(__args_2, __args_3)
}
