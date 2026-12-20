//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_range.h

use crate::include::v8_inspector::V8URLBreakpoint;
use crate::include::v8_persistent_handle::Global_Context;
use crate::lib::__filesystem::path::path;
use crate::src::copies::lib::map::__map_iterator_51cf;
use crate::test_::common::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_07c5, __rewrap_iter_23e3, __rewrap_iter_25a6, __rewrap_iter_373c, __rewrap_iter_7cee,
    __rewrap_iter_TestInfo_ptr_ptr_5943, __rewrap_iter_a84a, __rewrap_iter_d358, __rewrap_iter_e87b,
    __rewrap_iter_i8_ptr_ptr_2fb9, __unwrap_iter_1128, __unwrap_iter_1b64, __unwrap_iter_3c30, __unwrap_iter_4c5c,
    __unwrap_iter_7a84, __unwrap_iter_7b3b, __unwrap_iter_85b2, __unwrap_iter_TestInfo_ptr_ptr_b1cb,
    __unwrap_iter_ba72, __unwrap_iter_bd47, __unwrap_iter_const_path_ptr_ca0c, __unwrap_iter_fe7e,
    __unwrap_iter_i8_ptr_ptr_ef16,
};
use crate::test_::common::copies::lib::__iterator::reverse_iterator::reverse_iterator_TestInfo_ptr_ptr;
use crate::test_::common::copies::lib::__iterator::wrap_iter::__wrap_iter_TestInfo_ptr_ptr;
use crate::test_::common::copies::lib::__utility::pair::{
    pair_0143, pair_1231, pair_8827, pair_TestInfo_ptr_ptr_c009, pair_WasmValue_WasmValue, pair_c1a4,
    pair_const_path_ptr_const_path_ptr, pair_e1de, pair_e6a7, pair_ea06, pair_f138, pair_f2ba,
    pair_i8_ptr_ptr_i8_ptr_ptr,
};
use crate::test_::common::copies::lib::variant::variant_WasmValue_PrintSymbol;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{TestEventListener, TestInfo, TestSuite};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;

#[inline]
pub unsafe fn __unwrap_range_i8_ptr_ptr_i8_ptr_ptr(
    __first: *mut *mut i8,
    __last: *mut *mut i8,
) -> pair_i8_ptr_ptr_i8_ptr_ptr {
    pair_i8_ptr_ptr_i8_ptr_ptr::new_i8_ptr_ptr_i8_ptr_ptr_0(
        __unwrap_iter_i8_ptr_ptr_ef16(__first),
        __unwrap_iter_i8_ptr_ptr_ef16(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_const_path_ptr_const_path_ptr(
    __first: *const path,
    __last: *const path,
) -> pair_const_path_ptr_const_path_ptr {
    pair_const_path_ptr_const_path_ptr::new_const_path_ptr_const_path_ptr_0(
        __unwrap_iter_const_path_ptr_ca0c(__first),
        __unwrap_iter_const_path_ptr_ca0c(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_e789(
    __first: *const pair_WasmValue_WasmValue,
    __last: *const pair_WasmValue_WasmValue,
) -> pair_e6a7 {
    pair_e6a7::new_0ea0(__unwrap_iter_7a84(__first), __unwrap_iter_7a84(__last))
}

#[inline]
pub unsafe fn __unwrap_range_861f(
    __first: *const variant_WasmValue_PrintSymbol,
    __last: *const variant_WasmValue_PrintSymbol,
) -> pair_e1de {
    pair_e1de::new_9a57(__unwrap_iter_4c5c(__first), __unwrap_iter_4c5c(__last))
}

#[inline]
pub unsafe fn __unwrap_range_f86a(__first: *const EditType, __last: *const EditType) -> pair_8827 {
    pair_8827::new_a0ae(__unwrap_iter_1128(__first), __unwrap_iter_1128(__last))
}

#[inline]
pub unsafe fn __unwrap_range_d59e(__first: *const V8URLBreakpoint, __last: *const V8URLBreakpoint) -> pair_f2ba {
    pair_f2ba::new_c873(__unwrap_iter_85b2(__first), __unwrap_iter_85b2(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2c30(__first: __map_iterator_51cf, __last: __map_iterator_51cf) -> pair_1231 {
    pair_1231::new_3746(__unwrap_iter_3c30(__first), __unwrap_iter_3c30(__last))
}

#[inline]
pub unsafe fn __unwrap_range_4b09(
    __first: __wrap_iter_TestInfo_ptr_ptr,
    __last: __wrap_iter_TestInfo_ptr_ptr,
) -> pair_TestInfo_ptr_ptr_c009 {
    pair_TestInfo_ptr_ptr_c009::new_TestInfo_ptr_ptr_c91f(__unwrap_iter_ba72(__first), __unwrap_iter_ba72(__last))
}

#[inline]
pub unsafe fn __unwrap_range_c525(
    __first: reverse_iterator_TestInfo_ptr_ptr,
    __last: reverse_iterator_TestInfo_ptr_ptr,
) -> pair_f138 {
    pair_f138::new_14c7(__unwrap_iter_bd47(__first), __unwrap_iter_bd47(__last))
}

#[inline]
pub unsafe fn __unwrap_range_cebf(
    __first: *mut *mut TestEventListener,
    __last: *mut *mut TestEventListener,
) -> pair_c1a4 {
    pair_c1a4::new_8fd9(__unwrap_iter_7b3b(__first), __unwrap_iter_7b3b(__last))
}

#[inline]
pub unsafe fn __unwrap_range_TestInfo_ptr_ptr_a63e(
    __first: *mut *mut TestInfo,
    __last: *mut *mut TestInfo,
) -> pair_TestInfo_ptr_ptr_c009 {
    pair_TestInfo_ptr_ptr_c009::new_TestInfo_ptr_ptr_c91f(
        __unwrap_iter_TestInfo_ptr_ptr_b1cb(__first),
        __unwrap_iter_TestInfo_ptr_ptr_b1cb(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_f719(__first: *mut *mut TestSuite, __last: *mut *mut TestSuite) -> pair_0143 {
    pair_0143::new_93ee(__unwrap_iter_1b64(__first), __unwrap_iter_1b64(__last))
}

#[inline]
pub unsafe fn __unwrap_range_aa66(__first: *mut Global_Context, __last: *mut Global_Context) -> pair_ea06 {
    pair_ea06::new_d3fa(__unwrap_iter_fe7e(__first), __unwrap_iter_fe7e(__last))
}

#[inline]
pub unsafe fn __rewrap_range_i8_ptr_ptr_i8_ptr_ptr_i8_ptr_ptr(
    __orig_iter: *mut *mut i8,
    __iter: *mut *mut i8,
) -> *mut *mut i8 {
    __rewrap_iter_i8_ptr_ptr_2fb9(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_ef4a(
    __orig_iter: *const variant_WasmValue_PrintSymbol,
    __iter: *const variant_WasmValue_PrintSymbol,
) -> *const variant_WasmValue_PrintSymbol {
    __rewrap_iter_e87b(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_d63c(__orig_iter: *const EditType, __iter: *const EditType) -> *const EditType {
    __rewrap_iter_373c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_88e0(
    __orig_iter: *const V8URLBreakpoint,
    __iter: *const V8URLBreakpoint,
) -> *const V8URLBreakpoint {
    __rewrap_iter_25a6(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_5fc8(
    __orig_iter: __wrap_iter_TestInfo_ptr_ptr,
    __iter: *mut *mut TestInfo,
) -> __wrap_iter_TestInfo_ptr_ptr {
    __rewrap_iter_23e3(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_fb8f(
    __orig_iter: reverse_iterator_TestInfo_ptr_ptr,
    __iter: reverse_iterator_TestInfo_ptr_ptr,
) -> reverse_iterator_TestInfo_ptr_ptr {
    __rewrap_iter_07c5(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_353f(
    __orig_iter: *mut *mut TestEventListener,
    __iter: *mut *mut TestEventListener,
) -> *mut *mut TestEventListener {
    __rewrap_iter_a84a(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_TestInfo_ptr_ptr_3453(
    __orig_iter: *mut *mut TestInfo,
    __iter: *mut *mut TestInfo,
) -> *mut *mut TestInfo {
    __rewrap_iter_TestInfo_ptr_ptr_5943(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_ac2e(
    __orig_iter: *mut *mut TestSuite,
    __iter: *mut *mut TestSuite,
) -> *mut *mut TestSuite {
    __rewrap_iter_7cee(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_a238(
    __orig_iter: *mut Global_Context,
    __iter: *mut Global_Context,
) -> *mut Global_Context {
    __rewrap_iter_d358(__orig_iter, __iter)
}
