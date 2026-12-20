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

use crate::lib::__bit::countl::{__Cr___countl_zero_u32_u32_26_25bef, __Cr___countl_zero_usize_usize_26_0ce46};
use crate::lib::__charconv::tables::{__pow10_32, __pow10_64};
use crate::lib::__charconv::to_chars_base_10::{
    __itoa___base_10_u32_i8_ptr_u32_70881, __itoa___base_10_u64_i8_ptr_usize_116b1,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __traits_base_u32 {
    pub _empty: u8,
}

impl __traits_base_u32 {
    // The width estimation using a log10 algorithm.
    //
    // The algorithm is based on
    // http://graphics.stanford.edu/~seander/bithacks.html#IntegerLog10
    // Instead of using IntegerLogBase2 it uses __countl_zero.
    #[inline]
    pub unsafe fn __itoa___width_u32_0d587(__v: u32) -> i32 {
        let t: i32 = 32i32.wrapping_sub(__Cr___countl_zero_u32_u32_26_25bef(__v | 1)).wrapping_mul(1233) >> 12;
        t.wrapping_sub((__v < *(__pow10_32.p() as *const u32).offset(t as isize)) as i32).wrapping_add(1)
    }

    #[inline]
    pub unsafe fn __itoa___convert_i8_ptr_u32_517c9(__p: *mut i8, __v: u32) -> *mut i8 {
        __itoa___base_10_u32_i8_ptr_u32_70881(__p, __v)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __traits_base_usize {
    pub _empty: u8,
}

impl __traits_base_usize {
    // The width estimation using a log10 algorithm.
    //
    // The algorithm is based on
    // http://graphics.stanford.edu/~seander/bithacks.html#IntegerLog10
    // Instead of using IntegerLogBase2 it uses __countl_zero.
    #[inline]
    pub unsafe fn __itoa___width_usize_38089(__v: usize) -> i32 {
        let t: i32 = 64i32.wrapping_sub(__Cr___countl_zero_usize_usize_26_0ce46(__v | 1)).wrapping_mul(1233) >> 12;
        t.wrapping_sub((__v < *(__pow10_64.p() as *const usize).offset(t as isize)) as i32).wrapping_add(1)
    }

    #[inline]
    pub unsafe fn __itoa___convert_i8_ptr_usize_f2a47(__p: *mut i8, __v: usize) -> *mut i8 {
        __itoa___base_10_u64_i8_ptr_usize_116b1(__p, __v)
    }
}

#[inline]
pub unsafe fn __complement_u32(__x: u32) -> u32 { (!__x).wrapping_add(1) }

#[inline]
pub unsafe fn __complement_usize(__x: usize) -> usize { (!__x).wrapping_add(1) }
