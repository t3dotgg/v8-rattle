//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
///
/// \file
/// Double-precision implementation of tanh.
///
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/tanh_double_eval.h
use crate::third_party::llvm_libc::src::src::__support::CPP::bit::bit_cast_usize_f64;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FEnvImpl::{
    raise_underflow_except_if_required_f64, set_errno_if_required,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::FPBits_f64;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::{exact_add_1_f64, exact_sub_1_f64};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::except_value_utils::{
    round_result_slightly_down_f64, round_result_slightly_up_f64,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::fp_bitwise::{fp_and_f64, fp_xor_f64, scale_exp2_f64};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::macros::optimization::expects_bool_condition_bool;
use crate::third_party::llvm_libc::src::src::__support::math::exp_utils::{
    EXP2_MID, EXP_MASK, EXP_N_BITS, MLOG_2_EXP2_HI, MLOG_2_EXP2_MID, ROUND_BIAS, ROUND_MASK, ROUND_SHIFT, exp_poly,
};
use crate::third_party::llvm_libc::src::src::__support::math::tanh_accurate_128::{
    tanh_accurate_128, tanh_small_accurate_128,
};
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair_f64;

pub const TANH_C0_HI_11: f64 = -0.333251953125;

pub static TANH_SMALL_P_COEFFS: rt::Const<[f64; 6]> = rt::Const::new([
    -8.138020833333333e-05,
    0.13333333333330055,
    -0.053968253938492604,
    0.021869479757589478,
    -0.008862104603498042,
    0.0035258617361776223,
]);

#[inline(always)]
pub unsafe fn tanh_small_poly(x2: f64) -> f64 {
    let x4: f64 = x2 * x2;
    let x8: f64 = x4 * x4;
    let c0 = multiply_add(x2, (*TANH_SMALL_P_COEFFS.p())[1], (*TANH_SMALL_P_COEFFS.p())[0]);
    let c1 = multiply_add(x2, (*TANH_SMALL_P_COEFFS.p())[3], (*TANH_SMALL_P_COEFFS.p())[2]);
    let c2 = multiply_add(x2, (*TANH_SMALL_P_COEFFS.p())[5], (*TANH_SMALL_P_COEFFS.p())[4]);
    let c01 = multiply_add(x4, c1, c0);
    multiply_add(x8, c2, c01)
}

#[inline(always)]
pub unsafe fn tanh_eval(x: f64) -> f64 {
    let xbits = FPBits_f64::new_f64_0(x);
    let x_a = FPBits_f64::get_val(&xbits.base.abs());
    let x_2: f64 = 2.0 * x_a;
    let LOG2_E_SCALE: f64 = 184.6649652337873;
    // Using ROUND_BIAS, ROUND_SHIFT, and ROUND_MASK (see exp_utils.h), we compute
    // k_biased = fma(x_2, LOG2_E_SCALE, ROUND_BIAS) and extract in parallel:
    //   kd  = (k_biased & ROUND_MASK) - ROUND_SHIFT
    //   k_p = (k_bits >> 32) & 0x3'ffff.
    let k_biased = multiply_add(x_2, LOG2_E_SCALE, ROUND_BIAS);
    let kd: f64 = fp_and_f64(k_biased, ROUND_MASK) - ROUND_SHIFT;
    let k_p: i32 = (bit_cast_usize_f64(&raw const k_biased) >> 32) as i32 & 0x3_ffff;
    let k_m: i32 = k_p.wrapping_neg();
    let hi_m: i32 = k_m.wrapping_shr(EXP_N_BITS as u32);
    let idx_m = (k_m & EXP_MASK) as u32;
    // Scale m = EXP2_MID[idx_m] by 2^hi_m:
    // For 2^-3 <= |x| < 0x1.30fc1931f09cap+4, hi_m is in [-56, 0], so scaling by
    // 2^hi_m is always in the normal range:
    // - Since m.hi is in [1, 2), we use scale_exp2(m.hi, hi_m) directly.
    // - Since EXP2_MID[0].lo == 0.0, we scale m.lo by multiplying by:
    //     s_m = scale_exp2(1.0, hi_m).
    let s_m = scale_exp2_f64(1.0, hi_m);
    let mut m = *(EXP2_MID.p() as *const NumberPair_f64).offset(idx_m as isize);
    m.lo *= s_m;
    m.hi = scale_exp2_f64(m.hi, hi_m);
    // Reduced argument:
    //   u = (x_2 + kd * MLOG_2_EXP2_HI) + kd * MLOG_2_EXP2_MID.
    // Since MLOG_2_EXP2_HI has 35 significant bits and |kd| < 2^13,
    //   t1 = fma(kd, MLOG_2_EXP2_HI, x_2)
    // is exact in all rounding modes with or without FMA.
    let t1 = multiply_add(kd, MLOG_2_EXP2_HI, x_2);
    let t2: f64 = kd * MLOG_2_EXP2_MID;
    let u: f64 = t1 + t2;
    // Evaluate degree-3 minimax polynomial P(u) ~ (e^u - 1 - u) / u^2:
    //   e^u ~ 1 + t1 + exp_lo
    // where:
    //   exp_lo = t2 + u^2 * P(u).
    let u2: f64 = u * u;
    let p = exp_poly(u, u2);
    let exp_lo = multiply_add(u2, p, t2);
    // Denominator D = e^u + m ~ (1.0 + m.hi + t1 + exp_lo) + m.lo:
    //   s.hi  + s.lo  = 1.0 + m.hi      (exact FastTwoSum since m.hi <= 1.0)
    //   d1.hi + d1.lo = s.hi + t1       (FastTwoSum, |t1| < 2^-8 < s.hi)
    //   d.hi  + d.lo  = d1.hi + exp_lo  (FastTwoSum, |exp_lo| < 2^-17 < d1.hi).
    // Accumulating exp_lo into d.hi keeps |d_lo| <= 2^-50 so the linear
    // Karp-Markstein remainder is accurate to 105 bits:
    let s = exact_add_1_f64(1.0, m.hi);
    let d1 = exact_add_1_f64(s.hi, t1);
    let d = exact_add_1_f64(d1.hi, exp_lo);
    // Combine FastTwoSum residuals and table low part:
    //   d_lo = s.lo + d1.lo + d.lo + m.lo
    let sd1_lo: f64 = s.lo + d1.lo;
    let sdd_lo: f64 = sd1_lo + d.lo;
    let d_lo: f64 = sdd_lo + m.lo;
    // Karp-Markstein division for q_hi + q_lo ~ (2 * m) / (d.hi + d_lo):
    //   y_hi   = round(1.0 / d.hi)
    //   q_hi   = round(2 * m.hi * y_hi)
    //   rem_hi = 2 * m.hi - q_hi * d.hi
    //   rem_lo = 2 * m.lo - q_hi * d_lo
    //   q_lo   = (rem_hi + rem_lo) * y_hi.
    let two_m_hi: f64 = 2.0 * m.hi;
    let two_m_lo: f64 = 2.0 * m.lo;
    let y_hi: f64 = 1.0 / d.hi;
    let q_hi: f64 = two_m_hi * y_hi;
    let rem_hi = multiply_add(-q_hi, d.hi, two_m_hi);
    let rem_lo = multiply_add(-q_hi, d_lo, two_m_lo);
    let rem: f64 = rem_hi + rem_lo;
    let q_lo: f64 = rem * y_hi;
    // Subtract q_hi + q_lo from 1.0:
    //   r.hi + r.lo = 1.0 - q_hi   (FastTwoSum)
    //   r_lo        = r.lo - q_lo.
    // Since 1.0 is an exact power of two and q_hi is in (0, 0.88),
    // exact_sub(1.0, q_hi) is accurate to within 2^-105 in all rounding modes.
    let r = exact_sub_1_f64(1.0, q_hi);
    let mut r_lo: f64 = r.lo - q_lo;
    // Apply sign(x) before Ziv's rounding test so that (r_hi + lo_u) and
    // (r_hi + lo_l) round in the active rounding direction for negative x:
    let sign_x = fp_xor_f64(x, x_a);
    let r_hi = fp_xor_f64(r.hi, sign_x);
    r_lo = fp_xor_f64(r_lo, sign_x);
    // Error bound for Ziv's rounding test:
    // Since any error in e^u or q is damped by q_hi ~ 2 * e^(-2 * |x|), we scale
    // the relative error bound by q_hi:
    //   err = q_hi * TANH_ERR_REL + TANH_ERR_ABS.
    let TANH_ERR_REL: f64 = 1.6263032587282567e-19;
    let TANH_ERR_ABS: f64 = 4.930380657631324e-32;
    let err = multiply_add(q_hi, TANH_ERR_REL, TANH_ERR_ABS);
    let lo_u: f64 = r_lo + err;
    let lo_l: f64 = r_lo - err;
    // Ziv's rounding test in the current rounding mode:
    let upper: f64 = r_hi + lo_u;
    let lower: f64 = r_hi + lo_l;
    if expects_bool_condition_bool(upper == lower) {
        return upper;
    }
    tanh_accurate_128(x)
}

#[inline]
pub unsafe fn tanh_small_eval(x: f64, x_abs: usize) -> f64 {
    if expects_bool_condition_bool(x_abs <= 0x3e40_0000_0000_0000) {
        if expects_bool_condition_bool(x_abs == 0) {
            return x;
        }
        let res = multiply_add(x, -2.7755575615628914e-17, x);
        if expects_bool_condition_bool(x_abs <= 0x0010_0000_0000_0000) {
            if FPBits_f64::new_f64_0(res).base.abs().base.uintval() < 0x0010_0000_0000_0000 {
                set_errno_if_required(34);
                raise_underflow_except_if_required_f64();
            }
        }
        return res;
    }
    let HI_MASK_14: f64 = f64::from_bits(0xFFFFFF8000000000);
    let x_hi = fp_and_f64(x, HI_MASK_14);
    let x_lo: f64 = x - x_hi;
    let x2: f64 = x * x;
    let x2_hi: f64 = x_hi * x_hi;
    let x3_hi: f64 = x2_hi * x_hi;
    let y_hi: f64 = x3_hi * TANH_C0_HI_11;
    // Cubic remainder:
    //   x3_lo ~ x^3 - x_hi^3 = x_lo * (x^2 + x * x_hi + x_hi^2)
    let x2_mid = multiply_add(x, x_hi, x2);
    let x3_sum: f64 = x2_mid + x2_hi;
    let x3_lo: f64 = x_lo * x3_sum;
    // Polynomial remainder:
    //   x^3 * (TANH_C0_HI_11 + P_rem(x^2)) = y_hi + y_lo
    // where:
    //   y_lo ~ x_hi^3 * P_rem(x^2) + x3_lo * (TANH_C0_HI_11 + P_rem(x^2))
    let p_rem = tanh_small_poly(x2);
    let p_full: f64 = TANH_C0_HI_11 + p_rem;
    let y_lo_t: f64 = x3_lo * p_full;
    let y_lo = multiply_add(x3_hi, p_rem, y_lo_t);
    // Leading sum r.hi + r.lo = x + y_hi (exact FastTwoSum in all rounding modes
    // since |y_hi| < 2^-7 * |x|):
    let r = exact_add_1_f64(x, y_hi);
    // Error bound for Ziv's rounding test:
    // The error of y_hi + y_lo is bounded by |y_hi| * 0x1.8p-54, and the rounding
    // error of r.lo + y_lo is bounded by |x| * 2^-103.
    let x_err: f64 = x * 9.860761315262648e-32;
    let err = multiply_add(y_hi, -8.326672684688674e-17, x_err);
    // Low tail bounds lo_{u,l} ~ r.lo + (y_lo +/- err):
    let y_lo_u: f64 = y_lo + err;
    let y_lo_l: f64 = y_lo - err;
    let lo_u: f64 = r.lo + y_lo_u;
    let lo_l: f64 = r.lo + y_lo_l;
    // Ziv's rounding test in the current rounding mode:
    let upper: f64 = r.hi + lo_u;
    let lower: f64 = r.hi + lo_l;
    if expects_bool_condition_bool(upper == lower) {
        return upper;
    }
    tanh_small_accurate_128(x)
}

#[inline(never)]
pub unsafe fn tanh_exceptional(x: f64) -> f64 {
    let xbits = FPBits_f64::new_f64_0(x);
    if xbits.base.base.is_nan() {
        return x + 1.0;
    }
    if xbits.base.base.is_inf() {
        return if xbits.base.is_neg() { -1.0 } else { 1.0 };
    }
    if xbits.base.is_neg() { round_result_slightly_up_f64(-1.0) } else { round_result_slightly_down_f64(1.0) }
}

#[inline(always)]
pub unsafe fn tanh(x: f64) -> f64 {
    let xbits = FPBits_f64::new_f64_0(x);
    let x_abs: usize = xbits.base.abs().base.uintval();
    // - Small bound: 2^-3 = 0x1.0p-3
    let SMALL_BOUND: usize = 0x3fc0_0000_0000_0000;
    // - Saturation bound:
    //   > round(atanh(1 - 2^-54), D, RU)             = 0x1.30fc1931f09cap+4
    //   > round(atanh(1 - 2^-54), D, RD)             = 0x1.30fc1931f09c9p+4
    //   > round(tanh(0x1.30fc1931f09c9p+4), D, RN)   = 0x1.fffffffffffffp-1
    //   > round(tanh(0x1.30fc1931f09cap+4), D, RN)   = 0x1.0p+0
    let OVERFLOW_BOUND: usize = 0x4033_0fc1_931f_09ca;
    if expects_bool_condition_bool(x_abs < SMALL_BOUND || x_abs >= OVERFLOW_BOUND) {
        if x_abs < SMALL_BOUND {
            return tanh_small_eval(x, x_abs);
        }
        return tanh_exceptional(x);
    }
    tanh_eval(x)
}
