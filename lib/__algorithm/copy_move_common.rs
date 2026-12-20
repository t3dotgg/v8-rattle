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
use crate::lib::__algorithm::in_out_result::{__in_out_result_const_i8_ptr_fb73, __in_out_result_const_i8_ptr_i8_ptr};
use crate::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_4b9a, __rewrap_iter_5403, __rewrap_iter_i8_ptr_i8_ptr_3380, __unwrap_iter_4254, __unwrap_iter_5f42,
    __unwrap_iter_i8_ptr_e0e1,
};
use crate::lib::__algorithm::unwrap_range::{
    __Cr___unwrap_range_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_35_9d398,
    __Cr___unwrap_range_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_35_a5f6a, __rewrap_range_const_i8_ptr_30ff,
    __rewrap_range_const_i8_ptr_3250,
};
use crate::lib::__iterator::ostreambuf_iterator::ostreambuf_iterator_i8;
use crate::lib::__string::constexpr_c_functions::__constexpr_memmove_i8_const_i8;

#[inline]
pub unsafe fn __copy_trivial_impl_const_i8_i8(
    __first: *const i8,
    __last: *const i8,
    __result: *mut i8,
) -> __in_out_result_const_i8_ptr_i8_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_i8_const_i8(__result, __first, n);
    __in_out_result_const_i8_ptr_i8_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_d130(
    __first: *const i8,
    __last: *const i8,
    __out_first: *mut i8,
) -> __in_out_result_const_i8_ptr_i8_ptr {
    let range = __Cr___unwrap_range_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_35_a5f6a(__first, __last);
    let result: __in_out_result_const_i8_ptr_i8_ptr = rt::zeroed!(__copy_impl)
        .__Cr_call_const_i8_i8_0_i8_ptr_i8_ptr_i8_ptr_const_115_443eb(
            range.first,
            range.second,
            __unwrap_iter_i8_ptr_e0e1(__out_first),
        );
    __in_out_result_const_i8_ptr_i8_ptr {
        __in_: __rewrap_range_const_i8_ptr_30ff(__first, result.__in_),
        __out_: __rewrap_iter_i8_ptr_i8_ptr_3380(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_7c5f(
    __first: *const i8,
    __last: *const i8,
    __out_first: ostreambuf_iterator_i8,
) -> __in_out_result_const_i8_ptr_fb73 {
    let range = __Cr___unwrap_range_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_35_a5f6a(__first, __last);
    let result = __copy_impl::call_const_i8_ptr_a608(range.first, range.second, __unwrap_iter_4254(__out_first));
    __in_out_result_const_i8_ptr_fb73 {
        __in_: __rewrap_range_const_i8_ptr_30ff(__first, result.__in_),
        __out_: __rewrap_iter_5403(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_ec94(
    __first: *const i8,
    __last: *const i8,
    __out_first: ostreambuf_iterator_i8,
) -> __in_out_result_const_i8_ptr_fb73 {
    let range = __Cr___unwrap_range_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_35_9d398(__first, __last);
    let result = __copy_impl::call_const_i8_ptr_8076(range.first, range.second, __unwrap_iter_5f42(__out_first));
    __in_out_result_const_i8_ptr_fb73 {
        __in_: __rewrap_range_const_i8_ptr_3250(__first, result.__in_),
        __out_: __rewrap_iter_4b9a(__out_first, result.__out_),
    }
}
