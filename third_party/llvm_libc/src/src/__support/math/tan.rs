//===-- Double-precision tan function -------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/tan.h

use crate::third_party::llvm_libc::src::src::__support::CPP::array::array;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{
    FPBits, FPLayoutIEEE754Binary64, FPRepSemIEEE754Binary64, FPStorage, FPType,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::PolyEval::polyeval_with_value_with_8_args;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::{
    div, exact_add_fast2_sum, exact_add_no_fast2_sum, quick_mult_number_pair,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float::{DyadicFloat, quick_add_128, quick_mul};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::big_int::BigInt;
use crate::third_party::llvm_libc::src::src::__support::math::range_reduction_double_common::{
    LargeRangeReduction, SIN_K_PI_OVER_128_F128, range_reduction_small, range_reduction_small_f128,
};
use crate::third_party::llvm_libc::src::src::__support::math::range_reduction_double_fma::SIN_K_PI_OVER_128;
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair;
use crate::third_party::llvm_libc::src::src::__support::sign::{Sign, eq};

#[inline]
pub unsafe fn tan_eval_f64(u: NumberPair, result: *mut NumberPair) -> f64 {
    // Evaluate tan(y) = tan(x - k * (pi/128))
    // We use the degree-9 Taylor approximation:
    //   tan(y) ~ P(y) = y + y^3/3 + 2*y^5/15 + 17*y^7/315 + 62*y^9/2835
    // Then the error is bounded by:
    //   |tan(y) - P(y)| < 2^-6 * |y|^11 < 2^-6 * 2^-66 = 2^-72.
    // For y ~ u_hi + u_lo, fully expanding the polynomial and drop any terms
    // < ulp(u_hi^3) gives us:
    //   P(y) = y + y^3/3 + 2*y^5/15 + 17*y^7/315 + 62*y^9/2835 = ...
    // ~ u_hi + u_hi^3 * (1/3 + u_hi^2 * (2/15 + u_hi^2 * (17/315 +
    //                                                     + u_hi^2 * 62/2835))) +
    //        + u_lo (1 + u_hi^2 * (1 + u_hi^2 * 2/3))
    let u_hi_sq = u.hi * u.hi; // Error < ulp(u_hi^2) < 2^(-6 - 52) = 2^-58.
    // p1 ~ 17/315 + u_hi^2 62 / 2835.
    let p1 = multiply_add(u_hi_sq, 0.021869488536155203, 0.05396825396825397);
    // p2 ~ 1/3 + u_hi^2 2 / 15.
    let p2 = multiply_add(u_hi_sq, 0.13333333333333333, 0.3333333333333333);
    // q1 ~ 1 + u_hi^2 * 2/3.
    let q1 = multiply_add(u_hi_sq, 0.6666666666666666, 1.0);
    let u_hi_3 = u_hi_sq * u.hi;
    let u_hi_4 = u_hi_sq * u_hi_sq;
    // p3 ~ 1/3 + u_hi^2 * (2/15 + u_hi^2 * (17/315 + u_hi^2 * 62/2835))
    let p3 = multiply_add(u_hi_4, p1, p2);
    // q2 ~ 1 + u_hi^2 * (1 + u_hi^2 * 2/3)
    let q2 = multiply_add(u_hi_sq, q1, 1.0);
    let tan_lo = multiply_add(u_hi_3, p3, u.lo * q2);
    // Overall, |tan(y) - (u_hi + tan_lo)| < ulp(u_hi^3) <= 2^-71.
    // And the relative errors is:
    // |(tan(y) - (u_hi + tan_lo)) / tan(y) | <= 2*ulp(u_hi^2) < 2^-64
    *result = exact_add_fast2_sum(u.hi, tan_lo);
    multiply_add(
        FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
            &FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(u_hi_3).base.abs(),
        ),
        4.440892098500626e-16,
        1.9721522630525295e-31,
    )
}

#[inline]
pub unsafe fn tan_eval(u: *const DyadicFloat<128, 2>) -> DyadicFloat<128, 2> {
    let u_sq = quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(u, u);
    // tan(x) ~ x + x^3/3 + x^5 * 2/15 + x^7 * 17/315 + x^9 * 62/2835 +
    //          + x^11 * 1382/155925 + x^13 * 21844/6081075 +
    //          + x^15 * 929569/638512875 + x^17 * 6404582/10854718875
    // Relative errors < 2^-127 for |u| < pi/256.
    quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(
        u,
        &polyeval_with_value_with_8_args(
            &raw const u_sq,
            &raw const (*TAN_COEFFS.p())[0],
            &raw const (*TAN_COEFFS.p())[1],
            &raw const (*TAN_COEFFS.p())[2],
            &raw const (*TAN_COEFFS.p())[3],
            &raw const (*TAN_COEFFS.p())[4],
            &raw const (*TAN_COEFFS.p())[5],
            &raw const (*TAN_COEFFS.p())[6],
            &raw const (*TAN_COEFFS.p())[7],
            &raw const (*TAN_COEFFS.p())[8],
        ),
    )
}

/// tan(x) ~ x + x^3/3 + x^5 * 2/15 + x^7 * 17/315 + x^9 * 62/2835 +
///          + x^11 * 1382/155925 + x^13 * 21844/6081075 +
///          + x^15 * 929569/638512875 + x^17 * 6404582/10854718875
/// Relative errors < 2^-127 for |u| < pi/256.
pub static TAN_COEFFS: rt::Const<[DyadicFloat<128, 2>; 9]> = rt::Const::new([
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -127,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 9223372036854775808] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12297829382473034411, 12297829382473034410] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9838263505978427529, 9838263505978427528] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -132,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15050200720455094493, 15928617104917454093] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -133,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [7736570971301819002, 12909467457580158873] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -134,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15748556534257290954, 10463861599047378042] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16575167358799601596, 16963345042086231471] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [1065575500461742449, 13749967028040439221] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -138,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [1957596769649065226, 11145303244379136657] } },
    },
]);

#[inline]
pub unsafe fn newton_raphson_div(
    a: *const DyadicFloat<128, 2>,
    mut b: DyadicFloat<128, 2>,
    q: f64,
) -> DyadicFloat<128, 2> {
    rt::local!(DyadicFloat<128, 2>, q0 = DyadicFloat::<128, 2>::construct_from_value::<f64, { BigInt::<128, 2>::WORD_COUNT }, { FPType::IEEE754_Binary64 as i32 }, usize, { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS }, { FPLayoutIEEE754Binary64::FRACTION_LEN }, { BigInt::<128, 2>::WORD_COUNT }>(q));
    b.sign = if eq(b.sign, Sign::POS) { Sign::NEG } else { Sign::POS };
    let q1 = quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(
        q0,
        &quick_add_128(
            *NEWTON_RAPHSON_DIV_TWO.p(),
            quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(&raw const b, q0),
        ),
    );
    let q2 = quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(
        &raw const q1,
        &quick_add_128(
            *NEWTON_RAPHSON_DIV_TWO.p(),
            quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(&raw const b, &raw const q1),
        ),
    );
    quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(a, &raw const q2)
}

pub static NEWTON_RAPHSON_DIV_TWO: rt::Const<DyadicFloat<128, 2>> = rt::Const::new(DyadicFloat::<128, 2> {
    sign: Sign { is_negative: false },
    exponent: -126,
    mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 9223372036854775808] } },
});

#[inline]
pub unsafe fn tan(x: f64) -> f64 {
    let xbits = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(x);
    let x_e = xbits.base.get_biased_exponent();
    let mut y = NumberPair::new();
    let mut range_reduction_large = LargeRangeReduction::new();
    // |x| < 2^16
    let k: u32;
    if (x_e as i32) < FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS + 16 {
        // |x| < 2^-7
        if (x_e as i32) < FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS - 7 {
            // |x| < 2^-27, |tan(x) - x| < ulp(x)/2.
            if (x_e as i32) < FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS - 27 {
                // Signed zeros.
                if x == 0.0 {
                    // Make sure it works with FTZ/DAZ.
                    return x + x;
                }
                return multiply_add(x, 5.551115123125783e-17, x);
            }
            // No range reduction needed.
            k = 0;
            y.lo = 0.0;
            y.hi = x;
        } else {
            // Small range reduction.
            k = range_reduction_small(x, &raw mut y);
        }
    } else {
        // Inf or NaN
        if x_e as i32 > 2 * FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS {
            if xbits.base.base.is_signaling_nan() {
                return FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
                    &FPRepSemIEEE754Binary64::quiet_nan(Sign::POS, 0),
                );
            }
            // tan(+-Inf) = NaN
            if xbits.base.get_mantissa() == 0 {}
            return FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
                &FPRepSemIEEE754Binary64::quiet_nan(Sign::POS, 0),
            );
        }
        // Large range reduction.
        k = LargeRangeReduction::fast(&raw mut range_reduction_large, x, &raw mut y);
    }
    let mut tan_y = NumberPair::new();
    let err = tan_eval_f64(y, &raw mut tan_y);
    // Fast look up version, but needs 256-entry table.
    // cos(k * pi/128) = sin(k * pi/128 + pi/2) = sin((k + 64) * pi/128).
    let msin_k = *(SIN_K_PI_OVER_128.p() as *const NumberPair).offset((k.wrapping_add(128) & 255) as isize);
    let cos_k = *(SIN_K_PI_OVER_128.p() as *const NumberPair).offset((k.wrapping_add(64) & 255) as isize);
    // After range reduction, k = round(x * 128 / pi) and y = x - k * (pi / 128).
    // So k is an integer and -pi / 256 <= y <= pi / 256.
    // Then tan(x) = sin(x) / cos(x)
    //             = sin((k * pi/128 + y) / cos((k * pi/128 + y)
    //             = (cos(y) * sin(k*pi/128) + sin(y) * cos(k*pi/128)) /
    //               / (cos(y) * cos(k*pi/128) - sin(y) * sin(k*pi/128))
    //             = (sin(k*pi/128) + tan(y) * cos(k*pi/128)) /
    //               / (cos(k*pi/128) - tan(y) * sin(k*pi/128))
    let cos_k_tan_y = quick_mult_number_pair(tan_y, cos_k);
    let msin_k_tan_y = quick_mult_number_pair(tan_y, msin_k);
    // num_dd = sin(k*pi/128) + tan(y) * cos(k*pi/128)
    let mut num_dd = exact_add_no_fast2_sum(cos_k_tan_y.hi, -msin_k.hi);
    // den_dd = cos(k*pi/128) - tan(y) * sin(k*pi/128)
    let mut den_dd = exact_add_no_fast2_sum(msin_k_tan_y.hi, cos_k.hi);
    num_dd.lo += cos_k_tan_y.lo - msin_k.lo;
    den_dd.lo += msin_k_tan_y.lo + cos_k.lo;
    // Accurate test and pass for correctly rounded implementation.

    // Accurate double-double division
    let tan_x = div(num_dd, den_dd);
    // Simple error bound: |1 / den_dd| < 2^(1 + floor(-log2(den_dd)))).
    let den_inv = (((FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS + 1) as usize)
        << (FPLayoutIEEE754Binary64::FRACTION_LEN + 1))
        .wrapping_sub(
            FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(den_dd.hi).base.uintval()
                & FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_MASK,
        );
    // For tan_x = (num_dd + err) / (den_dd + err), the error is bounded by:
    //   | tan_x - num_dd / den_dd |  <= err * ( 1 + | tan_x * den_dd | ).
    let tan_err = err
        * multiply_add(
            FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&FPBits::<
                f64,
                { FPType::IEEE754_Binary64 as i32 },
                usize,
            >::from_usize(den_inv)),
            FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
                &FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(tan_x.hi).base.abs(),
            ),
            1.0,
        );
    let err_higher = tan_x.lo + tan_err;
    let err_lower = tan_x.lo - tan_err;
    let tan_upper = tan_x.hi + err_higher;
    let tan_lower = tan_x.hi + err_lower;
    // Ziv's rounding test.
    if tan_upper == tan_lower {
        return tan_upper;
    }
    rt::local!(DyadicFloat<128, 2>, u_f128 = DyadicFloat::<128, 2>::construct::<{ BigInt::<128, 2>::WORD_COUNT }>());
    if (x_e as i32) < FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS + 16 {
        *u_f128 = range_reduction_small_f128(x);
    } else {
        *u_f128 = LargeRangeReduction::accurate(&raw const range_reduction_large);
    }
    let tan_u = tan_eval(u_f128);
    let get_sin_k = |kk: u32| -> DyadicFloat<128, 2> {
        let idx: u32 = if (kk & 64) != 0 { 64 - (kk & 63) } else { kk & 63 };
        let mut ans = *(SIN_K_PI_OVER_128_F128.p() as *const DyadicFloat<128, 2>).offset(idx as isize);
        if (kk & 128) != 0 {
            ans.sign = Sign::NEG;
        }
        ans
    };
    // cos(k * pi/128) = sin(k * pi/128 + pi/2) = sin((k + 64) * pi/128).
    let sin_k_f128: DyadicFloat<128, 2> = get_sin_k(k);
    let cos_k_f128: DyadicFloat<128, 2> = get_sin_k(k.wrapping_add(64));
    let msin_k_f128: DyadicFloat<128, 2> = get_sin_k(k.wrapping_add(128));
    // num_f128 = sin(k*pi/128) + tan(y) * cos(k*pi/128)
    let num_f128 = quick_add_128(
        sin_k_f128,
        quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(&raw const cos_k_f128, &raw const tan_u),
    );
    // den_f128 = cos(k*pi/128) - tan(y) * sin(k*pi/128)
    let den_f128 = quick_add_128(
        cos_k_f128,
        quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(&raw const msin_k_f128, &raw const tan_u),
    );
    // tan(x) = (sin(k*pi/128) + tan(y) * cos(k*pi/128)) /
    //          / (cos(k*pi/128) - tan(y) * sin(k*pi/128))
    // TODO: The initial seed 1.0/den_dd.hi for Newton-Raphson reciprocal can be
    // reused from DoubleDouble fputil::div in the fast pass.
    let result = newton_raphson_div(&raw const num_f128, den_f128, 1.0 / den_dd.hi);
    // TODO: Add assertion if Ziv's accuracy tests fail in debug mode.
    // https://github.com/llvm/llvm-project/issues/96452.
    DyadicFloat::to_value(&raw const result)
}
