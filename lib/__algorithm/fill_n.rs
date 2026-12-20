//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/fill_n.h

use crate::lib::__utility::convert_to_integral::__Cr___convert_to_integral_usize_6934c;

#[inline]
pub unsafe fn __fill_n_i8_ptr_usize_i8_0(mut __first: *mut i8, mut __n: usize, __value: *const i8) -> *mut i8 {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_i32_ptr_usize_i32_0(mut __first: *mut i32, mut __n: usize, __value: *const i32) -> *mut i32 {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn fill_n_i8_ptr_usize_i8(__first: *mut i8, __n: usize, __value: *const i8) -> *mut i8 {
    __fill_n_i8_ptr_usize_i8_0(__first, __Cr___convert_to_integral_usize_6934c(__n), __value)
}

#[inline]
pub unsafe fn fill_n_i32_ptr_usize_i32(__first: *mut i32, __n: usize, __value: *const i32) -> *mut i32 {
    __fill_n_i32_ptr_usize_i32_0(__first, __Cr___convert_to_integral_usize_6934c(__n), __value)
}
