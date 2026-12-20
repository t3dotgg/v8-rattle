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
pub unsafe fn __Cr___constexpr_strlen_i8_i8_ptr_48_e2b87(__str: *const i8) -> usize {
    // GCC currently doesn't support __builtin_strlen for heap-allocated memory during constant evaluation.
    // https://gcc.gnu.org/bugzilla/show_bug.cgi?id=70816
    rt::strlen(__str)
}

#[inline]
pub unsafe fn __Cr___constexpr_strlen_i8_i8_ptr_48_7fe2e(__str: *const i8) -> usize {
    // GCC currently doesn't support __builtin_strlen for heap-allocated memory during constant evaluation.
    // https://gcc.gnu.org/bugzilla/show_bug.cgi?id=70816
    rt::strlen(__str)
}

#[inline]
pub unsafe fn __constexpr_memchr_const_i8_i8(__str: *const i8, __value: i8, __count: usize) -> *const i8 {
    let value_buffer: i8 = (&raw const __value).read_unaligned();
    rt::memchr(__str as *const rt::c_void, value_buffer as i32, __count) as *const i8
}

#[inline]
pub unsafe fn __constexpr_memmove_i8_const_i8(__dest: *mut i8, __src: *const i8, __n: __element_count) -> *mut i8 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<i8>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_i32_const_i32(__dest: *mut i32, __src: *const i32, __n: __element_count) -> *mut i32 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<i32>()));
    __dest
}
