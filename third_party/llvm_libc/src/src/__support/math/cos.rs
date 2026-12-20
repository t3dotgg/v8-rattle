//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
///
/// \file
/// Implementation header for cos.
///
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/cos.h
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{
    FPBitsF64, FPRepSemIEEE754Binary64, FPStorage, FPType,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::{
    exact_add_fast2_sum, quick_mult_number_pair,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float::{DyadicFloat, quick_add_128, quick_mul};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::except_value_utils::round_result_slightly_down;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::big_int::BigInt;
use crate::third_party::llvm_libc::src::src::__support::math::range_reduction_double_common::{
    LargeRangeReduction, SIN_K_PI_OVER_128_F128, range_reduction_small, range_reduction_small_f128,
};
use crate::third_party::llvm_libc::src::src::__support::math::range_reduction_double_fma::SIN_K_PI_OVER_128;
use crate::third_party::llvm_libc::src::src::__support::math::sincos_eval::{sincos_eval, sincos_eval_dyadic_float};
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair;
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;

#[inline]
pub unsafe fn cos_accurate(x: f64, x_e: u16, k: u32, range_reduction_large: *const LargeRangeReduction) -> f64 {
    rt::local!(DyadicFloat<128, 2>, u_f128 = DyadicFloat::<128, 2>::construct::<{ BigInt::<128, 2>::WORD_COUNT }>());
    rt::local!(DyadicFloat<128, 2>, sin_u = DyadicFloat::<128, 2>::construct::<{ BigInt::<128, 2>::WORD_COUNT }>());
    rt::local!(DyadicFloat<128, 2>, cos_u = DyadicFloat::<128, 2>::construct::<{ BigInt::<128, 2>::WORD_COUNT }>());
    if (x_e as i32) < FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS + 16 {
        *u_f128 = range_reduction_small_f128(x);
    } else {
        *u_f128 = LargeRangeReduction::accurate(range_reduction_large);
    }
    sincos_eval_dyadic_float(u_f128, sin_u, cos_u);
    let get_sin_k = CosAccurateClosure { _empty: 0 };
    // -sin(k * pi/128) = sin((k + 128) * pi/128)
    // cos(k * pi/128) = sin(k * pi/128 + pi/2) = sin((k + 64) * pi/128).
    let msin_k_f128 = CosAccurateClosure::call(&raw const get_sin_k, k.wrapping_add(128));
    let cos_k_f128 = CosAccurateClosure::call(&raw const get_sin_k, k.wrapping_add(64));
    // cos(x) = cos((k * pi/128 + u)
    //        = cos(u) * cos(k*pi/128) - sin(u) * sin(k*pi/128)
    let r = quick_add_128(
        quick_mul::<128, 2, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(&raw const cos_k_f128, cos_u),
        quick_mul::<128, 2, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(&raw const msin_k_f128, sin_u),
    );
    // TODO: Add assertion if Ziv's accuracy tests fail in debug mode.
    // https://github.com/llvm/llvm-project/issues/96452.

    DyadicFloat::<128, 2>::to_f64(&raw const r)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CosAccurateClosure {
    pub _empty: u8,
}

impl CosAccurateClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, kk: u32) -> DyadicFloat<128, 2> {
        let idx: u32 = if (kk & 64) != 0 { 64 - (kk & 63) } else { kk & 63 };
        let mut ans = *(SIN_K_PI_OVER_128_F128.p() as *const DyadicFloat<128, 2>).offset(idx as isize);
        if (kk & 128) != 0 {
            ans.sign = Sign::NEG;
        }
        ans
    }
}

#[inline]
pub unsafe fn cos(x: f64) -> f64 {
    let xbits = FPBitsF64::new(x);
    let x_e = xbits.base.get_biased_exponent();
    let mut y = NumberPair::new();
    let mut range_reduction_large = LargeRangeReduction::new();
    // |x| < 2^16.
    let k: u32;
    if (x_e as i32) < FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS + 16 {
        // |x| < 2^-4
        if (x_e as i32) < FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS - 4 {
            // |x| < 2^-27
            if (x_e as i32) < FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS - 27 {
                // Signed zeros.
                if x == 0.0 {
                    return 1.0;
                }
                // For |x| < 2^-27, |cos(x) - 1| < |x|^2/2 < 2^-54 = ulp(1 - 2^-53)/2.
                return round_result_slightly_down(1.0);
            }
            // No range reduction needed.

            // Use degree-8 polynomial approximation:
            //   cos(x) ~ 1 + a1 * x^2 + a2 * x^4 + a3 * x^6 + a4 * x^8
            //          ~ 1 + x^2 * Q(x^2).
            // > P = fpminimax(cos(x), [|0, 2, 4, 6, 8|], [|1, D...|], [0, 2^-4]);
            // > dirtyinfnorm(cos(x) - P, [-2^-4, 2^-4]);
            // 0x1.3cfe...p-70
            // > P;
            let x_sq = x * x;
            let c0 = multiply_add(x_sq, (*COS_COEFFS.p())[1], (*COS_COEFFS.p())[0]);
            let c1 = multiply_add(x_sq, (*COS_COEFFS.p())[3], (*COS_COEFFS.p())[2]);
            let x4 = x_sq * x_sq;
            let r_lo = multiply_add(x4, c1, c0) * x_sq;
            // Overall errors <= 1.0 * ulp(x^2) + 2^-69 for default rounding mode
            //                <= 2.0 * ulp(x^2) + 2^-69 for directed rounding mode.
            let err = multiply_add(x_sq, 4.440892098500626e-16, 1.6940658945086007e-21);
            let r_lo_u = r_lo + err;
            let r_lo_l = r_lo - err;
            let r_upper: f64 = 1.0 + r_lo_u;
            let r_lower: f64 = 1.0 + r_lo_l;
            if r_upper == r_lower {
                return r_upper;
            }
            k = range_reduction_small(x, &raw mut y);
            return cos_accurate(x, x_e, k, &raw const range_reduction_large);
        } else {
            // Small range reduction.
            k = range_reduction_small(x, &raw mut y);
        }
    } else {
        // Inf or NaN
        if x_e as i32 > 2 * FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS {
            if xbits.base.base.is_signaling_nan() {
                return FPBitsF64::get_val(&FPRepSemIEEE754Binary64::quiet_nan(Sign::POS, 0));
            }
            // cos(+-Inf) = NaN
            if xbits.base.get_mantissa() == 0 {}
            return FPBitsF64::get_val(&FPRepSemIEEE754Binary64::quiet_nan(Sign::POS, 0));
        }
        // Large range reduction.
        k = LargeRangeReduction::fast(&raw mut range_reduction_large, x, &raw mut y);
    }
    let mut sin_y = NumberPair::new();
    let mut cos_y = NumberPair::new();
    let err = sincos_eval(y, &raw mut sin_y, &raw mut cos_y);
    // Fast look up version, but needs 256-entry table.
    // -sin(k * pi/128) = sin((k + 128) * pi/128)
    // cos(k * pi/128) = sin(k * pi/128 + pi/2) = sin((k + 64) * pi/128).
    let msin_k = *(SIN_K_PI_OVER_128.p() as *const NumberPair).offset((k.wrapping_add(128) & 255) as isize);
    let cos_k = *(SIN_K_PI_OVER_128.p() as *const NumberPair).offset((k.wrapping_add(64) & 255) as isize);
    // After range reduction, k = round(x * 128 / pi) and y = x - k * (pi / 128).
    // So k is an integer and -pi / 256 <= y <= pi / 256.
    // Then cos(x) = cos((k * pi/128 + y)
    //             = cos(y) * cos(k*pi/128) - sin(y) * sin(k*pi/128)
    let cos_k_cos_y = quick_mult_number_pair(cos_y, cos_k);
    let msin_k_sin_y = quick_mult_number_pair(sin_y, msin_k);
    // When k != 64 mod 128,
    //   |cos( k * pi/128 )| > pi/128 - epsilon > |y| >= |sin(y)|,
    // and cos(y) > 1 - pi/128.  So we can use Fast2Sum for the subtraction:
    //   cos(y) * cos(k*pi/128) - sin(y) * sin(k*pi/128).
    let mut rr = exact_add_fast2_sum(cos_k_cos_y.hi, msin_k_sin_y.hi);
    rr.lo += msin_k_sin_y.lo + cos_k_cos_y.lo;
    let rlp = rr.lo + err;
    let rlm = rr.lo - err;
    let r_upper = rr.hi + rlp; // (rr.lo + ERR);
    let r_lower = rr.hi + rlm; // (rr.lo - ERR);
    // Ziv's rounding test.
    if r_upper == r_lower {
        return r_upper;
    }
    cos_accurate(x, x_e, k, &raw const range_reduction_large)
}

// No range reduction needed.

/// Use degree-8 polynomial approximation:
///   cos(x) ~ 1 + a1 * x^2 + a2 * x^4 + a3 * x^6 + a4 * x^8
///          ~ 1 + x^2 * Q(x^2).
/// > P = fpminimax(cos(x), [|0, 2, 4, 6, 8|], [|1, D...|], [0, 2^-4]);
/// > dirtyinfnorm(cos(x) - P, [-2^-4, 2^-4]);
/// 0x1.3cfe...p-70
/// > P;
pub static COS_COEFFS: rt::Const<[f64; 4]> =
    rt::Const::new([-0.5, 0.041666666666661425, -0.0013888888826265567, 2.479925520961421e-05]);
