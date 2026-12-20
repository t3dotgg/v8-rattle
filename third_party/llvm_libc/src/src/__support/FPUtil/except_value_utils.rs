//===-- Common header for helpers to set exceptional values -----*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/FPUtil/except_value_utils.h

use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{FPBits, FPRepSemIEEE754Binary64, FPType};
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;

/// Helper functions to set results for exceptional cases.
#[inline]
pub unsafe fn round_result_slightly_down(value_rn: f64) -> f64 { value_rn }

#[inline]
pub unsafe fn round_result_slightly_up(value_rn: f64) -> f64 { value_rn }

/// Set errno = ERANGE, raise FE_OVERFLOW | FE_INEXACT if required, and return
/// the rounded overflow result (+/-inf or +/-max_normal) for the active
/// rounding mode.
#[inline]
pub unsafe fn set_overflow(sign: Sign) -> f64 {
    FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&FPRepSemIEEE754Binary64::inf(sign))
}

/// Set errno = ERANGE, raise FE_UNDERFLOW | FE_INEXACT if required, and return
/// the rounded underflow result (+/-0.0 or +/-min_subnormal) for the active
/// rounding mode.
#[inline]
pub unsafe fn set_underflow(sign: Sign) -> f64 {
    FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&FPRepSemIEEE754Binary64::zero(sign))
}
