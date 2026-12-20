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
use crate::lib::__algorithm::in_out_result::{__in_out_result, __in_out_result___wrap_iter_Run_ptr_Run_ptr};
use crate::lib::__algorithm::move_backward::__move_backward_impl__ClassicAlgPolicy;
use crate::lib::__algorithm::unwrap_iter::{__Cr___rewrap_iter_T_T_75_3dc93, __Cr___unwrap_iter_T_62_5a597};
use crate::lib::__algorithm::unwrap_range::{
    __Cr___rewrap_range_T_T_46_1c8f7, __Cr___rewrap_range_T_T_46_4586f, __Cr___unwrap_range_T_T_35_4158b,
    __Cr___unwrap_range_T_T_35_8c377,
};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_ed9c(
    __first: __wrap_iter<*mut BenchmarkReporter_Run>,
    __last: __wrap_iter<*mut BenchmarkReporter_Run>,
    __out_first: *mut BenchmarkReporter_Run,
) -> __in_out_result___wrap_iter_Run_ptr_Run_ptr {
    let range = __Cr___unwrap_range_T_T_35_4158b::<*mut BenchmarkReporter_Run>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_Run_ptr_Run_ptr_Run_ptr_0(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut BenchmarkReporter_Run>(__out_first),
    );
    __in_out_result___wrap_iter_Run_ptr_Run_ptr {
        __in_: __Cr___rewrap_range_T_T_46_4586f::<BenchmarkReporter_Run>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<BenchmarkReporter_Run>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_9086(
    __first: *mut BenchmarkReporter_Run,
    __last: *mut BenchmarkReporter_Run,
    __out_first: *mut BenchmarkReporter_Run,
) -> __in_out_result<*mut BenchmarkReporter_Run, *mut BenchmarkReporter_Run> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut BenchmarkReporter_Run>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_Run_ptr_Run_ptr_Run_ptr(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut BenchmarkReporter_Run>(__out_first),
    );
    __in_out_result::<*mut BenchmarkReporter_Run, *mut BenchmarkReporter_Run> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<BenchmarkReporter_Run>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<BenchmarkReporter_Run>(__out_first, result.__out_),
    }
}
