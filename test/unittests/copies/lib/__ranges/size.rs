// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ranges/size.h

use crate::lib::__ranges::size::__fn;
use crate::lib::span::__Cr_span_af3c9;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;

impl __fn {
    /// `[range.prim.size]`: the array case (for lvalues).
    #[inline]
    pub unsafe fn call_const_u8_4(self, p1: *const [u8; 4]) -> usize { 4 }

    /// `[range.prim.size]`: `auto(t.size())` is a valid expression.
    #[inline]
    pub unsafe fn call_span_const_u8_ref(self, __t: __Cr_span_af3c9<u8, *const u8>) -> usize { __t.size() }

    #[inline]
    pub unsafe fn call_ZoneBuffer_ref(self, __t: *mut ZoneBuffer) -> usize { ZoneBuffer::size(__t) }
}
