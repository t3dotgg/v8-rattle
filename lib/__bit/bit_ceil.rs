//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit/bit_ceil.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__bit::countl::{__Cr___countl_zero_u32_u32_26_4a4fe, __Cr___countl_zero_usize_usize_26_b0cf0};
use crate::src::copies::lib::__bit::countl::__countl_zero_u8;

#[inline]
pub unsafe fn __bit_ceil_u8(__t: u8) -> u8 {
    if __t < 2 {
        return 1;
    }
    let n = 8i32.wrapping_sub(__countl_zero_u8(__t.wrapping_sub(1))) as u32;
    rt::check!(n != 8, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"bit_ceil.h:31: libc++ Hardening assertion __n != numeric_limits<_Tp>::digits failed: Bad input to bit_ceil\n".as_ptr()));
    let extra = (32i32 - 8) as u32;
    let ret_val: u32 = 1u32.wrapping_shl(n.wrapping_add(extra));
    ret_val.wrapping_shr(extra) as u8
}

#[inline]
pub unsafe fn __bit_ceil_u32(__t: u32) -> u32 {
    if __t < 2 {
        return 1;
    }
    let n = 32i32.wrapping_sub(__Cr___countl_zero_u32_u32_26_4a4fe(__t.wrapping_sub(1))) as u32;
    rt::check!(n != 32, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"bit_ceil.h:31: libc++ Hardening assertion __n != numeric_limits<_Tp>::digits failed: Bad input to bit_ceil\n".as_ptr()));
    1u32.wrapping_shl(n)
}

#[inline]
pub unsafe fn __bit_ceil_usize(__t: usize) -> usize {
    if __t < 2 {
        return 1;
    }
    let n = 64i32.wrapping_sub(__Cr___countl_zero_usize_usize_26_b0cf0(__t.wrapping_sub(1))) as u32;
    rt::check!(n != 64, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"bit_ceil.h:31: libc++ Hardening assertion __n != numeric_limits<_Tp>::digits failed: Bad input to bit_ceil\n".as_ptr()));
    1usize.wrapping_shl(n)
}

#[inline]
pub unsafe fn bit_ceil_u8(__t: u8) -> u8 { __bit_ceil_u8(__t) }

#[inline]
pub unsafe fn bit_ceil_u32(__t: u32) -> u32 { __bit_ceil_u32(__t) }

#[inline]
pub unsafe fn bit_ceil_usize(__t: usize) -> usize { __bit_ceil_usize(__t) }
