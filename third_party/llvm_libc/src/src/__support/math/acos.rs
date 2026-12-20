//===-- Implementation header for acos --------------------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/acos.h

use crate::third_party::llvm_libc::src::src::__support::FPUtil::FEnvImpl::{
    raise_except_if_required, set_errno_if_required,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{FPBits_f64, FPRepSem_2_FPBits_f64, FPStorage_2};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::{
    exact_add_1_f64, exact_mult_f64_27, quick_mult_27,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float::{
    DyadicFloat_128, quick_add_128, quick_mul_128,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::sqrt::sqrt_f64_f64;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::x86_64::nearest_integer::nearest_integer;
use crate::third_party::llvm_libc::src::src::__support::macros::optimization::expects_bool_condition_bool;
use crate::third_party::llvm_libc::src::src::__support::math::asin_utils::{
    PI, PI_F128, PI_OVER_TWO, PI_OVER_TWO_F128, asin_eval, asin_eval_NumberPair_f64_ref,
};
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair_f64;
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;

#[inline]
pub unsafe fn acos(x: f64) -> f64 {
    let xbits = FPBits_f64::new_f64_0(x);
    let x_exp = xbits.base.get_biased_exponent() as i32;
    // |x| < 0.5.
    if x_exp < FPStorage_2::EXP_BIAS - 1 {
        // |x| < 2^-55.
        if expects_bool_condition_bool(x_exp < FPStorage_2::EXP_BIAS - 55) {
            // Force the evaluation and prevent constant propagation so that it
            // is rounded correctly for FE_UPWARD rounding mode.
            return FPBits_f64::get_val(&xbits.base.abs()) + 6.842277657836021e-49 + PI_OVER_TWO.hi;
        }
        let mut idx: u32 = 0;
        let x_sq = exact_mult_f64_27(x, x);
        let mut err: f64 = FPBits_f64::get_val(&xbits.base.abs()) * 4.440892098500626e-16;
        // Polynomial approximation:
        //   p ~ asin(x)/x
        let p = asin_eval_NumberPair_f64_ref(&raw const x_sq, &raw mut idx, &raw mut err);
        // asin(x) ~ x * p
        let r0 = exact_mult_f64_27(x, p.hi);
        // acos(x) = pi/2 - asin(x)
        //         ~ pi/2 - x * p
        //         = pi/2 - x * (p.hi + p.lo)
        let mut r_hi = multiply_add(-x, p.hi, PI_OVER_TWO.hi);
        // Use Dekker's 2SUM algorithm to compute the lower part.
        let mut r_lo: f64 = PI_OVER_TWO.hi - r_hi - r0.hi - r0.lo;
        r_lo = multiply_add(-x, p.lo, r_lo + PI_OVER_TWO.lo);
        let r_upper: f64 = r_hi + (r_lo + err);
        let r_lower: f64 = r_hi + (r_lo - err);
        if expects_bool_condition_bool(r_upper == r_lower) {
            return r_upper;
        }
        // Recalculate mod 1/64.
        idx = rt::f64_to_u32(nearest_integer(x_sq.hi * 64.0));
        // Get x^2 - idx/64 exactly.  When FMA is available, double-double
        // multiplication will be correct for all rounding modes.  Otherwise we use
        // DFloat128 directly.
        let mut x_f128 = rt::room!(DyadicFloat_128);
        DyadicFloat_128::ctor_f64_0(&raw mut x_f128, x);
        // u = x^2 - idx/64
        let mut u_hi = rt::room!(DyadicFloat_128);
        DyadicFloat_128::ctor_f64_0(&raw mut u_hi, multiply_add(idx as f64, -0.015625, x_sq.hi));
        let u = quick_add_128(u_hi, {
            let mut v_1 = rt::room!(DyadicFloat_128);
            DyadicFloat_128::ctor_f64_0(&raw mut v_1, x_sq.lo);
            v_1
        });
        let p_f128 = asin_eval(&raw const u, idx);
        // Flip the sign of x_f128 to perform subtraction.
        x_f128.sign = x_f128.sign.negate();
        let r = quick_add_128(*PI_OVER_TWO_F128.p(), quick_mul_128(&raw const x_f128, &raw const p_f128));
        return DyadicFloat_128::to_f64_f64_void(&raw const r);
    }
    let x_abs = FPBits_f64::get_val(&xbits.base.abs());
    // Maintaining the sign:
    let x_sign = *(acos_SIGN.p() as *const f64).offset(xbits.base.is_neg() as isize);
    // |x| >= 1
    if expects_bool_condition_bool(x_exp >= FPStorage_2::EXP_BIAS) {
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
        if !xbits.base.base.is_nan() {
            set_errno_if_required(33);
        }
        raise_except_if_required(1);
        return FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::quiet_nan(Sign::POS, 0));
    }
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
    let v_hi = sqrt_f64_f64(u);
    let h = multiply_add(v_hi, -v_hi, u);
    // Scale v_lo and v_hi by 2 from the formula:
    //   vh = v_hi * 2
    //   vl = 2*v_lo = h / v_hi.
    let vh: f64 = v_hi * 2.0;
    let vl: f64 = h / v_hi;
    // Polynomial approximation:
    //   p ~ asin(sqrt(u))/sqrt(u)
    let mut idx: u32 = 0;
    let mut err: f64 = vh * 4.440892098500626e-16;
    let p = asin_eval_NumberPair_f64_ref(&NumberPair_f64 { lo: 0.0, hi: u }, &raw mut idx, &raw mut err);
    // Perform computations in double-double arithmetic:
    //   asin(x) = pi/2 - (v_hi + v_lo) * (ASIN_COEFFS[idx][0] + p)
    let r0 = quick_mult_27(NumberPair_f64 { lo: vl, hi: vh }, p);
    let mut r_hi: f64 = 0.0;
    let mut r_lo: f64 = 0.0;
    if xbits.base.is_pos() {
        r_hi = r0.hi;
        r_lo = r0.lo;
    } else {
        let r = exact_add_1_f64(PI.hi, -r0.hi);
        r_hi = r.hi;
        r_lo = PI.lo - r0.lo + r.lo;
    }
    let r_upper: f64 = r_hi + (r_lo + err);
    let r_lower: f64 = r_hi + (r_lo - err);
    if expects_bool_condition_bool(r_upper == r_lower) {
        return r_upper;
    }
    // Ziv's accuracy test failed, we redo the computations in DFloat128.
    // Recalculate mod 1/64.
    idx = rt::f64_to_u32(nearest_integer(u * 64.0));
    let vl_lo: f64 = multiply_add(-v_hi, vl, h) / v_hi;
    // vll = 2*v_ll = -vl * (h / (4u)).
    let t: f64 = h * -0.25 / u;
    let vll = multiply_add(vl, t, vl_lo);
    // m_v = -(v_hi + v_lo + v_ll).
    let mut m_v = quick_add_128(
        {
            let mut v_2 = rt::room!(DyadicFloat_128);
            DyadicFloat_128::ctor_f64_0(&raw mut v_2, vh);
            v_2
        },
        quick_add_128(
            {
                let mut v_3 = rt::room!(DyadicFloat_128);
                DyadicFloat_128::ctor_f64_0(&raw mut v_3, vl);
                v_3
            },
            {
                let mut v_4 = rt::room!(DyadicFloat_128);
                DyadicFloat_128::ctor_f64_0(&raw mut v_4, vll);
                v_4
            },
        ),
    );
    m_v.sign = xbits.base.base.base.sign();
    // Perform computations in DFloat128:
    //   acos(x) = (v_hi + v_lo + vll) * P(u)         , when 0.5 <= x < 1,
    //           = pi - (v_hi + v_lo + vll) * P(u)    , when -1 < x <= -0.5.
    let mut y_f128 = rt::room!(DyadicFloat_128);
    DyadicFloat_128::ctor_f64_0(&raw mut y_f128, multiply_add(idx as f64, -0.015625, u));
    let p_f128 = asin_eval(&raw const y_f128, idx);
    let mut r_f128 = quick_mul_128(&raw const m_v, &raw const p_f128);
    if xbits.base.is_neg() {
        r_f128 = quick_add_128(*PI_F128.p(), r_f128);
    }
    DyadicFloat_128::to_f64_f64_void(&raw const r_f128)
}

// Maintaining the sign:
pub static acos_SIGN: rt::Const<[f64; 2]> = rt::Const::new([1.0, -1.0]);
