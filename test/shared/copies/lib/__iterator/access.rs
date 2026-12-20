// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/access.h

use crate::lib::__iterator::wrap_iter::__wrap_iter_const_string_ptr;
use crate::lib::__vector::vector::vector_string;

#[inline]
pub unsafe fn begin_i8_2(__array: *mut [i8; 2]) -> *mut i8 { __array as *mut i8 }

#[inline]
pub unsafe fn begin_const_i8_1(__array: *const [i8; 1]) -> *const i8 { __array as *const i8 }

#[inline]
pub unsafe fn begin_const_u32_110(__array: *const [u32; 110]) -> *const u32 { __array as *const u32 }

#[inline]
pub unsafe fn begin_const_u32_1501(__array: *const [u32; 1501]) -> *const u32 { __array as *const u32 }

#[inline]
pub unsafe fn begin_const_u32_403(__array: *const [u32; 403]) -> *const u32 { __array as *const u32 }

#[inline]
pub unsafe fn end_i8_2(__array: *mut [i8; 2]) -> *mut i8 { (__array as *mut i8).add(2) }

#[inline]
pub unsafe fn end_const_u32_110(__array: *const [u32; 110]) -> *const u32 { (__array as *const u32).add(110) }

#[inline]
pub unsafe fn end_const_u32_1501(__array: *const [u32; 1501]) -> *const u32 { (__array as *const u32).add(1501) }

#[inline]
pub unsafe fn end_const_u32_403(__array: *const [u32; 403]) -> *const u32 { (__array as *const u32).add(403) }

#[inline]
pub unsafe fn begin_vector_string(__c: *const vector_string) -> __wrap_iter_const_string_ptr {
    vector_string::__Cr_begin_const_912fb(__c)
}

#[inline]
pub unsafe fn end_vector_string(__c: *const vector_string) -> __wrap_iter_const_string_ptr {
    vector_string::__Cr_end_const_a4519(__c)
}
