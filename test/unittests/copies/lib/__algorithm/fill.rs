//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/fill.h

use crate::lib::__iterator::wrap_iter::__wrap_iter_i8_ptr;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_u16_ptr_d44c5, __wrap_iter_u8_ptr, op_sub_i8_ptr, op_sub_u8_ptr,
};
use crate::test_::unittests::copies::lib::__algorithm::fill_n::{
    __fill_n___wrap_iter_i8_ptr_isize_i8_0, __fill_n___wrap_iter_u16_ptr_isize_u16_0,
    __fill_n___wrap_iter_u8_ptr_isize_u8_0, __fill_n_u32_ptr_isize_i32_0,
};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::op_sub_u16_ptr;

#[inline]
pub unsafe fn __fill___wrap_iter_i8_ptr_i8_0(
    __first: __wrap_iter_i8_ptr,
    __last: __wrap_iter_i8_ptr,
    __value: *const i8,
) -> __wrap_iter_i8_ptr {
    __fill_n___wrap_iter_i8_ptr_isize_i8_0(__first, op_sub_i8_ptr(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill___wrap_iter_u8_ptr_u8_0(
    __first: __wrap_iter_u8_ptr,
    __last: __wrap_iter_u8_ptr,
    __value: *const u8,
) -> __wrap_iter_u8_ptr {
    __fill_n___wrap_iter_u8_ptr_isize_u8_0(__first, op_sub_u8_ptr(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill___wrap_iter_u16_ptr_u16_0(
    __first: __Cr___wrap_iter_u16_ptr_d44c5,
    __last: __Cr___wrap_iter_u16_ptr_d44c5,
    __value: *const u16,
) -> __Cr___wrap_iter_u16_ptr_d44c5 {
    __fill_n___wrap_iter_u16_ptr_isize_u16_0(__first, op_sub_u16_ptr(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_u32_ptr_i32_0(__first: *mut u32, __last: *mut u32, __value: *const i32) -> *mut u32 {
    __fill_n_u32_ptr_isize_i32_0(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn fill___wrap_iter_i8_ptr_i8(__first: __wrap_iter_i8_ptr, __last: __wrap_iter_i8_ptr, __value: *const i8) {
    __fill___wrap_iter_i8_ptr_i8_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill___wrap_iter_u8_ptr_u8(__first: __wrap_iter_u8_ptr, __last: __wrap_iter_u8_ptr, __value: *const u8) {
    __fill___wrap_iter_u8_ptr_u8_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill___wrap_iter_u16_ptr_u16(
    __first: __Cr___wrap_iter_u16_ptr_d44c5,
    __last: __Cr___wrap_iter_u16_ptr_d44c5,
    __value: *const u16,
) {
    __fill___wrap_iter_u16_ptr_u16_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_u32_ptr_i32(__first: *mut u32, __last: *mut u32, __value: *const i32) {
    __fill_u32_ptr_i32_0(__first, __last, __value);
}
