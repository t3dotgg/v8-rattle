// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__charconv/traits.h

use crate::lib::__bit::countl::__Cr___countl_zero_usize_usize_26_b0cf0;
use crate::lib::__charconv::tables::{__pow10_128, __pow10_128_offset};
use crate::lib::__charconv::to_chars_base_10::__base_10_u128;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __traits_base_u128 {
    pub _empty: u8,
}

impl __traits_base_u128 {
    // The width estimation using a log10 algorithm.
    //
    // The algorithm is based on
    // http://graphics.stanford.edu/~seander/bithacks.html#IntegerLog10
    // Instead of using IntegerLogBase2 it uses __countl_zero.
    #[inline]
    pub unsafe fn __width(__v: u128) -> i32 {
        // There's always a bit set in the upper 64-bits.
        let t: i32 =
            128i32.wrapping_sub(__Cr___countl_zero_usize_usize_26_b0cf0((__v >> 64) as usize)).wrapping_mul(1233) >> 12;
        // __t is adjusted since the lookup table misses the lower entries.
        t.wrapping_sub(
            (__v < *(__pow10_128.p() as *const u128).offset(t.wrapping_sub(__pow10_128_offset) as isize)) as i32,
        )
        .wrapping_add(1)
    }

    #[inline]
    pub unsafe fn __convert(__p: *mut i8, __v: u128) -> *mut i8 { __base_10_u128(__p, __v) }
}

#[inline]
pub unsafe fn __complement_u128(__x: u128) -> u128 { (!__x).wrapping_add(1) }
