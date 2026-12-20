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
use crate::lib::__atomic::atomic_ref::{__atomic_ref_base, atomic_ref};
use crate::lib::__atomic::memory_order::memory_order;
use crate::lib::__atomic::to_gcc_order::__to_gcc_order;
use crate::lib::__cstddef::byte::byte;
use crate::test_::unittests::copies::lib::__memory::is_sufficiently_aligned::__is_sufficiently_aligned_1_i8;

impl __atomic_ref_base<i32> {
    #[inline(always)]
    pub unsafe fn store_i32(self, __desired: i32, __order: memory_order) {
        let this = self;
        { rt::atomic_store(this.__ptr_, __desired, __to_gcc_order(__order)) }
    }

    #[inline]
    pub unsafe fn exchange(self, mut __desired: i32, __order: memory_order) -> i32 {
        let mut mem = rt::room!(rt::Align4<[byte; 4]>);
        let ret_ = &raw mut mem.0 as *mut i32;
        *ret_ = rt::atomic_exchange(self.__ptr_, *Self::__clear_padding(&raw mut __desired), __to_gcc_order(__order));
        *ret_
    }
}

impl __atomic_ref_base<i8> {
    #[inline(always)]
    pub unsafe fn store(self, __desired: i8, __order: memory_order) {
        let this = self;
        { rt::atomic_store(this.__ptr_, __desired, __to_gcc_order(__order)) }
    }
}

impl __atomic_ref_base<usize> {
    #[inline(always)]
    pub unsafe fn __Cr_load_memory_order_const_e820c(self, __order: memory_order) -> usize {
        let this = self;
        { rt::atomic_load(this.__ptr_, __to_gcc_order(__order)) }
    }
}

impl __atomic_ref_base<isize> {
    #[inline]
    pub unsafe fn exchange_isize(self, mut __desired: isize, __order: memory_order) -> isize {
        rt::local!(mem, rt::Align8<[byte; 8]>);
        let ret_ = &raw mut (*mem).0 as *mut isize;
        *ret_ = rt::atomic_exchange(self.__ptr_, *Self::__clear_padding(&raw mut __desired), __to_gcc_order(__order));
        *ret_
    }
}

impl atomic_ref<i8> {
    #[inline]
    pub unsafe fn new(__obj: *mut i8) -> Self {
        let this = Self { base: __atomic_ref_base::<i8>::new(__obj) };
        rt::check!(__is_sufficiently_aligned_1_i8(__obj), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"atomic_ref.h:281: libc++ Hardening assertion std::__is_sufficiently_aligned<__base::required_alignment>(std::addressof(__obj)) failed: atomic_ref ctor: referenced object must be aligned to required_alignment\n".as_ptr()));
        this
    }
}
