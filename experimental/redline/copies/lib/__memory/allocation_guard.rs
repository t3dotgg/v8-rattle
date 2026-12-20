// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocation_guard.h

use crate::experimental::redline::copies::lib::__memory::allocator::{allocator_44b7, allocator_RarityState};
use crate::experimental::redline::copies::lib::__memory::allocator_traits::allocator_traits_ca09;
use crate::experimental::redline::copies::lib::__memory::shared_ptr::__shared_ptr_emplace_RarityState_a663;

// Helper class to allocate memory using an Allocator in an exception safe
// manner.
//
// The intended usage of this class is as follows:
//
// 0
// 1     __allocation_guard<SomeAllocator> guard(alloc, 10);
// 2     do_some_initialization_that_may_throw(guard.__get());
// 3     save_allocated_pointer_in_a_noexcept_operation(guard.__release_ptr());
// 4
//
// If line (2) throws an exception during initialization of the memory, the
// guard's destructor will be called, and the memory will be released using
// Allocator deallocation. Otherwise, we release the memory from the guard on
// line (3) in an operation that can't throw -- after that, the guard is not
// responsible for the memory anymore.
//
// This is similar to a unique_ptr, except it's easier to use with a
// custom allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_cfb1 {
    pub __alloc_: allocator_44b7,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_RarityState_a663,
}

impl rt::Destroy for __allocation_guard_cfb1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_cfb1) { __allocation_guard_cfb1::dtor(this) }
}

impl __allocation_guard_cfb1 {
    #[inline]
    pub unsafe fn ctor_allocator_RarityState(this: *mut Self, __alloc: allocator_RarityState, __n: usize) {
        _ = allocator_44b7::new_RarityState(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_ca09::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }

    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_RarityState_a663 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_RarityState_a663>();
        tmp
    }

    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_RarityState_a663 { (*this).__ptr_ }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_ca09::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}
