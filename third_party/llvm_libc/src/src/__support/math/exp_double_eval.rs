//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
///
/// \file
/// Double-precision implementation of exp.
///
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/exp_double_eval.h
use crate::third_party::llvm_libc::src::src::__support::CPP::bit::bit_cast_usize_f64;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::FPBits_f64;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::fp_bitwise::fp_and_f64;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::macros::optimization::expects_bool_condition_bool;
use crate::third_party::llvm_libc::src::src::__support::math::exp2_accurate_128::LOG2_E_192;
use crate::third_party::llvm_libc::src::src::__support::math::exp_utils::{
    EXP_ERR_D, EXP_MASK, EXP_N_BITS, ROUND_BIAS, ROUND_MASK, ROUND_SHIFT, exp2_eval, set_exceptional,
};
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair_f64;

#[inline(always)]
pub unsafe fn exp(x: f64) -> f64 {
    let xbits = FPBits_f64::new_f64_0(x);
    let x_u: usize = xbits.base.uintval();
    let x_abs: usize = xbits.base.abs().base.uintval();
    // Bound constants (with biased exponent and mantissa bits):
    // - Tiny bound: 2^-53 = 0x1.0p-53 (for |x| < 2^-53, exp(x) rounds to 1.0 + x)
    let TINY_BOUND: usize = 0x3ca0_0000_0000_0000;
    // - Overflow bound:
    //   > round(log(2^1023 * (2 - 2^-52)), D, RU) = 0x1.62e42fefa39f0p+9
    //   > round(log(2^1023 * (2 - 2^-52)), D, RD) = 0x1.62e42fefa39efp+9
    //   > round(log(2^1023 * (2 - 2^-52)), D, RN) = 0x1.62e42fefa39efp+9
    //   > round(exp(0x1.62e42fefa39f0p+9), D, RN) = +inf
    let OVERFLOW_BOUND: usize = 0x4086_2e42_fefa_39f0;
    // -0x1.62e42fefa39f0p+9:
    let NEG_OVERFLOW_BOUND: usize = 0xc086_2e42_fefa_39f0;
    // - Underflow bound: min denormal number / 2 = 2^-1075
    //   > round(log(2^-1075), D, RN) = -0x1.74910d52d3052p+9
    let UNDERFLOW_BOUND: usize = 0xc087_4910_d52d_3052;
    // Normal range: 2^-53 <= |x| < 0x1.62e42fefa39f0p+9.
    if expects_bool_condition_bool(x_abs.wrapping_sub(TINY_BOUND) >= OVERFLOW_BOUND.wrapping_sub(TINY_BOUND)) {
        // Exclude non-underflowing negative inputs in
        // (UNDERFLOW_BOUND, NEG_OVERFLOW_BOUND].
        if expects_bool_condition_bool(x_u < NEG_OVERFLOW_BOUND || x_u >= UNDERFLOW_BOUND) {
            return set_exceptional(x);
        }
    }
    // Range reduction:
    // Let x = k * (log(2) / 2^N) + u
    // in which:
    //   k   = round(x * 2^N * log2(e))
    //   hi  = k >> N
    //   idx = k & (2^N - 1)
    // then:
    //   exp(x) = 2^hi * 2^(idx / 2^N) * exp(u).
    //
    // Using ROUND_BIAS, ROUND_SHIFT, and ROUND_MASK (see exp_utils.h), we compute
    // k_biased = fma(x, LOG2_E_SCALE, ROUND_BIAS) and extract in parallel:
    //   kd  = (k_biased & ROUND_MASK) - ROUND_SHIFT
    //   hi  = (int32_t)(k_bits >> 19) >> (13 + N)
    //   idx = (k_bits >> 32) & (2^N - 1).
    let LOG2_E_SCALE: f64 = 184.6649652337873;
    let k_biased = multiply_add(x, LOG2_E_SCALE, ROUND_BIAS);
    let kd: f64 = fp_and_f64(k_biased, ROUND_MASK) - ROUND_SHIFT;
    let k_bits = bit_cast_usize_f64(&raw const k_biased);
    let hi: i32 = ((k_bits >> 19) as i32).wrapping_shr((13 + EXP_N_BITS) as u32);
    let idx: u32 = (k_bits >> 32) as u32 & EXP_MASK as u32;
    // With FMA, we use the full 53-bit:
    //   MLOG_2_HI_53 = -2^-7 * log(2) = -LOG_2.hi * EXP_SCALE_INV  (lsb = 2^-60)
    // to compute:
    //   u = x - k * 2^-7 * log(2) ~ t1 + d
    // where:
    //   t1 = fma(kd, MLOG_2_HI_53, x)
    //   d  = kd * MLOG_2_LO_53         (|d| < 2^18 * 2^-62 = 2^-44).
    //
    // For k != 0, |x| >= 2^-8 * log(2) > 2^-9 so lsb(x) >= 2^-61, and since kd is
    // an integer, lsb(kd * MLOG_2_HI_53) >= 2^-60. Because |t1| < 2^-8, every
    // non-zero bit of x + kd * MLOG_2_HI_53 lies in [2^-61, 2^-9] (at most 53
    // bits), so:
    //   t1 = fma(kd, MLOG_2_HI_53, x)
    // is exact.
    //
    // In exp2_eval, P(u.hi) is evaluated at u.hi = t1 alone. Writing:
    //   exp(t1 + d) = exp(t1) * exp(d)
    //               ~ (1 + t1 + t1^2 * P(t1)) * (1 + d)
    //               ~ 1 + t1 + d * (1 + t1) + t1^2 * P(t1),
    // we fold the linear cross-term t1 * d into:
    //   u.lo = fma(t1, d, d),
    // bounding the omitted term:
    //   |t1^2 * P(t1) * d| < 2^-63.
    let MLOG_2_HI_53: f64 = -0.0054152123481245725;
    let MLOG_2_LO_53: f64 = -1.8117553233174215e-19;
    let t1 = multiply_add(kd, MLOG_2_HI_53, x);
    let d: f64 = kd * MLOG_2_LO_53;
    let u_lo = multiply_add(t1, d, d);
    let u = NumberPair_f64 { lo: u_lo, hi: t1 };
    exp2_eval(x, u, hi, idx, EXP_ERR_D, LOG2_E_192.p())
}
