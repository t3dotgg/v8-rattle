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
use crate::lib::__memory::allocator_traits::allocator_traits_allocator_string;
use crate::lib::string::string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_string {
    pub __alloc_: *mut allocator_string,
    pub __s_: usize,
}

impl __allocator_destructor_allocator_string {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut string) {
        allocator_traits_allocator_string::__Cr_deallocate_allocator_string_ref_string_ptr_usize_77d68(
            (*this).__alloc_,
            __p,
            (*this).__s_,
        );
    }
}
