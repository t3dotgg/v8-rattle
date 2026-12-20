//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/temp_value.h

use crate::lib::__memory::allocator::allocator_string;
use crate::lib::__memory::allocator_traits::allocator_traits_allocator_string;
use crate::lib::string::string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_string_allocator_string {
    pub __v: string,
    pub __a: *mut allocator_string,
}

impl rt::Destroy for __temp_value_string_allocator_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut __temp_value_string_allocator_string) {
        __temp_value_string_allocator_string::dtor(this)
    }
}

impl __temp_value_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr___addr_8dadf(this: *mut Self) -> *mut string { &raw mut (*this).__v }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        allocator_traits_allocator_string::__Cr_destroy_string_0_allocator_string_ref_string_ptr_372_d37c8(
            *(*this).__a,
            Self::__Cr___addr_8dadf(this),
        );
    }
}
