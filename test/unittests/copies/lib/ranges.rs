// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ranges/access.h, third_party/libc++/src/include/__ranges/data.h, third_party/libc++/src/include/__ranges/size.h

use crate::lib::iterator::__wrap_iter;
use crate::lib::ranges::{DataFn, EndFn, SizeFn, __fn};
use crate::lib::span::span;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use rt::{Place as _, Ptr, Text as _};

impl __fn {
    #[inline]
    pub unsafe fn call_u8(self, __t: span<u8>) -> __wrap_iter<Ptr<u8>> { __t.begin() }
}

impl EndFn {
    #[inline]
    pub unsafe fn call_u8(self, __t: span<u8>) -> __wrap_iter<Ptr<u8>> { __t.end() }
}

impl DataFn {
    #[inline]
    pub unsafe fn call_zone_buffer(self, __t: Ptr<ZoneBuffer>) -> Ptr<u8> { __t.data() }
}

impl SizeFn {
    /// `[range.prim.size]`: the array case (for lvalues).
    #[inline]
    pub unsafe fn call(self, p1: Ptr<[u8; 4]>) -> usize { 4 }

    /// `[range.prim.size]`: `auto(t.size())` is a valid expression.
    #[inline]
    pub unsafe fn call_value_u8_span(self, __t: span<u8>) -> usize { __t.size() }

    #[inline]
    pub unsafe fn call_value_zone_buffer(self, __t: Ptr<ZoneBuffer>) -> usize { __t.size() }
}
