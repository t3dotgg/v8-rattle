//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
///
/// \file
/// Floating-point integer check functions.
///
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/FPUtil/is_integer.h
use crate::third_party::llvm_libc::src::src::__support::CPP::bit::countr_zero;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{
    FPBits, FPLayoutIEEE754Binary64, FPStorage, FPType,
};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// These helpers require finite inputs.

/// Check if x is an odd integer: its lowest set significand bit must be at the
/// unit position, so x_e + lsb == UNIT_EXPONENT.
#[inline]
pub unsafe fn is_odd_integer(x: f64) -> bool {
    let xbits = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(x);
    let x_u = xbits.uintval();
    let x_e = xbits.get_biased_exponent() as u32;
    let lsb = countr_zero(x_u | FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_MASK) as u32;
    let unit_exponent = (FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS
        + FPLayoutIEEE754Binary64::FRACTION_LEN) as u32;
    x_e.wrapping_add(lsb) == unit_exponent
}

/// Check if x is an integer: its lowest set significand bit must be at or above
/// the unit position, so x_e + lsb >= UNIT_EXPONENT.
#[inline]
pub unsafe fn is_integer(x: f64) -> bool {
    let xbits = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(x);
    if xbits.base.base.is_zero() {
        return true;
    }
    let x_u = xbits.uintval();
    let x_e = xbits.get_biased_exponent() as u32;
    let lsb = countr_zero(x_u | FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_MASK) as u32;
    let unit_exponent = (FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS
        + FPLayoutIEEE754Binary64::FRACTION_LEN) as u32;
    x_e.wrapping_add(lsb) >= unit_exponent
}
