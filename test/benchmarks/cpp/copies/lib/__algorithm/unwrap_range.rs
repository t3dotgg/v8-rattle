//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_range.h

use crate::test_::benchmarks::cpp::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_8e16, __rewrap_iter_Run_ptr_Run_ptr_ea8d, __rewrap_iter_const_BigO_ptr_7fa5,
    __rewrap_iter_const_isize_ptr_2f59, __unwrap_iter_9284, __unwrap_iter_Run_ptr_eb39,
    __unwrap_iter_const_BigO_ptr_96be, __unwrap_iter_const_isize_ptr_51aa,
};
use crate::test_::benchmarks::cpp::copies::lib::__iterator::wrap_iter::__wrap_iter_Run_ptr;
use crate::test_::benchmarks::cpp::copies::lib::__utility::pair::{
    pair_Run_ptr_Run_ptr, pair_const_BigO_ptr_const_BigO_ptr, pair_const_isize_ptr_const_isize_ptr,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::BigO;

#[inline]
pub unsafe fn __unwrap_range_Run_ptr_Run_ptr(
    __first: *mut BenchmarkReporter_Run,
    __last: *mut BenchmarkReporter_Run,
) -> pair_Run_ptr_Run_ptr {
    pair_Run_ptr_Run_ptr::new_Run_ptr_Run_ptr_0(__unwrap_iter_Run_ptr_eb39(__first), __unwrap_iter_Run_ptr_eb39(__last))
}

#[inline]
pub unsafe fn __unwrap_range_const_BigO_ptr_const_BigO_ptr(
    __first: *const BigO,
    __last: *const BigO,
) -> pair_const_BigO_ptr_const_BigO_ptr {
    pair_const_BigO_ptr_const_BigO_ptr::new_const_BigO_ptr_const_BigO_ptr_0(
        __unwrap_iter_const_BigO_ptr_96be(__first),
        __unwrap_iter_const_BigO_ptr_96be(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_const_isize_ptr_const_isize_ptr(
    __first: *const isize,
    __last: *const isize,
) -> pair_const_isize_ptr_const_isize_ptr {
    pair_const_isize_ptr_const_isize_ptr::new_const_isize_ptr_b268(
        __unwrap_iter_const_isize_ptr_51aa(__first),
        __unwrap_iter_const_isize_ptr_51aa(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_01cf(__first: __wrap_iter_Run_ptr, __last: __wrap_iter_Run_ptr) -> pair_Run_ptr_Run_ptr {
    pair_Run_ptr_Run_ptr::new_Run_ptr_Run_ptr_0(__unwrap_iter_9284(__first), __unwrap_iter_9284(__last))
}

#[inline]
pub unsafe fn __rewrap_range_Run_ptr_Run_ptr_Run_ptr(
    __orig_iter: *mut BenchmarkReporter_Run,
    __iter: *mut BenchmarkReporter_Run,
) -> *mut BenchmarkReporter_Run {
    __rewrap_iter_Run_ptr_Run_ptr_ea8d(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_BigO_ptr_66c6(__orig_iter: *const BigO, __iter: *const BigO) -> *const BigO {
    __rewrap_iter_const_BigO_ptr_7fa5(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_isize_ptr_84f8(__orig_iter: *const isize, __iter: *const isize) -> *const isize {
    __rewrap_iter_const_isize_ptr_2f59(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_2cc3(
    __orig_iter: __wrap_iter_Run_ptr,
    __iter: *mut BenchmarkReporter_Run,
) -> __wrap_iter_Run_ptr {
    __rewrap_iter_8e16(__orig_iter, __iter)
}
