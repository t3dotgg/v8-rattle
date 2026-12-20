//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy.h

use crate::lib::__algorithm::copy::__copy_impl;
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::copy_move_common::{
    __copy_move_unwrap_iters___copy_impl_1283, __copy_move_unwrap_iters___copy_impl_34cb,
    __copy_move_unwrap_iters___copy_impl_ed9c, __copy_trivial_impl_const_BigO_BigO,
    __copy_trivial_impl_const_isize_isize,
};
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::in_out_result::{
    __in_out_result_Run_ptr_Run_ptr, __in_out_result___wrap_iter_Run_ptr_Run_ptr,
    __in_out_result_const_BigO_ptr_BigO_ptr, __in_out_result_const_isize_ptr_isize_ptr,
};
use crate::test_::benchmarks::cpp::copies::lib::__iterator::wrap_iter::__wrap_iter_Run_ptr;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::BigO;

impl __copy_impl {
    #[inline]
    pub unsafe fn call_Run_ptr_Run_ptr_Run_ptr_0(
        self,
        mut __first: *mut BenchmarkReporter_Run,
        __last: *mut BenchmarkReporter_Run,
        mut __result: *mut BenchmarkReporter_Run,
    ) -> __in_out_result_Run_ptr_Run_ptr {
        while __first != __last {
            BenchmarkReporter_Run::benchmark_op_assign_Run_ref_a6317(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_Run_ptr_Run_ptr { __in_: __first, __out_: __result }
    }

    // At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_const_BigO_BigO_0(
        self,
        __first: *const BigO,
        __last: *const BigO,
        __result: *mut BigO,
    ) -> __in_out_result_const_BigO_ptr_BigO_ptr {
        __copy_trivial_impl_const_BigO_BigO(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_isize_isize_0(
        self,
        __first: *const isize,
        __last: *const isize,
        __result: *mut isize,
    ) -> __in_out_result_const_isize_ptr_isize_ptr {
        __copy_trivial_impl_const_isize_isize(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __copy_const_BigO_ptr_9476(
    __first: *const BigO,
    __last: *const BigO,
    __result: *mut BigO,
) -> __in_out_result_const_BigO_ptr_BigO_ptr {
    __copy_move_unwrap_iters___copy_impl_34cb(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_isize_ptr_abdf(
    __first: *const isize,
    __last: *const isize,
    __result: *mut isize,
) -> __in_out_result_const_isize_ptr_isize_ptr {
    __copy_move_unwrap_iters___copy_impl_1283(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_e175(
    __first: __wrap_iter_Run_ptr,
    __last: __wrap_iter_Run_ptr,
    __result: *mut BenchmarkReporter_Run,
) -> __in_out_result___wrap_iter_Run_ptr_Run_ptr {
    __copy_move_unwrap_iters___copy_impl_ed9c(__first, __last, __result)
}

#[inline]
pub unsafe fn copy_const_BigO_ptr_BigO_ptr(
    __first: *const BigO,
    __last: *const BigO,
    __result: *mut BigO,
) -> *mut BigO {
    __copy_const_BigO_ptr_9476(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_isize_ptr_isize_ptr(
    __first: *const isize,
    __last: *const isize,
    __result: *mut isize,
) -> *mut isize {
    __copy_const_isize_ptr_abdf(__first, __last, __result).__out_
}
