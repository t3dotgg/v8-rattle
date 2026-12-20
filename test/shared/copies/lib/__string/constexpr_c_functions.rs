//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__string/constexpr_c_functions.h

use crate::lib::__utility::element_count::__element_count;

#[inline]
pub unsafe fn __constexpr_memchr_i8_i8(__str: *mut i8, __value: i8, __count: usize) -> *mut i8 {
    let value_buffer: i8 = (&raw const __value).read_unaligned();
    rt::memchr(__str as *const rt::c_void, value_buffer as i32, __count) as *mut i8
}

#[inline]
pub unsafe fn __constexpr_memmove_i8_i8(__dest: *mut i8, __src: *mut i8, __n: __element_count) -> *mut i8 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<i8>()));
    __dest
}
