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

use crate::test_::common::copies::lib::__memory::allocator::{
    allocator_1f49, allocator_5014, allocator_7bf0, allocator_AsyncFuzzerResolver, allocator_FrontendChannelImpl,
    allocator_FuncData, allocator_ManagedData, allocator_TestResolver, allocator___list_node_vector_u16_void_ptr,
    allocator_a1d9, allocator_c02a, allocator_f4e8,
};
use crate::test_::common::copies::lib::__memory::allocator_traits::{
    allocator_traits_7cab, allocator_traits_7fbd, allocator_traits_a4d0, allocator_traits_cea6, allocator_traits_db7a,
    allocator_traits_e0e0, allocator_traits_f9c6,
};
use crate::test_::common::copies::lib::__memory::shared_ptr::{
    __shared_ptr_emplace_FuncData_allocator_FuncData, __shared_ptr_emplace_ManagedData_b81a,
    __shared_ptr_emplace_TestResolver_7f9d, __shared_ptr_emplace_ddb2, __shared_ptr_emplace_f0f1,
};
use crate::test_::common::copies::lib::list::{__list_node_pair_i8_const_i8_ptr_void_ptr, __list_node_vector_u16_void_ptr};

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
pub struct __allocation_guard_fb3b {
    pub __alloc_: allocator_c02a,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_pair_i8_const_i8_ptr_void_ptr,
}

impl rt::Destroy for __allocation_guard_fb3b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_fb3b) { __allocation_guard_fb3b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_25a0 {
    pub __alloc_: allocator___list_node_vector_u16_void_ptr,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_vector_u16_void_ptr,
}

impl rt::Destroy for __allocation_guard_25a0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_25a0) { __allocation_guard_25a0::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_92ce {
    pub __alloc_: allocator_a1d9,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_ddb2,
}

impl rt::Destroy for __allocation_guard_92ce {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_92ce) { __allocation_guard_92ce::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_a78a {
    pub __alloc_: allocator_f4e8,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_f0f1,
}

impl rt::Destroy for __allocation_guard_a78a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_a78a) { __allocation_guard_a78a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_edcf {
    pub __alloc_: allocator_1f49,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_TestResolver_7f9d,
}

impl rt::Destroy for __allocation_guard_edcf {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_edcf) { __allocation_guard_edcf::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_abbc {
    pub __alloc_: allocator_5014,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_FuncData_allocator_FuncData,
}

impl rt::Destroy for __allocation_guard_abbc {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_abbc) { __allocation_guard_abbc::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_8f39 {
    pub __alloc_: allocator_7bf0,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_ManagedData_b81a,
}

impl rt::Destroy for __allocation_guard_8f39 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_8f39) { __allocation_guard_8f39::dtor(this) }
}

impl __allocation_guard_fb3b {
    #[inline]
    pub unsafe fn ctor_feb9(this: *mut Self, __alloc: allocator_c02a, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_7fbd::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_25a0 {
    #[inline]
    pub unsafe fn ctor_2d3e(this: *mut Self, __alloc: allocator___list_node_vector_u16_void_ptr, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_7cab::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_92ce {
    #[inline]
    pub unsafe fn ctor_allocator_FrontendChannelImpl(
        this: *mut Self,
        __alloc: allocator_FrontendChannelImpl,
        __n: usize,
    ) {
        _ = allocator_a1d9::new_FrontendChannelImpl(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_a4d0::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_a78a {
    #[inline]
    pub unsafe fn ctor_allocator_AsyncFuzzerResolver(
        this: *mut Self,
        __alloc: allocator_AsyncFuzzerResolver,
        __n: usize,
    ) {
        _ = allocator_f4e8::new_AsyncFuzzerResolver(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_e0e0::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_edcf {
    #[inline]
    pub unsafe fn ctor_allocator_TestResolver(this: *mut Self, __alloc: allocator_TestResolver, __n: usize) {
        _ = allocator_1f49::new_TestResolver(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_f9c6::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_abbc {
    #[inline]
    pub unsafe fn ctor_allocator_FuncData(this: *mut Self, __alloc: allocator_FuncData, __n: usize) {
        _ = allocator_5014::new_FuncData(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_db7a::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_8f39 {
    #[inline]
    pub unsafe fn ctor_allocator_ManagedData(this: *mut Self, __alloc: allocator_ManagedData, __n: usize) {
        _ = allocator_7bf0::new_ManagedData(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_cea6::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_fb3b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_25a0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_92ce {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_a78a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_edcf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_abbc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_8f39 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_fb3b {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_pair_i8_const_i8_ptr_void_ptr {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_pair_i8_const_i8_ptr_void_ptr>();
        tmp
    }
}

impl __allocation_guard_25a0 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_vector_u16_void_ptr {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_vector_u16_void_ptr>();
        tmp
    }
}

impl __allocation_guard_92ce {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_ddb2 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_ddb2>();
        tmp
    }
}

impl __allocation_guard_a78a {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_f0f1 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_f0f1>();
        tmp
    }
}

impl __allocation_guard_edcf {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_TestResolver_7f9d {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_TestResolver_7f9d>();
        tmp
    }
}

impl __allocation_guard_abbc {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_FuncData_allocator_FuncData {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_FuncData_allocator_FuncData>();
        tmp
    }
}

impl __allocation_guard_8f39 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_ManagedData_b81a {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_ManagedData_b81a>();
        tmp
    }
}

impl __allocation_guard_fb3b {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_pair_i8_const_i8_ptr_void_ptr { (*this).__ptr_ }
}

impl __allocation_guard_25a0 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_vector_u16_void_ptr { (*this).__ptr_ }
}

impl __allocation_guard_92ce {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_ddb2 { (*this).__ptr_ }
}

impl __allocation_guard_a78a {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_f0f1 { (*this).__ptr_ }
}

impl __allocation_guard_edcf {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_TestResolver_7f9d { (*this).__ptr_ }
}

impl __allocation_guard_abbc {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_FuncData_allocator_FuncData { (*this).__ptr_ }
}

impl __allocation_guard_8f39 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_ManagedData_b81a { (*this).__ptr_ }
}

impl __allocation_guard_fb3b {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_7fbd::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_25a0 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_7cab::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_92ce {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_a4d0::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_a78a {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_e0e0::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_edcf {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_f9c6::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_abbc {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_db7a::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_8f39 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_cea6::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}
