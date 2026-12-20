//===-- Implementation header for atan --------------------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/atan.h

use crate::third_party::llvm_libc::src::src::__support::FPUtil::FEnvImpl::raise_except_if_required;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{
    FPBits_f64, FPLayout_2, FPRepSem_2_FPBits_f64, FPStorage_2,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::{
    div_f64, exact_add_1_f64, exact_mult_f64_27,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::x86_64::nearest_integer::nearest_integer;
use crate::third_party::llvm_libc::src::src::__support::macros::optimization::expects_bool_condition_bool;
use crate::third_party::llvm_libc::src::src::__support::math::atan_utils::{ATAN_I, atan_eval};
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair_f64;
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;

#[inline]
pub unsafe fn atan(x: f64) -> f64 {
    let PI_OVER_2 = NumberPair_f64 { lo: 6.123233995736766e-17, hi: 1.5707963267948966 };
    let MPI_OVER_2 = NumberPair_f64 { lo: -6.123233995736766e-17, hi: -1.5707963267948966 };
    let mut xbits = FPBits_f64::new_f64_0(x);
    let x_sign: bool = xbits.base.is_neg();
    xbits = xbits.base.abs();
    let x_abs: usize = xbits.base.uintval();
    let x_exp: i32 = (x_abs.wrapping_shr(FPLayout_2::FRACTION_LEN as u32) as i32).wrapping_sub(FPStorage_2::EXP_BIAS);
    // |x| < 1.
    if x_exp < 0 {
        if expects_bool_condition_bool(x_exp < -26) {
            if x == 0.0 {
                return x;
            }
            // |x| < 2^-26
            return multiply_add(-5.551115123125783e-17, x, x);
        }
        let x_d = FPBits_f64::get_val(&raw const xbits);
        // k = 2^-6 * round(2^6 * |x|)
        let mut k = nearest_integer(64.0 * x_d);
        let idx: u32 = rt::f64_to_u32(k);
        k *= 0.015625;
        // numerator = |x| - k
        let mut num = NumberPair_f64::new();
        let mut den = NumberPair_f64::new();
        num.lo = 0.0;
        num.hi = x_d - k;
        // denominator = 1 - k * |x|
        den.hi = multiply_add(x_d, k, 1.0);
        let prod = exact_mult_f64_27(x_d, k);
        // Using Dekker's 2SUM algorithm to compute the lower part.
        den.lo = 1.0 - den.hi + prod.hi + prod.lo;
        // x_r = (|x| - k) / (1 + k * |x|)
        let x_r = div_f64(num, den);
        // Approximating atan(x_r) using Taylor polynomial.
        let p = atan_eval(x_r);
        let c0 = exact_add_1_f64((*(ATAN_I.p() as *const NumberPair_f64).offset(idx as isize)).hi, p.hi);
        let c1: f64 = c0.lo + ((*(ATAN_I.p() as *const NumberPair_f64).offset(idx as isize)).lo + p.lo);
        let r: f64 = *(atan_IS_NEG.p() as *const f64).offset(x_sign as isize) * (c0.hi + c1);
        return r;
    }
    // |x| >= 2^53 or x is NaN.
    if expects_bool_condition_bool(x_exp >= 53) {
        // x is nan
        if xbits.base.base.is_nan() {
            if xbits.base.base.is_signaling_nan() {
                raise_except_if_required(1);
                return FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::quiet_nan(Sign::POS, 0));
            }
            return x;
        }
        // |x| >= 2^53
        // atan(x) ~ sign(x) * pi/2.
        if x_exp >= 53 {
            return multiply_add(
                *(atan_IS_NEG.p() as *const f64).offset(x_sign as isize),
                PI_OVER_2.hi,
                *(atan_IS_NEG.p() as *const f64).offset(x_sign as isize) * PI_OVER_2.lo,
            );
        }
    }
    let x_d = FPBits_f64::get_val(&raw const xbits);
    let y: f64 = 1.0 / x_d;
    // k = 2^-6 * round(2^6 / |x|)
    let mut k = nearest_integer(64.0 * y);
    let idx: u32 = rt::f64_to_u32(k);
    k *= 0.015625;
    // denominator = |x| + k
    let mut den = exact_add_1_f64(x_d, k);
    // numerator = 1 - k * |x|
    let mut num = NumberPair_f64::new();
    num.hi = multiply_add(-x_d, k, 1.0);
    let prod = exact_mult_f64_27(x_d, k);
    // Using Dekker's 2SUM algorithm to compute the lower part.
    num.lo = 1.0 - num.hi - prod.hi - prod.lo;
    // x_r = (1/|x| - k) / (1 - k/|x|)
    //     = (1 - k * |x|) / (|x| - k)
    let x_r = div_f64(num, den);
    // Approximating atan(x_r) using Taylor polynomial.
    let p = atan_eval(x_r);
    let c0 = exact_add_1_f64(MPI_OVER_2.hi, (*(ATAN_I.p() as *const NumberPair_f64).offset(idx as isize)).hi);
    let c1 = exact_add_1_f64(c0.hi, p.hi);
    let c2: f64 =
        c1.lo + (c0.lo + p.lo) + ((*(ATAN_I.p() as *const NumberPair_f64).offset(idx as isize)).lo + MPI_OVER_2.lo);
    let r: f64 = *(atan_IS_NEG.p() as *const f64).offset(!x_sign as isize) * (c1.hi + c2);
    r
}

pub static atan_IS_NEG: rt::Const<[f64; 2]> = rt::Const::new([1.0, -1.0]);
