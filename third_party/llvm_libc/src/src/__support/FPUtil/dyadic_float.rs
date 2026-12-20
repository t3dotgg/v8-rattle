//===-- A class to store high precision floating point numbers --*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/FPUtil/dyadic_float.h

use crate::third_party::llvm_libc::src::src::__support::CPP::array::array;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{
    FPBits_f32, FPBits_f64, FPLayout_1, FPLayout_2, FPRepImpl_2_FPBits_f64, FPRepSem_2_FPBits_f64, FPStorage,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::big_int::{BigInt, WORD_SIZE, countl_zero_1281, op_and, op_ge};
use crate::third_party::llvm_libc::src::src::__support::sign::{Sign, op_eq, op_ne};

/// A generic class to perform computations of high precision floating points.
/// We store the value in dyadic format, including 3 fields:
///   sign    : boolean value - false means positive, true means negative
///   exponent: the exponent value of the least significant bit of the mantissa.
///   mantissa: unsigned integer of length `Bits`.
/// So the real value that is stored is:
///   real value = (-1)^sign * 2^exponent * (mantissa as unsigned integer)
/// The stored data is normal if for non-zero mantissa, the leading bit is 1.
/// The outputs of the constructors and most functions will be normalized.
/// To simplify and improve the efficiency, many functions will assume that the
/// inputs are normal.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DyadicFloat<const Bits: usize, const N: usize> {
    pub sign: Sign,
    pub exponent: i32,
    pub mantissa: BigInt<Bits, N>,
}

impl<const Bits: usize, const N: usize> DyadicFloat<Bits, N> {
    #[inline]
    pub unsafe fn ctor<const M: usize>(this: *mut Self) {
        (*this).sign = Sign::POS;
        (*this).exponent = 0;
        BigInt::<Bits, N>::ctor::<M>(&raw mut (*this).mantissa, 0);
    }
}

impl DyadicFloat<128, 2> {
    #[inline]
    pub unsafe fn fputil_ctor_f64_0_f64_115_6b3a0(this: *mut Self, x: f64) {
        (*this).sign = Sign::POS;
        (*this).exponent = 0;
        BigInt::<128, 2>::ctor::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(&raw mut (*this).mantissa, 0);
        let x_bits = FPBits_f64::new_f64_0(x);
        (*this).sign = x_bits.base.base.base.internal_sign_const_a8b5d();
        (*this).exponent =
            x_bits.base.internal_get_explicit_exponent_const_46ead().wrapping_sub(FPLayout_2::FRACTION_LEN);
        {
            let mut t_1 = rt::room!(BigInt<128, 2>);
            BigInt::<128, 2>::ctor_usize::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(
                &raw mut t_1,
                x_bits.base.base.internal_get_explicit_mantissa_const_17ea5(),
            );
            (*this).mantissa = t_1;
        }
        Self::fputil_normalize_9d48a(this);
    }

    #[inline]
    pub unsafe fn ctor_f32_0(this: *mut Self, x: f32) {
        (*this).sign = Sign::POS;
        (*this).exponent = 0;
        BigInt::<128, 2>::ctor::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(&raw mut (*this).mantissa, 0);
        let x_bits = FPBits_f32::new_f32_0(x);
        (*this).sign = x_bits.base.base.base.internal_sign_const_029e3();
        (*this).exponent =
            x_bits.base.internal_get_explicit_exponent_const_1b004().wrapping_sub(FPLayout_1::FRACTION_LEN);
        {
            let mut t_1 = rt::room!(BigInt<128, 2>);
            BigInt::<128, 2>::ctor_u32_void(
                &raw mut t_1,
                x_bits.base.base.internal_get_explicit_mantissa_const_e3c95(),
            );
            (*this).mantissa = t_1;
        }
        Self::fputil_normalize_9d48a(this);
    }

    #[inline]
    pub unsafe fn ctor_Sign_i32_BigInt_128_0_ref(this: *mut Self, s: Sign, e: i32, m: BigInt<128, 2>) {
        (*this).sign = s;
        (*this).exponent = e;
        (*this).mantissa = m;
        Self::fputil_normalize_9d48a(this);
    }

    /// Normalizing the mantissa, bringing the leading 1 bit to the most
    /// significant bit.
    #[inline]
    pub unsafe fn fputil_normalize_9d48a(this: *mut Self) -> *mut Self {
        if !BigInt::<128, 2>::is_zero(&raw const (*this).mantissa) {
            let shift_length = countl_zero_1281::<128, 2>(&raw const (*this).mantissa);
            (*this).exponent = (*this).exponent.wrapping_sub(shift_length);
            BigInt::<128, 2>::__llvm_libc_cr_op_shl_assign_usize_df13b(
                &raw mut (*this).mantissa,
                shift_length as usize,
            );
        }
        this
    }

    /// Used for aligning exponents.  Output might not be normalized.
    #[inline]
    pub unsafe fn fputil_shift_left_u32_df56b(this: *mut Self, shift_length: u32) -> *mut Self {
        (*this).exponent = (*this).exponent.wrapping_sub(shift_length as i32);
        if shift_length < 128 {
            BigInt::<128, 2>::__llvm_libc_cr_op_shl_assign_usize_df13b(
                &raw mut (*this).mantissa,
                shift_length as usize,
            );
        } else {
            {
                let mut t_1 = rt::room!(BigInt<128, 2>);
                BigInt::<128, 2>::ctor::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(&raw mut t_1, 0);
                (*this).mantissa = t_1;
            }
        }
        this
    }

    /// Used for aligning exponents.  Output might not be normalized.
    #[inline]
    pub unsafe fn fputil_shift_right_u32_ad7cc(this: *mut Self, shift_length: u32) -> *mut Self {
        (*this).exponent = (*this).exponent.wrapping_add(shift_length as i32);
        if shift_length < 128 {
            BigInt::<128, 2>::__llvm_libc_cr_op_shr_assign_usize_daffb(
                &raw mut (*this).mantissa,
                shift_length as usize,
            );
        } else {
            {
                let mut t_1 = rt::room!(BigInt<128, 2>);
                BigInt::<128, 2>::ctor::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(&raw mut t_1, 0);
                (*this).mantissa = t_1;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn fputil_fast_as_f64_1_void_const_339_3f188(this: *const Self) -> f64 {
        if BigInt::<128, 2>::is_zero(&raw const (*this).mantissa) {
            return FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::zero((*this).sign));
        }
        // Assume that it is normalized, and output is also normal.
        let PRECISION = (FPLayout_2::FRACTION_LEN + 1) as u32;
        let IMPLICIT_MASK = FPStorage::<2, usize>::internal_SIG_MASK_b8ba2 - FPStorage::<2, usize>::FRACTION_MASK;
        let mut exp_hi =
            (*this).exponent.wrapping_add((128 - 1 + FPStorage::<2, usize>::internal_EXP_BIAS_a0991 as usize) as i32);
        if exp_hi > 2 * FPStorage::<2, usize>::internal_EXP_BIAS_a0991 {
            // Results overflow.
            return FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::inf((*this).sign));
        }
        let mut denorm = false;
        let mut shift = (128 - (FPLayout_2::FRACTION_LEN + 1) as u32 as usize) as u32;
        if exp_hi <= 0 {
            // Output is denormal.
            denorm = true;
            shift = (128 - (FPLayout_2::FRACTION_LEN + 1) as u32 as usize)
                .wrapping_add(1i32.wrapping_sub(exp_hi) as u32 as usize) as u32;
            exp_hi = FPStorage::<2, usize>::internal_EXP_BIAS_a0991;
        }
        let exp_lo = exp_hi.wrapping_sub(PRECISION as i32).wrapping_sub(1);
        let mut m_hi = rt::room!(BigInt<128, 2>);
        if shift as usize >= BigInt::<128, 2>::__llvm_libc_cr_BITS_bc75d {
            BigInt::<128, 2>::ctor::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(&raw mut m_hi, 0);
        } else {
            m_hi = (*this).mantissa.__llvm_libc_cr_op_shr_usize_const_e7c8a(shift as usize);
        }
        let d_hi = FPBits_f64::get_val(&FPRepImpl_2_FPBits_f64::create_value(
            (*this).sign,
            exp_hi as usize,
            (BigInt::<128, 2>::to_usize(&raw const m_hi) & FPStorage::<2, usize>::internal_SIG_MASK_b8ba2)
                | IMPLICIT_MASK,
        ));
        let mut round_mask = rt::room!(BigInt<128, 2>);
        {
            let mut t_1 = rt::room!(BigInt<128, 2>);
            if shift.wrapping_sub(1) as usize >= BigInt::<128, 2>::__llvm_libc_cr_BITS_bc75d {
                BigInt::<128, 2>::ctor::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(&raw mut round_mask, 0);
            } else {
                BigInt::<128, 2>::ctor::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(&raw mut t_1, 1);
                round_mask = t_1.__llvm_libc_cr_op_shl_usize_const_1f221(shift.wrapping_sub(1) as usize);
            }
        }
        let sticky_mask: BigInt<128, 2> = {
            let mut t_2 = rt::room!(BigInt<128, 2>);
            BigInt::<128, 2>::ctor::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(&raw mut t_2, 1);
            round_mask.__llvm_libc_cr_op_sub_BigInt_128_0_ref_const_c1813(&raw mut t_2)
        };
        let round_bit = !BigInt::<128, 2>::is_zero(&op_and::<
            128,
            2,
            { BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 },
        >(&raw const (*this).mantissa, &raw const round_mask));
        let sticky_bit = !BigInt::<128, 2>::is_zero(&op_and::<
            128,
            2,
            { BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 },
        >(&raw const (*this).mantissa, &raw const sticky_mask));
        let round_and_sticky = (round_bit as i32).wrapping_mul(2).wrapping_add(sticky_bit as i32);
        let mut d_lo = 0.0f64;
        if exp_lo <= 0 {
            // d_lo is denormal, but the output is normal.
            let scale_up_exponent: i32 = 1i32.wrapping_sub(exp_lo);
            let scale_up_factor = FPBits_f64::get_val(&FPRepImpl_2_FPBits_f64::create_value(
                Sign::POS,
                FPStorage::<2, usize>::internal_EXP_BIAS_a0991.wrapping_add(scale_up_exponent) as usize,
                IMPLICIT_MASK,
            ));
            let scale_down_factor = FPBits_f64::get_val(&FPRepImpl_2_FPBits_f64::create_value(
                Sign::POS,
                FPStorage::<2, usize>::internal_EXP_BIAS_a0991.wrapping_sub(scale_up_exponent) as usize,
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
        if denorm {
            // Exponent before rounding is in denormal range, simply clear the
            // exponent field.
            let clear_exp = (exp_hi as usize).wrapping_shl(FPLayout_2::SIG_LEN as u32);
            let mut r_bits = FPBits_f64::new_f64_0(r).base.uintval().wrapping_sub(clear_exp);
            if (r_bits & FPStorage::<2, usize>::internal_EXP_MASK_ff9c6) == 0 {
                // Output is denormal after rounding, clear the implicit bit for
                // 80-bit long double.
                r_bits = r_bits.wrapping_sub(IMPLICIT_MASK);
            }
            // Underflow exception and ERANGE are signaled when an unrounded result
            // in the denormal range is inexact, even if destination rounding rounds
            // it up to min_normal.
            return FPBits_f64::get_val(&FPBits_f64::new_usize_0(r_bits));
        }
        r
    }

    /// Assume that it is already normalized.
    /// Output is rounded correctly with respect to the current rounding mode.
    #[inline]
    pub unsafe fn fputil_as__f64_1_void_const_477_218ec(this: *const Self) -> f64 {
        Self::fputil_fast_as_f64_1_void_const_339_3f188(this)
    }

    #[inline]
    pub unsafe fn fputil_to_f64_f64_void_const_496_c8e2d(this: *const Self) -> f64 {
        // ShouldSignalExceptions=
        Self::fputil_as__f64_1_void_const_477_218ec(this)
    }

    #[inline]
    pub unsafe fn fputil_op_neg_const_a8089(this: *const Self) -> Self {
        rt::local!(v_1, Self);
        Self::ctor_Sign_i32_BigInt_128_0_ref(v_1, (*this).sign.negate(), (*this).exponent, (*this).mantissa);
        *v_1
    }
}

impl DyadicFloat<256, 4> {
    #[inline]
    pub unsafe fn fputil_ctor_f64_0_f64_115_a8c71(this: *mut Self, x: f64) {
        (*this).sign = Sign::POS;
        (*this).exponent = 0;
        BigInt::<256, 4>::ctor::<{ BigInt::<256, 4>::__llvm_libc_cr_WORD_COUNT_d24bf }>(&raw mut (*this).mantissa, 0);
        let x_bits = FPBits_f64::new_f64_0(x);
        (*this).sign = x_bits.base.base.base.internal_sign_const_a8b5d();
        (*this).exponent =
            x_bits.base.internal_get_explicit_exponent_const_46ead().wrapping_sub(FPLayout_2::FRACTION_LEN);
        {
            let mut t_1 = rt::room!(BigInt<256, 4>);
            BigInt::<256, 4>::ctor_usize::<{ BigInt::<256, 4>::__llvm_libc_cr_WORD_COUNT_d24bf }>(
                &raw mut t_1,
                x_bits.base.base.internal_get_explicit_mantissa_const_17ea5(),
            );
            (*this).mantissa = t_1;
        }
        Self::fputil_normalize_37bcb(this);
    }

    #[inline]
    pub unsafe fn ctor_Sign_i32_BigInt_256_0_ref(this: *mut Self, s: Sign, e: i32, m: *const BigInt<256, 4>) {
        (*this).sign = s;
        (*this).exponent = e;
        (*this).mantissa = *m;
        Self::fputil_normalize_37bcb(this);
    }

    #[inline]
    pub unsafe fn fputil_normalize_37bcb(this: *mut Self) -> *mut Self {
        if !BigInt::<256, 4>::is_zero(&raw const (*this).mantissa) {
            let shift_length = countl_zero_1281::<256, 4>(&raw const (*this).mantissa);
            (*this).exponent = (*this).exponent.wrapping_sub(shift_length);
            BigInt::<256, 4>::__llvm_libc_cr_op_shl_assign_usize_13f2b(
                &raw mut (*this).mantissa,
                shift_length as usize,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn fputil_shift_left_u32_0aa77(this: *mut Self, shift_length: u32) -> *mut Self {
        (*this).exponent = (*this).exponent.wrapping_sub(shift_length as i32);
        if shift_length < 256 {
            BigInt::<256, 4>::__llvm_libc_cr_op_shl_assign_usize_13f2b(
                &raw mut (*this).mantissa,
                shift_length as usize,
            );
        } else {
            {
                let mut t_1 = rt::room!(BigInt<256, 4>);
                BigInt::<256, 4>::ctor::<{ BigInt::<256, 4>::__llvm_libc_cr_WORD_COUNT_d24bf }>(&raw mut t_1, 0);
                (*this).mantissa = t_1;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn fputil_shift_right_u32_c65d5(this: *mut Self, shift_length: u32) -> *mut Self {
        (*this).exponent = (*this).exponent.wrapping_add(shift_length as i32);
        if shift_length < 256 {
            BigInt::<256, 4>::__llvm_libc_cr_op_shr_assign_usize_ab2e7(
                &raw mut (*this).mantissa,
                shift_length as usize,
            );
        } else {
            {
                let mut t_1 = rt::room!(BigInt<256, 4>);
                BigInt::<256, 4>::ctor::<{ BigInt::<256, 4>::__llvm_libc_cr_WORD_COUNT_d24bf }>(&raw mut t_1, 0);
                (*this).mantissa = t_1;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn fputil_fast_as_f64_1_void_const_339_59e4e(this: *const Self) -> f64 {
        if BigInt::<256, 4>::is_zero(&raw const (*this).mantissa) {
            return FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::zero((*this).sign));
        }
        // Assume that it is normalized, and output is also normal.
        let PRECISION = (FPLayout_2::FRACTION_LEN + 1) as u32;
        let IMPLICIT_MASK = FPStorage::<2, usize>::internal_SIG_MASK_b8ba2 - FPStorage::<2, usize>::FRACTION_MASK;
        let mut exp_hi =
            (*this).exponent.wrapping_add((256 - 1 + FPStorage::<2, usize>::internal_EXP_BIAS_a0991 as usize) as i32);
        if exp_hi > 2 * FPStorage::<2, usize>::internal_EXP_BIAS_a0991 {
            // Results overflow.
            return FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::inf((*this).sign));
        }
        let mut denorm = false;
        let mut shift = (256 - (FPLayout_2::FRACTION_LEN + 1) as u32 as usize) as u32;
        if exp_hi <= 0 {
            // Output is denormal.
            denorm = true;
            shift = (256 - (FPLayout_2::FRACTION_LEN + 1) as u32 as usize)
                .wrapping_add(1i32.wrapping_sub(exp_hi) as u32 as usize) as u32;
            exp_hi = FPStorage::<2, usize>::internal_EXP_BIAS_a0991;
        }
        let exp_lo = exp_hi.wrapping_sub(PRECISION as i32).wrapping_sub(1);
        let mut m_hi = rt::room!(BigInt<256, 4>);
        if shift as usize >= BigInt::<256, 4>::__llvm_libc_cr_BITS_6db32 {
            BigInt::<256, 4>::ctor::<{ BigInt::<256, 4>::__llvm_libc_cr_WORD_COUNT_d24bf }>(&raw mut m_hi, 0);
        } else {
            m_hi =
                BigInt::<256, 4>::__llvm_libc_cr_op_shr_usize_const_6f452(&raw const (*this).mantissa, shift as usize);
        }
        let d_hi = FPBits_f64::get_val(&FPRepImpl_2_FPBits_f64::create_value(
            (*this).sign,
            exp_hi as usize,
            (BigInt::<256, 4>::to_usize(&raw const m_hi) & FPStorage::<2, usize>::internal_SIG_MASK_b8ba2)
                | IMPLICIT_MASK,
        ));
        let mut round_mask = rt::room!(BigInt<256, 4>);
        {
            let mut t_1 = rt::room!(BigInt<256, 4>);
            if shift.wrapping_sub(1) as usize >= BigInt::<256, 4>::__llvm_libc_cr_BITS_6db32 {
                BigInt::<256, 4>::ctor::<{ BigInt::<256, 4>::__llvm_libc_cr_WORD_COUNT_d24bf }>(&raw mut round_mask, 0);
            } else {
                BigInt::<256, 4>::ctor::<{ BigInt::<256, 4>::__llvm_libc_cr_WORD_COUNT_d24bf }>(&raw mut t_1, 1);
                round_mask = BigInt::<256, 4>::__llvm_libc_cr_op_shl_usize_const_af6fc(
                    &raw mut t_1,
                    shift.wrapping_sub(1) as usize,
                );
            }
        }
        let sticky_mask: BigInt<256, 4> = {
            let mut t_2 = rt::room!(BigInt<256, 4>);
            BigInt::<256, 4>::ctor::<{ BigInt::<256, 4>::__llvm_libc_cr_WORD_COUNT_d24bf }>(&raw mut t_2, 1);
            BigInt::<256, 4>::__llvm_libc_cr_op_sub_BigInt_256_0_ref_const_5ee2d(&raw const round_mask, &raw mut t_2)
        };
        let round_bit = !BigInt::<256, 4>::is_zero(&op_and::<
            256,
            4,
            { BigInt::<256, 4>::__llvm_libc_cr_WORD_COUNT_d24bf },
        >(&raw const (*this).mantissa, &raw const round_mask));
        let sticky_bit = !BigInt::<256, 4>::is_zero(&op_and::<
            256,
            4,
            { BigInt::<256, 4>::__llvm_libc_cr_WORD_COUNT_d24bf },
        >(&raw const (*this).mantissa, &raw const sticky_mask));
        let round_and_sticky = (round_bit as i32).wrapping_mul(2).wrapping_add(sticky_bit as i32);
        let mut d_lo = 0.0f64;
        if exp_lo <= 0 {
            // d_lo is denormal, but the output is normal.
            let scale_up_exponent: i32 = 1i32.wrapping_sub(exp_lo);
            let scale_up_factor = FPBits_f64::get_val(&FPRepImpl_2_FPBits_f64::create_value(
                Sign::POS,
                FPStorage::<2, usize>::internal_EXP_BIAS_a0991.wrapping_add(scale_up_exponent) as usize,
                IMPLICIT_MASK,
            ));
            let scale_down_factor = FPBits_f64::get_val(&FPRepImpl_2_FPBits_f64::create_value(
                Sign::POS,
                FPStorage::<2, usize>::internal_EXP_BIAS_a0991.wrapping_sub(scale_up_exponent) as usize,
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
        if denorm {
            // Exponent before rounding is in denormal range, simply clear the
            // exponent field.
            let clear_exp = (exp_hi as usize).wrapping_shl(FPLayout_2::SIG_LEN as u32);
            let mut r_bits = FPBits_f64::new_f64_0(r).base.uintval().wrapping_sub(clear_exp);
            if (r_bits & FPStorage::<2, usize>::internal_EXP_MASK_ff9c6) == 0 {
                // Output is denormal after rounding, clear the implicit bit for
                // 80-bit long double.
                r_bits = r_bits.wrapping_sub(IMPLICIT_MASK);
            }
            // Underflow exception and ERANGE are signaled when an unrounded result
            // in the denormal range is inexact, even if destination rounding rounds
            // it up to min_normal.
            return FPBits_f64::get_val(&FPBits_f64::new_usize_0(r_bits));
        }
        r
    }

    #[inline]
    pub unsafe fn fputil_as__f64_1_void_const_477_83a4e(this: *const Self) -> f64 {
        Self::fputil_fast_as_f64_1_void_const_339_59e4e(this)
    }

    #[inline]
    pub unsafe fn fputil_to_f64_f64_void_const_496_eab22(this: *const Self) -> f64 {
        // ShouldSignalExceptions=
        Self::fputil_as__f64_1_void_const_477_83a4e(this)
    }

    #[inline]
    pub unsafe fn fputil_op_neg_const_fa8c8(this: *const Self) -> Self {
        rt::local!(v_1, Self);
        Self::ctor_Sign_i32_BigInt_256_0_ref(v_1, (*this).sign.negate(), (*this).exponent, &raw const (*this).mantissa);
        *v_1
    }
}

/// Quick add - Add 2 dyadic floats with rounding toward 0 and then normalize
/// the output:
///   - Align the exponents so that:
///     new a.exponent = new b.exponent = max(a.exponent, b.exponent)
///   - Add or subtract the mantissas depending on the signs.
///   - Normalize the result.
/// The absolute errors compared to the mathematical sum is bounded by:
///   | quick_add(a, b) - (a + b) | < MSB(a + b) * 2^(-Bits + 2),
/// i.e., errors are up to 2 ULPs.
/// Assume inputs are normalized (by constructors or other functions) so that
/// we don't need to normalize the inputs again in this function.  If the
/// inputs are not normalized, the results might lose precision significantly.
#[inline]
pub unsafe fn quick_add_128(mut a: DyadicFloat<128, 2>, mut b: DyadicFloat<128, 2>) -> DyadicFloat<128, 2> {
    if BigInt::<128, 2>::is_zero(&raw const a.mantissa) {
        return b;
    }
    if BigInt::<128, 2>::is_zero(&raw const b.mantissa) {
        return a;
    }
    // Align exponents
    if a.exponent > b.exponent {
        DyadicFloat::<128, 2>::fputil_shift_right_u32_ad7cc(&raw mut b, a.exponent.wrapping_sub(b.exponent) as u32);
    } else if b.exponent > a.exponent {
        DyadicFloat::<128, 2>::fputil_shift_right_u32_ad7cc(&raw mut a, b.exponent.wrapping_sub(a.exponent) as u32);
    }
    rt::local!(result, DyadicFloat<128, 2>);
    DyadicFloat::<128, 2>::ctor::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(result);
    if op_eq(a.sign, b.sign) {
        // Addition
        (*result).sign = a.sign;
        (*result).exponent = a.exponent;
        (*result).mantissa = a.mantissa;
        if BigInt::<128, 2>::add_overflow(&raw mut (*result).mantissa, &raw const b.mantissa) != 0 {
            // Mantissa addition overflow.
            DyadicFloat::<128, 2>::fputil_shift_right_u32_ad7cc(result, 1);
            *array::<2>::op_index(
                &raw mut (*result).mantissa.val,
                BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 - 1,
            ) |= 1 << 63;
        }
        // Result is already normalized.
        return *result;
    }
    // Subtraction
    if op_ge::<128, 2, { BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(
        &raw const a.mantissa,
        &raw const b.mantissa,
    ) {
        (*result).sign = a.sign;
        (*result).exponent = a.exponent;
        (*result).mantissa = a.mantissa.__llvm_libc_cr_op_sub_BigInt_128_0_ref_const_37126(&raw const b.mantissa);
    } else {
        (*result).sign = b.sign;
        (*result).exponent = b.exponent;
        (*result).mantissa = b.mantissa.__llvm_libc_cr_op_sub_BigInt_128_0_ref_const_37126(&raw const a.mantissa);
    }
    *DyadicFloat::<128, 2>::fputil_normalize_9d48a(result)
}

#[inline]
pub unsafe fn quick_add_256(mut a: DyadicFloat<256, 4>, mut b: DyadicFloat<256, 4>) -> DyadicFloat<256, 4> {
    if BigInt::<256, 4>::is_zero(&raw const a.mantissa) {
        return b;
    }
    if BigInt::<256, 4>::is_zero(&raw const b.mantissa) {
        return a;
    }
    // Align exponents
    if a.exponent > b.exponent {
        DyadicFloat::<256, 4>::fputil_shift_right_u32_c65d5(&raw mut b, a.exponent.wrapping_sub(b.exponent) as u32);
    } else if b.exponent > a.exponent {
        DyadicFloat::<256, 4>::fputil_shift_right_u32_c65d5(&raw mut a, b.exponent.wrapping_sub(a.exponent) as u32);
    }
    rt::local!(result, DyadicFloat<256, 4>);
    DyadicFloat::<256, 4>::ctor::<{ BigInt::<256, 4>::__llvm_libc_cr_WORD_COUNT_d24bf }>(result);
    if op_eq(a.sign, b.sign) {
        // Addition
        (*result).sign = a.sign;
        (*result).exponent = a.exponent;
        (*result).mantissa = a.mantissa;
        if BigInt::<256, 4>::add_overflow(&raw mut (*result).mantissa, &raw const b.mantissa) != 0 {
            // Mantissa addition overflow.
            DyadicFloat::<256, 4>::fputil_shift_right_u32_c65d5(result, 1);
            *array::<4>::op_index(
                &raw mut (*result).mantissa.val,
                BigInt::<256, 4>::__llvm_libc_cr_WORD_COUNT_d24bf - 1,
            ) |= 1 << 63;
        }
        // Result is already normalized.
        return *result;
    }
    // Subtraction
    if op_ge::<256, 4, { BigInt::<256, 4>::__llvm_libc_cr_WORD_COUNT_d24bf }>(
        &raw const a.mantissa,
        &raw const b.mantissa,
    ) {
        (*result).sign = a.sign;
        (*result).exponent = a.exponent;
        (*result).mantissa = BigInt::<256, 4>::__llvm_libc_cr_op_sub_BigInt_256_0_ref_const_163ff(
            &raw const a.mantissa,
            &raw const b.mantissa,
        );
    } else {
        (*result).sign = b.sign;
        (*result).exponent = b.exponent;
        (*result).mantissa = BigInt::<256, 4>::__llvm_libc_cr_op_sub_BigInt_256_0_ref_const_163ff(
            &raw const b.mantissa,
            &raw const a.mantissa,
        );
    }
    *DyadicFloat::<256, 4>::fputil_normalize_37bcb(result)
}

/// Quick Mul - Slightly less accurate but efficient multiplication of 2 dyadic
/// floats with rounding toward 0 and then normalize the output:
///   result.exponent = a.exponent + b.exponent + Bits,
///   result.mantissa = quick_mul_hi(a.mantissa + b.mantissa)
///                   ~ (full product a.mantissa * b.mantissa) >> Bits.
/// The errors compared to the mathematical product is bounded by:
///   2 * errors of quick_mul_hi = 2 * (UInt<Bits>::WORD_COUNT - 1) in ULPs.
/// Assume inputs are normalized (by constructors or other functions) so that
/// we don't need to normalize the inputs again in this function.  If the
/// inputs are not normalized, the results might lose precision significantly.
#[inline]
pub unsafe fn quick_mul_128(a: *const DyadicFloat<128, 2>, b: *const DyadicFloat<128, 2>) -> DyadicFloat<128, 2> {
    rt::local!(result, DyadicFloat<128, 2>);
    DyadicFloat::<128, 2>::ctor::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(result);
    (*result).sign = if op_ne((*a).sign, (*b).sign) { Sign::NEG } else { Sign::POS };
    (*result).exponent = (*a).exponent.wrapping_add((*b).exponent).wrapping_add(128);
    if !(BigInt::<128, 2>::is_zero(&raw const (*a).mantissa) || BigInt::<128, 2>::is_zero(&raw const (*b).mantissa)) {
        (*result).mantissa = BigInt::<128, 2>::quick_mul_hi::<1>(&raw const (*a).mantissa, &raw const (*b).mantissa);
        // Check the leading bit directly, should be faster than using clz in
        // normalize().
        if (*array::<2>::op_index(
            &raw mut (*result).mantissa.val,
            BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 - 1,
        ))
        .wrapping_shr((WORD_SIZE - 1) as u32)
            == 0
        {
            DyadicFloat::<128, 2>::fputil_shift_left_u32_df56b(result, 1);
        }
    } else {
        {
            let mut t_1 = rt::room!(BigInt<128, 2>);
            BigInt::<128, 2>::ctor::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(&raw mut t_1, 0);
            (*result).mantissa = t_1;
        }
    }
    *result
}

#[inline]
pub unsafe fn quick_mul_256(a: *const DyadicFloat<256, 4>, b: *const DyadicFloat<256, 4>) -> DyadicFloat<256, 4> {
    rt::local!(result, DyadicFloat<256, 4>);
    DyadicFloat::<256, 4>::ctor::<{ BigInt::<256, 4>::__llvm_libc_cr_WORD_COUNT_d24bf }>(result);
    (*result).sign = if op_ne((*a).sign, (*b).sign) { Sign::NEG } else { Sign::POS };
    (*result).exponent = (*a).exponent.wrapping_add((*b).exponent).wrapping_add(256);
    if !(BigInt::<256, 4>::is_zero(&raw const (*a).mantissa) || BigInt::<256, 4>::is_zero(&raw const (*b).mantissa)) {
        (*result).mantissa = BigInt::<256, 4>::quick_mul_hi::<3>(&raw const (*a).mantissa, &raw const (*b).mantissa);
        // Check the leading bit directly, should be faster than using clz in
        // normalize().
        if (*array::<4>::op_index(
            &raw mut (*result).mantissa.val,
            BigInt::<256, 4>::__llvm_libc_cr_WORD_COUNT_d24bf - 1,
        ))
        .wrapping_shr((WORD_SIZE - 1) as u32)
            == 0
        {
            DyadicFloat::<256, 4>::fputil_shift_left_u32_0aa77(result, 1);
        }
    } else {
        {
            let mut t_1 = rt::room!(BigInt<256, 4>);
            BigInt::<256, 4>::ctor::<{ BigInt::<256, 4>::__llvm_libc_cr_WORD_COUNT_d24bf }>(&raw mut t_1, 0);
            (*result).mantissa = t_1;
        }
    }
    *result
}

/// Simple polynomial approximation.
#[inline]
pub unsafe fn multiply_add_128(
    a: *const DyadicFloat<128, 2>,
    b: *const DyadicFloat<128, 2>,
    c: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    quick_add_128(*c, quick_mul_128(a, b))
}
