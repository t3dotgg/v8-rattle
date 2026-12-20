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
use crate::lib::__algorithm::in_out_result::__in_out_result_const_i8_ptr_i8_ptr;
use crate::lib::__algorithm::move_::__move_impl__ClassicAlgPolicy;
use crate::lib::__algorithm::move_backward::__move_backward_impl__ClassicAlgPolicy;
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;
use crate::src::copies::lib::__algorithm::in_out_result::__in_out_result_i8_ptr_i8_ptr;
use crate::src::copies::lib::__algorithm::unwrap_iter::{__rewrap_iter_i8_ptr_i8_ptr_65e7, __unwrap_iter_i8_ptr_c87f};
use crate::src::copies::lib::__algorithm::unwrap_range::{
    __rewrap_range_41d4, __unwrap_range_93a3, __unwrap_range_i8_ptr_i8_ptr,
};
use crate::test_::shared::copies::lib::__algorithm::in_out_result::__in_out_result___wrap_iter_const_i8_ptr_i8_ptr;
use crate::test_::shared::copies::lib::__algorithm::unwrap_range::__rewrap_range_i8_ptr_i8_ptr_i8_ptr;
use crate::test_::shared::copies::lib::__string::constexpr_c_functions::__constexpr_memmove_i8_i8;

#[inline]
pub unsafe fn __copy_trivial_impl_i8_i8(
    __first: *mut i8,
    __last: *mut i8,
    __result: *mut i8,
) -> __in_out_result_i8_ptr_i8_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_i8_i8(__result, __first, n);
    __in_out_result_i8_ptr_i8_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_i8_i8(
    __first: *mut i8,
    __last: *mut i8,
    mut __result: *mut i8,
) -> __in_out_result_i8_ptr_i8_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_i8_i8(__result, __first, n);
    __in_out_result_i8_ptr_i8_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_b9ce(
    __first: *mut i8,
    __last: *mut i8,
    __out_first: *mut i8,
) -> __in_out_result_i8_ptr_i8_ptr {
    let range = __unwrap_range_i8_ptr_i8_ptr(__first, __last);
    let result: __in_out_result_i8_ptr_i8_ptr =
        rt::zeroed!(__copy_impl).call_i8_i8_0(range.first, range.second, __unwrap_iter_i8_ptr_c87f(__out_first));
    __in_out_result_i8_ptr_i8_ptr {
        __in_: __rewrap_range_i8_ptr_i8_ptr_i8_ptr(__first, result.__in_),
        __out_: __rewrap_iter_i8_ptr_i8_ptr_65e7(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_0350(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
    __out_first: *mut i8,
) -> __in_out_result___wrap_iter_const_i8_ptr_i8_ptr {
    let range = __unwrap_range_93a3(__first, __last);
    let result: __in_out_result_const_i8_ptr_i8_ptr = rt::zeroed!(__copy_impl)
        .__Cr_call_const_i8_i8_0_i8_ptr_i8_ptr_i8_ptr_const_115_f3eef(
            range.first,
            range.second,
            __unwrap_iter_i8_ptr_c87f(__out_first),
        );
    __in_out_result___wrap_iter_const_i8_ptr_i8_ptr {
        __in_: __rewrap_range_41d4(__first, result.__in_),
        __out_: __rewrap_iter_i8_ptr_i8_ptr_65e7(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_e49f(
    __first: *mut i8,
    __last: *mut i8,
    __out_first: *mut i8,
) -> __in_out_result_i8_ptr_i8_ptr {
    let range = __unwrap_range_i8_ptr_i8_ptr(__first, __last);
    let result: __in_out_result_i8_ptr_i8_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_i8_i8_0(
        range.first,
        range.second,
        __unwrap_iter_i8_ptr_c87f(__out_first),
    );
    __in_out_result_i8_ptr_i8_ptr {
        __in_: __rewrap_range_i8_ptr_i8_ptr_i8_ptr(__first, result.__in_),
        __out_: __rewrap_iter_i8_ptr_i8_ptr_65e7(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_4536(
    __first: *mut i8,
    __last: *mut i8,
    __out_first: *mut i8,
) -> __in_out_result_i8_ptr_i8_ptr {
    let range = __unwrap_range_i8_ptr_i8_ptr(__first, __last);
    let result: __in_out_result_i8_ptr_i8_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_i8_i8_0(
        range.first,
        range.second,
        __unwrap_iter_i8_ptr_c87f(__out_first),
    );
    __in_out_result_i8_ptr_i8_ptr {
        __in_: __rewrap_range_i8_ptr_i8_ptr_i8_ptr(__first, result.__in_),
        __out_: __rewrap_iter_i8_ptr_i8_ptr_65e7(__out_first, result.__out_),
    }
}
