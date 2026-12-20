//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
///
/// \file
/// Double-precision implementation of cosh.
///
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/cosh_double_eval.h
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{FPBits, FPRepSemIEEE754Binary64, FPType};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::except_value_utils::{
    round_result_slightly_up, set_overflow,
};
use crate::third_party::llvm_libc::src::src::__support::math::sinhcosh_utils::exp_pm_eval;
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;

/// Bound constants (with biased exponent and mantissa bits):
/// - Tiny bound: 2^-27 = 0x1.0p-27
pub const COSH_TINY_BOUND: usize = 0x3e40_0000_0000_0000;

/// - Overflow bound:
///   > round(acosh(2^1023 * (2 - 2^-52)), D, RU) = 0x1.633ce8fb9f87ep+9
///   > round(acosh(2^1023 * (2 - 2^-52)), D, RD) = 0x1.633ce8fb9f87dp+9
///   > round(cosh(0x1.633ce8fb9f87dp+9), D, RN)  = 0x1.ffffffffffd3bp+1023
///   > round(cosh(0x1.633ce8fb9f87ep+9), D, RN)  = +inf
pub const COSH_OVERFLOW_BOUND: usize = 0x4086_33ce_8fb9_f87e;

/// Handle tiny (|x| <= 2^-27), overflow (|x| >= 0x1.633ce8fb9f87ep+9), inf, and
/// nan for cosh(x):
#[inline(never)]
pub unsafe fn cosh_exceptional(x: f64) -> f64 {
    let xbits = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(x);
    // Tiny and subnormal range: |x| <= 2^-27.
    // For 0 < |x| <= 2^-27:
    //   0 < cosh(x) - 1 ~ x^2 / 2 < 2^-55 < 0.5 * ulp(1.0),
    // so cosh(x) rounds to 1.0 + 2^-52 when rounding mode is FE_UPWARD and to
    // 1.0 otherwise, with FE_INEXACT raised for all x != 0.
    if xbits.base.abs().base.uintval() <= COSH_TINY_BOUND {
        if x == 0.0 {
            return 1.0;
        }
        return round_result_slightly_up(1.0);
    }
    if xbits.base.base.is_nan() {
        return x + 1.0;
    }
    if xbits.base.base.is_inf() {
        return FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&FPRepSemIEEE754Binary64::inf(
            Sign::POS,
        ));
    }
    set_overflow(Sign::POS)
}

#[inline(always)]
pub unsafe fn cosh(x: f64) -> f64 {
    let xbits = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(x);
    let x_abs = xbits.base.abs().base.uintval();
    if x_abs <= COSH_TINY_BOUND || x_abs >= COSH_OVERFLOW_BOUND {
        return cosh_exceptional(x);
    }
    exp_pm_eval(
        FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&xbits.base.abs()),
        /* is_sinh= */ false,
    )
}
