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

use crate::src::d8::copies::lib::__memory::allocator::{
    allocator_15ed, allocator_18a9, allocator_44cb, allocator_985a, allocator_AsyncHooksWrap,
    allocator_DelayedTaskRunner, allocator_ModuleEmbedderData, allocator_PAInSandboxAllocator, allocator_Worker,
    allocator_c19e,
};
use crate::src::d8::copies::lib::__memory::allocator_traits::{
    allocator_traits_21f0, allocator_traits_514f, allocator_traits_937a, allocator_traits_cfd5, allocator_traits_f876,
};
use crate::src::d8::copies::lib::__memory::shared_ptr::{
    __shared_ptr_emplace_1142, __shared_ptr_emplace_53f5, __shared_ptr_emplace_9352,
    __shared_ptr_emplace_AsyncHooksWrap_2d72, __shared_ptr_emplace_Worker_allocator_Worker,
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
pub struct __allocation_guard_5d59 {
    pub __alloc_: allocator_44cb,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_53f5,
}

impl rt::Destroy for __allocation_guard_5d59 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_5d59) { __allocation_guard_5d59::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_b117 {
    pub __alloc_: allocator_c19e,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_AsyncHooksWrap_2d72,
}

impl rt::Destroy for __allocation_guard_b117 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_b117) { __allocation_guard_b117::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_7c30 {
    pub __alloc_: allocator_15ed,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_9352,
}

impl rt::Destroy for __allocation_guard_7c30 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_7c30) { __allocation_guard_7c30::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_0420 {
    pub __alloc_: allocator_18a9,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_1142,
}

impl rt::Destroy for __allocation_guard_0420 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_0420) { __allocation_guard_0420::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_3527 {
    pub __alloc_: allocator_985a,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_Worker_allocator_Worker,
}

impl rt::Destroy for __allocation_guard_3527 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_3527) { __allocation_guard_3527::dtor(this) }
}

impl __allocation_guard_5d59 {
    #[inline]
    pub unsafe fn ctor_allocator_ModuleEmbedderData(
        this: *mut Self,
        __alloc: allocator_ModuleEmbedderData,
        __n: usize,
    ) {
        _ = allocator_44cb::new_ModuleEmbedderData(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_937a::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_b117 {
    #[inline]
    pub unsafe fn ctor_allocator_AsyncHooksWrap(this: *mut Self, __alloc: allocator_AsyncHooksWrap, __n: usize) {
        _ = allocator_c19e::new_AsyncHooksWrap(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_514f::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_7c30 {
    #[inline]
    pub unsafe fn ctor_allocator_DelayedTaskRunner(this: *mut Self, __alloc: allocator_DelayedTaskRunner, __n: usize) {
        _ = allocator_15ed::new_DelayedTaskRunner(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_f876::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_0420 {
    #[inline]
    pub unsafe fn ctor_allocator_PAInSandboxAllocator(
        this: *mut Self,
        __alloc: allocator_PAInSandboxAllocator,
        __n: usize,
    ) {
        _ = allocator_18a9::new_PAInSandboxAllocator(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_cfd5::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_3527 {
    #[inline]
    pub unsafe fn ctor_allocator_Worker(this: *mut Self, __alloc: allocator_Worker, __n: usize) {
        _ = allocator_985a::new_Worker(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_21f0::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_5d59 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_b117 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_7c30 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_0420 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_3527 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_5d59 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_53f5 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_53f5>();
        tmp
    }
}

impl __allocation_guard_b117 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_AsyncHooksWrap_2d72 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_AsyncHooksWrap_2d72>();
        tmp
    }
}

impl __allocation_guard_7c30 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_9352 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_9352>();
        tmp
    }
}

impl __allocation_guard_0420 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_1142 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_1142>();
        tmp
    }
}

impl __allocation_guard_3527 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_Worker_allocator_Worker {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_Worker_allocator_Worker>();
        tmp
    }
}

impl __allocation_guard_5d59 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_53f5 { (*this).__ptr_ }
}

impl __allocation_guard_b117 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_AsyncHooksWrap_2d72 { (*this).__ptr_ }
}

impl __allocation_guard_7c30 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_9352 { (*this).__ptr_ }
}

impl __allocation_guard_0420 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_1142 { (*this).__ptr_ }
}

impl __allocation_guard_3527 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_Worker_allocator_Worker { (*this).__ptr_ }
}

impl __allocation_guard_5d59 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_937a::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_b117 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_514f::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_7c30 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_f876::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_0420 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_cfd5::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_3527 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_21f0::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}
