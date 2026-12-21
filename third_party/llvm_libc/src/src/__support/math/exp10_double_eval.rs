//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
///
/// \file
/// Double-precision implementation of exp10.
///
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/exp10_double_eval.h
use crate::third_party::llvm_libc::src::src::__support::CPP::bit::bit_cast;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{FPBits, FPType};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::exact_mult;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::fp_bitwise::fp_and;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::math::exp2_accurate_128::LOG2_10_192;
use crate::third_party::llvm_libc::src::src::__support::math::exp_utils::{
    EXP_MASK, EXP_N_BITS, ROUND_BIAS, ROUND_MASK, ROUND_SHIFT, exp2_eval, set_exceptional,
};
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// log(10) = 0x1.26bb1bbb55516p+1 - 0x1.f48ad494ea3e9p-53
pub const LOG_10: NumberPair = NumberPair { lo: -2.1707562233822494e-16, hi: 2.302585092994046 };

/// Fast-path Ziv error bound for exp10:
pub const EXP10_ERR_D: f64 = 8.131516293641283e-20;

/// Exact powers of 10 in double precision: 10^1, 10^2, ..., 10^22.
pub static EXP10_EXACT: rt::Const<[f64; 22]> = rt::Const::new([
    1e01, 1e02, 1e03, 1e04, 1e05, 1e06, 1e07, 1e08, 1e09, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16, 1e17, 1e18, 1e19,
    1e20, 1e21, 1e22,
]);

#[inline(always)]
pub unsafe fn exp10(x: f64) -> f64 {
    let xbits = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(x);
    let x_u = xbits.uintval();
    let x_abs = xbits.abs().uintval();
    // Bound constants (with biased exponent and mantissa bits):
    // - Tiny bound: 10^x ~ 1 when |x| <= 2^-54 / log(10)
    //   > round(2^-54 / log(10), D, RD) = 0x1.bcb7b1526e50ep-56
    //   > round(2^-54 / log(10), D, RU) = 0x1.bcb7b1526e50fp-56
    let tiny_bound: usize = 0x3c7b_cb7b_1526_e50f;
    // - Overflow bound: 10^x overflows when x >= log10(2^1024)
    //   > round(log10(2^1024), D, RU) = 0x1.34413509f79ffp+8
    // -0x1.34413509f79ffp+8:
    let neg_overflow_bound: usize = 0xc073_4413_509f_79ff;
    // - Underflow bound: 10^x underflows to 0 when x <= log10(2^-1075)
    //   > round(log10(2^-1075), D, RD) = -0x1.439b746e36b53p+8
    let underflow_bound: usize = 0xc074_39b7_46e3_6b53;
    // Normal non-tiny range: TINY_BOUND <= |x| < OVERFLOW_BOUND.
    if x_abs.wrapping_sub(tiny_bound) >= 0x4073_4413_509f_79ff - 0x3c7b_cb7b_1526_e50f {
        // Exclude non-underflowing negative inputs in
        // (UNDERFLOW_BOUND, NEG_OVERFLOW_BOUND].
        if x_u < neg_overflow_bound || x_u >= underflow_bound {
            return set_exceptional(x);
        }
    }
    // Exact outputs when x = 1, 2, ..., 22 (must not raise FE_INEXACT).
    // 0x3ff0 = high 16 bits of 0x1.0p+0 (1.0)
    // 0x4036 = high 16 bits of 0x1.6p+4 (22.0)
    if x_u << 16 == 0 {
        let d = ((x_u >> 48) as u32).wrapping_sub(0x3ff0);
        if d <= 0x46 {
            let scaled: u32 = (16 | (d & 0xf)) << (d >> 4);
            if (scaled & 0xf) == 0 {
                return *EXP10_EXACT.p().cast::<f64>().offset(((scaled >> 4) - 1) as isize);
            }
        }
    }
    // Now -0x1.439b746e36b53p+8 < x < -0x1.bcb7b1526e50ep-56 or
    //     0x1.bcb7b1526e50ep-56 < x < 0x1.34413509f79ffp+8.

    // Range reduction:
    // Let x = k * (log10(2) / 2^N) + dx
    // in which:
    //   k   = round(x * 2^N * log2(10))
    //   hi  = k >> N
    //   idx = k & (2^N - 1)
    // then:
    //   10^x = 2^hi * 2^(idx / 2^N) * exp(dx * log(10)).
    //
    // Using ROUND_BIAS, ROUND_SHIFT, and ROUND_MASK (see exp_utils.h), we compute
    // k_biased = fma(x, LOG2_10_SCALE, ROUND_BIAS) and extract in parallel:
    //   kd  = (k_biased & ROUND_MASK) - ROUND_SHIFT
    //   hi  = (int32_t)(k_bits >> 19) >> (13 + N)
    //   idx = (k_bits >> 32) & (2^N - 1).
    let log2_10_scale: f64 = 425.20679614558236;
    let k_biased = multiply_add(x, log2_10_scale, ROUND_BIAS);
    let kd = fp_and(k_biased, ROUND_MASK) - ROUND_SHIFT;
    let k_bits = bit_cast::<usize, _>(k_biased.p());
    let hi = ((k_bits >> 19) as i32).wrapping_shr((13 + EXP_N_BITS) as u32);
    let idx = ((k_bits >> 32) as i32 & EXP_MASK) as u32;
    // With FMA, we use the full 53-bit:
    //   MLOG10_2_HI_53 = -2^-7 * log10(2) = -0x1.34413509f79ffp-9 (lsb = 2^-61)
    // and pre-multiplied remainder:
    //   MLOG10_2_MID_53_LOG10 = (-2^-7 * log10(2) - MLOG10_2_HI_53) * log(10)
    //                         = 0x1.dc5b0a78f8364p-65
    // to compute:
    //   u = (x - k * 2^-7 * log10(2)) * log(10) ~ t1 * log(10) + corr
    // where:
    //   t1   = fma(kd, MLOG10_2_HI_53, x)   (exact for k != 0)
    //   corr = kd * MLOG10_2_MID_53_LOG10   (|corr| < 2^18 * 2^-64 = 2^-46).
    //
    // Writing:
    //   exp(u.hi + d) = exp(u.hi) * exp(d)
    //                 ~ (1 + u.hi + u.hi^2 * P(u.hi)) * (1 + d),
    // we fold the linear cross-term u.hi * corr into u.lo.
    let mlog10_2_hi_53: f64 = -0.002351796841124853;
    let mlog10_2_mid_53_log10: f64 = 5.0436113998798737e-20;
    let t1 = multiply_add(kd, mlog10_2_hi_53, x); // exact
    let corr = kd * mlog10_2_mid_53_log10;
    let mut u = exact_mult(t1, LOG_10.hi);
    let lo1 = multiply_add(t1, LOG_10.lo, corr);
    let lo2 = multiply_add(u.hi, corr, lo1);
    u.lo += lo2;
    exp2_eval(x, u, hi, idx, EXP10_ERR_D, LOG2_10_192.p())
}
