//===-- Implementation header for expm1 -------------------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/expm1.h

use crate::third_party::llvm_libc::src::src::__support::CPP::array::array;
use crate::third_party::llvm_libc::src::src::__support::CPP::bit::bit_cast;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::{double_double, dyadic_float};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{
    FPBits, FPLayoutIEEE754Binary64, FPRepImplIEEE754Binary64, FPRepSemIEEE754Binary64, FPStorage, FPType,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::PolyEval::{
    polyeval_with_value_with_6_args, polyeval_with_value_with_6_args_2,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::{
    exact_add_fast2_sum, quick_mult_number_pair,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float::{DyadicFloat, quick_add_128, quick_mul};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::except_value_utils::{
    round_result_slightly_up, set_overflow,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::triple_double::TripleDouble;
use crate::third_party::llvm_libc::src::src::__support::big_int::BigInt;
use crate::third_party::llvm_libc::src::src::__support::integer_literals::lit_u128;
use crate::third_party::llvm_libc::src::src::__support::math::exp_constants::{EXP2_MID1, EXP2_MID2};
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair;
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;

/// log2(e)
pub const LOG2_E: f64 = 1.4426950408889634;

/// Error bounds:
/// Errors when using double precision.
/// 0x1.8p-63;
pub const ERR_D: usize = 0x3c08000000000000;

pub const ERR_DD: usize = 0x39c0000000000000;

/// -2^-12 * log(2)
/// > a = -2^-12 * log(2);
/// > b = round(a, 30, RN);
/// > c = round(a - b, 30, RN);
/// > d = round(a - b - c, D, RN);
/// Errors < 1.5 * 2^-133
pub const MLOG_2_EXP2_M12_HI: f64 = -0.00016922538588914904;

pub const MLOG_2_EXP2_M12_MID: f64 = 1.0256140314162804e-14;

pub const MLOG_2_EXP2_M12_MID_30: f64 = 1.0256140311365355e-14;

pub const MLOG_2_EXP2_M12_LO: f64 = 2.797449396191097e-24;

/// Polynomial approximations with double precision:
/// Return expm1(dx) / x ~ 1 + dx / 2 + dx^2 / 6 + dx^3 / 24.
/// For |dx| < 2^-13 + 2^-30:
///   | output - expm1(dx) / dx | < 2^-51.
#[inline]
pub unsafe fn poly_approx_d(dx: f64) -> f64 {
    // dx^2
    let dx2 = dx * dx;
    // c0 = 1 + dx / 2
    let c0 = multiply_add(dx, 0.5, 1.0);
    // c1 = 1/6 + dx / 24
    let c1 = multiply_add(dx, 0.041666666666666664, 0.16666666666666666);
    // p = dx^2 * c1 + c0 = 1 + dx / 2 + dx^2 / 6 + dx^3 / 24
    let p = multiply_add(dx2, c1, c0);
    p
}

/// Polynomial approximation with double-double precision:
/// Return expm1(dx) / dx ~ 1 + dx / 2 + dx^2 / 6 + ... + dx^6 / 5040
/// For |dx| < 2^-13 + 2^-30:
///   | output - expm1(dx) | < 2^-101
#[inline]
pub unsafe fn poly_approx_dd(dx: *const NumberPair) -> NumberPair {
    // Taylor polynomial.
    let p = polyeval_with_value_with_6_args_2(
        dx,
        (*POLY_APPROX_DD_COEFFS.p())[0],
        (*POLY_APPROX_DD_COEFFS.p())[1],
        (*POLY_APPROX_DD_COEFFS.p())[2],
        (*POLY_APPROX_DD_COEFFS.p())[3],
        (*POLY_APPROX_DD_COEFFS.p())[4],
        (*POLY_APPROX_DD_COEFFS.p())[5],
        (*POLY_APPROX_DD_COEFFS.p())[6],
    );
    p
}

/// Taylor polynomial.
pub static POLY_APPROX_DD_COEFFS: rt::Const<[NumberPair; 7]> = rt::Const::new([
    NumberPair { lo: 0.0, hi: 1.0 },
    NumberPair { lo: 0.0, hi: 0.5 },
    NumberPair { lo: 9.25185853854297e-18, hi: 0.16666666666666666 },
    NumberPair { lo: 2.3129646346357427e-18, hi: 0.041666666666666664 },
    NumberPair { lo: 1.1564823173178714e-19, hi: 0.008333333333333333 },
    NumberPair { lo: -5.300543954373577e-20, hi: 0.001388888888888889 },
    NumberPair { lo: 1.7209558293420705e-22, hi: 0.0001984126984126984 },
]);

#[inline]
pub unsafe fn poly_approx_f128(dx: *const DyadicFloat<128, 2>) -> DyadicFloat<128, 2> {
    let p = polyeval_with_value_with_6_args(
        dx,
        &raw const (*COEFFS_128.p())[0],
        &raw const (*COEFFS_128.p())[1],
        &raw const (*COEFFS_128.p())[2],
        &raw const (*COEFFS_128.p())[3],
        &raw const (*COEFFS_128.p())[4],
        &raw const (*COEFFS_128.p())[5],
        &raw const (*COEFFS_128.p())[6],
    );
    p
}

pub static COEFFS_128: rt::Const<[DyadicFloat<128, 2>; 7]> = rt::Const::new([
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -127,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 9223372036854775808] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 9223372036854775808] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12297829382473034411, 12297829382473034410] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -132,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12297829382473034411, 12297829382473034410] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -134,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9838263505978427529, 9838263505978427528] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6968769983401386166, 13117684674637903371] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -140,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [58561092297490640, 14991639628157603853] } },
    },
]);

#[inline]
pub unsafe fn expm1_f128(x: f64, kd: f64, idx1: i32, idx2: i32) -> DyadicFloat<128, 2> {
    // Recalculate dx:

    let t1 = multiply_add(kd, MLOG_2_EXP2_M12_HI, x); // exact
    let t2 = kd * MLOG_2_EXP2_M12_MID_30; // exact
    let t3 = kd * MLOG_2_EXP2_M12_LO; // Error < 2^-133
    let dx = quick_add_128(
        {
            rt::local!(DyadicFloat<128, 2>, v = DyadicFloat::<128, 2>::construct_from_value::<f64, { BigInt::<128, 2>::WORD_COUNT }, { FPType::IEEE754_Binary64 as i32 }, usize, { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS }, { FPLayoutIEEE754Binary64::FRACTION_LEN }, { BigInt::<128, 2>::WORD_COUNT }>(t1));
            *v
        },
        quick_add_128(
            {
                rt::local!(DyadicFloat<128, 2>, v = DyadicFloat::<128, 2>::construct_from_value::<f64, { BigInt::<128, 2>::WORD_COUNT }, { FPType::IEEE754_Binary64 as i32 }, usize, { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS }, { FPLayoutIEEE754Binary64::FRACTION_LEN }, { BigInt::<128, 2>::WORD_COUNT }>(t2));
                *v
            },
            {
                rt::local!(DyadicFloat<128, 2>, v = DyadicFloat::<128, 2>::construct_from_value::<f64, { BigInt::<128, 2>::WORD_COUNT }, { FPType::IEEE754_Binary64 as i32 }, usize, { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS }, { FPLayoutIEEE754Binary64::FRACTION_LEN }, { BigInt::<128, 2>::WORD_COUNT }>(t3));
                *v
            },
        ),
    );
    // TODO: Skip recalculating exp_mid1 and exp_mid2.
    let exp_mid1 = quick_add_128(
        {
            rt::local!(DyadicFloat<128, 2>, v = DyadicFloat::<128, 2>::construct_from_value::<f64, { BigInt::<128, 2>::WORD_COUNT }, { FPType::IEEE754_Binary64 as i32 }, usize, { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS }, { FPLayoutIEEE754Binary64::FRACTION_LEN }, { BigInt::<128, 2>::WORD_COUNT }>((*(EXP2_MID1.p() as *const TripleDouble).offset(idx1 as isize)).hi));
            *v
        },
        quick_add_128(
            {
                rt::local!(DyadicFloat<128, 2>, v = DyadicFloat::<128, 2>::construct_from_value::<f64, { BigInt::<128, 2>::WORD_COUNT }, { FPType::IEEE754_Binary64 as i32 }, usize, { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS }, { FPLayoutIEEE754Binary64::FRACTION_LEN }, { BigInt::<128, 2>::WORD_COUNT }>((*(EXP2_MID1.p() as *const TripleDouble).offset(idx1 as isize)).mid));
                *v
            },
            {
                rt::local!(DyadicFloat<128, 2>, v = DyadicFloat::<128, 2>::construct_from_value::<f64, { BigInt::<128, 2>::WORD_COUNT }, { FPType::IEEE754_Binary64 as i32 }, usize, { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS }, { FPLayoutIEEE754Binary64::FRACTION_LEN }, { BigInt::<128, 2>::WORD_COUNT }>((*(EXP2_MID1.p() as *const TripleDouble).offset(idx1 as isize)).lo));
                *v
            },
        ),
    );
    let exp_mid2 = quick_add_128(
        {
            rt::local!(DyadicFloat<128, 2>, v = DyadicFloat::<128, 2>::construct_from_value::<f64, { BigInt::<128, 2>::WORD_COUNT }, { FPType::IEEE754_Binary64 as i32 }, usize, { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS }, { FPLayoutIEEE754Binary64::FRACTION_LEN }, { BigInt::<128, 2>::WORD_COUNT }>((*(EXP2_MID2.p() as *const TripleDouble).offset(idx2 as isize)).hi));
            *v
        },
        quick_add_128(
            {
                rt::local!(DyadicFloat<128, 2>, v = DyadicFloat::<128, 2>::construct_from_value::<f64, { BigInt::<128, 2>::WORD_COUNT }, { FPType::IEEE754_Binary64 as i32 }, usize, { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS }, { FPLayoutIEEE754Binary64::FRACTION_LEN }, { BigInt::<128, 2>::WORD_COUNT }>((*(EXP2_MID2.p() as *const TripleDouble).offset(idx2 as isize)).mid));
                *v
            },
            {
                rt::local!(DyadicFloat<128, 2>, v = DyadicFloat::<128, 2>::construct_from_value::<f64, { BigInt::<128, 2>::WORD_COUNT }, { FPType::IEEE754_Binary64 as i32 }, usize, { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS }, { FPLayoutIEEE754Binary64::FRACTION_LEN }, { BigInt::<128, 2>::WORD_COUNT }>((*(EXP2_MID2.p() as *const TripleDouble).offset(idx2 as isize)).lo));
                *v
            },
        ),
    );
    let exp_mid =
        quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(&raw const exp_mid1, &raw const exp_mid2);
    let hi: i32 = rt::f64_to_i32(kd) >> 12;
    rt::local!(minus_one, DyadicFloat<128, 2>);
    {
        rt::local!(t, BigInt<128, 2>);
        DyadicFloat::<128, 2>::construct_with_sign(minus_one, Sign::NEG, -127 - hi, *{
            BigInt::<128, 2>::construct_from_value_u128(t, lit_u128(c"0x80000000'00000000'00000000'00000000".as_ptr()));
            t
        });
    }
    let exp_mid_m1 = quick_add_128(exp_mid, *minus_one);
    let p = poly_approx_f128(&raw const dx);
    // r = exp_mid * (1 + dx * P) - 1
    //   = (exp_mid - 1) + (dx * exp_mid) * P
    let mut r = dyadic_float::multiply_add(
        &quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(&raw const exp_mid, &raw const dx),
        &raw const p,
        &raw const exp_mid_m1,
    );
    r.exponent = r.exponent.wrapping_add(hi);
    r
}

/// Compute exp(x) - 1 with double-double precision.
#[inline]
pub unsafe fn exp_double_double(x: f64, kd: f64, exp_mid: NumberPair, hi_part: NumberPair) -> NumberPair {
    // Recalculate dx:
    //   dx = x - k * 2^-12 * log(2)
    let t1 = multiply_add(kd, MLOG_2_EXP2_M12_HI, x); // exact
    let t2 = kd * MLOG_2_EXP2_M12_MID_30; // exact
    let t3 = kd * MLOG_2_EXP2_M12_LO; // Error < 2^-130
    let mut dx = exact_add_fast2_sum(t1, t2);
    dx.lo += t3;
    // Degree-6 Taylor polynomial approximation in double-double precision.
    // | p - exp(x) | < 2^-100.
    let p = poly_approx_dd(&raw const dx);
    // Error bounds: 2^-99.
    let r = double_double::multiply_add(quick_mult_number_pair(exp_mid, dx), p, hi_part);
    r
}

/// Check for exceptional cases when
/// |x| <= 2^-53 or x < log(2^-54) or x >= 0x1.6232bdd7abcd3p+9
#[inline]
pub unsafe fn set_exceptional(x: f64) -> f64 {
    let xbits = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(x);
    let x_u = xbits.base.uintval();
    let x_abs = xbits.base.abs().base.uintval();
    // |x| <= 2^-53.
    if x_abs <= 0x3ca0_0000_0000_0000 {
        // expm1(x) ~ x.

        if x_abs <= 0x0370_0000_0000_0000 {
            if x_abs == 0 {
                return x;
            }
            // |x| <= 2^-968, need to scale up a bit before rounding, then scale it
            // back down.
            return 6.223015277861142e-61 * multiply_add(x, 1.6069380442589903e60, f64::MIN_POSITIVE);
        }
        // 2^-968 < |x| <= 2^-53.
        return round_result_slightly_up(x);
    }
    // x < log(2^-54) || x >= 0x1.6232bdd7abcd3p+9 or inf/nan.

    // x < log(2^-54) or -inf/nan
    if x_u >= 0xc042_b708_8723_20e2 {
        // expm1(-Inf) = -1
        if xbits.base.base.is_inf() {
            return -1.0;
        }
        // exp(nan) = nan
        if xbits.base.base.is_nan() {
            return x;
        }
        return round_result_slightly_up(-1.0);
    }
    // x >= round(log(MAX_NORMAL), D, RU) = 0x1.62e42fefa39fp+9 or +inf/nan
    // x is finite
    if x_u < 0x7ff0_0000_0000_0000 {
        return set_overflow(Sign::POS);
    }
    // x is +inf or nan
    x + FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&FPRepSemIEEE754Binary64::inf(Sign::POS))
}

#[inline]
pub unsafe fn expm1(x: f64) -> f64 {
    let xbits = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(x);
    let x_is_neg = xbits.base.is_neg();
    let x_u = xbits.base.uintval();
    // Upper bound: max normal number = 2^1023 * (2 - 2^-52)
    // > round(log (2^1023 ( 2 - 2^-52 )), D, RU) = 0x1.62e42fefa39fp+9
    // > round(log (2^1023 ( 2 - 2^-52 )), D, RD) = 0x1.62e42fefa39efp+9
    // > round(log (2^1023 ( 2 - 2^-52 )), D, RN) = 0x1.62e42fefa39efp+9
    // > round(exp(0x1.62e42fefa39fp+9), D, RN) = infty

    // Lower bound: log(2^-54) = -0x1.2b708872320e2p5
    // > round(log(2^-54), D, RN) = -0x1.2b708872320e2p5

    // x < log(2^-54) or x >= 0x1.6232bdd7abcd3p+9 or |x| <= 2^-53.

    if x_u >= 0xc042b708872320e2
        || (x_u <= 0xbca0000000000000 && x_u >= 0x40862e42fefa39f0)
        || x_u <= 0x3ca0000000000000
    {
        return set_exceptional(x);
    }
    // Now log(2^-54) <= x <= -2^-53 or 2^-53 <= x < log(2^1023 * (2 - 2^-52))

    // Range reduction:
    // Let x = log(2) * (hi + mid1 + mid2) + lo
    // in which:
    //   hi is an integer
    //   mid1 * 2^6 is an integer
    //   mid2 * 2^12 is an integer
    // then:
    //   exp(x) = 2^hi * 2^(mid1) * 2^(mid2) * exp(lo).
    // With this formula:
    //   - multiplying by 2^hi is exact and cheap, simply by adding the exponent
    //     field.
    //   - 2^(mid1) and 2^(mid2) are stored in 2 x 64-element tables.
    //   - exp(lo) ~ 1 + lo + a0 * lo^2 + ...
    //
    // They can be defined by:
    //   hi + mid1 + mid2 = 2^(-12) * round(2^12 * log_2(e) * x)
    // If we store L2E = round(log2(e), D, RN), then:
    //   log2(e) - L2E ~ 1.5 * 2^(-56)
    // So the errors when computing in double precision is:
    //   | x * 2^12 * log_2(e) - D(x * 2^12 * L2E) | <=
    //  <= | x * 2^12 * log_2(e) - x * 2^12 * L2E | +
    //     + | x * 2^12 * L2E - D(x * 2^12 * L2E) |
    //  <= 2^12 * ( |x| * 1.5 * 2^-56 + eps(x))  for RN
    //     2^12 * ( |x| * 1.5 * 2^-56 + 2*eps(x)) for other rounding modes.
    // So if:
    //   hi + mid1 + mid2 = 2^(-12) * round(x * 2^12 * L2E) is computed entirely
    // in double precision, the reduced argument:
    //   lo = x - log(2) * (hi + mid1 + mid2) is bounded by:
    //   |lo| <= 2^-13 + (|x| * 1.5 * 2^-56 + 2*eps(x))
    //         < 2^-13 + (1.5 * 2^9 * 1.5 * 2^-56 + 2*2^(9 - 52))
    //         < 2^-13 + 2^-41
    //

    // The following trick computes the round(x * L2E) more efficiently
    // than using the rounding instructions, with the tradeoff for less accuracy,
    // and hence a slightly larger range for the reduced argument `lo`.
    //
    // To be precise, since |x| < |log(2^-1075)| < 1.5 * 2^9,
    //   |x * 2^12 * L2E| < 1.5 * 2^9 * 1.5 < 2^23,
    // So we can fit the rounded result round(x * 2^12 * L2E) in int32_t.
    // Thus, the goal is to be able to use an additional addition and fixed width
    // shift to get an int32_t representing round(x * 2^12 * L2E).
    //
    // Assuming int32_t using 2-complement representation, since the mantissa part
    // of a double precision is unsigned with the leading bit hidden, if we add an
    // extra constant C = 2^e1 + 2^e2 with e1 > e2 >= 2^25 to the product, the
    // part that are < 2^e2 in resulted mantissa of (x*2^12*L2E + C) can be
    // considered as a proper 2-complement representations of x*2^12*L2E.
    //
    // One small problem with this approach is that the sum (x*2^12*L2E + C) in
    // double precision is rounded to the least significant bit of the dorminant
    // factor C.  In order to minimize the rounding errors from this addition, we
    // want to minimize e1.  Another constraint that we want is that after
    // shifting the mantissa so that the least significant bit of int32_t
    // corresponds to the unit bit of (x*2^12*L2E), the sign is correct without
    // any adjustment.  So combining these 2 requirements, we can choose
    //   C = 2^33 + 2^32, so that the sign bit corresponds to 2^31 bit, and hence
    // after right shifting the mantissa, the resulting int32_t has correct sign.
    // With this choice of C, the number of mantissa bits we need to shift to the
    // right is: 52 - 33 = 19.
    //
    // Moreover, since the integer right shifts are equivalent to rounding down,
    // we can add an extra 0.5 so that it will become round-to-nearest, tie-to-
    // +infinity.  So in particular, we can compute:
    //   hmm = x * 2^12 * L2E + C,
    // where C = 2^33 + 2^32 + 2^-1, then if
    //   k = int32_t(lower 51 bits of double(x * 2^12 * L2E + C) >> 19),
    // the reduced argument:
    //   lo = x - log(2) * 2^-12 * k is bounded by:
    //   |lo| <= 2^-13 + 2^-41 + 2^-12*2^-19
    //         = 2^-13 + 2^-31 + 2^-41.
    //
    // Finally, notice that k only uses the mantissa of x * 2^12 * L2E, so the
    // exponent 2^12 is not needed.  So we can simply define
    //   C = 2^(33 - 12) + 2^(32 - 12) + 2^(-13 - 12), and
    //   k = int32_t(lower 51 bits of double(x * L2E + C) >> 19).

    // Rounding errors <= 2^-31 + 2^-41.
    let tmp = multiply_add(x, LOG2_E, 3145728.0001220703);
    let k = (bit_cast::<usize, _>(&raw const tmp) >> 19) as i32;
    let kd = k as f64;
    let idx1 = ((k >> 6) & 0x3f) as u32;
    let idx2 = (k & 0x3f) as u32;
    let hi = k >> 12;
    let exp_mid1 = NumberPair {
        lo: (*(EXP2_MID1.p() as *const TripleDouble).offset(idx1 as isize)).mid,
        hi: (*(EXP2_MID1.p() as *const TripleDouble).offset(idx1 as isize)).hi,
    };
    let exp_mid2 = NumberPair {
        lo: (*(EXP2_MID2.p() as *const TripleDouble).offset(idx2 as isize)).mid,
        hi: (*(EXP2_MID2.p() as *const TripleDouble).offset(idx2 as isize)).hi,
    };
    let exp_mid = quick_mult_number_pair(exp_mid1, exp_mid2);
    // -2^(-hi)
    let one_scaled =
        FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&FPRepImplIEEE754Binary64::create_value(
            Sign::NEG,
            FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS.wrapping_sub(hi) as usize,
            0,
        ));
    // 2^(mid1 + mid2) - 2^(-hi)
    let mut hi_part: NumberPair = if x_is_neg {
        exact_add_fast2_sum(one_scaled, exp_mid.hi)
    } else {
        exact_add_fast2_sum(exp_mid.hi, one_scaled)
    };
    hi_part.lo += exp_mid.lo;
    // |x - (hi + mid1 + mid2) * log(2) - dx| < 2^11 * eps(M_LOG_2_EXP2_M12.lo)
    //                                        = 2^11 * 2^-13 * 2^-52
    //                                        = 2^-54.
    // |dx| < 2^-13 + 2^-30.
    let lo_h = multiply_add(kd, MLOG_2_EXP2_M12_HI, x); // exact
    let dx = multiply_add(kd, MLOG_2_EXP2_M12_MID, lo_h);
    // We use the degree-4 Taylor polynomial to approximate exp(lo):
    //   exp(lo) ~ 1 + lo + lo^2 / 2 + lo^3 / 6 + lo^4 / 24 = 1 + lo * P(lo)
    // So that the errors are bounded by:
    //   |P(lo) - expm1(lo)/lo| < |lo|^4 / 64 < 2^(-13 * 4) / 64 = 2^-58
    // Let P_ be an evaluation of P where all intermediate computations are in
    // double precision.  Using either Horner's or Estrin's schemes, the evaluated
    // errors can be bounded by:
    //      |P_(dx) - P(dx)| < 2^-51
    //   => |dx * P_(dx) - expm1(lo) | < 1.5 * 2^-64
    //   => 2^(mid1 + mid2) * |dx * P_(dx) - expm1(lo)| < 1.5 * 2^-63.
    // Since we approximate
    //   2^(mid1 + mid2) ~ exp_mid.hi + exp_mid.lo,
    // We use the expression:
    //    (exp_mid.hi + exp_mid.lo) * (1 + dx * P_(dx)) ~
    //  ~ exp_mid.hi + (exp_mid.hi * dx * P_(dx) + exp_mid.lo)
    // with errors bounded by 1.5 * 2^-63.

    // Finally, we have the following approximation formula:
    //   expm1(x) = 2^hi * 2^(mid1 + mid2) * exp(lo) - 1
    //            = 2^hi * ( 2^(mid1 + mid2) * exp(lo) - 2^(-hi) )
    //            ~ 2^hi * ( (exp_mid.hi - 2^-hi) +
    //                       + (exp_mid.hi * dx * P_(dx) + exp_mid.lo))

    let mid_lo = dx * exp_mid.hi;
    // Approximate expm1(dx)/dx ~ 1 + dx / 2 + dx^2 / 6 + dx^3 / 24.
    let p = poly_approx_d(dx);
    let lo = multiply_add(p, mid_lo, hi_part.lo);
    // TODO: The following line leaks encoding abstraction. Use FPBits methods
    // instead.
    let err: usize = if x_is_neg { (-hi as usize) << 52 } else { 0 };
    let err_d = bit_cast::<f64, _>(&ERR_D.wrapping_add(err));
    let upper = hi_part.hi + (lo + err_d);
    let lower = hi_part.hi + (lo - err_d);
    if upper == lower {
        // to multiply by 2^hi, a fast way is to simply add hi to the exponent
        // field.
        let exp_hi = (hi as i64).wrapping_mul(1 << FPLayoutIEEE754Binary64::FRACTION_LEN) as isize;
        let r = bit_cast::<f64, _>(&exp_hi.wrapping_add(bit_cast::<isize, _>(&raw const upper)));
        return r;
    }
    // Use double-double
    let r_dd = exp_double_double(x, kd, exp_mid, hi_part);
    let err_dd = bit_cast::<f64, _>(&ERR_DD.wrapping_add(err));
    let upper_dd = r_dd.hi + (r_dd.lo + err_dd);
    let lower_dd = r_dd.hi + (r_dd.lo - err_dd);
    if upper_dd == lower_dd {
        let exp_hi = (hi as i64).wrapping_mul(1 << FPLayoutIEEE754Binary64::FRACTION_LEN) as isize;
        let r = bit_cast::<f64, _>(&exp_hi.wrapping_add(bit_cast::<isize, _>(&raw const upper_dd)));
        return r;
    }
    // Use 128-bit precision
    let r_f128 = expm1_f128(x, kd, idx1 as i32, idx2 as i32);
    DyadicFloat::to_value(&raw const r_f128)
}
