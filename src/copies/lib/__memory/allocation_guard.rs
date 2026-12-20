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
    __Cr___allocation_guard_3a6e_c3a6e, __allocation_guard_0739, __allocation_guard_0839, __allocation_guard_15d9,
    __allocation_guard_17de, __allocation_guard_1be3, __allocation_guard_1d64, __allocation_guard_1d9f,
    __allocation_guard_252f, __allocation_guard_264f, __allocation_guard_27dc, __allocation_guard_3003,
    __allocation_guard_3db0, __allocation_guard_3dfa, __allocation_guard_4097, __allocation_guard_49b3,
    __allocation_guard_5c76, __allocation_guard_6195, __allocation_guard_6806, __allocation_guard_6dd2,
    __allocation_guard_78e4, __allocation_guard_7916, __allocation_guard_7cfb, __allocation_guard_816e,
    __allocation_guard_8590, __allocation_guard_8ee9, __allocation_guard_8fad, __allocation_guard_9210,
    __allocation_guard_9bf3, __allocation_guard_a1fe, __allocation_guard_acf8, __allocation_guard_b26c,
    __allocation_guard_b837, __allocation_guard_bd16, __allocation_guard_c050, __allocation_guard_c080,
    __allocation_guard_c650, __allocation_guard_d2be, __allocation_guard_d683, __allocation_guard_e1d4,
    __allocation_guard_e806, __allocation_guard_ee67, __allocation_guard_f5f4, __allocation_guard_fa51,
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
impl rt::Destroy for __allocation_guard_5c76 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_5c76) { __allocation_guard_5c76::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_8ee9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_8ee9) { __allocation_guard_8ee9::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_b837 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_b837) { __allocation_guard_b837::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_1be3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_1be3) { __allocation_guard_1be3::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_1d64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_1d64) { __allocation_guard_1d64::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_e806 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_e806) { __allocation_guard_e806::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_9bf3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_9bf3) { __allocation_guard_9bf3::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_0739 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_0739) { __allocation_guard_0739::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_8fad {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_8fad) { __allocation_guard_8fad::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_f5f4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_f5f4) { __allocation_guard_f5f4::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_c650 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_c650) { __allocation_guard_c650::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_264f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_264f) { __allocation_guard_264f::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_e1d4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_e1d4) { __allocation_guard_e1d4::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_c050 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_c050) { __allocation_guard_c050::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_8590 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_8590) { __allocation_guard_8590::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_acf8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_acf8) { __allocation_guard_acf8::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_6195 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_6195) { __allocation_guard_6195::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_3003 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_3003) { __allocation_guard_3003::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_49b3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_49b3) { __allocation_guard_49b3::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_17de {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_17de) { __allocation_guard_17de::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_7cfb {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_7cfb) { __allocation_guard_7cfb::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_78e4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_78e4) { __allocation_guard_78e4::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_1d9f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_1d9f) { __allocation_guard_1d9f::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_816e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_816e) { __allocation_guard_816e::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_4097 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_4097) { __allocation_guard_4097::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_252f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_252f) { __allocation_guard_252f::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_0839 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_0839) { __allocation_guard_0839::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_6dd2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_6dd2) { __allocation_guard_6dd2::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_ee67 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_ee67) { __allocation_guard_ee67::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_15d9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_15d9) { __allocation_guard_15d9::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __Cr___allocation_guard_3a6e_c3a6e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___allocation_guard_3a6e_c3a6e) {
        __Cr___allocation_guard_3a6e_c3a6e::__Cr_dtor_5aaf1(this)
    }
}

impl rt::Destroy for __allocation_guard_d683 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_d683) { __allocation_guard_d683::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_7916 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_7916) { __allocation_guard_7916::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_3dfa {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_3dfa) { __allocation_guard_3dfa::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_b26c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_b26c) { __allocation_guard_b26c::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_3db0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_3db0) { __allocation_guard_3db0::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_bd16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_bd16) { __allocation_guard_bd16::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_c080 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_c080) { __allocation_guard_c080::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_fa51 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_fa51) { __allocation_guard_fa51::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_a1fe {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_a1fe) { __allocation_guard_a1fe::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_27dc {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_27dc) { __allocation_guard_27dc::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_d2be {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_d2be) { __allocation_guard_d2be::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_9210 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_9210) { __allocation_guard_9210::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_6806 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_6806) { __allocation_guard_6806::__Cr_dtor_5aaf1(this) }
}
