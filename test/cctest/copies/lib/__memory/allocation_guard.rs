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

use crate::lib::__memory::allocation_guard::{
    __allocation_guard_1b79, __allocation_guard_79f8, __allocation_guard_aa61, __allocation_guard_af5b,
    __allocation_guard_ea07, __allocation_guard_feac,
};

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
impl rt::Destroy for __allocation_guard_aa61 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_aa61) { __allocation_guard_aa61::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_feac {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_feac) { __allocation_guard_feac::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_ea07 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_ea07) { __allocation_guard_ea07::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_1b79 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_1b79) { __allocation_guard_1b79::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_79f8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_79f8) { __allocation_guard_79f8::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_af5b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_af5b) { __allocation_guard_af5b::__Cr_dtor_5aaf1(this) }
}
