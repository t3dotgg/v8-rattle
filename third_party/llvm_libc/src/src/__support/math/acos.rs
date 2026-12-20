//===-- Implementation header for acos --------------------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/acos.h

use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{
    FPBits, FPLayoutIEEE754Binary64, FPRepSemIEEE754Binary64, FPStorage, FPType,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::{
    exact_add_fast2_sum, exact_mult, quick_mult_number_pair,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float::{DyadicFloat, quick_add_128, quick_mul};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::sqrt::sqrt;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::x86_64::nearest_integer::nearest_integer;
use crate::third_party::llvm_libc::src::src::__support::big_int::BigInt;
use crate::third_party::llvm_libc::src::src::__support::math::asin_utils::{
    PI, PI_F128, PI_OVER_TWO, PI_OVER_TWO_F128, asin_eval, asin_eval_f64,
};
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair;
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;

#[inline]
pub unsafe fn acos(x: f64) -> f64 {
    let xbits = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(x);
    let x_exp = xbits.base.get_biased_exponent() as i32;
    // |x| < 0.5.
    if x_exp < FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS - 1 {
        // |x| < 2^-55.
        if x_exp < FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS - 55 {
            // Force the evaluation and prevent constant propagation so that it
            // is rounded correctly for FE_UPWARD rounding mode.
            return FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&xbits.base.abs())
                + 6.842277657836021e-49
                + PI_OVER_TWO.hi;
        }
        let mut idx: u32 = 0;
        let x_sq = exact_mult(x, x);
        let mut err = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&xbits.base.abs())
            * 4.440892098500626e-16;
        // Polynomial approximation:
        //   p ~ asin(x)/x
        let p = asin_eval_f64(&raw const x_sq, &raw mut idx, &raw mut err);
        // asin(x) ~ x * p
        let r0 = exact_mult(x, p.hi);
        // acos(x) = pi/2 - asin(x)
        //         ~ pi/2 - x * p
        //         = pi/2 - x * (p.hi + p.lo)
        let mut r_hi = multiply_add(-x, p.hi, PI_OVER_TWO.hi);
        // Use Dekker's 2SUM algorithm to compute the lower part.
        let mut r_lo = PI_OVER_TWO.hi - r_hi - r0.hi - r0.lo;
        r_lo = multiply_add(-x, p.lo, r_lo + PI_OVER_TWO.lo);
        // Ziv's accuracy test.

        let r_upper = r_hi + (r_lo + err);
        let r_lower = r_hi + (r_lo - err);
        if r_upper == r_lower {
            return r_upper;
        }
        // Ziv's accuracy test failed, perform 128-bit calculation.

        // Recalculate mod 1/64.
        idx = rt::f64_to_u32(nearest_integer(x_sq.hi * 64.0));
        // Get x^2 - idx/64 exactly.  When FMA is available, double-double
        // multiplication will be correct for all rounding modes.  Otherwise we use
        // DFloat128 directly.
        rt::local!(DyadicFloat<128, 2>, x_f128 = DyadicFloat::<128, 2>::construct_from_value::<f64, { BigInt::<128, 2>::WORD_COUNT }, { FPType::IEEE754_Binary64 as i32 }, usize, { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS }, { FPLayoutIEEE754Binary64::FRACTION_LEN }, { BigInt::<128, 2>::WORD_COUNT }>(x));
        // u = x^2 - idx/64
        rt::local!(DyadicFloat<128, 2>, u_hi = DyadicFloat::<128, 2>::construct_from_value::<f64, { BigInt::<128, 2>::WORD_COUNT }, { FPType::IEEE754_Binary64 as i32 }, usize, { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS }, { FPLayoutIEEE754Binary64::FRACTION_LEN }, { BigInt::<128, 2>::WORD_COUNT }>(multiply_add(idx as f64, -0.015625, x_sq.hi)));
        let u = quick_add_128(*u_hi, {
            rt::local!(DyadicFloat<128, 2>, v = DyadicFloat::<128, 2>::construct_from_value::<f64, { BigInt::<128, 2>::WORD_COUNT }, { FPType::IEEE754_Binary64 as i32 }, usize, { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS }, { FPLayoutIEEE754Binary64::FRACTION_LEN }, { BigInt::<128, 2>::WORD_COUNT }>(x_sq.lo));
            *v
        });
        let p_f128 = asin_eval(&raw const u, idx);
        // Flip the sign of x_f128 to perform subtraction.
        (*x_f128).sign = (*x_f128).sign.negate();
        let r = quick_add_128(
            *PI_OVER_TWO_F128.p(),
            quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(x_f128, &raw const p_f128),
        );
        return DyadicFloat::to_value(&raw const r);
    }
    // |x| >= 0.5

    let x_abs = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&xbits.base.abs());
    // Maintaining the sign:
    let x_sign = *(ACOS_SIGN.p() as *const f64).offset(xbits.base.is_neg() as isize);
    // |x| >= 1
    if x_exp >= FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS {
        // x = +-1, asin(x) = +- pi/2
        if x_abs == 1.0 {
            // x = 1, acos(x) = 0,
            // x = -1, acos(x) = pi
            return if x == 1.0 { 0.0 } else { multiply_add(-x_sign, PI.hi, PI.lo) };
        }
        // |x| > 1, return NaN.
        if xbits.base.base.is_quiet_nan() {
            return x;
        }
        // Set domain error for non-NaN input.
        if !xbits.base.base.is_nan() {}
        return FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
            &FPRepSemIEEE754Binary64::quiet_nan(Sign::POS, 0),
        );
    }
    // When |x| >= 0.5, we perform range reduction as follow:
    //
    // When 0.5 <= x < 1, let:
    //   y = acos(x)
    // We will use the double angle formula:
    //   cos(2y) = 1 - 2 sin^2(y)
    // and the complement angle identity:
    //   x = cos(y) = 1 - 2 sin^2 (y/2)
    // So:
    //   sin(y/2) = sqrt( (1 - x)/2 )
    // And hence:
    //   y/2 = asin( sqrt( (1 - x)/2 ) )
    // Equivalently:
    //   acos(x) = y = 2 * asin( sqrt( (1 - x)/2 ) )
    // Let u = (1 - x)/2, then:
    //   acos(x) = 2 * asin( sqrt(u) )
    // Moreover, since 0.5 <= x < 1:
    //   0 < u <= 1/4, and 0 < sqrt(u) <= 0.5,
    // And hence we can reuse the same polynomial approximation of asin(x) when
    // |x| <= 0.5:
    //   acos(x) ~ 2 * sqrt(u) * P(u).
    //
    // When -1 < x <= -0.5, we reduce to the previous case using the formula:
    //   acos(x) = pi - acos(-x)
    //           = pi - 2 * asin ( sqrt( (1 + x)/2 ) )
    //           ~ pi - 2 * sqrt(u) * P(u),
    // where u = (1 - |x|)/2.

    // u = (1 - |x|)/2
    let u = multiply_add(x_abs, -0.5, 0.5);
    // v_hi + v_lo ~ sqrt(u).
    // Let:
    //   h = u - v_hi^2 = (sqrt(u) - v_hi) * (sqrt(u) + v_hi)
    // Then:
    //   sqrt(u) = v_hi + h / (sqrt(u) + v_hi)
    //            ~ v_hi + h / (2 * v_hi)
    // So we can use:
    //   v_lo = h / (2 * v_hi).
    let v_hi = sqrt(u);
    let h = multiply_add(v_hi, -v_hi, u);
    // Scale v_lo and v_hi by 2 from the formula:
    //   vh = v_hi * 2
    //   vl = 2*v_lo = h / v_hi.
    let vh = v_hi * 2.0;
    let vl = h / v_hi;
    // Polynomial approximation:
    //   p ~ asin(sqrt(u))/sqrt(u)
    let mut idx: u32 = 0;
    let mut err = vh * 4.440892098500626e-16;
    let p = asin_eval_f64(&NumberPair { lo: 0.0, hi: u }, &raw mut idx, &raw mut err);
    // Perform computations in double-double arithmetic:
    //   asin(x) = pi/2 - (v_hi + v_lo) * (ASIN_COEFFS[idx][0] + p)
    let r0 = quick_mult_number_pair(NumberPair { lo: vl, hi: vh }, p);
    let r_hi: f64;
    let r_lo: f64;
    if xbits.base.is_pos() {
        r_hi = r0.hi;
        r_lo = r0.lo;
    } else {
        let r = exact_add_fast2_sum(PI.hi, -r0.hi);
        r_hi = r.hi;
        r_lo = PI.lo - r0.lo + r.lo;
    }
    // Ziv's accuracy test.

    let r_upper = r_hi + (r_lo + err);
    let r_lower = r_hi + (r_lo - err);
    if r_upper == r_lower {
        return r_upper;
    }
    // Ziv's accuracy test failed, we redo the computations in DFloat128.
    // Recalculate mod 1/64.
    idx = rt::f64_to_u32(nearest_integer(u * 64.0));
    // After the first step of Newton-Raphson approximating v = sqrt(u), we have
    // that:
    //   sqrt(u) = v_hi + h / (sqrt(u) + v_hi)
    //      v_lo = h / (2 * v_hi)
    // With error:
    //   sqrt(u) - (v_hi + v_lo) = h * ( 1/(sqrt(u) + v_hi) - 1/(2*v_hi) )
    //                           = -h^2 / (2*v * (sqrt(u) + v)^2).
    // Since:
    //   (sqrt(u) + v_hi)^2 ~ (2sqrt(u))^2 = 4u,
    // we can add another correction term to (v_hi + v_lo) that is:
    //   v_ll = -h^2 / (2*v_hi * 4u)
    //        = -v_lo * (h / 4u)
    //        = -vl * (h / 8u),
    // making the errors:
    //   sqrt(u) - (v_hi + v_lo + v_ll) = O(h^3)
    // well beyond 128-bit precision needed.

    // Get the rounding error of vl = 2 * v_lo ~ h / vh
    // Get full product of vh * vl

    let vl_lo = multiply_add(-v_hi, vl, h) / v_hi;
    // vll = 2*v_ll = -vl * (h / (4u)).
    let t = h * -0.25 / u;
    let vll = multiply_add(vl, t, vl_lo);
    // m_v = -(v_hi + v_lo + v_ll).
    let mut m_v = quick_add_128(
        {
            rt::local!(DyadicFloat<128, 2>, v = DyadicFloat::<128, 2>::construct_from_value::<f64, { BigInt::<128, 2>::WORD_COUNT }, { FPType::IEEE754_Binary64 as i32 }, usize, { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS }, { FPLayoutIEEE754Binary64::FRACTION_LEN }, { BigInt::<128, 2>::WORD_COUNT }>(vh));
            *v
        },
        quick_add_128(
            {
                rt::local!(DyadicFloat<128, 2>, v = DyadicFloat::<128, 2>::construct_from_value::<f64, { BigInt::<128, 2>::WORD_COUNT }, { FPType::IEEE754_Binary64 as i32 }, usize, { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS }, { FPLayoutIEEE754Binary64::FRACTION_LEN }, { BigInt::<128, 2>::WORD_COUNT }>(vl));
                *v
            },
            {
                rt::local!(DyadicFloat<128, 2>, v = DyadicFloat::<128, 2>::construct_from_value::<f64, { BigInt::<128, 2>::WORD_COUNT }, { FPType::IEEE754_Binary64 as i32 }, usize, { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS }, { FPLayoutIEEE754Binary64::FRACTION_LEN }, { BigInt::<128, 2>::WORD_COUNT }>(vll));
                *v
            },
        ),
    );
    m_v.sign = xbits.base.base.base.sign();
    // Perform computations in DFloat128:
    //   acos(x) = (v_hi + v_lo + vll) * P(u)         , when 0.5 <= x < 1,
    //           = pi - (v_hi + v_lo + vll) * P(u)    , when -1 < x <= -0.5.
    rt::local!(DyadicFloat<128, 2>, y_f128 = DyadicFloat::<128, 2>::construct_from_value::<f64, { BigInt::<128, 2>::WORD_COUNT }, { FPType::IEEE754_Binary64 as i32 }, usize, { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS }, { FPLayoutIEEE754Binary64::FRACTION_LEN }, { BigInt::<128, 2>::WORD_COUNT }>(multiply_add(idx as f64, -0.015625, u)));
    let p_f128 = asin_eval(y_f128, idx);
    let mut r_f128 = quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(&raw const m_v, &raw const p_f128);
    if xbits.base.is_neg() {
        r_f128 = quick_add_128(*PI_F128.p(), r_f128);
    }
    DyadicFloat::to_value(&raw const r_f128)
}

/// Maintaining the sign:
pub static ACOS_SIGN: rt::Const<[f64; 2]> = rt::Const::new([1.0, -1.0]);
