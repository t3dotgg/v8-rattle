//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_range.h

use crate::lib::__memory::shared_ptr::__Cr_shared_ptr_BackingStore_e6e27;
use crate::src::d8::async_hooks_wrapper::AsyncContext;
use crate::src::d8::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_3765, __rewrap_iter_5107, __rewrap_iter_8dc1, __unwrap_iter_1fe9, __unwrap_iter_7136,
    __unwrap_iter_771b, __unwrap_iter_bd12, __unwrap_iter_d51f,
};
use crate::src::d8::copies::lib::__memory::unique_ptr::unique_ptr_SerializationData;
use crate::src::d8::copies::lib::__utility::pair::{pair_0609, pair_1308, pair_933f, pair_935a, pair_e0f2};
use crate::src::d8::copies::lib::tuple::tuple_Global_Promise_67ea;
use crate::src::d8::copies::lib::unordered_map::__hash_map_iterator_a77a;

#[inline]
pub unsafe fn __unwrap_range_1034(
    __first: *const __Cr_shared_ptr_BackingStore_e6e27,
    __last: *const __Cr_shared_ptr_BackingStore_e6e27,
) -> pair_933f {
    pair_933f::new_8af3(__unwrap_iter_bd12(__first), __unwrap_iter_bd12(__last))
}

#[inline]
pub unsafe fn __unwrap_range_92a7(__first: __hash_map_iterator_a77a, __last: __hash_map_iterator_a77a) -> pair_e0f2 {
    pair_e0f2::new_547f(__unwrap_iter_d51f(__first), __unwrap_iter_d51f(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2cf7(
    __first: *mut tuple_Global_Promise_67ea,
    __last: *mut tuple_Global_Promise_67ea,
) -> pair_1308 {
    pair_1308::new_c9bc(__unwrap_iter_771b(__first), __unwrap_iter_771b(__last))
}

#[inline]
pub unsafe fn __unwrap_range_a51c(
    __first: *mut unique_ptr_SerializationData,
    __last: *mut unique_ptr_SerializationData,
) -> pair_935a {
    pair_935a::new_66b4(__unwrap_iter_1fe9(__first), __unwrap_iter_1fe9(__last))
}

#[inline]
pub unsafe fn __unwrap_range_ebe3(__first: *mut *mut AsyncContext, __last: *mut *mut AsyncContext) -> pair_0609 {
    pair_0609::new_03e6(__unwrap_iter_7136(__first), __unwrap_iter_7136(__last))
}

#[inline]
pub unsafe fn __rewrap_range_f43f(
    __orig_iter: *mut tuple_Global_Promise_67ea,
    __iter: *mut tuple_Global_Promise_67ea,
) -> *mut tuple_Global_Promise_67ea {
    __rewrap_iter_3765(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_c9ed(
    __orig_iter: *mut unique_ptr_SerializationData,
    __iter: *mut unique_ptr_SerializationData,
) -> *mut unique_ptr_SerializationData {
    __rewrap_iter_5107(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_beef(
    __orig_iter: *mut *mut AsyncContext,
    __iter: *mut *mut AsyncContext,
) -> *mut *mut AsyncContext {
    __rewrap_iter_8dc1(__orig_iter, __iter)
}
