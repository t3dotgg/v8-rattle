// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator_traits.h

use crate::include::cppgc::default_platform::DefaultPlatform;
use crate::lib::__memory::allocator::allocator_3c13;
use crate::lib::__memory::allocator_traits::allocator_traits_eb5f;
use crate::lib::__utility::pair::pair_const_string_string;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, tuple};
use crate::samples::copies::lib::__memory::allocator::{allocator_51e4, allocator_DefaultPlatform};
use crate::samples::copies::lib::__memory::construct_at::{
    __construct_at_414c, __construct_at_DefaultPlatform_42f1, __destroy_at_DefaultPlatform,
};
use crate::samples::copies::lib::__memory::shared_ptr::__shared_ptr_emplace_DefaultPlatform_7fc4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_DefaultPlatform {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_2342 {
    pub _empty: u8,
}

impl allocator_traits_2342 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_51e4, __n: usize) -> *mut __shared_ptr_emplace_DefaultPlatform_7fc4 {
        allocator_51e4::allocate(__a, __n)
    }

    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_51e4,
        __p: *mut __shared_ptr_emplace_DefaultPlatform_7fc4,
        __n: usize,
    ) {
        allocator_51e4::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_DefaultPlatform {
    #[inline]
    pub unsafe fn construct_DefaultPlatform_0(p1: allocator_DefaultPlatform, __p: *mut DefaultPlatform) {
        __construct_at_DefaultPlatform_42f1(__p);
    }
}

impl allocator_traits_eb5f {
    #[inline]
    pub unsafe fn construct_fec4(
        p1: allocator_3c13,
        __p: *mut pair_const_string_string,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        __construct_at_414c(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_allocator_DefaultPlatform {
    #[inline]
    pub unsafe fn destroy_DefaultPlatform_0(p1: allocator_DefaultPlatform, __p: *mut DefaultPlatform) {
        __destroy_at_DefaultPlatform(__p);
    }
}

impl allocator_traits_2342 {
    #[inline]
    pub unsafe fn max_size_6a60(p1: allocator_51e4) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_DefaultPlatform_7fc4>()
    }
}
