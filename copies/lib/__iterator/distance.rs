// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/distance.h

use crate::lib::__hash_table::{
    __hash_const_iterator___hash_node_usize_void_ptr_ptr,
    op_ne___hash_const_iterator___hash_node_usize_void_ptr_ptr_ref,
};
use crate::lib::__iterator::wrap_iter::{__wrap_iter_i8_ptr, op_sub_i8_ptr};
use crate::lib::third_party::abseil_cpp::absl::types::source_location::SourceLocation;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;

#[inline]
pub unsafe fn __distance_i8_ptr_0(__first: *mut i8, __last: *mut i8) -> isize { rt::ptr_diff(__last, __first) }

#[inline]
pub unsafe fn __distance_const_SourceLocation_ptr_0(
    __first: *const SourceLocation,
    __last: *const SourceLocation,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_Payload_ptr_0(__first: *const Payload, __last: *const Payload) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_i8_ptr_0(__first: *const i8, __last: *const i8) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_i8_ptr_0(__first: __wrap_iter_i8_ptr, __last: __wrap_iter_i8_ptr) -> isize {
    op_sub_i8_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_5e47(
    mut __first: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
    __last: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
) -> isize {
    let mut r: isize = 0;
    while op_ne___hash_const_iterator___hash_node_usize_void_ptr_ptr_ref(__first, __last) {
        r = r.wrapping_add(1);
        __hash_const_iterator___hash_node_usize_void_ptr_ptr::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn distance_i8_ptr(__first: *mut i8, __last: *mut i8) -> isize { __distance_i8_ptr_0(__first, __last) }

#[inline]
pub unsafe fn distance_const_SourceLocation_ptr(
    __first: *const SourceLocation,
    __last: *const SourceLocation,
) -> isize {
    __distance_const_SourceLocation_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_Payload_ptr(__first: *const Payload, __last: *const Payload) -> isize {
    __distance_const_Payload_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_i8_ptr(__first: *const i8, __last: *const i8) -> isize {
    __distance_const_i8_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_a984(
    __first: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
    __last: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
) -> isize {
    __distance_5e47(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_i8_ptr(__first: __wrap_iter_i8_ptr, __last: __wrap_iter_i8_ptr) -> isize {
    __distance___wrap_iter_i8_ptr_0(__first, __last)
}
