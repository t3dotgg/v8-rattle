//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/move_backward.h

use crate::lib::__algorithm::in_out_result::__in_out_result;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::move_backward::__move_backward_impl__ClassicAlgPolicy;
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::copy_move_common::__copy_move_unwrap_iters_9086;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;

impl __move_backward_impl__ClassicAlgPolicy {
    #[inline]
    pub unsafe fn call_Run_ptr_Run_ptr_Run_ptr(
        self,
        __first: *mut BenchmarkReporter_Run,
        __last: *mut BenchmarkReporter_Run,
        mut __result: *mut BenchmarkReporter_Run,
    ) -> __in_out_result<*mut BenchmarkReporter_Run, *mut BenchmarkReporter_Run> {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next::<*mut BenchmarkReporter_Run>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<BenchmarkReporter_Run>(last_iter);
            __result = __result.sub(1);
            BenchmarkReporter_Run::benchmark_op_assign_Run_ref_d04dc(__result, a_1);
        }
        __in_out_result::<*mut BenchmarkReporter_Run, *mut BenchmarkReporter_Run> {
            __in_: original_last_iter,
            __out_: __result,
        }
    }
}

#[inline]
pub unsafe fn __move_backward_2d6e(
    __first: *mut BenchmarkReporter_Run,
    __last: *mut BenchmarkReporter_Run,
    __result: *mut BenchmarkReporter_Run,
) -> __in_out_result<*mut BenchmarkReporter_Run, *mut BenchmarkReporter_Run> {
    __copy_move_unwrap_iters_9086(__first, __last, __result)
}

#[inline]
pub unsafe fn move_backward_Run_ptr_Run_ptr(
    __first: *mut BenchmarkReporter_Run,
    __last: *mut BenchmarkReporter_Run,
    __result: *mut BenchmarkReporter_Run,
) -> *mut BenchmarkReporter_Run {
    __move_backward_2d6e(__first, __last, __result).__out_
}
