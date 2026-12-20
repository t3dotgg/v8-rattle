//===-- Implementation header for atan --------------------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/atan.h

use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{
    FPBits, FPLayoutIEEE754Binary64, FPRepSemIEEE754Binary64, FPStorage, FPType,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::{div, exact_add_fast2_sum, exact_mult};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::x86_64::nearest_integer::nearest_integer;
use crate::third_party::llvm_libc::src::src::__support::math::atan_utils::{ATAN_I, atan_eval};
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair;
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;

// To compute atan(x), we divided it into the following cases:
// * |x| < 2^-26:
//      Since |x| > atan(|x|) > |x| - |x|^3/3, and |x|^3/3 < ulp(x)/2, we simply
//      return atan(x) = x - sign(x) * epsilon.
// * 2^-26 <= |x| < 1:
//      We perform range reduction mod 2^-6 = 1/64 as follow:
//      Let k = 2^(-6) * round(|x| * 2^6), then
//        atan(x) = sign(x) * atan(|x|)
//                = sign(x) * (atan(k) + atan((|x| - k) / (1 + |x|*k)).
//      We store atan(k) in a look up table, and perform intermediate steps in
//      double-double.
// * 1 < |x| < 2^53:
//      First we perform the transformation y = 1/|x|:
//        atan(x) = sign(x) * (pi/2 - atan(1/|x|))
//                = sign(x) * (pi/2 - atan(y)).
//      Then we compute atan(y) using range reduction mod 2^-6 = 1/64 as the
//      previous case:
//      Let k = 2^(-6) * round(y * 2^6), then
//        atan(y) = atan(k) + atan((y - k) / (1 + y*k))
//                = atan(k) + atan((1/|x| - k) / (1 + k/|x|)
//                = atan(k) + atan((1 - k*|x|) / (|x| + k)).
// * |x| >= 2^53:
//      Using the reciprocal transformation:
//        atan(x) = sign(x) * (pi/2 - atan(1/|x|)).
//      We have that:
//        atan(1/|x|) <= 1/|x| <= 2^-53,
//      which is smaller than ulp(pi/2) / 2.
//      So we can return:
//        atan(x) = sign(x) * (pi/2 - epsilon)

#[inline]
pub unsafe fn atan(x: f64) -> f64 {
    let pi_over_2 = NumberPair { lo: 6.123233995736766e-17, hi: 1.5707963267948966 };
    let mpi_over_2 = NumberPair { lo: -6.123233995736766e-17, hi: -1.5707963267948966 };
    let mut xbits = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(x);
    let x_sign = xbits.base.is_neg();
    xbits = xbits.base.abs();
    let x_abs = xbits.base.uintval();
    let x_exp = (x_abs.wrapping_shr(FPLayoutIEEE754Binary64::FRACTION_LEN as u32) as i32)
        .wrapping_sub(FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS);
    // |x| < 1.
    if x_exp < 0 {
        if x_exp < -26 {
            if x == 0.0 {
                return x;
            }
            // |x| < 2^-26
            return multiply_add(-5.551115123125783e-17, x, x);
        }
        let x_d = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&raw const xbits);
        // k = 2^-6 * round(2^6 * |x|)
        let mut k = nearest_integer(64.0 * x_d);
        let idx: u32 = rt::f64_to_u32(k);
        k *= 0.015625;
        // numerator = |x| - k
        let mut num = NumberPair::new();
        let mut den = NumberPair::new();
        num.lo = 0.0;
        num.hi = x_d - k;
        // denominator = 1 - k * |x|
        den.hi = multiply_add(x_d, k, 1.0);
        let prod = exact_mult(x_d, k);
        // Using Dekker's 2SUM algorithm to compute the lower part.
        den.lo = 1.0 - den.hi + prod.hi + prod.lo;
        // x_r = (|x| - k) / (1 + k * |x|)
        let x_r = div(num, den);
        // Approximating atan(x_r) using Taylor polynomial.
        let p = atan_eval(x_r);
        let c0 = exact_add_fast2_sum((*(ATAN_I.p() as *const NumberPair).offset(idx as isize)).hi, p.hi);
        let c1 = c0.lo + ((*(ATAN_I.p() as *const NumberPair).offset(idx as isize)).lo + p.lo);
        let r = *(IS_NEG.p() as *const f64).offset(x_sign as isize) * (c0.hi + c1);
        return r;
    }
    // |x| >= 2^53 or x is NaN.
    if x_exp >= 53 {
        // x is nan
        if xbits.base.base.is_nan() {
            if xbits.base.base.is_signaling_nan() {
                return FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
                    &FPRepSemIEEE754Binary64::quiet_nan(Sign::POS, 0),
                );
            }
            return x;
        }
        // |x| >= 2^53
        // atan(x) ~ sign(x) * pi/2.
        if x_exp >= 53 {
            return multiply_add(
                *(IS_NEG.p() as *const f64).offset(x_sign as isize),
                pi_over_2.hi,
                *(IS_NEG.p() as *const f64).offset(x_sign as isize) * pi_over_2.lo,
            );
        }
    }
    let x_d = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&raw const xbits);
    let y: f64 = 1.0 / x_d;
    // k = 2^-6 * round(2^6 / |x|)
    let mut k = nearest_integer(64.0 * y);
    let idx: u32 = rt::f64_to_u32(k);
    k *= 0.015625;
    // denominator = |x| + k
    let mut den = exact_add_fast2_sum(x_d, k);
    // numerator = 1 - k * |x|
    let mut num = NumberPair::new();
    let prod = exact_mult(x_d, k);
    num.hi = 1.0 - prod.hi;
    // Using Dekker's 2SUM algorithm to compute the lower part.
    num.lo = 1.0 - num.hi - prod.hi - prod.lo;
    // x_r = (1/|x| - k) / (1 - k/|x|)
    //     = (1 - k * |x|) / (|x| - k)
    let x_r = div(num, den);
    // Approximating atan(x_r) using Taylor polynomial.
    let p = atan_eval(x_r);
    let c0 = exact_add_fast2_sum(mpi_over_2.hi, (*(ATAN_I.p() as *const NumberPair).offset(idx as isize)).hi);
    let c1 = exact_add_fast2_sum(c0.hi, p.hi);
    let c2 = c1.lo + (c0.lo + p.lo) + ((*(ATAN_I.p() as *const NumberPair).offset(idx as isize)).lo + mpi_over_2.lo);
    let r = *(IS_NEG.p() as *const f64).offset(!x_sign as isize) * (c1.hi + c2);
    r
}

pub static IS_NEG: rt::Const<[f64; 2]> = rt::Const::new([1.0, -1.0]);
