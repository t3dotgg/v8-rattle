//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
///
/// \file
/// Double-precision implementation of sinh.
///
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/sinh_double_eval.h
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FEnvImpl::set_errno_if_required;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::FPBits_f64;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::except_value_utils::set_overflow_f64;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::fp_bitwise::fp_and_f64;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::macros::optimization::expects_bool_condition_bool;
use crate::third_party::llvm_libc::src::src::__support::math::sinhcosh_accurate_128::sinh_small_accurate_128;
use crate::third_party::llvm_libc::src::src::__support::math::sinhcosh_utils::exp_pm_eval;

pub const SINH_C0_HI_11: f64 = 0.1666259765625;

pub static SINH_SMALL_P_COEFFS: rt::Const<[f64; 6]> = rt::Const::new([
    4.0690104166666664e-05,
    0.008333333333333333,
    0.00019841269841272226,
    2.755731921104458e-06,
    2.5052132576076998e-08,
    1.6049142360016266e-10,
]);

#[inline(always)]
pub unsafe fn sinh_small_poly(x2: f64) -> f64 {
    let x4: f64 = x2 * x2;
    let x8: f64 = x4 * x4;
    let c0 = multiply_add(x2, (*SINH_SMALL_P_COEFFS.p())[1], (*SINH_SMALL_P_COEFFS.p())[0]);
    let c1 = multiply_add(x2, (*SINH_SMALL_P_COEFFS.p())[3], (*SINH_SMALL_P_COEFFS.p())[2]);
    let c2 = multiply_add(x2, (*SINH_SMALL_P_COEFFS.p())[5], (*SINH_SMALL_P_COEFFS.p())[4]);
    let c01 = multiply_add(x4, c1, c0);
    multiply_add(x8, c2, c01)
}

#[inline]
pub unsafe fn sinh_small_eval(x: f64, x_abs: usize) -> f64 {
    if expects_bool_condition_bool(x_abs <= 0x3e50_0000_0000_0000) {
        if expects_bool_condition_bool(x_abs == 0) {
            return x;
        }
        if expects_bool_condition_bool(x_abs < 0x0010_0000_0000_0000) {
            set_errno_if_required(34);
            return multiply_add(x, 2.7755575615628914e-17, x);
        }
        return multiply_add(x, 2.7755575615628914e-17, x);
    }
    let HI_MASK_14: f64 = f64::from_bits(0xFFFFFF8000000000);
    let x_hi = fp_and_f64(x, HI_MASK_14);
    let x_lo: f64 = x - x_hi;
    let x2: f64 = x * x;
    let x2_hi: f64 = x_hi * x_hi;
    let x3_hi: f64 = x2_hi * x_hi;
    let y_hi: f64 = x3_hi * SINH_C0_HI_11;
    // Cubic remainder:
    //   x3_lo ~ x^3 - x_hi^3 = x_lo * (x^2 + x * x_hi + x_hi^2)
    let x2_mid = multiply_add(x, x_hi, x2);
    let x3_sum: f64 = x2_mid + x2_hi;
    let x3_lo: f64 = x_lo * x3_sum;
    // Polynomial remainder:
    //   x^3 * (SINH_C0_HI_11 + P_rem(x^2)) = y_hi + y_lo
    // where:
    //   y_lo ~ x_hi^3 * P_rem(x^2) + x3_lo * (SINH_C0_HI_11 + P_rem(x^2))
    let p_rem = sinh_small_poly(x2);
    let p_full: f64 = SINH_C0_HI_11 + p_rem;
    let y_lo_t: f64 = x3_lo * p_full;
    let y_lo = multiply_add(x3_hi, p_rem, y_lo_t);
    // Leading sum r_hi + s_err = x + y_hi (exact FastTwoSum in all rounding modes
    // since |y_hi| < 2^-6 * |x|):
    let r_hi: f64 = x + y_hi;
    let r_t: f64 = x - r_hi;
    let s_err: f64 = r_t + y_hi;
    // Error bound for Ziv's rounding test:
    // The error of y_hi + y_lo is bounded by |y_hi| * 2^-57, and the rounding
    // error of s_err + y_lo is bounded by |x| * 2^-103.
    let x_err: f64 = x * 9.860761315262648e-32;
    let err = multiply_add(y_hi, 6.938893903907228e-18, x_err);
    // Low tail bounds lo_{u,l} ~ s_err + (y_lo +/- err):
    let y_lo_u: f64 = y_lo + err;
    let y_lo_l: f64 = y_lo - err;
    let lo_u: f64 = s_err + y_lo_u;
    let lo_l: f64 = s_err + y_lo_l;
    // Ziv's rounding test in the current rounding mode:
    let upper: f64 = r_hi + lo_u;
    let lower: f64 = r_hi + lo_l;
    if expects_bool_condition_bool(upper == lower) {
        return upper;
    }
    sinh_small_accurate_128(x)
}

#[inline(never)]
pub unsafe fn sinh_exceptional(x: f64) -> f64 {
    let xbits = FPBits_f64::new_f64_0(x);
    if xbits.base.base.is_nan() {
        return x + 1.0;
    }
    if xbits.base.base.is_inf() {
        return x;
    }
    set_overflow_f64(xbits.base.base.base.sign())
}

#[inline(always)]
pub unsafe fn sinh(x: f64) -> f64 {
    let xbits = FPBits_f64::new_f64_0(x);
    let x_abs: usize = xbits.base.abs().base.uintval();
    // - Small bound: 2^-2 = 0x1.0p-2
    let SMALL_BOUND: usize = 0x3fd0_0000_0000_0000;
    // - Overflow bound:
    //   > round(asinh(2^1023 * (2 - 2^-52)), D, RU) = 0x1.633ce8fb9f87ep+9
    //   > round(asinh(2^1023 * (2 - 2^-52)), D, RD) = 0x1.633ce8fb9f87dp+9
    //   > round(sinh(0x1.633ce8fb9f87dp+9), D, RN)  = 0x1.fffffffffffffp+1023
    //   > round(sinh(0x1.633ce8fb9f87ep+9), D, RN)  = +inf
    let OVERFLOW_BOUND: usize = 0x4086_33ce_8fb9_f87e;
    if expects_bool_condition_bool(x_abs < SMALL_BOUND || x_abs >= OVERFLOW_BOUND) {
        if x_abs < SMALL_BOUND {
            return sinh_small_eval(x, x_abs);
        }
        return sinh_exceptional(x);
    }
    exp_pm_eval(x, true)
}
