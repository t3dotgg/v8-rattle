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
use crate::lib::__memory::temp_value::__temp_value_string_allocator_string;
use crate::lib::string::string;
use crate::test_::common::copies::lib::__memory::allocator::allocator_TestSuite_ptr;
use crate::test_::common::copies::lib::__memory::allocator_traits::allocator_traits_allocator_TestSuite_ptr;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSuite;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_TestSuite_ptr_a8e1 {
    pub __v: *mut TestSuite,
    pub __a: *mut allocator_TestSuite_ptr,
}

impl __temp_value_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr___addr_9f127(this: *mut Self) -> *mut string { &raw mut (*this).__v }
}

impl __temp_value_TestSuite_ptr_a8e1 {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut *mut TestSuite { &raw mut (*this).__v }
}

impl __temp_value_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr_get_38035(this: *mut Self) -> *mut string { Self::__Cr___addr_9f127(this) }
}

impl __temp_value_TestSuite_ptr_a8e1 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut *mut TestSuite { Self::__addr(this) }
}

impl __temp_value_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr_ctor_string_allocator_string_ref_string_ref_47_86fdf(
        this: *mut Self,
        __alloc: *mut allocator_string,
        __args: *mut string,
    ) {
        (*this).__a = __alloc;
        allocator_traits_allocator_string::__Cr_construct_string_string_0_allocator_string_ref_string_ptr_string_ref_361_ca027(*(*this).__a, Self::__Cr___addr_9f127(this), __args);
    }
}

impl __temp_value_TestSuite_ptr_a8e1 {
    #[inline]
    pub unsafe fn ctor_TestSuite_ptr_ref(
        this: *mut Self,
        __alloc: *mut allocator_TestSuite_ptr,
        __args: *mut TestSuite,
    ) {
        (*this).__a = __alloc;
        allocator_traits_allocator_TestSuite_ptr::construct_TestSuite_ptr_7a11(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }
}
