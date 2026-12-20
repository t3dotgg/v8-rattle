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
use crate::lib::__algorithm::move_::__move_impl__ClassicAlgPolicy;
use crate::lib::__algorithm::move_backward::__move_backward_impl__ClassicAlgPolicy;
use crate::lib::__iterator::ostream_iterator::ostream_iterator_string;
use crate::lib::__iterator::wrap_iter::__wrap_iter_string_ptr;
use crate::src::copies::lib::__algorithm::unwrap_range::{__rewrap_range_0401, __unwrap_range_6b0a};
use crate::src::d8::async_hooks_wrapper::AsyncContext;
use crate::src::d8::copies::lib::__algorithm::in_out_result::{
    __in_out_result_1bf1, __in_out_result_ac9c, __in_out_result_da2f, __in_out_result_e94b,
    __in_out_result_string_ptr_a778,
};
use crate::src::d8::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_3765, __rewrap_iter_5107, __rewrap_iter_8dc1, __rewrap_iter_8f85, __unwrap_iter_1fe9,
    __unwrap_iter_7136, __unwrap_iter_771b, __unwrap_iter_ed49,
};
use crate::src::d8::copies::lib::__algorithm::unwrap_range::{
    __rewrap_range_beef, __rewrap_range_c9ed, __rewrap_range_f43f, __unwrap_range_2cf7, __unwrap_range_a51c,
    __unwrap_range_ebe3,
};
use crate::src::d8::copies::lib::__memory::unique_ptr::unique_ptr_SerializationData;
use crate::src::d8::copies::lib::__string::constexpr_c_functions::__constexpr_memmove_AsyncContext_ptr_5a4f;
use crate::src::d8::copies::lib::tuple::tuple_Global_Promise_67ea;

#[inline]
pub unsafe fn __copy_trivial_impl_AsyncContext_ptr_fd3e(
    __first: *mut *mut AsyncContext,
    __last: *mut *mut AsyncContext,
    __result: *mut *mut AsyncContext,
) -> __in_out_result_1bf1 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_AsyncContext_ptr_5a4f(__result, __first, n);
    __in_out_result_1bf1 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_AsyncContext_ptr_4005(
    __first: *mut *mut AsyncContext,
    __last: *mut *mut AsyncContext,
    mut __result: *mut *mut AsyncContext,
) -> __in_out_result_1bf1 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_AsyncContext_ptr_5a4f(__result, __first, n);
    __in_out_result_1bf1 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_c0b1(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __out_first: ostream_iterator_string,
) -> __in_out_result_e94b {
    let range = __unwrap_range_6b0a(__first, __last);
    let result: __in_out_result_string_ptr_a778 =
        rt::zeroed!(__copy_impl).call_string_ptr_199e(range.first, range.second, __unwrap_iter_ed49(__out_first));
    __in_out_result_e94b {
        __in_: __rewrap_range_0401(__first, result.__in_),
        __out_: __rewrap_iter_8f85(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_0f3a(
    __first: *mut *mut AsyncContext,
    __last: *mut *mut AsyncContext,
    __out_first: *mut *mut AsyncContext,
) -> __in_out_result_1bf1 {
    let range = __unwrap_range_ebe3(__first, __last);
    let result: __in_out_result_1bf1 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_AsyncContext_ptr_8c1c(
        range.first,
        range.second,
        __unwrap_iter_7136(__out_first),
    );
    __in_out_result_1bf1 {
        __in_: __rewrap_range_beef(__first, result.__in_),
        __out_: __rewrap_iter_8dc1(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ccfb(
    __first: *mut tuple_Global_Promise_67ea,
    __last: *mut tuple_Global_Promise_67ea,
    __out_first: *mut tuple_Global_Promise_67ea,
) -> __in_out_result_ac9c {
    let range = __unwrap_range_2cf7(__first, __last);
    let result: __in_out_result_ac9c = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_703b(
        range.first,
        range.second,
        __unwrap_iter_771b(__out_first),
    );
    __in_out_result_ac9c {
        __in_: __rewrap_range_f43f(__first, result.__in_),
        __out_: __rewrap_iter_3765(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_c884(
    __first: *mut unique_ptr_SerializationData,
    __last: *mut unique_ptr_SerializationData,
    __out_first: *mut unique_ptr_SerializationData,
) -> __in_out_result_da2f {
    let range = __unwrap_range_a51c(__first, __last);
    let result: __in_out_result_da2f = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_ba05(
        range.first,
        range.second,
        __unwrap_iter_1fe9(__out_first),
    );
    __in_out_result_da2f {
        __in_: __rewrap_range_c9ed(__first, result.__in_),
        __out_: __rewrap_iter_5107(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_a9a3(
    __first: *mut *mut AsyncContext,
    __last: *mut *mut AsyncContext,
    __out_first: *mut *mut AsyncContext,
) -> __in_out_result_1bf1 {
    let range = __unwrap_range_ebe3(__first, __last);
    let result: __in_out_result_1bf1 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_AsyncContext_ptr_071a(
        range.first,
        range.second,
        __unwrap_iter_7136(__out_first),
    );
    __in_out_result_1bf1 {
        __in_: __rewrap_range_beef(__first, result.__in_),
        __out_: __rewrap_iter_8dc1(__out_first, result.__out_),
    }
}
