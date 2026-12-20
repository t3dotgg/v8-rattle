//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/iterator_operations.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::wrap_iter::__wrap_iter_usize_ptr;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_f64_ptr, __wrap_iter_i32_ptr, __wrap_iter_isize_ptr};
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::iter_swap::{iter_swap_12e4, iter_swap_3be1, iter_swap_5173};
use crate::test_::common::copies::lib::__algorithm::iter_swap::iter_swap_a4da;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;

impl _IterOps__ClassicAlgPolicy {
    // iter_move
    #[inline]
    pub unsafe fn __iter_move_Run_ptr_ref_0(__i: *mut BenchmarkReporter_Run) -> *mut BenchmarkReporter_Run { __i }

    // iter_swap
    #[inline]
    pub unsafe fn iter_swap_fc2a(__a: __wrap_iter_f64_ptr, __b: __wrap_iter_f64_ptr) { iter_swap_3be1(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_9b47(__a: __wrap_iter_i32_ptr, __b: __wrap_iter_i32_ptr) { iter_swap_a4da(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_8257(__a: __wrap_iter_isize_ptr, __b: __wrap_iter_isize_ptr) { iter_swap_12e4(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_68af(__a: __wrap_iter_usize_ptr, __b: __wrap_iter_usize_ptr) { iter_swap_5173(__a, __b); }

    // next
    #[inline]
    pub unsafe fn next_Run_ptr(
        p1: *mut BenchmarkReporter_Run,
        __last: *mut BenchmarkReporter_Run,
    ) -> *mut BenchmarkReporter_Run {
        __last
    }

    #[inline]
    pub unsafe fn next___wrap_iter_usize_ptr(
        p1: __wrap_iter_usize_ptr,
        __last: __wrap_iter_usize_ptr,
    ) -> __wrap_iter_usize_ptr {
        __last
    }
}
