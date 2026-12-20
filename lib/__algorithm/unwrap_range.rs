//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_range.h

use crate::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_const_i8_ptr_0f4a, __rewrap_iter_const_i8_ptr_cfce, __unwrap_iter_const_i8_ptr_cc25,
    __unwrap_iter_const_i8_ptr_e0fc, __unwrap_iter_d85f,
};
use crate::lib::__hash_table::__hash_const_iterator___hash_node_usize_void_ptr_ptr;
use crate::lib::__utility::pair::{pair_8bd9, pair_const_i8_ptr_const_i8_ptr};

#[inline]
pub unsafe fn __Cr___unwrap_range_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_35_a5f6a(
    __first: *const i8,
    __last: *const i8,
) -> pair_const_i8_ptr_const_i8_ptr {
    pair_const_i8_ptr_const_i8_ptr::__Cr_new_const_i8_ptr_const_i8_ptr_0_i8_ptr_ref_i8_ptr_ref_155_f80de(
        __unwrap_iter_const_i8_ptr_e0fc(__first),
        __unwrap_iter_const_i8_ptr_e0fc(__last),
    )
}

#[inline]
pub unsafe fn __Cr___unwrap_range_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_35_9d398(
    __first: *const i8,
    __last: *const i8,
) -> pair_const_i8_ptr_const_i8_ptr {
    pair_const_i8_ptr_const_i8_ptr::__Cr_new_const_i8_ptr_const_i8_ptr_0_i8_ptr_ref_i8_ptr_ref_155_85b68(
        __unwrap_iter_const_i8_ptr_cc25(__first),
        __unwrap_iter_const_i8_ptr_cc25(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_1f14(
    __first: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
    __last: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
) -> pair_8bd9 {
    pair_8bd9::new_8b0d(__unwrap_iter_d85f(__first), __unwrap_iter_d85f(__last))
}

#[inline]
pub unsafe fn __rewrap_range_const_i8_ptr_30ff(__orig_iter: *const i8, __iter: *const i8) -> *const i8 {
    __rewrap_iter_const_i8_ptr_cfce(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_i8_ptr_3250(__orig_iter: *const i8, __iter: *const i8) -> *const i8 {
    __rewrap_iter_const_i8_ptr_0f4a(__orig_iter, __iter)
}
