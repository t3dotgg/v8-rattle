//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit/bit_ceil.h, third_party/libc++/src/include/__bit/bit_floor.h, third_party/libc++/src/include/__bit/bit_log2.h, third_party/libc++/src/include/__bit/bit_width.h, third_party/libc++/src/include/__bit/countl.h, third_party/libc++/src/include/__bit/countr.h, third_party/libc++/src/include/__bit/invert_if.h, third_party/libc++/src/include/__bit/popcount.h

use crate::imports::__libcpp_verbose_abort;
use crate::lib::bit;
use crate::lib::bit::__countl_zero_u32;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[inline]
pub unsafe fn __bit_ceil_u8(__t: u8) -> u8 {
    if __t < 2 {
        return 1;
    }
    let n = 8i32.wrapping_sub(__countl_zero(__t.wrapping_sub(1))) as u32;
    rt::check!(n != 8, __libcpp_verbose_abort(c"%s".as_ptr(), c"bit_ceil.h:31: libc++ Hardening assertion __n != numeric_limits<_Tp>::digits failed: Bad input to bit_ceil\n".as_ptr() as *mut i8));
    let extra = (32i32 - 8) as u32;
    let ret_val: u32 = 1u32.wrapping_shl(n.wrapping_add(extra));
    ret_val.wrapping_shr(extra) as u8
}

#[inline]
pub unsafe fn __bit_ceil_u32(__t: u32) -> u32 {
    if __t < 2 {
        return 1;
    }
    let n = 32i32.wrapping_sub(__countl_zero_u32(__t - 1)) as u32;
    rt::check!(n != 32, __libcpp_verbose_abort(c"%s".as_ptr(), c"bit_ceil.h:31: libc++ Hardening assertion __n != numeric_limits<_Tp>::digits failed: Bad input to bit_ceil\n".as_ptr() as *mut i8));
    1u32.wrapping_shl(n)
}

#[inline]
pub unsafe fn __bit_ceil_usize(__t: usize) -> usize {
    if __t < 2 {
        return 1;
    }
    let n = 64i32.wrapping_sub(bit::__countl_zero(__t - 1)) as u32;
    rt::check!(n != 64, __libcpp_verbose_abort(c"%s".as_ptr(), c"bit_ceil.h:31: libc++ Hardening assertion __n != numeric_limits<_Tp>::digits failed: Bad input to bit_ceil\n".as_ptr() as *mut i8));
    1usize.wrapping_shl(n)
}

#[inline]
pub unsafe fn bit_floor(__t: u32) -> u32 { if __t == 0 { 0 } else { 1u32.wrapping_shl(__bit_log2_u32(__t)) } }

#[inline]
pub unsafe fn __bit_log2_u8(__t: u8) -> u8 { (8i32 - 1).wrapping_sub(__countl_zero(__t)) as u8 }

#[inline]
pub unsafe fn __bit_log2_u32(__t: u32) -> u32 { (32i32 - 1).wrapping_sub(__countl_zero_u32(__t)) as u32 }

#[inline]
pub unsafe fn bit_width(__t: u8) -> i32 { if __t == 0 { 0 } else { __bit_log2_u8(__t) as i32 + 1 } }

#[inline]
pub unsafe fn __countl_zero(__t: u8) -> i32 { __t.leading_zeros() as i32 }

#[inline]
pub unsafe fn __countr_zero_u8(__t: u8) -> i32 { __t.trailing_zeros() as i32 }

#[inline]
pub unsafe fn __countr_zero_u16(__t: u16) -> i32 { __t.trailing_zeros() as i32 }

#[inline]
pub unsafe fn __invert_if_no_invert(__v: usize) -> usize { __v }

#[inline]
pub unsafe fn __invert_if_invert(__v: usize) -> usize { !__v }

#[inline]
pub unsafe fn __popcount_u32(__t: u32) -> i32 { __t.count_ones() as i32 }

#[inline]
pub unsafe fn __popcount_usize(__t: usize) -> i32 { __t.count_ones() as i32 }
