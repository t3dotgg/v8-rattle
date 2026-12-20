//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_move_common.h

use crate::lib::__algorithm::copy::__copy_impl;
use crate::lib::__algorithm::move_backward::__move_backward_impl__ClassicAlgPolicy;
use crate::src::copies::lib::__algorithm::unwrap_iter::__unwrap_iter_isize_ptr_ab0b;
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::in_out_result::{
    __in_out_result_Run_ptr_Run_ptr, __in_out_result___wrap_iter_Run_ptr_Run_ptr,
    __in_out_result_const_BigO_ptr_BigO_ptr, __in_out_result_const_isize_ptr_isize_ptr,
};
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_BigO_ptr_5c9c, __rewrap_iter_Run_ptr_Run_ptr_ea8d, __rewrap_iter_isize_ptr_2f67,
    __unwrap_iter_BigO_ptr_3c99, __unwrap_iter_Run_ptr_eb39,
};
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::unwrap_range::{
    __rewrap_range_2cc3, __rewrap_range_Run_ptr_Run_ptr_Run_ptr, __rewrap_range_const_BigO_ptr_66c6,
    __rewrap_range_const_isize_ptr_84f8, __unwrap_range_01cf, __unwrap_range_Run_ptr_Run_ptr,
    __unwrap_range_const_BigO_ptr_const_BigO_ptr, __unwrap_range_const_isize_ptr_const_isize_ptr,
};
use crate::test_::benchmarks::cpp::copies::lib::__iterator::wrap_iter::__wrap_iter_Run_ptr;
use crate::test_::benchmarks::cpp::copies::lib::__string::constexpr_c_functions::{
    __constexpr_memmove_BigO_const_BigO, __constexpr_memmove_isize_const_isize,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::BigO;

#[inline]
pub unsafe fn __copy_trivial_impl_const_BigO_BigO(
    __first: *const BigO,
    __last: *const BigO,
    __result: *mut BigO,
) -> __in_out_result_const_BigO_ptr_BigO_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_BigO_const_BigO(__result, __first, n);
    __in_out_result_const_BigO_ptr_BigO_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_isize_isize(
    __first: *const isize,
    __last: *const isize,
    __result: *mut isize,
) -> __in_out_result_const_isize_ptr_isize_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_isize_const_isize(__result, __first, n);
    __in_out_result_const_isize_ptr_isize_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_34cb(
    __first: *const BigO,
    __last: *const BigO,
    __out_first: *mut BigO,
) -> __in_out_result_const_BigO_ptr_BigO_ptr {
    let range = __unwrap_range_const_BigO_ptr_const_BigO_ptr(__first, __last);
    let result: __in_out_result_const_BigO_ptr_BigO_ptr = rt::zeroed!(__copy_impl).call_const_BigO_BigO_0(
        range.first,
        range.second,
        __unwrap_iter_BigO_ptr_3c99(__out_first),
    );
    __in_out_result_const_BigO_ptr_BigO_ptr {
        __in_: __rewrap_range_const_BigO_ptr_66c6(__first, result.__in_),
        __out_: __rewrap_iter_BigO_ptr_5c9c(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_1283(
    __first: *const isize,
    __last: *const isize,
    __out_first: *mut isize,
) -> __in_out_result_const_isize_ptr_isize_ptr {
    let range = __unwrap_range_const_isize_ptr_const_isize_ptr(__first, __last);
    let result: __in_out_result_const_isize_ptr_isize_ptr = rt::zeroed!(__copy_impl).call_const_isize_isize_0(
        range.first,
        range.second,
        __unwrap_iter_isize_ptr_ab0b(__out_first),
    );
    __in_out_result_const_isize_ptr_isize_ptr {
        __in_: __rewrap_range_const_isize_ptr_84f8(__first, result.__in_),
        __out_: __rewrap_iter_isize_ptr_2f67(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_ed9c(
    __first: __wrap_iter_Run_ptr,
    __last: __wrap_iter_Run_ptr,
    __out_first: *mut BenchmarkReporter_Run,
) -> __in_out_result___wrap_iter_Run_ptr_Run_ptr {
    let range = __unwrap_range_01cf(__first, __last);
    let result: __in_out_result_Run_ptr_Run_ptr = rt::zeroed!(__copy_impl).call_Run_ptr_Run_ptr_Run_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_Run_ptr_eb39(__out_first),
    );
    __in_out_result___wrap_iter_Run_ptr_Run_ptr {
        __in_: __rewrap_range_2cc3(__first, result.__in_),
        __out_: __rewrap_iter_Run_ptr_Run_ptr_ea8d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_9086(
    __first: *mut BenchmarkReporter_Run,
    __last: *mut BenchmarkReporter_Run,
    __out_first: *mut BenchmarkReporter_Run,
) -> __in_out_result_Run_ptr_Run_ptr {
    let range = __unwrap_range_Run_ptr_Run_ptr(__first, __last);
    let result: __in_out_result_Run_ptr_Run_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_Run_ptr_Run_ptr_Run_ptr(range.first, range.second, __unwrap_iter_Run_ptr_eb39(__out_first));
    __in_out_result_Run_ptr_Run_ptr {
        __in_: __rewrap_range_Run_ptr_Run_ptr_Run_ptr(__first, result.__in_),
        __out_: __rewrap_iter_Run_ptr_Run_ptr_ea8d(__out_first, result.__out_),
    }
}
