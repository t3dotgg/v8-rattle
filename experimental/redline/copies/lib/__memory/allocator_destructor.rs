//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator_destructor.h

use crate::experimental::redline::copies::lib::__memory::allocator::{
    allocator_Binding, allocator_Scope, allocator_vector_ArgSpec,
};
use crate::experimental::redline::copies::lib::__memory::allocator_traits::{
    allocator_traits_allocator_Binding, allocator_traits_allocator_Scope, allocator_traits_allocator_vector_ArgSpec,
};
use crate::experimental::redline::copies::lib::__vector::vector::vector_ArgSpec;
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::lib::__memory::allocator::allocator_string;
use crate::lib::__memory::allocator_destructor::__allocator_destructor_allocator_string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_Binding {
    pub __alloc_: *mut allocator_Binding,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_Scope {
    pub __alloc_: *mut allocator_Scope,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_vector_ArgSpec {
    pub __alloc_: *mut allocator_vector_ArgSpec,
    pub __s_: usize,
}

impl __allocator_destructor_allocator_Binding {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_Binding, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_allocator_Scope {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_Scope, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_allocator_string {
    #[inline]
    pub unsafe fn __Cr_new_allocator_string_ref_usize_7cc5b(__a: *mut allocator_string, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_allocator_vector_ArgSpec {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_vector_ArgSpec, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_allocator_Binding {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut Binding) {
        allocator_traits_allocator_Binding::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_allocator_Scope {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut Scope) {
        allocator_traits_allocator_Scope::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_allocator_vector_ArgSpec {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut vector_ArgSpec) {
        allocator_traits_allocator_vector_ArgSpec::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}
