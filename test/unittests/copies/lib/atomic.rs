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

use crate::lib::atomic::{__atomic_ref_base, __to_gcc_order, memory_order};
use crate::lib::cstddef::byte;
use rt::{Place as _, Ptr, Text as _};

impl __atomic_ref_base<i32> {
    #[inline(always)]
    pub unsafe fn store(this: Self, __desired: i32, __order: memory_order) {
        rt::atomic_store(this.__ptr, __desired, __to_gcc_order(__order))
    }

    #[inline]
    pub unsafe fn exchange(self, mut __desired: i32, __order: memory_order) -> i32 {
        let mut mem = rt::room!(rt::Align4<[byte; 4]>);
        let ret_ = mem.0.p().cast::<i32>();
        *ret_.m() = rt::atomic_exchange(self.__ptr, *Self::__clear_padding(__desired.p()), __to_gcc_order(__order));
        *ret_
    }
}

impl __atomic_ref_base<i8> {
    #[inline(always)]
    pub unsafe fn store(this: Self, __desired: i8, __order: memory_order) {
        rt::atomic_store(this.__ptr, __desired, __to_gcc_order(__order))
    }
}

impl __atomic_ref_base<usize> {
    #[inline(always)]
    pub unsafe fn load(this: Self, __order: memory_order) -> usize {
        rt::atomic_load(this.__ptr, __to_gcc_order(__order))
    }
}

impl __atomic_ref_base<isize> {
    #[inline]
    pub unsafe fn exchange(self, mut __desired: isize, __order: memory_order) -> isize {
        rt::local!(mem, rt::Align8<[byte; 8]>);
        let ret_ = (*mem).0.p().cast::<isize>();
        *ret_.m() = rt::atomic_exchange(self.__ptr, *Self::__clear_padding(__desired.p()), __to_gcc_order(__order));
        *ret_
    }
}
