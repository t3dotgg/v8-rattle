//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::lib::string::string;
use crate::src::copies::lib::__utility::pair::pair_i8_ptr_i8_ptr;
use crate::src::copies::lib::__vector::vector::__Cr_vector_u16_afb8d;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_b09d {
    pub first: *const __Cr_vector_u16_afb8d,
    pub second: *const __Cr_vector_u16_afb8d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_usize {
    pub first: string,
    pub second: usize,
}

impl rt::Destroy for pair_string_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_string_usize) { pair_string_usize::dtor(this) }
}

impl pair_string_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

impl pair_i8_ptr_i8_ptr {
    #[inline]
    pub unsafe fn new_i8_ptr_ref_i8_ptr_ref_0(__u1: *mut i8, __u2: *mut i8) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_b09d {
    #[inline]
    pub unsafe fn new_f4e5(__u1: *const __Cr_vector_u16_afb8d, __u2: *const __Cr_vector_u16_afb8d) -> Self {
        Self { first: __u1, second: __u2 }
    }
}
