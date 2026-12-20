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
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;
use crate::src::copies::lib::__algorithm::in_out_result::__in_out_result_i8_ptr_i8_ptr;
use crate::test_::shared::copies::lib::__algorithm::copy_move_common::{
    __copy_move_unwrap_iters___copy_impl_0350, __copy_move_unwrap_iters___copy_impl_b9ce, __copy_trivial_impl_i8_i8,
};
use crate::test_::shared::copies::lib::__algorithm::in_out_result::__in_out_result___wrap_iter_const_i8_ptr_i8_ptr;

impl __copy_impl {
    // At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_i8_i8_0(
        self,
        __first: *mut i8,
        __last: *mut i8,
        __result: *mut i8,
    ) -> __in_out_result_i8_ptr_i8_ptr {
        __copy_trivial_impl_i8_i8(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __copy_i8_ptr_i8_ptr_i8_ptr(
    __first: *mut i8,
    __last: *mut i8,
    __result: *mut i8,
) -> __in_out_result_i8_ptr_i8_ptr {
    __copy_move_unwrap_iters___copy_impl_b9ce(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_b39d(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
    __result: *mut i8,
) -> __in_out_result___wrap_iter_const_i8_ptr_i8_ptr {
    __copy_move_unwrap_iters___copy_impl_0350(__first, __last, __result)
}
