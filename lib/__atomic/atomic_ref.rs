// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//                        Kokkos v. 4.0
//       Copyright (2022) National Technology & Engineering
//               Solutions of Sandia, LLC (NTESS).
//
// Under the terms of Contract DE-NA0003525 with NTESS,
// the U.S. Government retains certain rights in this software.
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/atomic_ref.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__atomic::memory_order::memory_order;
use crate::lib::__atomic::to_gcc_order::{__to_gcc_failure_order, __to_gcc_order};
use crate::lib::__memory::is_sufficiently_aligned::{
    __is_sufficiently_aligned_1_u8, __is_sufficiently_aligned_2_u16, __is_sufficiently_aligned_4_i32,
    __is_sufficiently_aligned_4_u32, __is_sufficiently_aligned_8_isize, __is_sufficiently_aligned_8_usize,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_ref_base_i32 {
    pub __ptr_: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_ref_base_isize {
    pub __ptr_: *mut isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_ref_base_u8 {
    pub __ptr_: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_ref_base_u32 {
    pub __ptr_: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_ref_base_usize {
    pub __ptr_: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_ref_base_u16 {
    pub __ptr_: *mut u16,
}

impl __atomic_ref_base_u16 {
    #[inline]
    pub unsafe fn __compare_exchange(
        __ptr: *mut u16,
        __expected: *mut u16,
        __desired: *mut u16,
        __is_weak: bool,
        __success: i32,
        __failure: i32,
    ) -> bool {
        rt::atomic_compare_exchange_strong(__ptr, __expected, *__desired, __success, __failure)
    }
}

impl __atomic_ref_base_u8 {
    #[inline(always)]
    pub unsafe fn store(self, __desired: u8, __order: memory_order) {
        let this = self;
        { rt::atomic_store(this.__ptr_, __desired, __to_gcc_order(__order)) }
    }
}

impl __atomic_ref_base_u32 {
    #[inline(always)]
    pub unsafe fn store(self, __desired: u32, __order: memory_order) {
        let this = self;
        { rt::atomic_store(this.__ptr_, __desired, __to_gcc_order(__order)) }
    }
}

impl __atomic_ref_base_usize {
    #[inline(always)]
    pub unsafe fn store(self, __desired: usize, __order: memory_order) {
        let this = self;
        { rt::atomic_store(this.__ptr_, __desired, __to_gcc_order(__order)) }
    }
}

impl __atomic_ref_base_u16 {
    #[inline(always)]
    pub unsafe fn store(self, __desired: u16, __order: memory_order) {
        let this = self;
        { rt::atomic_store(this.__ptr_, __desired, __to_gcc_order(__order)) }
    }
}

impl __atomic_ref_base_u8 {
    #[inline(always)]
    pub unsafe fn load(self, __order: memory_order) -> u8 {
        let this = self;
        { rt::atomic_load(this.__ptr_, __to_gcc_order(__order)) }
    }
}

impl __atomic_ref_base_u16 {
    #[inline(always)]
    pub unsafe fn load(self, __order: memory_order) -> u16 {
        let this = self;
        { rt::atomic_load(this.__ptr_, __to_gcc_order(__order)) }
    }

    #[inline]
    pub unsafe fn compare_exchange_strong(
        self,
        __expected: *mut u16,
        mut __desired: u16,
        __order: memory_order,
    ) -> bool {
        Self::__compare_exchange(
            self.__ptr_,
            __expected,
            &raw mut __desired,
            false,
            __to_gcc_order(__order),
            __to_gcc_failure_order(__order),
        )
    }
}

impl __atomic_ref_base_i32 {
    #[inline]
    pub unsafe fn new(__obj: *mut i32) -> Self { Self { __ptr_: __obj } }
}

impl __atomic_ref_base_isize {
    #[inline]
    pub unsafe fn new(__obj: *mut isize) -> Self { Self { __ptr_: __obj } }
}

impl __atomic_ref_base_u8 {
    #[inline]
    pub unsafe fn new(__obj: *mut u8) -> Self { Self { __ptr_: __obj } }
}

impl __atomic_ref_base_u32 {
    #[inline]
    pub unsafe fn new(__obj: *mut u32) -> Self { Self { __ptr_: __obj } }
}

impl __atomic_ref_base_usize {
    #[inline]
    pub unsafe fn new(__obj: *mut usize) -> Self { Self { __ptr_: __obj } }
}

impl __atomic_ref_base_u16 {
    #[inline]
    pub unsafe fn new(__obj: *mut u16) -> Self { Self { __ptr_: __obj } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_ref_i32 {
    pub base: __atomic_ref_base_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_ref_isize {
    pub base: __atomic_ref_base_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_ref_u8 {
    pub base: __atomic_ref_base_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_ref_u32 {
    pub base: __atomic_ref_base_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_ref_usize {
    pub base: __atomic_ref_base_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_ref_u16 {
    pub base: __atomic_ref_base_u16,
}

impl atomic_ref_i32 {
    #[inline]
    pub unsafe fn new(__obj: *mut i32) -> Self {
        let this = Self { base: __atomic_ref_base_i32::new(__obj) };
        rt::check!(__is_sufficiently_aligned_4_i32(__obj), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"atomic_ref.h:281: libc++ Hardening assertion std::__is_sufficiently_aligned<__base::required_alignment>(std::addressof(__obj)) failed: atomic_ref ctor: referenced object must be aligned to required_alignment\n".as_ptr()));
        this
    }
}

impl atomic_ref_isize {
    #[inline]
    pub unsafe fn new(__obj: *mut isize) -> Self {
        let this = Self { base: __atomic_ref_base_isize::new(__obj) };
        rt::check!(__is_sufficiently_aligned_8_isize(__obj), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"atomic_ref.h:281: libc++ Hardening assertion std::__is_sufficiently_aligned<__base::required_alignment>(std::addressof(__obj)) failed: atomic_ref ctor: referenced object must be aligned to required_alignment\n".as_ptr()));
        this
    }
}

impl atomic_ref_u8 {
    #[inline]
    pub unsafe fn new(__obj: *mut u8) -> Self {
        let this = Self { base: __atomic_ref_base_u8::new(__obj) };
        rt::check!(__is_sufficiently_aligned_1_u8(__obj), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"atomic_ref.h:281: libc++ Hardening assertion std::__is_sufficiently_aligned<__base::required_alignment>(std::addressof(__obj)) failed: atomic_ref ctor: referenced object must be aligned to required_alignment\n".as_ptr()));
        this
    }
}

impl atomic_ref_u32 {
    #[inline]
    pub unsafe fn new(__obj: *mut u32) -> Self {
        let this = Self { base: __atomic_ref_base_u32::new(__obj) };
        rt::check!(__is_sufficiently_aligned_4_u32(__obj), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"atomic_ref.h:281: libc++ Hardening assertion std::__is_sufficiently_aligned<__base::required_alignment>(std::addressof(__obj)) failed: atomic_ref ctor: referenced object must be aligned to required_alignment\n".as_ptr()));
        this
    }
}

impl atomic_ref_usize {
    #[inline]
    pub unsafe fn new(__obj: *mut usize) -> Self {
        let this = Self { base: __atomic_ref_base_usize::new(__obj) };
        rt::check!(__is_sufficiently_aligned_8_usize(__obj), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"atomic_ref.h:281: libc++ Hardening assertion std::__is_sufficiently_aligned<__base::required_alignment>(std::addressof(__obj)) failed: atomic_ref ctor: referenced object must be aligned to required_alignment\n".as_ptr()));
        this
    }
}

impl atomic_ref_u16 {
    #[inline]
    pub unsafe fn new(__obj: *mut u16) -> Self {
        let this = Self { base: __atomic_ref_base_u16::new(__obj) };
        rt::check!(__is_sufficiently_aligned_2_u16(__obj), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"atomic_ref.h:281: libc++ Hardening assertion std::__is_sufficiently_aligned<__base::required_alignment>(std::addressof(__obj)) failed: atomic_ref ctor: referenced object must be aligned to required_alignment\n".as_ptr()));
        this
    }
}

impl atomic_ref_i32 {
    #[inline]
    pub unsafe fn fetch_add(self, __arg: i32, __order: memory_order) -> i32 {
        rt::atomic_fetch_add(self.base.__ptr_, __arg, __to_gcc_order(__order))
    }
}

impl atomic_ref_isize {
    #[inline]
    pub unsafe fn fetch_add(self, __arg: isize, __order: memory_order) -> isize {
        rt::atomic_fetch_add(self.base.__ptr_, __arg, __to_gcc_order(__order))
    }

    #[inline]
    pub unsafe fn fetch_or(self, __arg: isize, __order: memory_order) -> isize {
        rt::atomic_fetch_or(self.base.__ptr_, __arg, __to_gcc_order(__order))
    }
}
