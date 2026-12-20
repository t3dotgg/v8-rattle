// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ranges/access.h, third_party/libc++/src/include/__ranges/size.h

use crate::lib::iterator::__wrap_iter;
use crate::lib::ranges::{EndFn, SizeFn, __fn};
use crate::lib::span::span;

impl __fn {
    #[inline]
    pub unsafe fn call_u8(self, __t: *const [u8; 4]) -> *const u8 { (__t as *const u8).add(0) }

    #[inline]
    pub unsafe fn call_u8_2(self, __t: span<u8, *const u8>) -> __wrap_iter<*const u8> { __t.begin() }
}

impl EndFn {
    #[inline]
    pub unsafe fn call_u8(self, __t: *const [u8; 4]) -> *const u8 { (__t as *const u8).add(4) }

    #[inline]
    pub unsafe fn call_u8_2(self, __t: span<u8, *const u8>) -> __wrap_iter<*const u8> { __t.end() }
}

impl SizeFn {
    /// `[range.prim.size]`: the array case (for lvalues).
    #[inline]
    pub unsafe fn call(self, p1: *const [u8; 4]) -> usize { 4 }

    /// `[range.prim.size]`: `auto(t.size())` is a valid expression.
    #[inline]
    pub unsafe fn call_t_u8_span_ref(self, __t: span<u8, *const u8>) -> usize { __t.size() }
}
