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
use crate::src::copies::lib::__algorithm::in_out_result::__in_out_result_i8_ptr_i8_ptr;
use crate::test_::shared::copies::lib::__algorithm::copy_move_common::{
    __copy_backward_trivial_impl_i8_i8, __copy_move_unwrap_iters_e49f,
};

impl __move_backward_impl__ClassicAlgPolicy {
    // At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_i8_i8_0(
        self,
        __first: *mut i8,
        __last: *mut i8,
        __result: *mut i8,
    ) -> __in_out_result_i8_ptr_i8_ptr {
        __copy_backward_trivial_impl_i8_i8(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __move_backward_96ec(
    __first: *mut i8,
    __last: *mut i8,
    __result: *mut i8,
) -> __in_out_result_i8_ptr_i8_ptr {
    __copy_move_unwrap_iters_e49f(__first, __last, __result)
}
