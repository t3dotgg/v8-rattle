//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/destruct_n.h

use crate::lib::__memory::destruct_n::__destruct_n;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::pair_span_const_u8_f2cd;

impl __destruct_n {
    #[inline]
    pub unsafe fn __process_eb7f(this: *mut Self, mut __p: *mut pair_span_const_u8_f2cd, p2: integral_constant<bool>) {
        let mut i: usize = 0;
        while i < (*this).__size_ {
            pair_span_const_u8_f2cd::__Cr_dtor_b453d(__p);
            i = i.wrapping_add(1);
            __p = __p.add(1);
        }
    }

    #[inline]
    pub unsafe fn __incr_fbf8(this: *mut Self) { Self::__incr(this, rt::zeroed!(integral_constant<bool>)); }

    #[inline]
    pub unsafe fn call_e4ce(this: *mut Self, __p: *mut pair_span_const_u8_f2cd) {
        Self::__process_eb7f(this, __p, rt::zeroed!(integral_constant<bool>));
    }
}
