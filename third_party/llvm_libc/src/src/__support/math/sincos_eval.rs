//===-- Compute sin + cos for small angles ----------------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/sincos_eval.h

use crate::third_party::llvm_libc::src::src::__support::CPP::array::array;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{FPBits, FPType};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::PolyEval::polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_10;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::exact_add_fast2_sum;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float::{DyadicFloat, quick_mul};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::big_int::BigInt;
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair;
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;

#[inline]
pub unsafe fn sincos_eval(u: NumberPair, sin_u: *mut NumberPair, cos_u: *mut NumberPair) -> f64 {
    // Evaluate sin(y) = sin(x - k * (pi/128))
    // We use the degree-7 Taylor approximation:
    //   sin(y) ~ y - y^3/3! + y^5/5! - y^7/7!
    // Then the error is bounded by:
    //   |sin(y) - (y - y^3/3! + y^5/5! - y^7/7!)| < |y|^9/9! < 2^-54/9! < 2^-72.
    // For y ~ u_hi + u_lo, fully expanding the polynomial and drop any terms
    // < ulp(u_hi^3) gives us:
    //   y - y^3/3! + y^5/5! - y^7/7! = ...
    // ~ u_hi + u_hi^3 * (-1/6 + u_hi^2 * (1/120 - u_hi^2 * 1/5040)) +
    //        + u_lo (1 + u_hi^2 * (-1/2 + u_hi^2 / 24))
    let u_hi_sq = u.hi * u.hi; // Error < ulp(u_hi^2) < 2^(-6 - 52) = 2^-58.
    // p1 ~ 1/120 + u_hi^2 / 5040.
    let p1 = multiply_add(u_hi_sq, -0.0001984126984126984, 0.008333333333333333);
    // q1 ~ -1/2 + u_hi^2 / 24.
    let q1 = multiply_add(u_hi_sq, 0.041666666666666664, -0.5);
    let u_hi_3 = u_hi_sq * u.hi;
    // p2 ~ -1/6 + u_hi^2 (1/120 - u_hi^2 * 1/5040)
    let p2 = multiply_add(u_hi_sq, p1, -0.16666666666666666);
    // q2 ~ 1 + u_hi^2 (-1/2 + u_hi^2 / 24)
    let q2 = multiply_add(u_hi_sq, q1, 1.0);
    let sin_lo = multiply_add(u_hi_3, p2, u.lo * q2);
    // Overall, |sin(y) - (u_hi + sin_lo)| < 2*ulp(u_hi^3) < 2^-69.

    // Evaluate cos(y) = cos(x - k * (pi/128))
    // We use the degree-8 Taylor approximation:
    //   cos(y) ~ 1 - y^2/2 + y^4/4! - y^6/6! + y^8/8!
    // Then the error is bounded by:
    //   |cos(y) - (...)| < |y|^10/10! < 2^-81
    // For y ~ u_hi + u_lo, fully expanding the polynomial and drop any terms
    // < ulp(u_hi^3) gives us:
    //   1 - y^2/2 + y^4/4! - y^6/6! + y^8/8! = ...
    // ~ 1 - u_hi^2/2 + u_hi^4(1/24 + u_hi^2 (-1/720 + u_hi^2/40320)) +
    //     + u_hi u_lo (-1 + u_hi^2/6)
    // We compute 1 - u_hi^2 accurately:
    //   v_hi + v_lo ~ 1 - u_hi^2/2
    // with error <= 2^-105.
    let u_hi_neg_half: f64 = -0.5 * u.hi;
    let mut v = NumberPair::new();
    v.hi = multiply_add(u.hi, u_hi_neg_half, 1.0);
    v.lo = 1.0 - v.hi; // Exact
    v.lo = multiply_add(u.hi, u_hi_neg_half, v.lo);
    // r1 ~ -1/720 + u_hi^2 / 40320
    let r1 = multiply_add(u_hi_sq, 2.48015873015873e-05, -0.001388888888888889);
    // s1 ~ -1 + u_hi^2 / 6
    let s1 = multiply_add(u_hi_sq, 0.16666666666666666, -1.0);
    let u_hi_4 = u_hi_sq * u_hi_sq;
    let u_hi_u_lo = u.hi * u.lo;
    // r2 ~ 1/24 + u_hi^2 (-1/720 + u_hi^2 / 40320)
    let r2 = multiply_add(u_hi_sq, r1, 0.041666666666666664);
    // s2 ~ v_lo + u_hi * u_lo * (-1 + u_hi^2 / 6)
    let s2 = multiply_add(u_hi_u_lo, s1, v.lo);
    let cos_lo = multiply_add(u_hi_4, r2, s2);
    // Overall, |cos(y) - (v_hi + cos_lo)| < 2*ulp(u_hi^4) < 2^-75.

    *sin_u = exact_add_fast2_sum(u.hi, sin_lo);
    *cos_u = exact_add_fast2_sum(v.hi, cos_lo);
    multiply_add(
        FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
            &FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(u_hi_3).base.abs(),
        ),
        4.440892098500626e-16,
        2.465190328815662e-32,
    )
}

#[inline]
pub unsafe fn sincos_eval_dyadic_float(
    u: *const DyadicFloat<128, 2>,
    sin_u: *mut DyadicFloat<128, 2>,
    cos_u: *mut DyadicFloat<128, 2>,
) {
    let u_sq = quick_mul::<128, 2, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(u, u);
    // sin(u) ~ x - x^3/3! + x^5/5! - x^7/7! + x^9/9! - x^11/11! + x^13/13!
    // cos(u) ~ 1 - x^2/2 + x^4/4! - x^6/6! + x^8/8! - x^10/10! + x^12/12!
    *sin_u = quick_mul::<128, 2, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(
        u,
        &polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_10(
            &raw const u_sq,
            &raw const (*SIN_COEFFS.p())[0],
            &raw const (*SIN_COEFFS.p())[1],
            &raw const (*SIN_COEFFS.p())[2],
            &raw const (*SIN_COEFFS.p())[3],
            &raw const (*SIN_COEFFS.p())[4],
            &raw const (*SIN_COEFFS.p())[5],
            &raw const (*SIN_COEFFS.p())[6],
        ),
    );
    *cos_u = polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_10(
        &raw const u_sq,
        &raw const (*COS_COEFFS.p())[0],
        &raw const (*COS_COEFFS.p())[1],
        &raw const (*COS_COEFFS.p())[2],
        &raw const (*COS_COEFFS.p())[3],
        &raw const (*COS_COEFFS.p())[4],
        &raw const (*COS_COEFFS.p())[5],
        &raw const (*COS_COEFFS.p())[6],
    );
}

/// sin(u) ~ x - x^3/3! + x^5/5! - x^7/7! + x^9/9! - x^11/11! + x^13/13!
pub static SIN_COEFFS: rt::Const<[DyadicFloat<128, 2>; 7]> = rt::Const::new([
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -127,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 9223372036854775808] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12297829382473034411, 12297829382473034410] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -134,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9838263505978427529, 9838263505978427528] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -140,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [58561092297490640, 14991639628157603853] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -146,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6200968995500953330, 13325901891695647869] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -153,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4197114891794091792, 15506504019427662975] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -160,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2024806264520058526, 12723285349273979877] } },
    },
]);

/// cos(u) ~ 1 - x^2/2 + x^4/4! - x^6/6! + x^8/8! - x^10/10! + x^12/12!
pub static COS_COEFFS: rt::Const<[DyadicFloat<128, 2>; 7]> = rt::Const::new([
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -127,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 9223372036854775808] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 9223372036854775808] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -132,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12297829382473034411, 12297829382473034410] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6968769983401386166, 13117684674637903371] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [58561092297490640, 14991639628157603853] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -149,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [8650124011142672987, 10660721513356518295] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -156,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2798076594529394528, 10337669346285108650] } },
    },
]);
