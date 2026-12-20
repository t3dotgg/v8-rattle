//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/fill.h

use crate::test_::unittests::copies::lib::__algorithm::fill_n::__fill_n_u32_ptr_isize_i32_0;

#[inline]
pub unsafe fn __fill_u32_ptr_i32_0(__first: *mut u32, __last: *mut u32, __value: *const i32) -> *mut u32 {
    __fill_n_u32_ptr_isize_i32_0(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn fill_u32_ptr_i32(__first: *mut u32, __last: *mut u32, __value: *const i32) {
    __fill_u32_ptr_i32_0(__first, __last, __value);
}
