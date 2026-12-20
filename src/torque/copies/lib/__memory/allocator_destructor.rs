//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator_destructor.h

use crate::lib::__memory::allocator::allocator_string;
use crate::lib::__memory::allocator_destructor::__allocator_destructor_allocator_string;
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__memory::allocator::allocator_Block_ptr;
use crate::src::torque::copies::lib::__memory::allocator_traits::allocator_traits_allocator_Block_ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_Block_ptr {
    pub __alloc_: *mut allocator_Block_ptr,
    pub __s_: usize,
}

impl __allocator_destructor_allocator_string {
    #[inline]
    pub unsafe fn __Cr_new_allocator_string_ref_usize_cbae2(__a: *mut allocator_string, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_allocator_Block_ptr {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_Block_ptr, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }

    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut Block) {
        allocator_traits_allocator_Block_ptr::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}
