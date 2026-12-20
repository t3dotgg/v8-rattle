// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/identity.h

use crate::lib::__functional::identity::__identity;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;

impl __identity {
    #[inline]
    pub unsafe fn call_Run_ref(self, __t: *const BenchmarkReporter_Run) -> *const BenchmarkReporter_Run { __t }

    #[inline]
    pub unsafe fn call_isize_ref(self, __t: *mut isize) -> *mut isize { __t }
}
