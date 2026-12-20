//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/temp_value.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits_allocator_string;
use crate::lib::__memory::temp_value::__temp_value;
use crate::lib::string::basic_string;

impl __temp_value<basic_string<i8>> {
    #[inline]
    pub unsafe fn __Cr_ctor_string_allocator_string_ref_string_ref_47_86fdf(
        this: *mut Self,
        __alloc: *mut allocator<basic_string<i8>>,
        __args: *mut basic_string<i8>,
    ) {
        (*this).__a = __alloc;
        allocator_traits_allocator_string::__Cr_construct_T_string_ptr_string_ref_361_1effb(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }
}
