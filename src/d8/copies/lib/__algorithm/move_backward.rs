//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/move_backward.h

use crate::lib::__algorithm::move_backward::__move_backward_impl__ClassicAlgPolicy;
use crate::src::d8::async_hooks_wrapper::AsyncContext;
use crate::src::d8::copies::lib::__algorithm::copy_move_common::{
    __copy_backward_trivial_impl_AsyncContext_ptr_4005, __copy_move_unwrap_iters_0f3a,
};
use crate::src::d8::copies::lib::__algorithm::in_out_result::__in_out_result_1bf1;

impl __move_backward_impl__ClassicAlgPolicy {
    // At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_AsyncContext_ptr_8c1c(
        self,
        __first: *mut *mut AsyncContext,
        __last: *mut *mut AsyncContext,
        __result: *mut *mut AsyncContext,
    ) -> __in_out_result_1bf1 {
        __copy_backward_trivial_impl_AsyncContext_ptr_4005(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __move_backward_3c84(
    __first: *mut *mut AsyncContext,
    __last: *mut *mut AsyncContext,
    __result: *mut *mut AsyncContext,
) -> __in_out_result_1bf1 {
    __copy_move_unwrap_iters_0f3a(__first, __last, __result)
}

#[inline]
pub unsafe fn move_backward_90b7(
    __first: *mut *mut AsyncContext,
    __last: *mut *mut AsyncContext,
    __result: *mut *mut AsyncContext,
) -> *mut *mut AsyncContext {
    __move_backward_3c84(__first, __last, __result).__out_
}
