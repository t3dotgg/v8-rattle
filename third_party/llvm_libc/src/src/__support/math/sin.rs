//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
///
/// \file
/// Implementation header for sin.
///
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/sin.h
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{
    FPBitsF64, FPRepSemIEEE754Binary64, FPStorage, FPType,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::{
    exact_add_fast2_sum, quick_mult_number_pair,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float::{DyadicFloat, quick_add_128, quick_mul};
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
pub unsafe fn sin_accurate(x: f64, x_e: u16, k: u32, range_reduction_large: *const LargeRangeReduction) -> f64 {
    rt::local!(DyadicFloat<128, 2>, u_f128 = DyadicFloat::<128, 2>::construct::<{ BigInt::<128, 2>::WORD_COUNT }>());
    rt::local!(DyadicFloat<128, 2>, sin_u = DyadicFloat::<128, 2>::construct::<{ BigInt::<128, 2>::WORD_COUNT }>());
    rt::local!(DyadicFloat<128, 2>, cos_u = DyadicFloat::<128, 2>::construct::<{ BigInt::<128, 2>::WORD_COUNT }>());
    if (x_e as i32) < FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS + 16 {
        *u_f128 = range_reduction_small_f128(x);
    } else {
        *u_f128 = LargeRangeReduction::accurate(range_reduction_large);
    }
    sincos_eval_dyadic_float(u_f128, sin_u, cos_u);
    let get_sin_k = SinAccurateClosure { _empty: 0 };
    // cos(k * pi/128) = sin(k * pi/128 + pi/2) = sin((k + 64) * pi/128).
    let sin_k_f128 = SinAccurateClosure::call(&raw const get_sin_k, k);
    let cos_k_f128 = SinAccurateClosure::call(&raw const get_sin_k, k.wrapping_add(64));
    // sin(x) = sin(k * pi/128 + u)
    //        = sin(u) * cos(k*pi/128) + cos(u) * sin(k*pi/128)
    let r = quick_add_128(
        quick_mul::<128, 2, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(&raw const sin_k_f128, cos_u),
        quick_mul::<128, 2, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(&raw const cos_k_f128, sin_u),
    );
    // TODO: Add assertion if Ziv's accuracy tests fail in debug mode.
    // https://github.com/llvm/llvm-project/issues/96452.

    DyadicFloat::<128, 2>::to_f64(&raw const r)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SinAccurateClosure {
    pub _empty: u8,
}

impl SinAccurateClosure {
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
pub unsafe fn sin(x: f64) -> f64 {
    let xbits = FPBitsF64::new(x);
    let x_e = xbits.base.get_biased_exponent();
    let mut y = NumberPair::new();
    let mut range_reduction_large = LargeRangeReduction::new();
    // |x| < 2^16
    let k: u32;
    if (x_e as i32) < FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS + 16 {
        // |x| < 2^-4
        if (x_e as i32) < FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS - 4 {
            // |x| < 2^-26, |sin(x) - x| < ulp(x)/2.
            if (x_e as i32) < FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS - 26 {
                // Signed zeros.
                if x == 0.0 {
                    // Make sure it works with FTZ/DAZ.
                    return x + x;
                }
                return multiply_add(x, -5.551115123125783e-17, x);
            }
            // No range reduction needed.

            // Use degree-9 polynomial approximation:
            //   sin(x) ~ x + a1 * x^3 + a2 * x^5 + a3 * x^7 + a4 * x^9
            //          ~ x + x^3 * Q(x^2).
            // > P = fpminimax(sin(x)/x, [|0, 2, 4, 6, 8|], [|1, D...|], [0, 2^-4]);
            // > dirtyinfnorm((sin(x) - x*P)/sin(x), [-2^-4, 2^-4]);
            // 0x1.3c2e...p-69
            // > P;
            let x_sq = x * x;
            let c0 = multiply_add(x_sq, (*SIN_COEFFS.p())[1], (*SIN_COEFFS.p())[0]);
            let c1 = multiply_add(x_sq, (*SIN_COEFFS.p())[3], (*SIN_COEFFS.p())[2]);
            let x4 = x_sq * x_sq;
            let x3 = x * x_sq;
            let r_lo = multiply_add(x4, c1, c0) * x3;
            // Overall errors <= ulp(x^3) + |x| * 2^-68.
            let err = multiply_add(x_sq, 2.220446049250313e-16, 3.3881317890172014e-21);
            let r_lo_u = multiply_add(x, err, r_lo);
            let r_lo_l = multiply_add(-x, err, r_lo);
            let r_upper = x + r_lo_u;
            let r_lower = x + r_lo_l;
            if r_upper == r_lower {
                return r_upper;
            }
            k = range_reduction_small(x, &raw mut y);
            return sin_accurate(x, x_e, k, &raw const range_reduction_large);
        } else {
            // Small range reduction.
            k = range_reduction_small(x, &raw mut y);
        }
    } else {
        // Inf or NaN
        if x_e as i32 > 2 * FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS {
            // sin(+-Inf) = NaN
            if xbits.base.base.is_signaling_nan() {
                return FPBitsF64::get_val(&FPRepSemIEEE754Binary64::quiet_nan(Sign::POS, 0));
            }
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
    // cos(k * pi/128) = sin(k * pi/128 + pi/2) = sin((k + 64) * pi/128).
    let sin_k = *(SIN_K_PI_OVER_128.p() as *const NumberPair).offset((k & 255) as isize);
    let cos_k = *(SIN_K_PI_OVER_128.p() as *const NumberPair).offset((k.wrapping_add(64) & 255) as isize);
    // After range reduction, k = round(x * 128 / pi) and y = x - k * (pi / 128).
    // So k is an integer and -pi / 256 <= y <= pi / 256.
    // Then sin(x) = sin((k * pi/128 + y)
    //             = sin(y) * cos(k*pi/128) + cos(y) * sin(k*pi/128)
    let sin_k_cos_y = quick_mult_number_pair(cos_y, sin_k);
    let cos_k_sin_y = quick_mult_number_pair(sin_y, cos_k);
    // When k != 0 mod 128,
    //   |sin( k * pi/128 )| > pi/128 - epsilon > |y| >= |sin(y)|,
    // and cos(y) > 1 - pi/128.  So we can use Fast2Sum for the addition:
    //   sin(y) * cos(k*pi/128) + cos(y) * sin(k*pi/128).
    let mut rr = exact_add_fast2_sum(sin_k_cos_y.hi, cos_k_sin_y.hi);
    rr.lo += sin_k_cos_y.lo + cos_k_sin_y.lo;
    // Accurate test and pass for correctly rounded implementation.

    let rlp = rr.lo + err;
    let rlm = rr.lo - err;
    let r_upper = rr.hi + rlp; // (rr.lo + ERR);
    let r_lower = rr.hi + rlm; // (rr.lo - ERR);
    // Ziv's rounding test.
    if r_upper == r_lower {
        return r_upper;
    }
    sin_accurate(x, x_e, k, &raw const range_reduction_large)
}

// No range reduction needed.

/// Use degree-9 polynomial approximation:
///   sin(x) ~ x + a1 * x^3 + a2 * x^5 + a3 * x^7 + a4 * x^9
///          ~ x + x^3 * Q(x^2).
/// > P = fpminimax(sin(x)/x, [|0, 2, 4, 6, 8|], [|1, D...|], [0, 2^-4]);
/// > dirtyinfnorm((sin(x) - x*P)/sin(x), [-2^-4, 2^-4]);
/// 0x1.3c2e...p-69
/// > P;
pub static SIN_COEFFS: rt::Const<[f64; 4]> =
    rt::Const::new([-0.16666666666666666, 0.008333333333320677, -0.00019841269299313875, 2.7549179097726733e-06]);
