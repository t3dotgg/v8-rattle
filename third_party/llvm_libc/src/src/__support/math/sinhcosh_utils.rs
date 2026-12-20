//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
///
/// \file
/// Shared utilities for double-precision sinh and cosh functions.
///
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/sinhcosh_utils.h
use crate::third_party::llvm_libc::src::src::__support::CPP::bit::bit_cast;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::FPBits_f64;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::{exact_add_1_f64, exact_sub_1_f64};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::fp_bitwise::{fp_and_f64, fp_xor_f64, scale_exp2_f64};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::math::exp_utils::{
    EXP2_MID, EXP_MASK, EXP_N_BITS, EXP_P_COEFFS, MLOG_2_EXP2_HI, MLOG_2_EXP2_MID, ROUND_BIAS, ROUND_MASK, ROUND_SHIFT,
};
use crate::third_party::llvm_libc::src::src::__support::math::sinhcosh_accurate_128::exp_pm_accurate_128;
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair_f64;

/// Evaluate:
///   sinh(x) = (e^x - e^-x) / 2   (when is_sinh is true)
///   cosh(x) = (e^x + e^-x) / 2   (when is_sinh is false, with x >= 0)
/// in double-double precision for 2^-2 <= |x| < 0x1.633ce8fb9f87ep+9 (sinh) or
/// 2^-27 < x < 0x1.633ce8fb9f87ep+9 (cosh), falling back to
/// exp_pm_accurate_128(x, is_sinh) when Ziv's rounding test fails.
///
/// Range reduction:
/// Let |x| = k_p * (log(2) / 2^7) + u
/// in which:
///   k_p   = round(|x| * 2^7 * log2(e)),  k_m = -k_p
///   hi_p  = k_p >> 7,                    idx_p = k_p & 0x7f
///   hi_m  = k_m >> 7,                    idx_m = k_m & 0x7f
///   |u|  <= 2^-8 * log(2)
/// then:
///   e^|x|  = 2^hi_p * 2^(idx_p / 2^7) * e^u
///   e^-|x| = 2^hi_m * 2^(idx_m / 2^7) * e^-u
///          = 2^hi_p * (2^(hi_m - hi_p) * 2^(idx_m / 2^7)) * e^-u.
///
/// Factoring out 2^(hi_p - 1):
///   (e^|x| -/+ e^-|x|) / 2 = 2^(hi_p - 1) * (m_p * e^u + m_m * e^-u)
/// where:
///   m_p = 2^(idx_p / 2^7)
///   m_m = (-/+ 1) * 2^(hi_m - hi_p) * 2^(idx_m / 2^7).
///
/// For |x| < 0x1.633ce8fb9f87ep+9, hi_p is in [0, 1025] so hi_p - 1 is in
/// [-1, 1024]. When hi_p == 1025, idx_p == 0 and u < 0, which keeps:
///   r = m_p * e^u + m_m * e^-u < 1.0
/// (biased exponent 1022). Adding hi_p - 1 = 1024 in scale_exp2(r, hi_p - 1)
/// produces biased exponent 2046, handling the top octave
/// [1024 * log(2), 1025 * log(2)) without a separate branch.
#[inline(always)]
pub unsafe fn exp_pm_eval(x: f64, is_sinh: bool) -> f64 {
    let xbits = FPBits_f64::new_f64_0(x);
    let x_a = FPBits_f64::get_val(&xbits.base.abs());
    let LOG2_E_SCALE: f64 = 184.6649652337873;
    // Using ROUND_BIAS, ROUND_SHIFT, and ROUND_MASK (see exp_utils.h), we compute
    // k_biased = fma(x_a, LOG2_E_SCALE, ROUND_BIAS) and extract in parallel:
    //   kd  = (k_biased & ROUND_MASK) - ROUND_SHIFT
    //   k_p = (k_bits >> 32) & 0x3'ffff.
    let k_biased = multiply_add(x_a, LOG2_E_SCALE, ROUND_BIAS);
    let kd = fp_and_f64(k_biased, ROUND_MASK) - ROUND_SHIFT;
    let k_p = (bit_cast::<f64, usize>(&raw const k_biased) >> 32) as i32 & 0x3_ffff;
    let k_m = k_p.wrapping_neg();
    let hi_p = k_p.wrapping_shr(EXP_N_BITS as u32);
    let idx_p = (k_p & EXP_MASK) as u32;
    let hi_m = k_m.wrapping_shr(EXP_N_BITS as u32);
    let idx_m = (k_m & EXP_MASK) as u32;
    // Secondary exponent offset:
    //   exp_diff = hi_m - hi_p
    // clamped at -100 (where e^-|x| <= 2^-99 * e^|x| << SINH_ERR_D) to avoid
    // underflow in m_m:
    let exp_diff = hi_m.wrapping_sub(hi_p);
    let clamped_diff: i32 = if exp_diff > -100 { exp_diff } else { -100 };
    // Subtracting (1 << 11) = 0x800 (for sinh) sets bit 11 of the 12-bit
    // two's-complement exponent field, flipping the sign bit of m_m when shifted
    // left by 52 in scale_exp2:
    let sign_shift = (is_sinh as i32) << 11;
    let scale_m = clamped_diff.wrapping_sub(sign_shift);
    let m_p = *(EXP2_MID.p() as *const NumberPair_f64).offset(idx_p as isize);
    // Scale m_m = EXP2_MID[idx_m] by (-/+ 1) * 2^clamped_diff:
    // - Since m_m.hi is in [1, 2), we use scale_exp2(m_m.hi, scale_m) directly.
    // - Since EXP2_MID[0].lo == 0.0, we scale m_m.lo by multiplying by:
    //     s_m = scale_exp2(1.0, scale_m).
    let s_m = scale_exp2_f64(1.0, scale_m);
    let mut m_m = *(EXP2_MID.p() as *const NumberPair_f64).offset(idx_m as isize);
    m_m.lo *= s_m;
    m_m.hi = scale_exp2_f64(m_m.hi, scale_m);
    // Reduced argument:
    //   u = (x_a + kd * MLOG_2_EXP2_HI) + kd * MLOG_2_EXP2_MID.
    // Since MLOG_2_EXP2_HI has 35 significant bits and |kd| < 2^18,
    //   t1 = fma(kd, MLOG_2_EXP2_HI, x_a)
    // is exact in all rounding modes with or without FMA.
    let t1 = multiply_add(kd, MLOG_2_EXP2_HI, x_a); // exact
    let u = multiply_add(kd, MLOG_2_EXP2_MID, t1);
    let u2 = u * u;
    // Separate e^(+/-u) into even and odd parts:
    //   e^u  ~ (1 + u^2 * P_even(u^2)) + (u + u^3 * P_odd(u^2))
    //   e^-u ~ (1 + u^2 * P_even(u^2)) - (u + u^3 * P_odd(u^2))
    // where:
    //   P_even(u^2) = p_0 + p_2 * u^2
    //   P_odd(u^2)  = p_1 + p_3 * u^2
    // Then:
    //   m_p * e^u + m_m * e^-u
    //     ~ (m_p + m_m) * (1 + u^2 * P_even(u^2))
    //       + (m_p - m_m) * (u + u^3 * P_odd(u^2)).
    let p_even = multiply_add(u2, (*EXP_P_COEFFS.p())[2], (*EXP_P_COEFFS.p())[0]);
    let p_odd = multiply_add(u2, (*EXP_P_COEFFS.p())[3], (*EXP_P_COEFFS.p())[1]);
    // Decompose m_p * e^u + m_m * e^-u ~ r_hi + r_lo:
    //   s.hi + s.lo  = m_p.hi + m_m.hi   (exact FastTwoSum)
    //   d.hi + d.lo  = m_p.hi - m_m.hi   (exact FastTwoSum)
    //   r_hi + r_err = s.hi + d.hi * t1
    //   r_lo         ~ r_err + (s.lo + (m_p.lo - m_m.lo + d.lo) * t1)
    //                  + ((m_p.lo + m_m.lo) + s.hi * u^2 * P_even(u^2))
    //                  + d.hi * (kd * MLOG_2_EXP2_MID + u^3 * P_odd(u^2)).
    //
    // For |x| >= 2^-2, k_p >= 46 so hi_p >= 0 and hi_m <= -1, hence
    // m_p.hi >= 1.0 > |m_m.hi|. By Sterbenz's lemma, both (s.hi - m_p.hi) and
    // (m_p.hi - d.hi) are exact in all rounding modes.
    let s = exact_add_1_f64(m_p.hi, m_m.hi);
    let d = exact_sub_1_f64(m_p.hi, m_m.hi);
    // Leading term r_hi = round(s.hi + d.hi * t1) and its rounding error r_err:
    // Since |d.hi * t1| <= 2^-7 * log(2) < 2^-7 and s.hi > 2^-2, (s.hi - r_hi) is
    // exact by Sterbenz's lemma.
    let mut r_hi = multiply_add(d.hi, t1, s.hi);
    let r_t = s.hi - r_hi; // exact
    let r_err = multiply_add(d.hi, t1, r_t);
    // Odd polynomial and low reduced-argument correction:
    //   odd_lo ~ (u - t1) + u^3 * P_odd(u^2) = kd * MLOG_2_EXP2_MID + u^3 * p_odd
    let t2 = kd * MLOG_2_EXP2_MID;
    let u3 = u * u2;
    let odd_lo = multiply_add(u3, p_odd, t2);
    // Combine table low parts and polynomial terms in parallel with the
    // FastTwoSum residuals (s.lo, d.lo) and r_hi rounding error (r_err):
    //   mp_lo   ~ m_p.lo * (1 + t1)
    //   mm_lo   ~ m_m.lo * (1 - t1)
    //   even_lo ~ mp_lo + (s.hi * u^2) * P_even(u^2)
    //   poly_lo ~ even_lo + d.hi * odd_lo
    let mp_lo = multiply_add(m_p.lo, t1, m_p.lo);
    let mut mm_lo = multiply_add(-m_m.lo, t1, m_m.lo);
    let s_u2 = s.hi * u2;
    let even_lo = multiply_add(s_u2, p_even, mp_lo);
    let mut poly_lo = multiply_add(d.hi, odd_lo, even_lo);
    // Total linear error from FastTwoSum residuals and r_hi rounding:
    //   sd_lo   ~ s.lo + d.lo * t1
    //   err_tot ~ r_err + sd_lo
    let sd_lo = multiply_add(d.lo, t1, s.lo);
    let mut err_tot = r_err + sd_lo;
    // Apply sign(x) to r_hi, mm_lo, poly_lo, and err_tot before the final Ziv
    // test additions so that (r_hi + lo_u) and (r_hi + lo_l) round in the active
    // rounding direction for negative inputs (for cosh, the caller passes x >= 0
    // so sign_x == +0.0):
    let sign_x = fp_xor_f64(x, x_a);
    r_hi = fp_xor_f64(r_hi, sign_x);
    mm_lo = fp_xor_f64(mm_lo, sign_x);
    poly_lo = fp_xor_f64(poly_lo, sign_x);
    err_tot = fp_xor_f64(err_tot, sign_x);
    // Fold +/-SINH_ERR_D into mm_lo off the critical path so tail_{u,l} and
    // err_tot finish in parallel:
    let SINH_ERR_D: f64 = 6.776263578034403e-20;
    let mm_lo_u = mm_lo + SINH_ERR_D;
    let mm_lo_l = mm_lo - SINH_ERR_D;
    let tail_u = poly_lo + mm_lo_u;
    let tail_l = poly_lo + mm_lo_l;
    let lo_u = err_tot + tail_u;
    let lo_l = err_tot + tail_l;
    // Ziv's rounding test in the current rounding mode:
    let upper = r_hi + lo_u;
    let lower = r_hi + lo_l;
    if upper == lower {
        return scale_exp2_f64(upper, hi_p.wrapping_sub(1));
    }
    exp_pm_accurate_128(x, is_sinh)
}
