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

use crate::lib::__memory::allocation_guard::{__Cr___allocation_guard_ca2b_5ca2b, __allocation_guard_7845};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::{allocator_traits_133e, allocator_traits_6e03};
use crate::lib::__memory::shared_ptr::__shared_ptr_emplace;
use crate::lib::list::__list_node;
use crate::src::torque::cfg::Block;
use crate::src::torque::implementation_visitor::LocationReference;

/// Helper class to allocate memory using an Allocator in an exception safe
/// manner.
///
/// The intended usage of this class is as follows:
///
/// 0
/// 1     __allocation_guard<SomeAllocator> guard(alloc, 10);
/// 2     do_some_initialization_that_may_throw(guard.__get());
/// 3     save_allocated_pointer_in_a_noexcept_operation(guard.__release_ptr());
/// 4
///
/// If line (2) throws an exception during initialization of the memory, the
/// guard's destructor will be called, and the memory will be released using
/// Allocator deallocation. Otherwise, we release the memory from the guard on
/// line (3) in an operation that can't throw -- after that, the guard is not
/// responsible for the memory anymore.
///
/// This is similar to a unique_ptr, except it's easier to use with a
/// custom allocator.
impl rt::Destroy for __Cr___allocation_guard_ca2b_5ca2b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___allocation_guard_ca2b_5ca2b) {
        __Cr___allocation_guard_ca2b_5ca2b::__Cr_dtor_8ad17(this)
    }
}

impl rt::Destroy for __allocation_guard_7845 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_7845) { __allocation_guard_7845::__Cr_dtor_8ad17(this) }
}

impl __Cr___allocation_guard_ca2b_5ca2b {
    #[inline]
    pub unsafe fn ctor_f23e(this: *mut Self, __alloc: allocator<__list_node<Block>>, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_6e03::__Cr_allocate_T_usize_3aed9(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_7845 {
    #[inline]
    pub unsafe fn ctor_allocator_LocationReference(this: *mut Self, __alloc: allocator<LocationReference>, __n: usize) {
        _ = allocator::<__shared_ptr_emplace<LocationReference>>::new::<LocationReference>(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_133e::__Cr_allocate_T_usize_3aed9(&raw mut (*this).__alloc_, (*this).__n_);
    }
}
