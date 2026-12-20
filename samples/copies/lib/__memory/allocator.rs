// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator.h

use crate::lib::__new::exceptions::__throw_bad_array_new_length;
use crate::samples::copies::lib::__memory::allocator_traits::allocator_traits_2342;
use crate::samples::copies::lib::__memory::shared_ptr::__shared_ptr_emplace_DefaultPlatform_7fc4;
use crate::samples::copies::lib::__new::allocate::{__libcpp_allocate_a652, __libcpp_deallocate_c011};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DefaultPlatform {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_51e4 {
    pub _empty: u8,
}

impl allocator_51e4 {
    #[inline]
    pub unsafe fn new_DefaultPlatform(p1: allocator_DefaultPlatform) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_DefaultPlatform_7fc4 {
        if __n > allocator_traits_2342::max_size_6a60(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a652(__n, align_of::<__shared_ptr_emplace_DefaultPlatform_7fc4>())
    }

    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_DefaultPlatform_7fc4, __n: usize) {
        __libcpp_deallocate_c011(__p, __n, align_of::<__shared_ptr_emplace_DefaultPlatform_7fc4>());
    }
}
