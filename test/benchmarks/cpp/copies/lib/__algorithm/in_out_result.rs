// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/in_out_result.h

use crate::test_::benchmarks::cpp::copies::lib::__iterator::wrap_iter::__wrap_iter_Run_ptr;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::BigO;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Run_ptr_Run_ptr {
    pub __in_: *mut BenchmarkReporter_Run,
    pub __out_: *mut BenchmarkReporter_Run,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_BigO_ptr_BigO_ptr {
    pub __in_: *const BigO,
    pub __out_: *mut BigO,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_isize_ptr_isize_ptr {
    pub __in_: *const isize,
    pub __out_: *mut isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result___wrap_iter_Run_ptr_Run_ptr {
    pub __in_: __wrap_iter_Run_ptr,
    pub __out_: *mut BenchmarkReporter_Run,
}
