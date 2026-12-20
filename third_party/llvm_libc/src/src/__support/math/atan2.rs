//===-- Implementation header for atan2 -------------------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/atan2.h

use crate::third_party::llvm_libc::src::src::__support::FPUtil::FEnvImpl::raise_except_if_required;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{FPBits_f64, FPLayout_2, FPRepSem_2_FPBits_f64};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::{
    add_1_f64, div_f64, exact_add_1_f64, exact_mult_f64_27,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::x86_64::nearest_integer::nearest_integer;
use crate::third_party::llvm_libc::src::src::__support::macros::optimization::expects_bool_condition_bool;
use crate::third_party::llvm_libc::src::src::__support::math::atan_utils::{ATAN_I, atan_eval};
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair_f64;
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;

#[inline]
pub unsafe fn atan2(y: f64, x: f64) -> f64 {
    // Adjustment for constant term:
    //   CONST_ADJ[x_sign][y_sign][recip]
    let mut x_bits = FPBits_f64::new_f64_0(x);
    let mut y_bits = FPBits_f64::new_f64_0(y);
    let x_sign: bool = x_bits.base.base.base.sign().is_neg();
    let y_sign: bool = y_bits.base.base.base.sign().is_neg();
    x_bits = x_bits.base.abs();
    y_bits = y_bits.base.abs();
    let x_abs: usize = x_bits.base.uintval();
    let y_abs: usize = y_bits.base.uintval();
    let recip: bool = x_abs < y_abs;
    let mut min_abs: usize = if recip { x_abs } else { y_abs };
    let mut max_abs: usize = if !recip { x_abs } else { y_abs };
    let mut min_exp = min_abs.wrapping_shr(FPLayout_2::FRACTION_LEN as u32) as u32;
    let mut max_exp = max_abs.wrapping_shr(FPLayout_2::FRACTION_LEN as u32) as u32;
    let mut num = FPBits_f64::get_val(&FPBits_f64::new_usize_0(min_abs));
    let mut den = FPBits_f64::get_val(&FPBits_f64::new_usize_0(max_abs));
    // Check for exceptional cases, whether inputs are 0, inf, nan, or close to
    // overflow, or close to underflow.
    if expects_bool_condition_bool(max_exp > 0x7ff - 128 || min_exp < 128) {
        if x_bits.base.base.is_nan() || y_bits.base.base.is_nan() {
            if x_bits.base.base.is_signaling_nan() || y_bits.base.base.is_signaling_nan() {
                raise_except_if_required(1);
            }
            return FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::quiet_nan(Sign::POS, 0));
        }
        let x_except = if x == 0.0 {
            0i32
        } else if FPBits_f64::new_usize_0(x_abs).base.base.is_inf() {
            2i32
        } else {
            1i32
        } as u32;
        let y_except = if y == 0.0 {
            0i32
        } else if FPBits_f64::new_usize_0(y_abs).base.base.is_inf() {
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
            let mut r = *(((atan2_EXCEPTS.p() as *const [[NumberPair_f64; 2]; 3]).offset(y_except as isize)
                as *const [NumberPair_f64; 2])
                .offset(x_except as isize) as *const NumberPair_f64)
                .offset(x_sign as isize);
            return multiply_add(
                *(atan2_IS_NEG.p() as *const f64).offset(y_sign as isize),
                r.hi,
                *(atan2_IS_NEG.p() as *const f64).offset(y_sign as isize) * r.lo,
            );
        }
        let scale_up: bool = min_exp < 128;
        let scale_down: bool = max_exp > 0x7ff - 128;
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
        min_abs = FPBits_f64::new_f64_0(num).base.uintval();
        max_abs = FPBits_f64::new_f64_0(den).base.uintval();
        min_exp = min_abs.wrapping_shr(FPLayout_2::FRACTION_LEN as u32) as u32;
        max_exp = max_abs.wrapping_shr(FPLayout_2::FRACTION_LEN as u32) as u32;
    }
    let final_sign = *(atan2_IS_NEG.p() as *const f64).offset(((x_sign != y_sign) != recip) as isize);
    let const_term = *(((atan2_CONST_ADJ.p() as *const [[NumberPair_f64; 2]; 2]).offset(x_sign as isize)
        as *const [NumberPair_f64; 2])
        .offset(y_sign as isize) as *const NumberPair_f64)
        .offset(recip as isize);
    let exp_diff: u32 = max_exp.wrapping_sub(min_exp);
    // We have the following bound for normalized n and d:
    //   2^(-exp_diff - 1) < n/d < 2^(-exp_diff + 1).
    if expects_bool_condition_bool(exp_diff > 54) {
        return multiply_add(final_sign, const_term.hi, final_sign * (const_term.lo + num / den));
    }
    let mut k = nearest_integer(64.0 * num / den);
    let idx: u32 = rt::f64_to_u32(k);
    // k = idx / 64
    k *= 0.015625;
    // Range reduction:
    // atan(n/d) - atan(k/64) = atan((n/d - k/64) / (1 + (n/d) * (k/64)))
    //                        = atan((n - d * k/64)) / (d + n * k/64))
    let num_k = exact_mult_f64_27(num, k);
    let den_k = exact_mult_f64_27(den, k);
    // num_dd = n - d * k
    let num_dd = exact_add_1_f64(num - den_k.hi, -den_k.lo);
    // den_dd = d + n * k
    let mut den_dd = exact_add_1_f64(den, num_k.hi);
    den_dd.lo += num_k.lo;
    // q = (n - d * k) / (d + n * k)
    let q = div_f64(num_dd, den_dd);
    // p ~ atan(q)
    let p = atan_eval(q);
    let mut r = add_1_f64(const_term, add_1_f64(*(ATAN_I.p() as *const NumberPair_f64).offset(idx as isize), p));
    r.hi *= final_sign;
    r.lo *= final_sign;
    r.hi + r.lo
}

pub static atan2_IS_NEG: rt::Const<[f64; 2]> = rt::Const::new([1.0, -1.0]);

// Adjustment for constant term:
//   CONST_ADJ[x_sign][y_sign][recip]
pub static atan2_CONST_ADJ: rt::Const<[[[NumberPair_f64; 2]; 2]; 2]> = rt::Const::new([
    [
        [NumberPair_f64 { lo: 0.0, hi: 0.0 }, NumberPair_f64 { lo: -6.123233995736766e-17, hi: -1.5707963267948966 }],
        [NumberPair_f64 { lo: -0.0, hi: -0.0 }, NumberPair_f64 { lo: -6.123233995736766e-17, hi: -1.5707963267948966 }],
    ],
    [
        [
            NumberPair_f64 { lo: -1.2246467991473532e-16, hi: -3.141592653589793 },
            NumberPair_f64 { lo: 6.123233995736766e-17, hi: 1.5707963267948966 },
        ],
        [
            NumberPair_f64 { lo: -1.2246467991473532e-16, hi: -3.141592653589793 },
            NumberPair_f64 { lo: 6.123233995736766e-17, hi: 1.5707963267948966 },
        ],
    ],
]);

// Exceptional cases:
//   EXCEPT[y_except][x_except][x_is_neg]
// with x_except & y_except:
//   0: zero
//   1: finite, non-zero
//   2: infinity
pub static atan2_EXCEPTS: rt::Const<[[[NumberPair_f64; 2]; 3]; 3]> = rt::Const::new([
    [
        [NumberPair_f64 { lo: 0.0, hi: 0.0 }, NumberPair_f64 { lo: 1.2246467991473532e-16, hi: 3.141592653589793 }],
        [NumberPair_f64 { lo: 0.0, hi: 0.0 }, NumberPair_f64 { lo: 1.2246467991473532e-16, hi: 3.141592653589793 }],
        [NumberPair_f64 { lo: 0.0, hi: 0.0 }, NumberPair_f64 { lo: 1.2246467991473532e-16, hi: 3.141592653589793 }],
    ],
    [
        [
            NumberPair_f64 { lo: 6.123233995736766e-17, hi: 1.5707963267948966 },
            NumberPair_f64 { lo: 6.123233995736766e-17, hi: 1.5707963267948966 },
        ],
        [NumberPair_f64 { lo: 0.0, hi: 0.0 }, NumberPair_f64 { lo: 0.0, hi: 0.0 }],
        [NumberPair_f64 { lo: 0.0, hi: 0.0 }, NumberPair_f64 { lo: 1.2246467991473532e-16, hi: 3.141592653589793 }],
    ],
    [
        [
            NumberPair_f64 { lo: 6.123233995736766e-17, hi: 1.5707963267948966 },
            NumberPair_f64 { lo: 6.123233995736766e-17, hi: 1.5707963267948966 },
        ],
        [
            NumberPair_f64 { lo: 6.123233995736766e-17, hi: 1.5707963267948966 },
            NumberPair_f64 { lo: 6.123233995736766e-17, hi: 1.5707963267948966 },
        ],
        [
            NumberPair_f64 { lo: 3.061616997868383e-17, hi: 0.7853981633974483 },
            NumberPair_f64 { lo: 9.184850993605148e-17, hi: 2.356194490192345 },
        ],
    ],
]);
