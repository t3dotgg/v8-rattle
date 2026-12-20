//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
///
/// \file
/// Implementation header for double-precision pow(x, y).
///
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/pow.h
use crate::third_party::llvm_libc::src::src::__support::CPP::bit::countl_zero;
use crate::third_party::llvm_libc::src::src::__support::CPP::optional::optional;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{
    FPBits, FPLayoutIEEE754Binary64, FPRepSemIEEE754Binary64, FPStorage, FPType,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::{
    exact_add_fast2_sum, exact_mult, quick_mult_number_pair,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float::DyadicFloat;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::except_value_utils::{set_overflow, set_underflow};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::is_integer::is_integer;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::triple_double::TripleDouble;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::x86_64::nearest_integer::nearest_integer;
use crate::third_party::llvm_libc::src::src::__support::big_int::BigInt;
use crate::third_party::llvm_libc::src::src::__support::math::common_constants::RD;
use crate::third_party::llvm_libc::src::src::__support::math::exp_constants::EXP2_MID1;
use crate::third_party::llvm_libc::src::src::__support::math::pow_accurate_128::pow_accurate;
use crate::third_party::llvm_libc::src::src::__support::math::pow_utils::{
    LOG2_R_DD, Y_LOWER_BOUND, Y_UPPER_BOUND, check_exceptional_cases, check_special_inputs, is_exact_rounding_boundary,
    ziv_test_denorm,
};
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair;
use crate::third_party::llvm_libc::src::src::__support::sign::{Sign, eq};

// Overview of the main part of pow(x, y) = x^y computations.
//
// Let x = 2^(e_x) * m_x > 0.  Then:
//   x^y = 2^( y * log2(x) )
//       = 2^( y * ( e_x + log2(m_x) ) )
//       = 2^( e_h + e_l )
//       = 2^(e_h) * 2^(e_l)
// where:
//   e_h = round(y * log2(x)),
//   e_l = {y * log2(x)} = y * log2(x) - e_h.
//
// In particular, e_h is an integer, and |e_l| <= 0.5.
//
// For the final result to be fit in double precision, the exponent field can be
// bounded by:
//   -1075 <= e_h <= 1024,
// and anything outside that can be passed to quick overflow/underflow logic.
//
// Since |e_l| <= 0.5:
//   0.5 < 2^(e_l) < 2,
// the relative error of x^y = 2^(e_h) * 2^(e_l) is about
//    ~ absolute error of e_l
//    ~ absolute error of y * log2(x)
//    ~ relative error(log2(x)) * |y|
//    ~ relative error(log2(x)) * |e_h|
//    < relative error(log2(x)) * 2^11.
//
// Roughly speaking, to compute x^y with relative error < 2^(-n), we will need
// to compute log2(x) with relative error < 2^(-n - 11), approximately.
//
// To compute log2(x), we will perform range reduction for log2(m_x):
//   dx = r * m_x - 1.
// Then m_x = (1 + dx) / r, and
//   log2(m_x) = log2( (1 + dx) / r )
//             = log2(1 + dx) - log2(r),
// where -log2(r) is obtained from look up tables.
// The computation of dx = r * m_x - 1 is exact, and we choose the size of the
// look up table for r's such that:
//    -2^-8 <= dx < 2^-7.
// Combining them together, we have that:
//   log2(x) = e_x - log2(r) + log2(1 + dx)
//           = e_x - log2(r) + log2(e) * (dx - dx^2/2 + dx^3/3 - ...)
// So in the worst case, where e_x = log2(r) = 0, the relative error of log2(x)
// computation will be:
//   ~ absolute_error(log2(1 + dx)) / |dx|.
// So if we compute log2(1 + dx) accurately up to dx^n term, and use a
// polynomial approximation for the dx^(n + 1) and higher terms:
//   log2(1 + dx) ~ log2(e) * (dx - dx^2/2 + ... + (-1)^(n + 1) dx^n / n) +
//                  dx^(n + 1) * P(dx)
// such that the absolute error of P(dx) is smaller than double precision ulp,
// then the overall relative error of our log2(1 + dx) approximation is:
//   ~ ulp(dx^(n + 1)) / |dx| ~ 2^(-52) * |dx^n|
//
// Let's consider 3 cases:
// - For a fast path of a correctly rounded implementation, we will want the
//   relative error of x^y bounded above by:
//     ~ 2^(-precision - 10) = 2^(-53 - 10) = 2^(-63)
//   so that the Ziv accuracy test passes with probability > 1 - 2^-10 ~ 99.99%.
//   And from the above argument, we need to compute log2(1 + dx) with relative
//   error ~ 2^(-63 - 11) = 2^(-74).
//   So we will need to compute log2(1 + dx) accurately up to dx^n such that:
//     2^(-52) * |dx^n| ~ 2^(-74).
//   Or equivalently:
//     |dx^n| < 2^(-22).
//   With our bounds from range reduction |dx| < 2^(-7), n = 3 will be quite
//   close to our desired precision needed.
//
//   In summary, for a fast path of correctly rounded implementation, we will
//   compute log2(e) * (dx - dx^2/2 + dx^3/3) accurately, and approximate higher
//   terms with dx^4 * P(dx), where:
//     |(log2(1 + dx) - log2(e) * (dx - dx^2/2 + dx^3/3))/dx^4 - P(dx)| < 2^-53.
//
// - For a strictly < 1 ULP error fast version across the full exponent range
//   (as implemented in pow_fast), we will want the relative error of x^y
//   bounded above by:
//     ~ 2^(-precision) = 2^(-53).
//   So the relative error needed to approximate log2(1 + dx) is:
//     ~ 2^(-53 - 11) = 2^(-64),
//   and we will need to compute log2(1 + dx) accurately up to dx^n such that:
//     2^(-52) * |dx^n| ~ 2^(-64),
//   or equivalently:
//     |dx^n| < 2^-12.
//   With |dx| < 2^(-7), n = 2 satisfies |dx^2| < 2^(-14) < 2^(-12).
//   Hence, we compute log2(e) * (dx - dx^2/2) accurately in DoubleDouble, and
//   approximate higher terms with dx^3 * P(dx), where:
//     |(log2(1 + dx) - log2(e) * (dx - dx^2/2))/dx^3 - P(dx)| < 2^-53.
//   This guarantees error < 1 ULP everywhere (empirically bounded by 0.75 ULP).
//
// - If we were to choose n = 1 (computing only log2(e) * dx accurately, and
//   approximating higher terms with dx^2 * P(dx)), the relative error of
//   log2(1 + dx) is only bounded by:
//     ~ 2^(-52) * |dx| < 2^(-52) * 2^(-7) = 2^(-59).
//   The resulting relative error of x^y is about:
//     ~ 2^(-59) * |e_h|.
//   While this achieves < 1 ULP for typical inputs with |e_h| <= 64, near
//   extreme exponent boundaries (|e_h| ~ 2^10 and |dx| ~ 2^-7) the error can
//   drift up to ~7.8 ULPs (bounded theoretically by ~16 ULPs).

#[inline]
pub unsafe fn pow(mut x: f64, mut y: f64) -> f64 {
    let xbits = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(x);
    let ybits = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(y);
    let x_u = xbits.base.uintval();
    let y_u = ybits.base.uintval();
    let y_a = ybits.base.abs().base.uintval();
    if (x_u & 0x0003_FFFF_FFFF_FFFF) == 0 || (y_u & 0x000F_FFFF_FFFF_FFFF) == 0 {
        let mut r = check_special_inputs(x, y);
        if r.has_value() {
            return *optional::value(&raw mut r);
        }
    }
    let mut e_x = xbits.base.get_exponent() as f64;
    let mut x_mant = xbits.base.get_mantissa();
    let mut is_neg = false;
    let mut sign_d: f64 = 1.0;
    if y_a <= Y_LOWER_BOUND
        || y_a >= Y_UPPER_BOUND
        || x_u >= FPRepSemIEEE754Binary64::inf(Sign::POS).base.uintval()
        || x_u < FPRepSemIEEE754Binary64::min_normal(Sign::POS).base.uintval()
    {
        let mut r = check_exceptional_cases(
            &raw mut x,
            &raw mut y,
            &raw mut e_x,
            &raw mut x_mant,
            &raw mut is_neg,
            &raw mut sign_d,
        );
        if r.has_value() {
            return *optional::value(&raw mut r);
        }
    }
    // x^y = 2^( y * log2(x) )
    //     = 2^( y * ( e_x + log2(m_x) ) )
    // First we compute log2(x) = e_x + log2(m_x)

    // Extract exponent field of x.

    // Use the highest 7 fractional bits of m_x as the index for look up tables.
    let idx_x = x_mant.wrapping_shr((FPLayoutIEEE754Binary64::FRACTION_LEN - 7) as u32) as u32;
    // Add the hidden bit to the mantissa.
    // 1 <= m_x < 2
    let m_x = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::from_usize(x_mant | 0x3ff0_0000_0000_0000);
    // Reduced argument for log2(m_x):
    //   dx = r * m_x - 1.
    // The computation is exact, and -2^-8 <= dx < 2^-7.
    // Then m_x = (1 + dx) / r, and
    //   log2(m_x) = log2( (1 + dx) / r )
    //             = log2(1 + dx) - log2(r).

    // As analyzed in the overview comment above, we evaluate the cubic part
    // (dx * C1 + dx^2 * C2 + dx^3 * C3) accurately using DoubleDouble (n = 3)
    // and approximate higher terms with dx^4 * P(dx) to ensure relative error
    // < 2^-63 for this fast path.

    // Degree-5 polynomial approximation for:
    //   P(dx) ~ (log2(1 + dx) - (dx - dx^2/2 + dx^3/3)/log(2)) / dx^4
    // Generated by Sollya with:
    // > P = fpminimax((log2(1 + x) - (x - x^2/2 + x^3/3)/log(2))/x^4, 5,
    //                 [|D...|], [-2^-8, 2^-7]);
    // > dirtyinfnorm((log2(1 + x) - (x - x^2/2 + x^3/3)/log(2))/x - x^3*P,
    //                [-2^-8, 2^-7]);
    //   0x1.a643c...p-74
    // > dirtyinfnorm((log2(1 + x) - (x - x^2/2 + x^3/3)/log(2))/x^4 - P,
    //                [-2^-8, 2^-7]);
    //   0x1.b81c5...p-53
    // Constants for C_k = (-1)^(k-1) / (k * log(2)) in DoubleDouble:
    // C1 = 1 / log(2)
    let c1 = NumberPair { lo: 2.0355273740931033e-17, hi: 1.4426950408889634 };
    // C2 = -1 / (2 * log(2))
    let c2 = NumberPair { lo: -1.0177636870465517e-17, hi: -0.7213475204444817 };
    // C3 = 1 / (3 * log(2))
    let c3 = NumberPair { lo: 1.5240898915680242e-15, hi: 0.4808983469629863 };
    // Perform exact range reduction.

    let dx = multiply_add(
        *(RD.p() as *const f64).offset(idx_x as isize),
        FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&raw const m_x),
        -1.0,
    ); // Exact
    // Evaluate the cubic part (dx * C1 + dx^2 * C2 + dx^3 * C3) and polynomial
    // tail using a parallel Double-Double Estrin scheme.

    // Error-free transformation for r = C1.hi + dx * C2.hi:
    let r_hi = multiply_add(dx, c2.hi, c1.hi);
    let r_lo = multiply_add(dx, c2.hi, c1.hi - r_hi); // Exact error
    // Low parts polynomial evaluated in parallel:
    //   C1.lo + dx * (C2.lo + dx * C3.lo) + r_lo
    let lo_tail = multiply_add(dx, c3.lo, c2.lo);
    let mut lo_poly = multiply_add(dx, lo_tail, c1.lo + r_lo);
    // Evaluate polynomial tail P(dx) using Estrin's scheme:
    let dx2 = dx * dx;
    let c0 = multiply_add(dx, (*POW_COEFFS.p())[1], (*POW_COEFFS.p())[0]);
    let c1_2 = multiply_add(dx, (*POW_COEFFS.p())[3], (*POW_COEFFS.p())[2]);
    let c2_2 = multiply_add(dx, (*POW_COEFFS.p())[5], (*POW_COEFFS.p())[4]);
    let dx4 = dx2 * dx2;
    let d0 = multiply_add(dx2, c1_2, c0);
    let p = multiply_add(dx4, c2_2, d0);
    // High part of cubic term: C3.hi + dx * P(dx)
    let q = multiply_add(dx, p, c3.hi);
    // Combine dx^2 * q into lo_poly:
    lo_poly = multiply_add(dx2, q, lo_poly);
    // Multiply by dx to get log2(1 + dx) in DoubleDouble:
    let mut log2_1p = exact_mult(dx, r_hi);
    log2_1p.lo = multiply_add(dx, lo_poly, log2_1p.lo);
    // Combine with e_x - log2(r):
    let log2_x_hi =
        exact_add_fast2_sum(e_x + (*(LOG2_R_DD.p() as *const NumberPair).offset(idx_x as isize)).hi, log2_1p.hi);
    let log2_x_lo = log2_1p.lo + (*(LOG2_R_DD.p() as *const NumberPair).offset(idx_x as isize)).lo;
    let mut log2_x = exact_add_fast2_sum(log2_x_hi.hi, log2_x_lo);
    log2_x.lo += log2_x_hi.lo;
    // To compute 2^(y * log2(x)), we break the exponent into 3 parts:
    //   y * log2(x) = hi + mid + lo, where
    //   hi is an integer
    //   mid * 2^6 is an integer
    //   |lo| <= 2^-7
    // Then:
    //   x^y = 2^(y * log2(x)) = 2^hi * 2^mid * 2^lo,
    // In which 2^mid is obtained from a look-up table of size 2^6 = 64 elements,
    // and 2^lo ~ 1 + lo * P(lo).
    // Thus, we have:
    //   hi + mid = 2^-6 * round( 2^6 * y * log2(x) )
    // If we restrict the output such that |hi| < 512, (hi + mid) uses (9 + 6)
    // bits, hence, if we use double precision to perform
    //   round( 2^6 * y * log2(x))
    // the lo part is bounded by 2^-7 + 2^(-(52 - 15)) = 2^-7 + 2^-37

    // In the following computations:
    //   y6  = 2^6 * y
    //   hm  = 2^6 * (hi + mid) = round(2^6 * y * log2(x)) ~ round(y6 * s)
    //   lo6 = 2^6 * lo = 2^6 * (y - (hi + mid)) = y6 * log2(x) - hm.
    let scale: f64 = 64.0;
    let y6 = y * scale; // Exact.
    let mut y6_log2_x = exact_mult(y6, log2_x.hi);
    y6_log2_x.lo = multiply_add(y6, log2_x.lo, y6_log2_x.lo);
    // Check overflow/underflow.
    let mut scale_2: f64 = 1.0;
    let mut is_denorm = false;
    // |2^(hi + mid) - exp2_hi_mid| <= ulp(exp2_hi_mid) / 2

    // The fast computation for 2^hi below requires that:
    //   |hi| < 512, or equivalently, |hm| < 512 * 2^6.
    // This guarantees that the biased exponent:
    //   exp_biased = (hm_i >> 6) + EXP_BIAS = hi + 1023
    // is strictly within the normal double range:
    //   1023 - 511 <= exp_biased <= 1023 + 511, or 512 <= exp_biased <= 1534.
    // Hence, 2^hi is always a normal, non-zero, finite power of 2, and the
    // multiplication upper * exp2_hi is exact and never underflows or overflows.
    //
    // From the edge case checks above:
    //   2^(-54) / 1074       <= |y|       <= 1075 * 2^53, and
    //   |log_2(1 - 2^(-53))| <= |log2(x)| <= 1074.
    // So their product is bounded by:
    //   2^-117 < |y * log2(x)| < 2^74.
    //
    // The meaningful range for y * log2(x) in double precision is:
    //   -1075 <= y * log2(x) <= 1024.
    // Any value > 1024 overflows, and any value < -1075 underflows.
    //
    // When |y * log2(x)| >= 511, we shift the exponent by an offset S:
    //   y * log2(x) = (y * log2(x) - S) + S
    // and multiply by scale = 2^S at the end.
    // To ensure the shifted exponent (y * log2(x) - S) stays within [-511, 511]:
    // - For positive range [511, 1024]:
    //     511 - S > -511  ==>  S < 1022
    //    1024 - S <  511  ==>  S > 513
    // - For negative range [-1076, -511]:
    //    -511 + S <  511  ==>  S <= 1022
    //   -1076 + S > -511  ==>  S >= 565
    // Combined, the shift must satisfy: 565 <= S <= 1022.
    // We choose S = 600, which yields:
    //   y * log2(x) - 600 in [-89, 424] for the positive range, and
    //   y * log2(x) + 600 in [-476, 89] for the negative range,
    // both fitting well within [-511, 511].
    //
    // For exponents that are completely out of range:
    //   y * log2(x) > 1025  or  y * log2(x) < -1076,
    // the product can be as large as 2^74, so subtracting or adding 600 * 64
    // would still overflow a 32-bit int when computing hm_i.
    // We return early with overflow or underflow in these cases.
    //
    // Alternatively, for less branching or in SIMD / vector implementations, one
    // could clamp y6_log2_x.hi to:
    // - UPPER_EXP_BOUND (511 * 64) for overflow, which when multiplied by
    //   scale = 2^600 yields 2^1111 and correctly overflows.
    // - -500 * 64 for underflow, which when multiplied by scale = 2^-600 yields
    //   2^-1100 and correctly underflows.
    // However, in this correctly rounded version, such clamping can cause the
    // Ziv accuracy test to fail on the clamped exponent, unnecessarily
    // triggering the slow accurate paths for overflow or underflow cases.

    let upper_exp_bound: f64 = 32704.0;
    if FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
        &FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(y6_log2_x.hi).base.abs(),
    ) >= upper_exp_bound
    {
        if eq(
            FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(y6_log2_x.hi).base.base.base.sign(),
            Sign::POS,
        ) {
            if y6_log2_x.hi > 1025.0 * scale {
                return set_overflow(if is_neg { Sign::NEG } else { Sign::POS });
            }
            scale_2 = 4.149515568880993e180;
            y6_log2_x.hi -= 600.0 * scale;
        } else if y6_log2_x.hi <= -1021.0 * scale {
            if y6_log2_x.hi < -1076.0 * scale {
                return set_underflow(if is_neg { Sign::NEG } else { Sign::POS });
            }
            is_denorm = true;
        } else {
            scale_2 = 2.409919865102884e-181;
            y6_log2_x.hi += 600.0 * scale;
        }
    }
    let hm = nearest_integer(y6_log2_x.hi);
    // lo6 = 2^6 * lo.
    let lo6 = exact_add_fast2_sum(y6_log2_x.hi - hm, y6_log2_x.lo);
    let hm_i: i32 = rt::f64_to_i32(hm);
    let idx_y = (hm_i & 0x3f) as u32;
    // 2^hi
    let hi = hm_i >> 6;
    let mut exp2_hi: f64 = 1.0;
    if !is_denorm {
        let exp2_hi_i = (hi.wrapping_add(FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS) as usize)
            .wrapping_shl(FPLayoutIEEE754Binary64::FRACTION_LEN as u32) as isize;
        exp2_hi = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&FPBits::<
            f64,
            { FPType::IEEE754_Binary64 as i32 },
            usize,
        >::from_usize(
            exp2_hi_i as usize
        ));
    }
    // 2^mid
    let exp2_mid = NumberPair {
        lo: (*(EXP2_MID1.p() as *const TripleDouble).offset(idx_y as isize)).mid * sign_d,
        hi: (*(EXP2_MID1.p() as *const TripleDouble).offset(idx_y as isize)).hi * sign_d,
    };
    // Polynomial expansion for 2^(lo6/64):
    // 2^(lo6/64) ~ 1 + lo6 * (log(2)/64) + lo6^2 * P(lo6)
    // The linear term is computed in DoubleDouble, and the degree-3 polynomial
    // P(lo6) is evaluated with standard double precision.
    //
    // hi and lo parts of log(2)/64, generated by Sollya with:
    // > a = D(log(2)/64);
    // > b = D(log(2)/64 - a);
    let log_2_over_64 = NumberPair { lo: 3.623510646634843e-19, hi: 0.010830424696249145 };
    // Degree-3 polynomial approximation for (2^(lo6/64) - 1 - lo6*log(2)/64) /
    // lo6^2: Generated by Sollya with:
    //   > f = (2^(x/64) - 1 - x*log(2)/64) / x^2;
    //   > P = fpminimax(f, 5, [|D...|], [-0.5, 0.5]);
    //   > dirtyinfnorm((f - P) * x^2, [-0.5, 0.5]);
    //     0x1.1778...p-73
    let lo_log_2 = quick_mult_number_pair(lo6, log_2_over_64);
    let mut lo_log_2_p1 = exact_add_fast2_sum(1.0, lo_log_2.hi);
    lo_log_2_p1.lo += lo_log_2.lo;
    let lo6_sq = lo6.hi * lo6.hi;
    let e0 = multiply_add(lo6.hi, (*EXP2_COEFFS.p())[1], (*EXP2_COEFFS.p())[0]);
    let e1 = multiply_add(lo6.hi, (*EXP2_COEFFS.p())[3], (*EXP2_COEFFS.p())[2]);
    let e2 = multiply_add(lo6.hi, (*EXP2_COEFFS.p())[5], (*EXP2_COEFFS.p())[4]);
    let lo6_4 = lo6_sq * lo6_sq;
    let f0 = multiply_add(lo6_sq, e0, lo_log_2_p1.lo);
    let f1 = multiply_add(lo6_sq, e2, e1);
    lo_log_2_p1.lo = multiply_add(lo6_4, f1, f0);
    let mut r = quick_mult_number_pair(exp2_mid, lo_log_2_p1);
    // Absolute error bound for r:
    // - Base error from exp2 stage is bounded by 0x1.0p-64.
    // - Propagated error from log2(x):
    //     |y| * err(log2(x)) * (2^mid * log(2)) <= |y| * 2^-73.5
    // Dynamic error bound adapting to exponent scale |y|:

    let err_r = multiply_add(
        FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
            &FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(y).base.abs(),
        ),
        1.5881867761018131e-22,
        5.421010862427522e-20,
    );
    if is_denorm {
        let mut r_denorm = ziv_test_denorm(hi, r.hi, r.lo, err_r, is_neg);
        if r_denorm.has_value() {
            let res = *optional::value(&raw mut r_denorm);
            // Since is_denorm is triggered when y * log2(x) <= -1021 * 2^6, the
            // rounded result can still be a normal number (>= 2^-1022). In that
            // case, no underflow has occurred, so return directly.
            if FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(res).base.base.is_normal() {
                return res;
            }
            // When the rounded result is denormal or zero, underflow and ERANGE
            // should only be set if the result is inexact. We check for exact
            // results:
            // 1. If x = 2^e_x (x_mant == 0), then x^y = 2^(e_x * y) is an exact
            //    power of 2 iff e_x * y is an integer and >= -1074.0 (the smallest
            //    representable power of 2 in double precision).
            if x_mant == 0 {
                let ex_y = e_x * y;
                if ex_y >= -1074.0 && is_integer(ex_y) {
                    return res;
                }
            } else if y > 0.0 && y <= 35.0 {
                // 2. If x is not a power of 2, exact results in double precision can
                //    only occur for 0 < y <= 35 (Lauter and Lefevre). If it falls on
                //    an exact boundary, convert via DyadicFloat to ensure that
                //    underflow and inexact exceptions are not signaled.
                let mut exact_m: usize = 0;
                let mut exact_exp: i32 = 0;
                if is_exact_rounding_boundary(x, y, &raw mut exact_m, &raw mut exact_exp) {
                    let l: i32 = 64i32.wrapping_sub(countl_zero(exact_m));
                    rt::local!(exact_f128, DyadicFloat<128, 2>);
                    {
                        let mut t = rt::room!(BigInt<128, 2>);
                        DyadicFloat::<128, 2>::construct_with_sign(
                            exact_f128,
                            if is_neg { Sign::NEG } else { Sign::POS },
                            exact_exp.wrapping_add(l).wrapping_sub(128),
                            (*{
                                BigInt::construct_from_value_usize::<{ BigInt::<128, 2>::WORD_COUNT }>(
                                    &raw mut t, exact_m,
                                );
                                &raw mut t
                            })
                            .shl(128i32.wrapping_sub(l) as usize),
                        );
                    }
                    DyadicFloat::normalize(exact_f128);
                    return DyadicFloat::to_value(exact_f128);
                }
            }
            // Otherwise, the denormal or zero result is inexact, so we signal the
            // underflow exception and set ERANGE if required.
            return res;
        }
        return pow_accurate(x, y, is_neg, rt::f64_to_i32(e_x), idx_x, dx);
    }
    let upper = r.hi + (r.lo + err_r);
    let lower = r.hi + (r.lo - err_r);
    if upper == lower {
        let tmp1 = upper * exp2_hi;
        return tmp1 * scale_2;
    }
    pow_accurate(x, y, is_neg, rt::f64_to_i32(e_x), idx_x, dx)
}

// Reduced argument for log2(m_x):
//   dx = r * m_x - 1.
// The computation is exact, and -2^-8 <= dx < 2^-7.
// Then m_x = (1 + dx) / r, and
//   log2(m_x) = log2( (1 + dx) / r )
//             = log2(1 + dx) - log2(r).

// As analyzed in the overview comment above, we evaluate the cubic part
// (dx * C1 + dx^2 * C2 + dx^3 * C3) accurately using DoubleDouble (n = 3)
// and approximate higher terms with dx^4 * P(dx) to ensure relative error
// < 2^-63 for this fast path.

/// Degree-5 polynomial approximation for:
///   P(dx) ~ (log2(1 + dx) - (dx - dx^2/2 + dx^3/3)/log(2)) / dx^4
/// Generated by Sollya with:
/// > P = fpminimax((log2(1 + x) - (x - x^2/2 + x^3/3)/log(2))/x^4, 5,
///                 [|D...|], [-2^-8, 2^-7]);
/// > dirtyinfnorm((log2(1 + x) - (x - x^2/2 + x^3/3)/log(2))/x - x^3*P,
///                [-2^-8, 2^-7]);
///   0x1.a643c...p-74
/// > dirtyinfnorm((log2(1 + x) - (x - x^2/2 + x^3/3)/log(2))/x^4 - P,
///                [-2^-8, 2^-7]);
///   0x1.b81c5...p-53
pub static POW_COEFFS: rt::Const<[f64; 6]> = rt::Const::new([
    -0.3606737602222408,
    0.28853900817761663,
    -0.2404491735197775,
    0.20609932763743805,
    -0.18033626551338244,
    0.15864221285355748,
]);

/// Degree-3 polynomial approximation for (2^(lo6/64) - 1 - lo6*log(2)/64) /
/// lo6^2: Generated by Sollya with:
///   > f = (2^(x/64) - 1 - x*log(2)/64) / x^2;
///   > P = fpminimax(f, 5, [|D...|], [-0.5, 0.5]);
///   > dirtyinfnorm((f - P) * x^2, [-0.5, 0.5]);
///     0x1.1778...p-73
pub static EXP2_COEFFS: rt::Const<[f64; 6]> = rt::Const::new([
    5.86490495505617e-05,
    2.1173137155464776e-07,
    5.732851688268262e-10,
    1.2417843699605636e-12,
    2.2416290024272464e-15,
    3.468771581628778e-18,
]);
