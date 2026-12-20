//===-- A class to store high precision floating point numbers --*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/FPUtil/dyadic_float.h

use crate::third_party::llvm_libc::src::src::__support::CPP::array::{array_usize_2, array_usize_4};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FEnvImpl::{
    raise_underflow_except_if_required_f64, set_errno_if_required,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{
    FPBits_f32, FPBits_f64, FPLayout_1, FPLayout_2, FPRepImpl_2_FPBits_f64, FPRepSem_2_FPBits_f64, FPStorage_2,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::big_int::{
    BigInt_128_0, BigInt_256_0, countl_zero_BigInt_128_0, countl_zero_BigInt_256_0, op_and, op_and_BigInt_256_0_ref,
    op_ge, op_ge_BigInt_256_0_ref,
};
use crate::third_party::llvm_libc::src::src::__support::macros::optimization::expects_bool_condition_bool;
use crate::third_party::llvm_libc::src::src::__support::sign::{Sign, op_eq, op_ne};

// A generic class to perform computations of high precision floating points.
// We store the value in dyadic format, including 3 fields:
//   sign    : boolean value - false means positive, true means negative
//   exponent: the exponent value of the least significant bit of the mantissa.
//   mantissa: unsigned integer of length `Bits`.
// So the real value that is stored is:
//   real value = (-1)^sign * 2^exponent * (mantissa as unsigned integer)
// The stored data is normal if for non-zero mantissa, the leading bit is 1.
// The outputs of the constructors and most functions will be normalized.
// To simplify and improve the efficiency, many functions will assume that the
// inputs are normal.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DyadicFloat_128 {
    pub sign: Sign,
    pub exponent: i32,
    pub mantissa: BigInt_128_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DyadicFloat_256 {
    pub sign: Sign,
    pub exponent: i32,
    pub mantissa: BigInt_256_0,
}

impl DyadicFloat_128 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).sign = Sign::POS;
        (*this).exponent = 0;
        BigInt_128_0::ctor_i32_void(&raw mut (*this).mantissa, 0);
    }
}

impl DyadicFloat_256 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).sign = Sign::POS;
        (*this).exponent = 0;
        BigInt_256_0::ctor_i32_void(&raw mut (*this).mantissa, 0);
    }
}

impl DyadicFloat_128 {
    #[inline]
    pub unsafe fn ctor_f64_0(this: *mut Self, x: f64) {
        (*this).sign = Sign::POS;
        (*this).exponent = 0;
        BigInt_128_0::ctor_i32_void(&raw mut (*this).mantissa, 0);
        let x_bits = FPBits_f64::new_f64_0(x);
        (*this).sign = x_bits.base.base.base.sign();
        (*this).exponent = x_bits.base.get_explicit_exponent().wrapping_sub(FPLayout_2::FRACTION_LEN);
        {
            let mut t_1 = rt::room!(BigInt_128_0);
            BigInt_128_0::ctor_usize_void(&raw mut t_1, x_bits.base.base.get_explicit_mantissa());
            (*this).mantissa = t_1;
        }
        Self::normalize(this);
    }

    #[inline]
    pub unsafe fn ctor_f32_0(this: *mut Self, x: f32) {
        (*this).sign = Sign::POS;
        (*this).exponent = 0;
        BigInt_128_0::ctor_i32_void(&raw mut (*this).mantissa, 0);
        let x_bits = FPBits_f32::new_f32_0(x);
        (*this).sign = x_bits.base.base.base.sign();
        (*this).exponent = x_bits.base.get_explicit_exponent().wrapping_sub(FPLayout_1::FRACTION_LEN);
        {
            let mut t_1 = rt::room!(BigInt_128_0);
            BigInt_128_0::ctor_u32_void(&raw mut t_1, x_bits.base.base.get_explicit_mantissa());
            (*this).mantissa = t_1;
        }
        Self::normalize(this);
    }
}

impl DyadicFloat_256 {
    #[inline]
    pub unsafe fn ctor_f64_0(this: *mut Self, x: f64) {
        (*this).sign = Sign::POS;
        (*this).exponent = 0;
        BigInt_256_0::ctor_i32_void(&raw mut (*this).mantissa, 0);
        let x_bits = FPBits_f64::new_f64_0(x);
        (*this).sign = x_bits.base.base.base.sign();
        (*this).exponent = x_bits.base.get_explicit_exponent().wrapping_sub(FPLayout_2::FRACTION_LEN);
        {
            let mut t_1 = rt::room!(BigInt_256_0);
            BigInt_256_0::ctor_usize_void(&raw mut t_1, x_bits.base.base.get_explicit_mantissa());
            (*this).mantissa = t_1;
        }
        Self::normalize(this);
    }
}

impl DyadicFloat_128 {
    #[inline]
    pub unsafe fn ctor_Sign(this: *mut Self, s: Sign, e: i32, m: BigInt_128_0) {
        (*this).sign = s;
        (*this).exponent = e;
        (*this).mantissa = m;
        Self::normalize(this);
    }
}

impl DyadicFloat_256 {
    #[inline]
    pub unsafe fn ctor_Sign(this: *mut Self, s: Sign, e: i32, m: *const BigInt_256_0) {
        (*this).sign = s;
        (*this).exponent = e;
        (*this).mantissa = *m;
        Self::normalize(this);
    }
}

impl DyadicFloat_128 {
    #[inline]
    pub unsafe fn normalize(this: *mut Self) -> *mut Self {
        if !BigInt_128_0::is_zero(&raw const (*this).mantissa) {
            let shift_length = countl_zero_BigInt_128_0(&raw const (*this).mantissa);
            (*this).exponent = (*this).exponent.wrapping_sub(shift_length);
            BigInt_128_0::op_shl_assign(&raw mut (*this).mantissa, shift_length as usize);
        }
        this
    }
}

impl DyadicFloat_256 {
    #[inline]
    pub unsafe fn normalize(this: *mut Self) -> *mut Self {
        if !BigInt_256_0::is_zero(&raw const (*this).mantissa) {
            let shift_length = countl_zero_BigInt_256_0(&raw const (*this).mantissa);
            (*this).exponent = (*this).exponent.wrapping_sub(shift_length);
            BigInt_256_0::op_shl_assign(&raw mut (*this).mantissa, shift_length as usize);
        }
        this
    }
}

impl DyadicFloat_128 {
    #[inline]
    pub unsafe fn shift_left(this: *mut Self, shift_length: u32) -> *mut Self {
        (*this).exponent = (*this).exponent.wrapping_sub(shift_length as i32);
        if shift_length < 128 {
            BigInt_128_0::op_shl_assign(&raw mut (*this).mantissa, shift_length as usize);
        } else {
            {
                let mut t_1 = rt::room!(BigInt_128_0);
                BigInt_128_0::ctor_i32_void(&raw mut t_1, 0);
                (*this).mantissa = t_1;
            }
        }
        this
    }
}

impl DyadicFloat_256 {
    #[inline]
    pub unsafe fn shift_left(this: *mut Self, shift_length: u32) -> *mut Self {
        (*this).exponent = (*this).exponent.wrapping_sub(shift_length as i32);
        if shift_length < 256 {
            BigInt_256_0::op_shl_assign(&raw mut (*this).mantissa, shift_length as usize);
        } else {
            {
                let mut t_1 = rt::room!(BigInt_256_0);
                BigInt_256_0::ctor_i32_void(&raw mut t_1, 0);
                (*this).mantissa = t_1;
            }
        }
        this
    }
}

impl DyadicFloat_128 {
    #[inline]
    pub unsafe fn shift_right(this: *mut Self, shift_length: u32) -> *mut Self {
        (*this).exponent = (*this).exponent.wrapping_add(shift_length as i32);
        if shift_length < 128 {
            BigInt_128_0::op_shr_assign(&raw mut (*this).mantissa, shift_length as usize);
        } else {
            {
                let mut t_1 = rt::room!(BigInt_128_0);
                BigInt_128_0::ctor_i32_void(&raw mut t_1, 0);
                (*this).mantissa = t_1;
            }
        }
        this
    }
}

impl DyadicFloat_256 {
    #[inline]
    pub unsafe fn shift_right(this: *mut Self, shift_length: u32) -> *mut Self {
        (*this).exponent = (*this).exponent.wrapping_add(shift_length as i32);
        if shift_length < 256 {
            BigInt_256_0::op_shr_assign(&raw mut (*this).mantissa, shift_length as usize);
        } else {
            {
                let mut t_1 = rt::room!(BigInt_256_0);
                BigInt_256_0::ctor_i32_void(&raw mut t_1, 0);
                (*this).mantissa = t_1;
            }
        }
        this
    }
}

impl DyadicFloat_128 {
    #[inline]
    pub unsafe fn fast_as_f64_1_void(this: *const Self) -> f64 {
        if expects_bool_condition_bool(BigInt_128_0::is_zero(&raw const (*this).mantissa)) {
            return FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::zero((*this).sign));
        }
        // Assume that it is normalized, and output is also normal.
        let PRECISION = (FPLayout_2::FRACTION_LEN + 1) as u32;
        let IMPLICIT_MASK: usize = FPStorage_2::SIG_MASK - FPStorage_2::FRACTION_MASK;
        let mut exp_hi: i32 = (*this).exponent.wrapping_add((128 - 1 + FPStorage_2::EXP_BIAS as usize) as i32);
        if expects_bool_condition_bool(exp_hi > 2 * FPStorage_2::EXP_BIAS) {
            // Results overflow.
            set_errno_if_required(34);
            return FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::inf((*this).sign));
        }
        let mut denorm: bool = false;
        let mut shift = 128usize.wrapping_sub(PRECISION as usize) as u32;
        if expects_bool_condition_bool(exp_hi <= 0) {
            // Output is denormal.
            denorm = true;
            shift = 128usize.wrapping_sub(PRECISION as usize).wrapping_add(1i32.wrapping_sub(exp_hi) as u32 as usize)
                as u32;
            exp_hi = FPStorage_2::EXP_BIAS;
        }
        let exp_lo: i32 = exp_hi.wrapping_sub(PRECISION as i32).wrapping_sub(1);
        let mut m_hi = rt::room!(BigInt_128_0);
        if shift as usize >= BigInt_128_0::BITS {
            BigInt_128_0::ctor_i32_void(&raw mut m_hi, 0);
        } else {
            m_hi = (*this).mantissa.op_shr(shift as usize);
        }
        let d_hi = FPBits_f64::get_val(&FPRepImpl_2_FPBits_f64::create_value(
            (*this).sign,
            exp_hi as usize,
            (BigInt_128_0::to_usize_usize(&raw const m_hi) & FPStorage_2::SIG_MASK) | IMPLICIT_MASK,
        ));
        let mut round_mask = rt::room!(BigInt_128_0);
        {
            let mut t_1 = rt::room!(BigInt_128_0);
            if shift.wrapping_sub(1) as usize >= BigInt_128_0::BITS {
                BigInt_128_0::ctor_i32_void(&raw mut round_mask, 0);
            } else {
                BigInt_128_0::ctor_i32_void(&raw mut t_1, 1);
                round_mask = t_1.op_shl(shift.wrapping_sub(1) as usize);
            }
        }
        let sticky_mask: BigInt_128_0 = {
            let mut t_2 = rt::room!(BigInt_128_0);
            BigInt_128_0::ctor_i32_void(&raw mut t_2, 1);
            round_mask.__llvm_libc_cr_op_sub_BigInt_128_0_ref_const_c1813(&raw mut t_2)
        };
        let round_bit: bool = !BigInt_128_0::is_zero(&op_and(&raw const (*this).mantissa, &raw const round_mask));
        let sticky_bit: bool = !BigInt_128_0::is_zero(&op_and(&raw const (*this).mantissa, &raw const sticky_mask));
        let round_and_sticky: i32 = (round_bit as i32).wrapping_mul(2).wrapping_add(sticky_bit as i32);
        let mut d_lo = 0.0f64;
        if expects_bool_condition_bool(exp_lo <= 0) {
            // d_lo is denormal, but the output is normal.
            let scale_up_exponent: i32 = 1i32.wrapping_sub(exp_lo);
            let scale_up_factor = FPBits_f64::get_val(&FPRepImpl_2_FPBits_f64::create_value(
                Sign::POS,
                FPStorage_2::EXP_BIAS.wrapping_add(scale_up_exponent) as usize,
                IMPLICIT_MASK,
            ));
            let scale_down_factor = FPBits_f64::get_val(&FPRepImpl_2_FPBits_f64::create_value(
                Sign::POS,
                FPStorage_2::EXP_BIAS.wrapping_sub(scale_up_exponent) as usize,
                IMPLICIT_MASK,
            ));
            d_lo = FPBits_f64::get_val(&FPRepImpl_2_FPBits_f64::create_value(
                (*this).sign,
                exp_lo.wrapping_add(scale_up_exponent) as usize,
                IMPLICIT_MASK,
            ));
            return multiply_add(d_lo, round_and_sticky as f64, d_hi * scale_up_factor) * scale_down_factor;
        }
        d_lo = FPBits_f64::get_val(&FPRepImpl_2_FPBits_f64::create_value((*this).sign, exp_lo as usize, IMPLICIT_MASK));
        // Still correct without FMA instructions if `d_lo` is not underflow.
        let r = multiply_add(d_lo, round_and_sticky as f64, d_hi);
        if expects_bool_condition_bool(denorm) {
            // Exponent before rounding is in denormal range, simply clear the
            // exponent field.
            let clear_exp: usize = (exp_hi as usize).wrapping_shl(FPLayout_2::SIG_LEN as u32);
            let mut r_bits: usize = FPBits_f64::new_f64_0(r).base.uintval().wrapping_sub(clear_exp);
            if (r_bits & FPStorage_2::EXP_MASK) == 0 {
                // Output is denormal after rounding, clear the implicit bit for
                // 80-bit long double.
                r_bits = r_bits.wrapping_sub(IMPLICIT_MASK);
            }
            // Underflow exception and ERANGE are signaled when an unrounded result
            // in the denormal range is inexact, even if destination rounding rounds
            // it up to min_normal.
            if round_and_sticky != 0 {
                set_errno_if_required(34);
                raise_underflow_except_if_required_f64();
            }
            return FPBits_f64::get_val(&FPBits_f64::new_usize_0(r_bits));
        }
        r
    }
}

impl DyadicFloat_256 {
    #[inline]
    pub unsafe fn fast_as_f64_1_void(this: *const Self) -> f64 {
        if expects_bool_condition_bool(BigInt_256_0::is_zero(&raw const (*this).mantissa)) {
            return FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::zero((*this).sign));
        }
        // Assume that it is normalized, and output is also normal.
        let PRECISION = (FPLayout_2::FRACTION_LEN + 1) as u32;
        let IMPLICIT_MASK: usize = FPStorage_2::SIG_MASK - FPStorage_2::FRACTION_MASK;
        let mut exp_hi: i32 = (*this).exponent.wrapping_add((256 - 1 + FPStorage_2::EXP_BIAS as usize) as i32);
        if expects_bool_condition_bool(exp_hi > 2 * FPStorage_2::EXP_BIAS) {
            // Results overflow.
            set_errno_if_required(34);
            return FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::inf((*this).sign));
        }
        let mut denorm: bool = false;
        let mut shift = 256usize.wrapping_sub(PRECISION as usize) as u32;
        if expects_bool_condition_bool(exp_hi <= 0) {
            // Output is denormal.
            denorm = true;
            shift = 256usize.wrapping_sub(PRECISION as usize).wrapping_add(1i32.wrapping_sub(exp_hi) as u32 as usize)
                as u32;
            exp_hi = FPStorage_2::EXP_BIAS;
        }
        let exp_lo: i32 = exp_hi.wrapping_sub(PRECISION as i32).wrapping_sub(1);
        let mut m_hi = rt::room!(BigInt_256_0);
        if shift as usize >= BigInt_256_0::BITS {
            BigInt_256_0::ctor_i32_void(&raw mut m_hi, 0);
        } else {
            m_hi = BigInt_256_0::op_shr(&raw const (*this).mantissa, shift as usize);
        }
        let d_hi = FPBits_f64::get_val(&FPRepImpl_2_FPBits_f64::create_value(
            (*this).sign,
            exp_hi as usize,
            (BigInt_256_0::to_usize_usize(&raw const m_hi) & FPStorage_2::SIG_MASK) | IMPLICIT_MASK,
        ));
        let mut round_mask = rt::room!(BigInt_256_0);
        {
            let mut t_1 = rt::room!(BigInt_256_0);
            if shift.wrapping_sub(1) as usize >= BigInt_256_0::BITS {
                BigInt_256_0::ctor_i32_void(&raw mut round_mask, 0);
            } else {
                BigInt_256_0::ctor_i32_void(&raw mut t_1, 1);
                round_mask = BigInt_256_0::op_shl(&raw mut t_1, shift.wrapping_sub(1) as usize);
            }
        }
        let sticky_mask: BigInt_256_0 = {
            let mut t_2 = rt::room!(BigInt_256_0);
            BigInt_256_0::ctor_i32_void(&raw mut t_2, 1);
            BigInt_256_0::__llvm_libc_cr_op_sub_BigInt_256_0_ref_const_5ee2d(&raw const round_mask, &raw mut t_2)
        };
        let round_bit: bool =
            !BigInt_256_0::is_zero(&op_and_BigInt_256_0_ref(&raw const (*this).mantissa, &raw const round_mask));
        let sticky_bit: bool =
            !BigInt_256_0::is_zero(&op_and_BigInt_256_0_ref(&raw const (*this).mantissa, &raw const sticky_mask));
        let round_and_sticky: i32 = (round_bit as i32).wrapping_mul(2).wrapping_add(sticky_bit as i32);
        let mut d_lo = 0.0f64;
        if expects_bool_condition_bool(exp_lo <= 0) {
            // d_lo is denormal, but the output is normal.
            let scale_up_exponent: i32 = 1i32.wrapping_sub(exp_lo);
            let scale_up_factor = FPBits_f64::get_val(&FPRepImpl_2_FPBits_f64::create_value(
                Sign::POS,
                FPStorage_2::EXP_BIAS.wrapping_add(scale_up_exponent) as usize,
                IMPLICIT_MASK,
            ));
            let scale_down_factor = FPBits_f64::get_val(&FPRepImpl_2_FPBits_f64::create_value(
                Sign::POS,
                FPStorage_2::EXP_BIAS.wrapping_sub(scale_up_exponent) as usize,
                IMPLICIT_MASK,
            ));
            d_lo = FPBits_f64::get_val(&FPRepImpl_2_FPBits_f64::create_value(
                (*this).sign,
                exp_lo.wrapping_add(scale_up_exponent) as usize,
                IMPLICIT_MASK,
            ));
            return multiply_add(d_lo, round_and_sticky as f64, d_hi * scale_up_factor) * scale_down_factor;
        }
        d_lo = FPBits_f64::get_val(&FPRepImpl_2_FPBits_f64::create_value((*this).sign, exp_lo as usize, IMPLICIT_MASK));
        // Still correct without FMA instructions if `d_lo` is not underflow.
        let r = multiply_add(d_lo, round_and_sticky as f64, d_hi);
        if expects_bool_condition_bool(denorm) {
            // Exponent before rounding is in denormal range, simply clear the
            // exponent field.
            let clear_exp: usize = (exp_hi as usize).wrapping_shl(FPLayout_2::SIG_LEN as u32);
            let mut r_bits: usize = FPBits_f64::new_f64_0(r).base.uintval().wrapping_sub(clear_exp);
            if (r_bits & FPStorage_2::EXP_MASK) == 0 {
                // Output is denormal after rounding, clear the implicit bit for
                // 80-bit long double.
                r_bits = r_bits.wrapping_sub(IMPLICIT_MASK);
            }
            // Underflow exception and ERANGE are signaled when an unrounded result
            // in the denormal range is inexact, even if destination rounding rounds
            // it up to min_normal.
            if round_and_sticky != 0 {
                set_errno_if_required(34);
                raise_underflow_except_if_required_f64();
            }
            return FPBits_f64::get_val(&FPBits_f64::new_usize_0(r_bits));
        }
        r
    }
}

impl DyadicFloat_128 {
    // Assume that it is already normalized.
    // Output is rounded correctly with respect to the current rounding mode.
    #[inline]
    pub unsafe fn as__f64_1_void(this: *const Self) -> f64 { Self::fast_as_f64_1_void(this) }
}

impl DyadicFloat_256 {
    #[inline]
    pub unsafe fn as__f64_1_void(this: *const Self) -> f64 { Self::fast_as_f64_1_void(this) }
}

impl DyadicFloat_128 {
    #[inline]
    pub unsafe fn to_f64_f64_void(this: *const Self) -> f64 { Self::as__f64_1_void(this) }
}

impl DyadicFloat_256 {
    #[inline]
    pub unsafe fn to_f64_f64_void(this: *const Self) -> f64 { Self::as__f64_1_void(this) }
}

impl DyadicFloat_128 {
    #[inline]
    pub unsafe fn op_neg(this: *const Self) -> Self {
        let mut v_1 = rt::room!(Self);
        Self::ctor_Sign(&raw mut v_1, (*this).sign.negate(), (*this).exponent, (*this).mantissa);
        v_1
    }
}

impl DyadicFloat_256 {
    #[inline]
    pub unsafe fn op_neg(this: *const Self) -> Self {
        let mut v_1 = rt::room!(Self);
        Self::ctor_Sign(&raw mut v_1, (*this).sign.negate(), (*this).exponent, &raw const (*this).mantissa);
        v_1
    }
}

// Quick add - Add 2 dyadic floats with rounding toward 0 and then normalize
// the output:
//   - Align the exponents so that:
//     new a.exponent = new b.exponent = max(a.exponent, b.exponent)
//   - Add or subtract the mantissas depending on the signs.
//   - Normalize the result.
// The absolute errors compared to the mathematical sum is bounded by:
//   | quick_add(a, b) - (a + b) | < MSB(a + b) * 2^(-Bits + 2),
// i.e., errors are up to 2 ULPs.
// Assume inputs are normalized (by constructors or other functions) so that
// we don't need to normalize the inputs again in this function.  If the
// inputs are not normalized, the results might lose precision significantly.
#[inline]
pub unsafe fn quick_add_128(mut a: DyadicFloat_128, mut b: DyadicFloat_128) -> DyadicFloat_128 {
    if expects_bool_condition_bool(BigInt_128_0::is_zero(&raw const a.mantissa)) {
        return b;
    }
    if expects_bool_condition_bool(BigInt_128_0::is_zero(&raw const b.mantissa)) {
        return a;
    }
    // Align exponents
    if a.exponent > b.exponent {
        DyadicFloat_128::shift_right(&raw mut b, a.exponent.wrapping_sub(b.exponent) as u32);
    } else if b.exponent > a.exponent {
        DyadicFloat_128::shift_right(&raw mut a, b.exponent.wrapping_sub(a.exponent) as u32);
    }
    let mut result = rt::room!(DyadicFloat_128);
    DyadicFloat_128::ctor(&raw mut result);
    if op_eq(a.sign, b.sign) {
        // Addition
        result.sign = a.sign;
        result.exponent = a.exponent;
        result.mantissa = a.mantissa;
        if BigInt_128_0::add_overflow(&raw mut result.mantissa, &raw const b.mantissa) != 0 {
            // Mantissa addition overflow.
            DyadicFloat_128::shift_right(&raw mut result, 1);
            *array_usize_2::op_index(&raw mut result.mantissa.val, BigInt_128_0::WORD_COUNT - 1) |= 1 << 63;
        }
        // Result is already normalized.
        return result;
    }
    // Subtraction
    if op_ge(&raw const a.mantissa, &raw const b.mantissa) {
        result.sign = a.sign;
        result.exponent = a.exponent;
        result.mantissa = a.mantissa.__llvm_libc_cr_op_sub_BigInt_128_0_ref_const_37126(&raw const b.mantissa);
    } else {
        result.sign = b.sign;
        result.exponent = b.exponent;
        result.mantissa = b.mantissa.__llvm_libc_cr_op_sub_BigInt_128_0_ref_const_37126(&raw const a.mantissa);
    }
    *DyadicFloat_128::normalize(&raw mut result)
}

#[inline]
pub unsafe fn quick_add_256(mut a: DyadicFloat_256, mut b: DyadicFloat_256) -> DyadicFloat_256 {
    if expects_bool_condition_bool(BigInt_256_0::is_zero(&raw const a.mantissa)) {
        return b;
    }
    if expects_bool_condition_bool(BigInt_256_0::is_zero(&raw const b.mantissa)) {
        return a;
    }
    // Align exponents
    if a.exponent > b.exponent {
        DyadicFloat_256::shift_right(&raw mut b, a.exponent.wrapping_sub(b.exponent) as u32);
    } else if b.exponent > a.exponent {
        DyadicFloat_256::shift_right(&raw mut a, b.exponent.wrapping_sub(a.exponent) as u32);
    }
    let mut result = rt::room!(DyadicFloat_256);
    DyadicFloat_256::ctor(&raw mut result);
    if op_eq(a.sign, b.sign) {
        // Addition
        result.sign = a.sign;
        result.exponent = a.exponent;
        result.mantissa = a.mantissa;
        if BigInt_256_0::add_overflow(&raw mut result.mantissa, &raw const b.mantissa) != 0 {
            // Mantissa addition overflow.
            DyadicFloat_256::shift_right(&raw mut result, 1);
            *array_usize_4::op_index(&raw mut result.mantissa.val, BigInt_256_0::WORD_COUNT - 1) |= 1 << 63;
        }
        // Result is already normalized.
        return result;
    }
    // Subtraction
    if op_ge_BigInt_256_0_ref(&raw const a.mantissa, &raw const b.mantissa) {
        result.sign = a.sign;
        result.exponent = a.exponent;
        result.mantissa = BigInt_256_0::__llvm_libc_cr_op_sub_BigInt_256_0_ref_const_163ff(
            &raw const a.mantissa,
            &raw const b.mantissa,
        );
    } else {
        result.sign = b.sign;
        result.exponent = b.exponent;
        result.mantissa = BigInt_256_0::__llvm_libc_cr_op_sub_BigInt_256_0_ref_const_163ff(
            &raw const b.mantissa,
            &raw const a.mantissa,
        );
    }
    *DyadicFloat_256::normalize(&raw mut result)
}

// Quick Mul - Slightly less accurate but efficient multiplication of 2 dyadic
// floats with rounding toward 0 and then normalize the output:
//   result.exponent = a.exponent + b.exponent + Bits,
//   result.mantissa = quick_mul_hi(a.mantissa + b.mantissa)
//                   ~ (full product a.mantissa * b.mantissa) >> Bits.
// The errors compared to the mathematical product is bounded by:
//   2 * errors of quick_mul_hi = 2 * (UInt<Bits>::WORD_COUNT - 1) in ULPs.
// Assume inputs are normalized (by constructors or other functions) so that
// we don't need to normalize the inputs again in this function.  If the
// inputs are not normalized, the results might lose precision significantly.
#[inline]
pub unsafe fn quick_mul_128(a: *const DyadicFloat_128, b: *const DyadicFloat_128) -> DyadicFloat_128 {
    let mut result = rt::room!(DyadicFloat_128);
    DyadicFloat_128::ctor(&raw mut result);
    result.sign = if op_ne((*a).sign, (*b).sign) { Sign::NEG } else { Sign::POS };
    result.exponent = (*a).exponent.wrapping_add((*b).exponent).wrapping_add(128);
    if !(BigInt_128_0::is_zero(&raw const (*a).mantissa) || BigInt_128_0::is_zero(&raw const (*b).mantissa)) {
        result.mantissa = BigInt_128_0::quick_mul_hi(&raw const (*a).mantissa, &raw const (*b).mantissa);
        // Check the leading bit directly, should be faster than using clz in
        // normalize().
        if (*array_usize_2::op_index(&raw mut result.mantissa.val, BigInt_128_0::WORD_COUNT - 1))
            .wrapping_shr((BigInt_128_0::WORD_SIZE - 1) as u32)
            == 0
        {
            DyadicFloat_128::shift_left(&raw mut result, 1);
        }
    } else {
        {
            let mut t_1 = rt::room!(BigInt_128_0);
            BigInt_128_0::ctor_i32_void(&raw mut t_1, 0);
            result.mantissa = t_1;
        }
    }
    result
}

#[inline]
pub unsafe fn quick_mul_256(a: *const DyadicFloat_256, b: *const DyadicFloat_256) -> DyadicFloat_256 {
    let mut result = rt::room!(DyadicFloat_256);
    DyadicFloat_256::ctor(&raw mut result);
    result.sign = if op_ne((*a).sign, (*b).sign) { Sign::NEG } else { Sign::POS };
    result.exponent = (*a).exponent.wrapping_add((*b).exponent).wrapping_add(256);
    if !(BigInt_256_0::is_zero(&raw const (*a).mantissa) || BigInt_256_0::is_zero(&raw const (*b).mantissa)) {
        result.mantissa = BigInt_256_0::quick_mul_hi(&raw const (*a).mantissa, &raw const (*b).mantissa);
        // Check the leading bit directly, should be faster than using clz in
        // normalize().
        if (*array_usize_4::op_index(&raw mut result.mantissa.val, BigInt_256_0::WORD_COUNT - 1))
            .wrapping_shr((BigInt_256_0::WORD_SIZE - 1) as u32)
            == 0
        {
            DyadicFloat_256::shift_left(&raw mut result, 1);
        }
    } else {
        {
            let mut t_1 = rt::room!(BigInt_256_0);
            BigInt_256_0::ctor_i32_void(&raw mut t_1, 0);
            result.mantissa = t_1;
        }
    }
    result
}

// Simple polynomial approximation.
#[inline]
pub unsafe fn multiply_add_128(
    a: *const DyadicFloat_128,
    b: *const DyadicFloat_128,
    c: *const DyadicFloat_128,
) -> DyadicFloat_128 {
    quick_add_128(*c, quick_mul_128(a, b))
}
