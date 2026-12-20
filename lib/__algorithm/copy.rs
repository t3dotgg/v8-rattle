//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy.h

use crate::lib::__algorithm::copy_move_common::{
    __copy_move_unwrap_iters___copy_impl_7c5f, __copy_move_unwrap_iters___copy_impl_d130,
    __copy_move_unwrap_iters___copy_impl_ec94, __copy_trivial_impl_const_i8_i8,
};
use crate::lib::__algorithm::in_out_result::{__in_out_result_const_i8_ptr_fb73, __in_out_result_const_i8_ptr_i8_ptr};
use crate::lib::__iterator::ostreambuf_iterator::{__specialized_algorithm___copy_4c53, ostreambuf_iterator_i8};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_impl {
    pub _empty: u8,
}

impl __copy_impl {
    #[inline]
    pub unsafe fn call_const_i8_ptr_a608(
        __first: *const i8,
        __last: *const i8,
        __result: ostreambuf_iterator_i8,
    ) -> __in_out_result_const_i8_ptr_fb73 {
        __specialized_algorithm___copy_4c53::__Cr_call_i8_ptr_i8_ptr_ostreambuf_iterator_i8_3b3ef(
            __first, __last, __result,
        )
    }

    #[inline]
    pub unsafe fn call_const_i8_ptr_8076(
        __first: *const i8,
        __last: *const i8,
        __result: ostreambuf_iterator_i8,
    ) -> __in_out_result_const_i8_ptr_fb73 {
        __specialized_algorithm___copy_4c53::__Cr_call_i8_ptr_i8_ptr_ostreambuf_iterator_i8_bf37e(
            __first, __last, __result,
        )
    }

    // At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn __Cr_call_const_i8_i8_0_i8_ptr_i8_ptr_i8_ptr_const_115_443eb(
        self,
        __first: *const i8,
        __last: *const i8,
        __result: *mut i8,
    ) -> __in_out_result_const_i8_ptr_i8_ptr {
        __copy_trivial_impl_const_i8_i8(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __copy_const_i8_ptr_const_i8_ptr_i8_ptr(
    __first: *const i8,
    __last: *const i8,
    __result: *mut i8,
) -> __in_out_result_const_i8_ptr_i8_ptr {
    __copy_move_unwrap_iters___copy_impl_d130(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_i8_ptr_5038(
    __first: *const i8,
    __last: *const i8,
    __result: ostreambuf_iterator_i8,
) -> __in_out_result_const_i8_ptr_fb73 {
    __copy_move_unwrap_iters___copy_impl_7c5f(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_i8_ptr_3fa1(
    __first: *const i8,
    __last: *const i8,
    __result: ostreambuf_iterator_i8,
) -> __in_out_result_const_i8_ptr_fb73 {
    __copy_move_unwrap_iters___copy_impl_ec94(__first, __last, __result)
}

#[inline]
pub unsafe fn copy_const_i8_ptr_18dc(
    __first: *const i8,
    __last: *const i8,
    __result: ostreambuf_iterator_i8,
) -> ostreambuf_iterator_i8 {
    __copy_const_i8_ptr_5038(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_i8_ptr_af35(
    __first: *const i8,
    __last: *const i8,
    __result: ostreambuf_iterator_i8,
) -> ostreambuf_iterator_i8 {
    __copy_const_i8_ptr_3fa1(__first, __last, __result).__out_
}
