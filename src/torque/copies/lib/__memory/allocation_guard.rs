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

use crate::src::torque::copies::lib::__memory::allocator::{
    allocator_LocationReference, allocator___list_node_Block_void_ptr, allocator_de51,
};
use crate::src::torque::copies::lib::__memory::allocator_traits::{allocator_traits_133e, allocator_traits_6e03};
use crate::src::torque::copies::lib::__memory::shared_ptr::__shared_ptr_emplace_ca6a;
use crate::src::torque::copies::lib::list::__list_node_Block_void_ptr;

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
pub struct __allocation_guard_ca2b {
    pub __alloc_: allocator___list_node_Block_void_ptr,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_Block_void_ptr,
}

impl rt::Destroy for __allocation_guard_ca2b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_ca2b) { __allocation_guard_ca2b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_7845 {
    pub __alloc_: allocator_de51,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_ca6a,
}

impl rt::Destroy for __allocation_guard_7845 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_7845) { __allocation_guard_7845::dtor(this) }
}

impl __allocation_guard_ca2b {
    #[inline]
    pub unsafe fn ctor_f23e(this: *mut Self, __alloc: allocator___list_node_Block_void_ptr, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_6e03::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_7845 {
    #[inline]
    pub unsafe fn ctor_allocator_LocationReference(this: *mut Self, __alloc: allocator_LocationReference, __n: usize) {
        _ = allocator_de51::new_LocationReference(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_133e::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_ca2b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_7845 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_ca2b {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_Block_void_ptr {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_Block_void_ptr>();
        tmp
    }
}

impl __allocation_guard_7845 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_ca6a {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_ca6a>();
        tmp
    }
}

impl __allocation_guard_ca2b {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_Block_void_ptr { (*this).__ptr_ }
}

impl __allocation_guard_7845 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_ca6a { (*this).__ptr_ }
}

impl __allocation_guard_ca2b {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_6e03::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_7845 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_133e::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}
