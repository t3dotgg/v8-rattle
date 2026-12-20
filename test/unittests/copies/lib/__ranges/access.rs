// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ranges/access.h

use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__ranges::access::{__begin___fn, __end___fn};
use crate::lib::span::__Cr_span_af3c9;

impl __begin___fn {
    #[inline]
    pub unsafe fn call_const_u8_4(self, __t: *const [u8; 4]) -> *const u8 { (__t as *const u8).add(0) }

    #[inline]
    pub unsafe fn call_span_const_u8_ref(self, __t: __Cr_span_af3c9<u8, *const u8>) -> __wrap_iter<*const u8> {
        __t.begin()
    }
}

impl __end___fn {
    #[inline]
    pub unsafe fn call_const_u8_4(self, __t: *const [u8; 4]) -> *const u8 { (__t as *const u8).add(4) }

    #[inline]
    pub unsafe fn call_span_const_u8_ref(self, __t: __Cr_span_af3c9<u8, *const u8>) -> __wrap_iter<*const u8> {
        __t.__Cr_end_const_2c54d()
    }
}
