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

use crate::lib::__memory::allocator::allocator_usize;
use crate::test_::cctest::copies::lib::__memory::allocator::{
    allocator_3a3d, allocator_62a5, allocator_7ea1, allocator_CustomInSandboxAllocator, allocator_DummyAllocator,
    allocator_MetricsRecorder, allocator_NullptrAllocator, allocator_Resolver, allocator_b803, allocator_cd3f,
    allocator_db56,
};
use crate::test_::cctest::copies::lib::__memory::allocator_traits::{
    allocator_traits_47e2, allocator_traits_5254, allocator_traits_5296, allocator_traits_6125, allocator_traits_6389,
    allocator_traits_d444,
};
use crate::test_::cctest::copies::lib::__memory::shared_ptr::{
    __shared_ptr_emplace_DummyAllocator_319b, __shared_ptr_emplace_MetricsRecorder_fc58,
    __shared_ptr_emplace_NullptrAllocator_99a0, __shared_ptr_emplace_Resolver_allocator_Resolver,
    __shared_ptr_emplace_e341, __shared_ptr_emplace_usize_allocator_usize,
};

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
pub struct __allocation_guard_aa61 {
    pub __alloc_: allocator_7ea1,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_MetricsRecorder_fc58,
}

impl rt::Destroy for __allocation_guard_aa61 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_aa61) { __allocation_guard_aa61::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_feac {
    pub __alloc_: allocator_b803,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_e341,
}

impl rt::Destroy for __allocation_guard_feac {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_feac) { __allocation_guard_feac::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_ea07 {
    pub __alloc_: allocator_cd3f,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_DummyAllocator_319b,
}

impl rt::Destroy for __allocation_guard_ea07 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_ea07) { __allocation_guard_ea07::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_1b79 {
    pub __alloc_: allocator_3a3d,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_NullptrAllocator_99a0,
}

impl rt::Destroy for __allocation_guard_1b79 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_1b79) { __allocation_guard_1b79::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_79f8 {
    pub __alloc_: allocator_62a5,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_Resolver_allocator_Resolver,
}

impl rt::Destroy for __allocation_guard_79f8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_79f8) { __allocation_guard_79f8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_af5b {
    pub __alloc_: allocator_db56,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_usize_allocator_usize,
}

impl rt::Destroy for __allocation_guard_af5b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_af5b) { __allocation_guard_af5b::dtor(this) }
}

impl __allocation_guard_aa61 {
    #[inline]
    pub unsafe fn ctor_allocator_MetricsRecorder(this: *mut Self, __alloc: allocator_MetricsRecorder, __n: usize) {
        _ = allocator_7ea1::new_MetricsRecorder(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_6125::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_feac {
    #[inline]
    pub unsafe fn ctor_b179(this: *mut Self, __alloc: allocator_CustomInSandboxAllocator, __n: usize) {
        _ = allocator_b803::new_CustomInSandboxAllocator(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_d444::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_ea07 {
    #[inline]
    pub unsafe fn ctor_allocator_DummyAllocator(this: *mut Self, __alloc: allocator_DummyAllocator, __n: usize) {
        _ = allocator_cd3f::new_DummyAllocator(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_6389::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_1b79 {
    #[inline]
    pub unsafe fn ctor_allocator_NullptrAllocator(this: *mut Self, __alloc: allocator_NullptrAllocator, __n: usize) {
        _ = allocator_3a3d::new_NullptrAllocator(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_5254::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_79f8 {
    #[inline]
    pub unsafe fn ctor_allocator_Resolver(this: *mut Self, __alloc: allocator_Resolver, __n: usize) {
        _ = allocator_62a5::new_Resolver(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_5296::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_af5b {
    #[inline]
    pub unsafe fn ctor_allocator_usize(this: *mut Self, __alloc: allocator_usize, __n: usize) {
        _ = allocator_db56::new_usize(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_47e2::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_aa61 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_feac {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_ea07 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_1b79 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_79f8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_af5b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_aa61 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_MetricsRecorder_fc58 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_MetricsRecorder_fc58>();
        tmp
    }
}

impl __allocation_guard_feac {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_e341 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_e341>();
        tmp
    }
}

impl __allocation_guard_ea07 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_DummyAllocator_319b {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_DummyAllocator_319b>();
        tmp
    }
}

impl __allocation_guard_1b79 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_NullptrAllocator_99a0 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_NullptrAllocator_99a0>();
        tmp
    }
}

impl __allocation_guard_79f8 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_Resolver_allocator_Resolver {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_Resolver_allocator_Resolver>();
        tmp
    }
}

impl __allocation_guard_af5b {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_usize_allocator_usize {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_usize_allocator_usize>();
        tmp
    }
}

impl __allocation_guard_aa61 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_MetricsRecorder_fc58 { (*this).__ptr_ }
}

impl __allocation_guard_feac {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_e341 { (*this).__ptr_ }
}

impl __allocation_guard_ea07 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_DummyAllocator_319b { (*this).__ptr_ }
}

impl __allocation_guard_1b79 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_NullptrAllocator_99a0 { (*this).__ptr_ }
}

impl __allocation_guard_79f8 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_Resolver_allocator_Resolver { (*this).__ptr_ }
}

impl __allocation_guard_af5b {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_usize_allocator_usize { (*this).__ptr_ }
}

impl __allocation_guard_aa61 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_6125::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_feac {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_d444::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_ea07 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_6389::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_1b79 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_5254::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_79f8 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_5296::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_af5b {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_47e2::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}
