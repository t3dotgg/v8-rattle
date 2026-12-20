//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
///
/// \file
/// Double-precision implementation of exp2.
///
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/exp2_double_eval.h
use crate::third_party::llvm_libc::src::src::__support::CPP::bit::bit_cast;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{FPBits, FPType};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::exact_mult;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::fp_bitwise::fp_and;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::math::exp2_accurate_128::ExpBase192;
use crate::third_party::llvm_libc::src::src::__support::math::exp_utils::{
    EXP2_ERR_D, EXP_MASK, EXP_N_BITS, EXP_SCALE, EXP_SCALE_INV, LOG_2, ROUND_BIAS, ROUND_MASK, ROUND_SHIFT, exp2_eval,
    set_exceptional,
};

#[inline(always)]
pub unsafe fn exp2(x: f64) -> f64 {
    let xbits = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(x);
    let x_u = xbits.base.uintval();
    let x_abs = xbits.base.abs().base.uintval();
    // Bound constants (with biased exponent and mantissa bits):
    // - Tiny bound: nextafter(2^-54, +inf) = 0x1.0000000000001p-54
    //   (since |x| <= 2^-54 is handled by 1.0 + x in set_exceptional)
    let tiny_bound: usize = 0x3c90_0000_0000_0001;
    // - Overflow bound: 1024.0
    // -1024.0
    let neg_overflow_bound: usize = 0xc090_0000_0000_0000;
    // - Underflow bound: -1075.0
    let underflow_bound: usize = 0xc090_cc00_0000_0000;
    // Normal range: 2^-54 <= |x| < 1024.
    if x_abs.wrapping_sub(tiny_bound) >= 0x4090_0000_0000_0000 - 0x3c90_0000_0000_0001 {
        // Exclude non-underflowing negative inputs in (-1075, -1024].
        if x_u < neg_overflow_bound || x_u >= underflow_bound {
            return set_exceptional(x);
        }
    }
    // Now -1075 < x < -2^-54 or 2^-54 < x < 1024.

    // Range reduction:
    // Let x = k * 2^-N + dx
    // in which:
    //   k   = round(x * 2^N)
    //   hi  = k >> N
    //   idx = k & (2^N - 1)
    // then:
    //   2^x = 2^hi * 2^(idx / 2^N) * 2^dx.
    //
    // Using ROUND_BIAS, ROUND_SHIFT, and ROUND_MASK (see exp_utils.h), we compute
    // k_biased = fma(x, EXP_SCALE, ROUND_BIAS) and extract in parallel:
    //   kd  = (k_biased & ROUND_MASK) - ROUND_SHIFT
    //   hi  = (int32_t)(k_bits >> 19) >> (13 + N)
    //   idx = (k_bits >> 32) & (2^N - 1).
    let k_biased = multiply_add(x, EXP_SCALE, ROUND_BIAS);
    let kd = fp_and(k_biased, ROUND_MASK) - ROUND_SHIFT;
    let k_bits = bit_cast::<f64, usize>(&raw const k_biased);
    let hi = ((k_bits >> 19) as i32).wrapping_shr((13 + EXP_N_BITS) as u32);
    let idx = ((k_bits >> 32) as i32 & EXP_MASK) as u32;
    let dx = multiply_add(kd, -EXP_SCALE_INV, x); // exact
    let mut u = exact_mult(dx, LOG_2.hi);
    u.lo = multiply_add(dx, LOG_2.lo, u.lo);
    exp2_eval(x, u, hi, idx, EXP2_ERR_D, std::ptr::null::<ExpBase192>())
}
