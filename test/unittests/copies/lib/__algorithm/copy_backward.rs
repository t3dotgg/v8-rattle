//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_backward.h

use crate::lib::__algorithm::copy_backward::__copy_backward_impl__ClassicAlgPolicy;
use crate::src::copies::lib::__algorithm::copy_move_common::__copy_backward_trivial_impl_i32_i32;
use crate::src::copies::lib::__algorithm::in_out_result::__in_out_result_i32_ptr_i32_ptr;
use crate::test_::unittests::copies::lib::__algorithm::copy_move_common::__copy_move_unwrap_iters_f2ee;

impl __copy_backward_impl__ClassicAlgPolicy {
    // At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_i32_i32_0(
        self,
        __first: *mut i32,
        __last: *mut i32,
        __result: *mut i32,
    ) -> __in_out_result_i32_ptr_i32_ptr {
        __copy_backward_trivial_impl_i32_i32(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __copy_backward_9842(
    __first: *mut i32,
    __last: *mut i32,
    __result: *mut i32,
) -> __in_out_result_i32_ptr_i32_ptr {
    __copy_move_unwrap_iters_f2ee(__first, __last, __result)
}

#[inline]
pub unsafe fn copy_backward_i32_ptr_i32_ptr(__first: *mut i32, __last: *mut i32, __result: *mut i32) -> *mut i32 {
    __copy_backward_9842(__first, __last, __result).__out_
}
