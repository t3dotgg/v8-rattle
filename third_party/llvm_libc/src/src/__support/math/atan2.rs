//===-- Implementation header for atan2 -------------------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/atan2.h

use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{
    FPBits, FPLayoutIEEE754Binary64, FPRepSemIEEE754Binary64, FPType,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::{add, div, exact_add_fast2_sum, exact_mult};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::x86_64::nearest_integer::nearest_integer;
use crate::third_party::llvm_libc::src::src::__support::math::atan_utils::{ATAN_I, atan_eval};
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair;
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;

// There are several range reduction steps we can take for atan2(y, x) as
// follow:

// * Range reduction 1: signness
// atan2(y, x) will return a number between -PI and PI representing the angle
// forming by the 0x axis and the vector (x, y) on the 0xy-plane.
// In particular, we have that:
//   atan2(y, x) = atan( y/x )         if x >= 0 and y >= 0 (I-quadrant)
//               = pi + atan( y/x )    if x < 0 and y >= 0  (II-quadrant)
//               = -pi + atan( y/x )   if x < 0 and y < 0   (III-quadrant)
//               = atan( y/x )         if x >= 0 and y < 0  (IV-quadrant)
// Since atan function is odd, we can use the formula:
//   atan(-u) = -atan(u)
// to adjust the above conditions a bit further:
//   atan2(y, x) = atan( |y|/|x| )         if x >= 0 and y >= 0 (I-quadrant)
//               = pi - atan( |y|/|x| )    if x < 0 and y >= 0  (II-quadrant)
//               = -pi + atan( |y|/|x| )   if x < 0 and y < 0   (III-quadrant)
//               = -atan( |y|/|x| )        if x >= 0 and y < 0  (IV-quadrant)
// Which can be simplified to:
//   atan2(y, x) = sign(y) * atan( |y|/|x| )             if x >= 0
//               = sign(y) * (pi - atan( |y|/|x| ))      if x < 0

// * Range reduction 2: reciprocal
// Now that the argument inside atan is positive, we can use the formula:
//   atan(1/x) = pi/2 - atan(x)
// to make the argument inside atan <= 1 as follow:
//   atan2(y, x) = sign(y) * atan( |y|/|x|)            if 0 <= |y| <= x
//               = sign(y) * (pi/2 - atan( |x|/|y| )   if 0 <= x < |y|
//               = sign(y) * (pi - atan( |y|/|x| ))    if 0 <= |y| <= -x
//               = sign(y) * (pi/2 + atan( |x|/|y| ))  if 0 <= -x < |y|

// * Range reduction 3: look up table.
// After the previous two range reduction steps, we reduce the problem to
// compute atan(u) with 0 <= u <= 1, or to be precise:
//   atan( n / d ) where n = min(|x|, |y|) and d = max(|x|, |y|).
// An accurate polynomial approximation for the whole [0, 1] input range will
// require a very large degree.  To make it more efficient, we reduce the input
// range further by finding an integer idx such that:
//   | n/d - idx/64 | <= 1/128.
// In particular,
//   idx := round(2^6 * n/d)
// Then for the fast pass, we find a polynomial approximation for:
//   atan( n/d ) ~ atan( idx/64 ) + (n/d - idx/64) * Q(n/d - idx/64)
// For the accurate pass, we use the addition formula:
//   atan( n/d ) - atan( idx/64 ) = atan( (n/d - idx/64)/(1 + (n*idx)/(64*d)) )
//                                = atan( (n - d*(idx/64))/(d + n*(idx/64)) )
// And for the fast pass, we use degree-9 Taylor polynomial to compute the RHS:
//   atan(u) ~ P(u) = u - u^3/3 + u^5/5 - u^7/7 + u^9/9
// with absolute errors bounded by:
//   |atan(u) - P(u)| < |u|^11 / 11 < 2^-80
// and relative errors bounded by:
//   |(atan(u) - P(u)) / P(u)| < u^10 / 11 < 2^-73.

#[inline]
pub unsafe fn atan2(y: f64, x: f64) -> f64 {
    // Adjustment for constant term:
    //   CONST_ADJ[x_sign][y_sign][recip]
    let mut x_bits = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(x);
    let mut y_bits = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(y);
    let x_sign = x_bits.base.base.base.sign().is_neg();
    let y_sign = y_bits.base.base.base.sign().is_neg();
    x_bits = x_bits.base.abs();
    y_bits = y_bits.base.abs();
    let x_abs = x_bits.base.uintval();
    let y_abs = y_bits.base.uintval();
    let recip = x_abs < y_abs;
    let mut min_abs: usize = if recip { x_abs } else { y_abs };
    let mut max_abs: usize = if !recip { x_abs } else { y_abs };
    let mut min_exp = min_abs.wrapping_shr(FPLayoutIEEE754Binary64::FRACTION_LEN as u32) as u32;
    let mut max_exp = max_abs.wrapping_shr(FPLayoutIEEE754Binary64::FRACTION_LEN as u32) as u32;
    let mut num = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&FPBits::<
        f64,
        { FPType::IEEE754_Binary64 as i32 },
        usize,
    >::from_usize(min_abs));
    let mut den = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&FPBits::<
        f64,
        { FPType::IEEE754_Binary64 as i32 },
        usize,
    >::from_usize(max_abs));
    // Check for exceptional cases, whether inputs are 0, inf, nan, or close to
    // overflow, or close to underflow.
    if max_exp > 0x7ff - 128 || min_exp < 128 {
        if x_bits.base.base.is_nan() || y_bits.base.base.is_nan() {
            if x_bits.base.base.is_signaling_nan() || y_bits.base.base.is_signaling_nan() {}
            return FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
                &FPRepSemIEEE754Binary64::quiet_nan(Sign::POS, 0),
            );
        }
        let x_except = if x == 0.0 {
            0i32
        } else if FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::from_usize(x_abs).base.base.is_inf() {
            2i32
        } else {
            1i32
        } as u32;
        let y_except = if y == 0.0 {
            0i32
        } else if FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::from_usize(y_abs).base.base.is_inf() {
            2i32
        } else {
            1i32
        } as u32;
        // Exceptional cases:
        //   EXCEPT[y_except][x_except][x_is_neg]
        // with x_except & y_except:
        //   0: zero
        //   1: finite, non-zero
        //   2: infinity
        if x_except != 1 || y_except != 1 {
            let mut r = *((&raw const (*(&raw const (*ATAN2_EXCEPTS.p())[0]).offset(y_except as isize))[0])
                .offset(x_except as isize) as *const NumberPair)
                .offset(x_sign as isize);
            return multiply_add(
                *(IS_NEG.p() as *const f64).offset(y_sign as isize),
                r.hi,
                *(IS_NEG.p() as *const f64).offset(y_sign as isize) * r.lo,
            );
        }
        let scale_up = min_exp < 128;
        let scale_down = max_exp > 0x7ff - 128;
        // At least one input is denormal, multiply both numerator and denominator
        // by some large enough power of 2 to normalize denormal inputs.
        if scale_up {
            num *= 1.8446744073709552e19;
            if !scale_down {
                den *= 1.8446744073709552e19;
            }
        } else if scale_down {
            den *= 5.421010862427522e-20;
            if !scale_up {
                num *= 5.421010862427522e-20;
            }
        }
        min_abs = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(num).base.uintval();
        max_abs = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(den).base.uintval();
        min_exp = min_abs.wrapping_shr(FPLayoutIEEE754Binary64::FRACTION_LEN as u32) as u32;
        max_exp = max_abs.wrapping_shr(FPLayoutIEEE754Binary64::FRACTION_LEN as u32) as u32;
    }
    let final_sign = *(IS_NEG.p() as *const f64).offset(((x_sign != y_sign) != recip) as isize);
    let const_term = *((&raw const (*(&raw const (*CONST_ADJ.p())[0]).offset(x_sign as isize))[0])
        .offset(y_sign as isize) as *const NumberPair)
        .offset(recip as isize);
    let exp_diff = max_exp.wrapping_sub(min_exp);
    // We have the following bound for normalized n and d:
    //   2^(-exp_diff - 1) < n/d < 2^(-exp_diff + 1).
    if exp_diff > 54 {
        return multiply_add(final_sign, const_term.hi, final_sign * (const_term.lo + num / den));
    }
    let mut k = nearest_integer(64.0 * num / den);
    let idx: u32 = rt::f64_to_u32(k);
    // k = idx / 64
    k *= 0.015625;
    // Range reduction:
    // atan(n/d) - atan(k/64) = atan((n/d - k/64) / (1 + (n/d) * (k/64)))
    //                        = atan((n - d * k/64)) / (d + n * k/64))
    let num_k = exact_mult(num, k);
    let den_k = exact_mult(den, k);
    // num_dd = n - d * k
    let num_dd = exact_add_fast2_sum(num - den_k.hi, -den_k.lo);
    // den_dd = d + n * k
    let mut den_dd = exact_add_fast2_sum(den, num_k.hi);
    den_dd.lo += num_k.lo;
    // q = (n - d * k) / (d + n * k)
    let q = div(num_dd, den_dd);
    // p ~ atan(q)
    let p = atan_eval(q);
    let mut r = add(const_term, add(*(ATAN_I.p() as *const NumberPair).offset(idx as isize), p));
    r.hi *= final_sign;
    r.lo *= final_sign;
    r.hi + r.lo
}

pub static IS_NEG: rt::Const<[f64; 2]> = rt::Const::new([1.0, -1.0]);

/// Adjustment for constant term:
///   CONST_ADJ[x_sign][y_sign][recip]
pub static CONST_ADJ: rt::Const<[[[NumberPair; 2]; 2]; 2]> = rt::Const::new([
    [
        [NumberPair { lo: 0.0, hi: 0.0 }, NumberPair { lo: -6.123233995736766e-17, hi: -1.5707963267948966 }],
        [NumberPair { lo: -0.0, hi: -0.0 }, NumberPair { lo: -6.123233995736766e-17, hi: -1.5707963267948966 }],
    ],
    [
        [
            NumberPair { lo: -1.2246467991473532e-16, hi: -3.141592653589793 },
            NumberPair { lo: 6.123233995736766e-17, hi: 1.5707963267948966 },
        ],
        [
            NumberPair { lo: -1.2246467991473532e-16, hi: -3.141592653589793 },
            NumberPair { lo: 6.123233995736766e-17, hi: 1.5707963267948966 },
        ],
    ],
]);

/// Exceptional cases:
///   EXCEPT[y_except][x_except][x_is_neg]
/// with x_except & y_except:
///   0: zero
///   1: finite, non-zero
///   2: infinity
pub static ATAN2_EXCEPTS: rt::Const<[[[NumberPair; 2]; 3]; 3]> = rt::Const::new([
    [
        [NumberPair { lo: 0.0, hi: 0.0 }, NumberPair { lo: 1.2246467991473532e-16, hi: 3.141592653589793 }],
        [NumberPair { lo: 0.0, hi: 0.0 }, NumberPair { lo: 1.2246467991473532e-16, hi: 3.141592653589793 }],
        [NumberPair { lo: 0.0, hi: 0.0 }, NumberPair { lo: 1.2246467991473532e-16, hi: 3.141592653589793 }],
    ],
    [
        [
            NumberPair { lo: 6.123233995736766e-17, hi: 1.5707963267948966 },
            NumberPair { lo: 6.123233995736766e-17, hi: 1.5707963267948966 },
        ],
        [NumberPair { lo: 0.0, hi: 0.0 }, NumberPair { lo: 0.0, hi: 0.0 }],
        [NumberPair { lo: 0.0, hi: 0.0 }, NumberPair { lo: 1.2246467991473532e-16, hi: 3.141592653589793 }],
    ],
    [
        [
            NumberPair { lo: 6.123233995736766e-17, hi: 1.5707963267948966 },
            NumberPair { lo: 6.123233995736766e-17, hi: 1.5707963267948966 },
        ],
        [
            NumberPair { lo: 6.123233995736766e-17, hi: 1.5707963267948966 },
            NumberPair { lo: 6.123233995736766e-17, hi: 1.5707963267948966 },
        ],
        [
            NumberPair { lo: 3.061616997868383e-17, hi: 0.7853981633974483 },
            NumberPair { lo: 9.184850993605148e-17, hi: 2.356194490192345 },
        ],
    ],
]);
