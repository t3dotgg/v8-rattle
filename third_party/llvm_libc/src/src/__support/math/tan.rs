//===-- Double-precision tan function -------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/tan.h

use crate::third_party::llvm_libc::src::src::__support::CPP::array::array_usize_2;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FEnvImpl::{
    raise_except_if_required, set_errno_if_required,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{
    FPBits_f64, FPLayout_2, FPRepSem_2_FPBits_f64, FPStorage_2,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::PolyEval::polyeval_DyadicFloat_128_fa63;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::{
    div_f64, exact_add_0_f64, exact_add_1_f64, quick_mult_27,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float::{
    DyadicFloat_128, quick_add_128, quick_mul_128,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::big_int::BigInt_128_0;
use crate::third_party::llvm_libc::src::src::__support::macros::optimization::expects_bool_condition_bool;
use crate::third_party::llvm_libc::src::src::__support::math::range_reduction_double_common::{
    LargeRangeReduction, SIN_K_PI_OVER_128_F128, range_reduction_small, range_reduction_small_f128,
};
use crate::third_party::llvm_libc::src::src::__support::math::range_reduction_double_fma::SIN_K_PI_OVER_128;
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair_f64;
use crate::third_party::llvm_libc::src::src::__support::sign::{Sign, op_eq};

#[inline]
pub unsafe fn tan_eval_NumberPair_f64_ref(u: NumberPair_f64, result: *mut NumberPair_f64) -> f64 {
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
    let u_hi_sq: f64 = u.hi * u.hi;
    // p1 ~ 17/315 + u_hi^2 62 / 2835.
    let p1 = multiply_add(u_hi_sq, 0.021869488536155203, 0.05396825396825397);
    // p2 ~ 1/3 + u_hi^2 2 / 15.
    let p2 = multiply_add(u_hi_sq, 0.13333333333333333, 0.3333333333333333);
    // q1 ~ 1 + u_hi^2 * 2/3.
    let q1 = multiply_add(u_hi_sq, 0.6666666666666666, 1.0);
    let u_hi_3: f64 = u_hi_sq * u.hi;
    let u_hi_4: f64 = u_hi_sq * u_hi_sq;
    // p3 ~ 1/3 + u_hi^2 * (2/15 + u_hi^2 * (17/315 + u_hi^2 * 62/2835))
    let p3 = multiply_add(u_hi_4, p1, p2);
    // q2 ~ 1 + u_hi^2 * (1 + u_hi^2 * 2/3)
    let q2 = multiply_add(u_hi_sq, q1, 1.0);
    let tan_lo = multiply_add(u_hi_3, p3, u.lo * q2);
    // Overall, |tan(y) - (u_hi + tan_lo)| < ulp(u_hi^3) <= 2^-71.
    // And the relative errors is:
    // |(tan(y) - (u_hi + tan_lo)) / tan(y) | <= 2*ulp(u_hi^2) < 2^-64
    *result = exact_add_1_f64(u.hi, tan_lo);
    multiply_add(
        FPBits_f64::get_val(&FPBits_f64::new_f64_0(u_hi_3).base.abs()),
        4.440892098500626e-16,
        1.9721522630525295e-31,
    )
}

#[inline]
pub unsafe fn tan_eval(u: *const DyadicFloat_128) -> DyadicFloat_128 {
    let u_sq = quick_mul_128(u, u);
    // tan(x) ~ x + x^3/3 + x^5 * 2/15 + x^7 * 17/315 + x^9 * 62/2835 +
    //          + x^11 * 1382/155925 + x^13 * 21844/6081075 +
    //          + x^15 * 929569/638512875 + x^17 * 6404582/10854718875
    // Relative errors < 2^-127 for |u| < pi/256.
    quick_mul_128(
        u,
        &polyeval_DyadicFloat_128_fa63(
            &raw const u_sq,
            &raw const (*tan_eval_TAN_COEFFS.p())[0],
            &raw const (*tan_eval_TAN_COEFFS.p())[1],
            &raw const (*tan_eval_TAN_COEFFS.p())[2],
            &raw const (*tan_eval_TAN_COEFFS.p())[3],
            &raw const (*tan_eval_TAN_COEFFS.p())[4],
            &raw const (*tan_eval_TAN_COEFFS.p())[5],
            &raw const (*tan_eval_TAN_COEFFS.p())[6],
            &raw const (*tan_eval_TAN_COEFFS.p())[7],
            &raw const (*tan_eval_TAN_COEFFS.p())[8],
        ),
    )
}

// tan(x) ~ x + x^3/3 + x^5 * 2/15 + x^7 * 17/315 + x^9 * 62/2835 +
//          + x^11 * 1382/155925 + x^13 * 21844/6081075 +
//          + x^15 * 929569/638512875 + x^17 * 6404582/10854718875
// Relative errors < 2^-127 for |u| < pi/256.
pub static tan_eval_TAN_COEFFS: rt::Const<[DyadicFloat_128; 9]> = rt::Const::new([
    DyadicFloat_128 {
        sign: Sign { is_negative: false },
        exponent: -127,
        mantissa: BigInt_128_0 { val: array_usize_2 { Data: [0, 9223372036854775808] } },
    },
    DyadicFloat_128 {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt_128_0 { val: array_usize_2 { Data: [12297829382473034411, 12297829382473034410] } },
    },
    DyadicFloat_128 {
        sign: Sign { is_negative: false },
        exponent: -130,
        mantissa: BigInt_128_0 { val: array_usize_2 { Data: [9838263505978427529, 9838263505978427528] } },
    },
    DyadicFloat_128 {
        sign: Sign { is_negative: false },
        exponent: -132,
        mantissa: BigInt_128_0 { val: array_usize_2 { Data: [15050200720455094493, 15928617104917454093] } },
    },
    DyadicFloat_128 {
        sign: Sign { is_negative: false },
        exponent: -133,
        mantissa: BigInt_128_0 { val: array_usize_2 { Data: [7736570971301819002, 12909467457580158873] } },
    },
    DyadicFloat_128 {
        sign: Sign { is_negative: false },
        exponent: -134,
        mantissa: BigInt_128_0 { val: array_usize_2 { Data: [15748556534257290954, 10463861599047378042] } },
    },
    DyadicFloat_128 {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt_128_0 { val: array_usize_2 { Data: [16575167358799601596, 16963345042086231471] } },
    },
    DyadicFloat_128 {
        sign: Sign { is_negative: false },
        exponent: -137,
        mantissa: BigInt_128_0 { val: array_usize_2 { Data: [1065575500461742449, 13749967028040439221] } },
    },
    DyadicFloat_128 {
        sign: Sign { is_negative: false },
        exponent: -138,
        mantissa: BigInt_128_0 { val: array_usize_2 { Data: [1957596769649065226, 11145303244379136657] } },
    },
]);

#[inline]
pub unsafe fn newton_raphson_div(a: *const DyadicFloat_128, mut b: DyadicFloat_128, q: f64) -> DyadicFloat_128 {
    let mut q0 = rt::room!(DyadicFloat_128);
    DyadicFloat_128::ctor_f64_0(&raw mut q0, q);
    b.sign = if op_eq(b.sign, Sign::POS) { Sign::NEG } else { Sign::POS };
    let q1 = quick_mul_128(
        &raw const q0,
        &quick_add_128(*newton_raphson_div_TWO.p(), quick_mul_128(&raw const b, &raw const q0)),
    );
    let q2 = quick_mul_128(
        &raw const q1,
        &quick_add_128(*newton_raphson_div_TWO.p(), quick_mul_128(&raw const b, &raw const q1)),
    );
    quick_mul_128(a, &raw const q2)
}

pub static newton_raphson_div_TWO: rt::Const<DyadicFloat_128> = rt::Const::new(DyadicFloat_128 {
    sign: Sign { is_negative: false },
    exponent: -126,
    mantissa: BigInt_128_0 { val: array_usize_2 { Data: [0, 9223372036854775808] } },
});

#[inline]
pub unsafe fn tan(x: f64) -> f64 {
    let xbits = FPBits_f64::new_f64_0(x);
    let x_e: u16 = xbits.base.get_biased_exponent();
    let mut y = NumberPair_f64::new();
    let mut k: u32 = 0;
    let mut range_reduction_large = LargeRangeReduction::new();
    // |x| < 2^16
    if expects_bool_condition_bool((x_e as i32) < FPStorage_2::EXP_BIAS + 16) {
        // |x| < 2^-7
        if expects_bool_condition_bool((x_e as i32) < FPStorage_2::EXP_BIAS - 7) {
            // |x| < 2^-27, |tan(x) - x| < ulp(x)/2.
            if expects_bool_condition_bool((x_e as i32) < FPStorage_2::EXP_BIAS - 27) {
                // Signed zeros.
                if expects_bool_condition_bool(x == 0.0) {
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
        if expects_bool_condition_bool(x_e as i32 > 2 * FPStorage_2::EXP_BIAS) {
            if xbits.base.base.is_signaling_nan() {
                raise_except_if_required(1);
                return FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::quiet_nan(Sign::POS, 0));
            }
            // tan(+-Inf) = NaN
            if xbits.base.get_mantissa() == 0 {
                set_errno_if_required(33);
                raise_except_if_required(1);
            }
            return FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::quiet_nan(Sign::POS, 0));
        }
        // Large range reduction.
        k = LargeRangeReduction::fast(&raw mut range_reduction_large, x, &raw mut y);
    }
    let mut tan_y = NumberPair_f64::new();
    let err = tan_eval_NumberPair_f64_ref(y, &raw mut tan_y);
    // Fast look up version, but needs 256-entry table.
    // cos(k * pi/128) = sin(k * pi/128 + pi/2) = sin((k + 64) * pi/128).
    let msin_k = *(SIN_K_PI_OVER_128.p() as *const NumberPair_f64).offset((k.wrapping_add(128) & 255) as isize);
    let cos_k = *(SIN_K_PI_OVER_128.p() as *const NumberPair_f64).offset((k.wrapping_add(64) & 255) as isize);
    // After range reduction, k = round(x * 128 / pi) and y = x - k * (pi / 128).
    // So k is an integer and -pi / 256 <= y <= pi / 256.
    // Then tan(x) = sin(x) / cos(x)
    //             = sin((k * pi/128 + y) / cos((k * pi/128 + y)
    //             = (cos(y) * sin(k*pi/128) + sin(y) * cos(k*pi/128)) /
    //               / (cos(y) * cos(k*pi/128) - sin(y) * sin(k*pi/128))
    //             = (sin(k*pi/128) + tan(y) * cos(k*pi/128)) /
    //               / (cos(k*pi/128) - tan(y) * sin(k*pi/128))
    let cos_k_tan_y = quick_mult_27(tan_y, cos_k);
    let msin_k_tan_y = quick_mult_27(tan_y, msin_k);
    // num_dd = sin(k*pi/128) + tan(y) * cos(k*pi/128)
    let mut num_dd = exact_add_0_f64(cos_k_tan_y.hi, -msin_k.hi);
    // den_dd = cos(k*pi/128) - tan(y) * sin(k*pi/128)
    let mut den_dd = exact_add_0_f64(msin_k_tan_y.hi, cos_k.hi);
    num_dd.lo += cos_k_tan_y.lo - msin_k.lo;
    den_dd.lo += msin_k_tan_y.lo + cos_k.lo;
    // Accurate double-double division
    let tan_x = div_f64(num_dd, den_dd);
    // Simple error bound: |1 / den_dd| < 2^(1 + floor(-log2(den_dd)))).
    let den_inv: usize = (((FPStorage_2::EXP_BIAS + 1) as usize) << (FPLayout_2::FRACTION_LEN + 1))
        .wrapping_sub(FPBits_f64::new_f64_0(den_dd.hi).base.uintval() & FPStorage_2::EXP_MASK);
    // For tan_x = (num_dd + err) / (den_dd + err), the error is bounded by:
    //   | tan_x - num_dd / den_dd |  <= err * ( 1 + | tan_x * den_dd | ).
    let tan_err: f64 = err
        * multiply_add(
            FPBits_f64::get_val(&FPBits_f64::new_usize_0(den_inv)),
            FPBits_f64::get_val(&FPBits_f64::new_f64_0(tan_x.hi).base.abs()),
            1.0,
        );
    let err_higher: f64 = tan_x.lo + tan_err;
    let err_lower: f64 = tan_x.lo - tan_err;
    let tan_upper: f64 = tan_x.hi + err_higher;
    let tan_lower: f64 = tan_x.hi + err_lower;
    // Ziv's rounding test.
    if expects_bool_condition_bool(tan_upper == tan_lower) {
        return tan_upper;
    }
    let mut u_f128 = rt::room!(DyadicFloat_128);
    DyadicFloat_128::ctor(&raw mut u_f128);
    if expects_bool_condition_bool((x_e as i32) < FPStorage_2::EXP_BIAS + 16) {
        u_f128 = range_reduction_small_f128(x);
    } else {
        u_f128 = LargeRangeReduction::accurate(&raw const range_reduction_large);
    }
    let tan_u = tan_eval(&raw const u_f128);
    let get_sin_k = tan_Lambda { _empty: 0 };
    // cos(k * pi/128) = sin(k * pi/128 + pi/2) = sin((k + 64) * pi/128).
    let sin_k_f128 = tan_Lambda::call(&raw const get_sin_k, k);
    let cos_k_f128 = tan_Lambda::call(&raw const get_sin_k, k.wrapping_add(64));
    let msin_k_f128 = tan_Lambda::call(&raw const get_sin_k, k.wrapping_add(128));
    // num_f128 = sin(k*pi/128) + tan(y) * cos(k*pi/128)
    let num_f128 = quick_add_128(sin_k_f128, quick_mul_128(&raw const cos_k_f128, &raw const tan_u));
    // den_f128 = cos(k*pi/128) - tan(y) * sin(k*pi/128)
    let den_f128 = quick_add_128(cos_k_f128, quick_mul_128(&raw const msin_k_f128, &raw const tan_u));
    // tan(x) = (sin(k*pi/128) + tan(y) * cos(k*pi/128)) /
    //          / (cos(k*pi/128) - tan(y) * sin(k*pi/128))
    // TODO: The initial seed 1.0/den_dd.hi for Newton-Raphson reciprocal can be
    // reused from DoubleDouble fputil::div in the fast pass.
    let result = newton_raphson_div(&raw const num_f128, den_f128, 1.0 / den_dd.hi);
    // TODO: Add assertion if Ziv's accuracy tests fail in debug mode.
    // https://github.com/llvm/llvm-project/issues/96452.
    DyadicFloat_128::to_f64_f64_void(&raw const result)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tan_Lambda {
    pub _empty: u8,
}

impl tan_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, kk: u32) -> DyadicFloat_128 {
        let idx: u32 = if (kk & 64) != 0 { 64u32.wrapping_sub(kk & 63) } else { kk & 63 };
        let mut ans = *(SIN_K_PI_OVER_128_F128.p() as *const DyadicFloat_128).offset(idx as isize);
        if (kk & 128) != 0 {
            ans.sign = Sign::NEG;
        }
        ans
    }
}
