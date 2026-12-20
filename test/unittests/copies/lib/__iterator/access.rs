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

use crate::lib::__iterator::access::{__Cr_begin_T_23_2e67b, __Cr_end_T_28_45b61};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::array::__Cr_array_8103f;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;

#[inline]
pub unsafe fn begin_array_u8_0(__c: __Cr_array_8103f<u8, 1>) -> __wrap_iter<*const u8> {
    // --------
    __c.begin_const()
}

#[inline]
pub unsafe fn begin_string(__c: *const basic_string<i8>) -> __wrap_iter<*const i8> {
    // --------
    <basic_string<i8>>::__Cr_begin_const_a7072(__c)
}

#[inline]
pub unsafe fn begin_string_view(__c: basic_string_view<i8, char_traits_i8>) -> __wrap_iter<*const i8> {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn end_array_u8_0(__c: __Cr_array_8103f<u8, 1>) -> __wrap_iter<*const u8> {
    // --------
    __c.end_const()
}

#[inline]
pub unsafe fn end_string(__c: *const basic_string<i8>) -> __wrap_iter<*const i8> {
    // --------
    <basic_string<i8>>::__Cr_end_const_83253(__c)
}

#[inline]
pub unsafe fn end_string_view(__c: basic_string_view<i8, char_traits_i8>) -> __wrap_iter<*const i8> {
    // --------
    __c.end()
}

#[inline]
pub unsafe fn cbegin_usize_array(__c: *const [usize; 5]) -> *const usize { __Cr_begin_T_23_2e67b::<usize, 5>(__c) }

#[inline]
pub unsafe fn cend_usize_array(__c: *const [usize; 5]) -> *const usize { __Cr_end_T_28_45b61::<usize, 5>(__c) }
