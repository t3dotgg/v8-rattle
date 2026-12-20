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
use crate::third_party::llvm_libc::src::src::__support::CPP::bit::countr_zero_usize;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{FPBits_f64, FPLayout_2, FPStorage};

// These helpers require finite inputs.

/// Check if x is an odd integer: its lowest set significand bit must be at the
/// unit position, so x_e + lsb == UNIT_EXPONENT.
#[inline]
pub unsafe fn is_odd_integer_f64(x: f64) -> bool {
    let xbits = FPBits_f64::new_f64_0(x);
    let x_u = xbits.base.uintval();
    let x_e = xbits.base.get_biased_exponent() as u32;
    let lsb = countr_zero_usize(x_u | FPStorage::<2, usize>::internal_EXP_MASK_ff9c6) as u32;
    let UNIT_EXPONENT = (FPStorage::<2, usize>::internal_EXP_BIAS_a0991 + FPLayout_2::FRACTION_LEN) as u32;
    x_e.wrapping_add(lsb) == UNIT_EXPONENT
}

/// Check if x is an integer: its lowest set significand bit must be at or above
/// the unit position, so x_e + lsb >= UNIT_EXPONENT.
#[inline]
pub unsafe fn is_integer_f64(x: f64) -> bool {
    let xbits = FPBits_f64::new_f64_0(x);
    if xbits.base.base.internal_is_zero_const_8cafa() {
        return true;
    }
    let x_u = xbits.base.uintval();
    let x_e = xbits.base.get_biased_exponent() as u32;
    let lsb = countr_zero_usize(x_u | FPStorage::<2, usize>::internal_EXP_MASK_ff9c6) as u32;
    let UNIT_EXPONENT = (FPStorage::<2, usize>::internal_EXP_BIAS_a0991 + FPLayout_2::FRACTION_LEN) as u32;
    x_e.wrapping_add(lsb) >= UNIT_EXPONENT
}
