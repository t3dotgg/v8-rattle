//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator_destructor.h

use crate::src::d8::async_hooks_wrapper::AsyncContext;
use crate::src::d8::copies::lib::__memory::allocator::allocator_AsyncContext;
use crate::src::d8::copies::lib::__memory::allocator_traits::allocator_traits_allocator_AsyncContext;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_AsyncContext {
    pub __alloc_: *mut allocator_AsyncContext,
    pub __s_: usize,
}

impl __allocator_destructor_allocator_AsyncContext {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_AsyncContext, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }

    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut AsyncContext) {
        allocator_traits_allocator_AsyncContext::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}
