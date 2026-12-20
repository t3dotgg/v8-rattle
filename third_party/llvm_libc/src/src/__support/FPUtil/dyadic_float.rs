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
    FPBits, FPLayoutIEEE754Binary32, FPLayoutIEEE754Binary64, FPRepImplIEEE754Binary64, FPRepSemIEEE754Binary64,
    FPStorage, FPType,
};
use crate::third_party::llvm_libc::src::src::__support::big_int::{
    BigInt, QuickMulHi, Shift, Shift_2, WORD_SIZE, bitand, countl_zero_bigint, ge,
};
use crate::third_party::llvm_libc::src::src::__support::sign::{Sign, eq, ne};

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
pub struct DyadicFloat<const BITS: usize, const N: usize> {
    pub sign: Sign,
    pub exponent: i32,
    pub mantissa: BigInt<BITS, N>,
}

impl<const BITS: usize, const N: usize> DyadicFloat<BITS, N> {
    #[inline]
    pub unsafe fn construct<const M: usize>(this: *mut Self) {
        (*this).sign = Sign::POS;
        (*this).exponent = 0;
        BigInt::<BITS, N>::construct_from_v::<M>(&raw mut (*this).mantissa, 0);
    }

    #[inline]
    pub unsafe fn construct_from_x<const M: usize>(this: *mut Self, x: f64)
    where
        array<N>: Shift,
    {
        (*this).sign = Sign::POS;
        (*this).exponent = 0;
        BigInt::<BITS, N>::construct_from_v::<M>(&raw mut (*this).mantissa, 0);
        let x_bits = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(x);
        (*this).sign = x_bits.base.base.base.sign();
        (*this).exponent = x_bits.base.get_explicit_exponent().wrapping_sub(FPLayoutIEEE754Binary64::FRACTION_LEN);
        {
            let mut t = rt::room::<BigInt<BITS, N>>();
            BigInt::<BITS, N>::construct_from_v_usize::<M>(&raw mut t, x_bits.base.base.get_explicit_mantissa());
            (*this).mantissa = t;
        }
        Self::normalize(this);
    }

    /// Normalizing the mantissa, bringing the leading 1 bit to the most
    /// significant bit.
    #[inline]
    pub unsafe fn normalize(this: *mut Self) -> *mut Self
    where
        array<N>: Shift,
    {
        if !BigInt::<BITS, N>::is_zero(&raw const (*this).mantissa) {
            let shift_length = countl_zero_bigint::<BITS, N>(&raw const (*this).mantissa);
            (*this).exponent = (*this).exponent.wrapping_sub(shift_length);
            BigInt::<BITS, N>::shl_assign(&raw mut (*this).mantissa, shift_length as usize);
        }
        this
    }

    /// Used for aligning exponents.  Output might not be normalized.
    #[inline]
    pub unsafe fn shift_left<const M: u32, const K: usize>(this: *mut Self, shift_length: u32) -> *mut Self
    where
        array<N>: Shift,
    {
        (*this).exponent = (*this).exponent.wrapping_sub(shift_length as i32);
        if shift_length < M {
            BigInt::<BITS, N>::shl_assign(&raw mut (*this).mantissa, shift_length as usize);
        } else {
            {
                let mut t = rt::room::<BigInt<BITS, N>>();
                BigInt::<BITS, N>::construct_from_v::<K>(&raw mut t, 0);
                (*this).mantissa = t;
            }
        }
        this
    }

    /// Used for aligning exponents.  Output might not be normalized.
    #[inline]
    pub unsafe fn shift_right<const M: u32, const K: usize>(this: *mut Self, shift_length: u32) -> *mut Self
    where
        array<N>: Shift_2,
    {
        (*this).exponent = (*this).exponent.wrapping_add(shift_length as i32);
        if shift_length < M {
            BigInt::<BITS, N>::shr_assign(&raw mut (*this).mantissa, shift_length as usize);
        } else {
            {
                let mut t = rt::room::<BigInt<BITS, N>>();
                BigInt::<BITS, N>::construct_from_v::<K>(&raw mut t, 0);
                (*this).mantissa = t;
            }
        }
        this
    }

    /// Assume that it is already normalized.
    /// Output is rounded correctly with respect to the current rounding mode.
    #[inline]
    pub unsafe fn as_(this: *const Self) -> f64
    where
        Self: FastAs,
    {
        <Self as FastAs>::fast_as(this)
    }

    #[inline]
    pub unsafe fn to_f64(this: *const Self) -> f64
    where
        Self: FastAs,
    {
        // ShouldSignalExceptions=
        Self::as_(this)
    }
}

impl DyadicFloat<128, 2> {
    #[inline]
    pub unsafe fn construct_from_x_f32(this: *mut Self, x: f32) {
        (*this).sign = Sign::POS;
        (*this).exponent = 0;
        BigInt::<128, 2>::construct_from_v::<{ BigInt::<128, 2>::WORD_COUNT }>(&raw mut (*this).mantissa, 0);
        let x_bits = <FPBits<f32, { FPType::IEEE754_Binary32 as i32 }>>::new(x);
        (*this).sign = x_bits.base.base.base.sign();
        (*this).exponent = x_bits.base.get_explicit_exponent().wrapping_sub(FPLayoutIEEE754Binary32::FRACTION_LEN);
        {
            let mut t = rt::room!(BigInt<128, 2>);
            BigInt::<128, 2>::construct_from_v_u32(&raw mut t, x_bits.base.base.get_explicit_mantissa());
            (*this).mantissa = t;
        }
        Self::normalize(this);
    }

    #[inline]
    pub unsafe fn construct_with_s(this: *mut Self, s: Sign, e: i32, m: BigInt<128, 2>) {
        (*this).sign = s;
        (*this).exponent = e;
        (*this).mantissa = m;
        Self::normalize(this);
    }

    #[inline]
    pub unsafe fn fast_as(this: *const Self) -> f64 {
        if BigInt::<128, 2>::is_zero(&raw const (*this).mantissa) {
            return FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&FPRepSemIEEE754Binary64::zero(
                (*this).sign,
            ));
        }
        // Assume that it is normalized, and output is also normal.
        let precision = (FPLayoutIEEE754Binary64::FRACTION_LEN + 1) as u32;
        let implicit_mask = FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::SIG_MASK
            - FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::FRACTION_MASK;
        let mut exp_hi = (*this).exponent.wrapping_add(
            (128 - 1 + FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS as usize) as i32,
        );
        if exp_hi > 2 * FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS {
            // Results overflow.
            return FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&FPRepSemIEEE754Binary64::inf(
                (*this).sign,
            ));
        }
        let mut denorm = false;
        let mut shift = (128 - (FPLayoutIEEE754Binary64::FRACTION_LEN + 1) as u32 as usize) as u32;
        if exp_hi <= 0 {
            // Output is denormal.
            denorm = true;
            shift = (128 - (FPLayoutIEEE754Binary64::FRACTION_LEN + 1) as u32 as usize
                + 1i32.wrapping_sub(exp_hi) as u32 as usize) as u32;
            exp_hi = FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS;
        }
        let exp_lo = exp_hi.wrapping_sub(precision as i32).wrapping_sub(1);
        let mut m_hi = rt::room!(BigInt<128, 2>);
        if shift as usize >= BigInt::<128, 2>::BITS {
            BigInt::<128, 2>::construct_from_v::<{ BigInt::<128, 2>::WORD_COUNT }>(&raw mut m_hi, 0);
        } else {
            m_hi = (*this).mantissa.shr(shift as usize);
        }
        let d_hi = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
            &FPRepImplIEEE754Binary64::create_value(
                (*this).sign,
                exp_hi as usize,
                (BigInt::<128, 2>::to_usize(&raw const m_hi)
                    & FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::SIG_MASK)
                    | implicit_mask,
            ),
        );
        let mut round_mask = rt::room!(BigInt<128, 2>);
        {
            let mut t = rt::room!(BigInt<128, 2>);
            if shift.wrapping_sub(1) as usize >= BigInt::<128, 2>::BITS {
                BigInt::<128, 2>::construct_from_v::<{ BigInt::<128, 2>::WORD_COUNT }>(&raw mut round_mask, 0);
            } else {
                BigInt::<128, 2>::construct_from_v::<{ BigInt::<128, 2>::WORD_COUNT }>(&raw mut t, 1);
                round_mask = t.shl(shift.wrapping_sub(1) as usize);
            }
        }
        let sticky_mask: BigInt<128, 2> = {
            let mut t = rt::room!(BigInt<128, 2>);
            BigInt::<128, 2>::construct_from_v::<{ BigInt::<128, 2>::WORD_COUNT }>(&raw mut t, 1);
            round_mask.sub(&raw mut t)
        };
        let round_bit = !BigInt::<128, 2>::is_zero(&bitand::<128, 2, { BigInt::<128, 2>::WORD_COUNT }>(
            &raw const (*this).mantissa,
            &raw const round_mask,
        ));
        let sticky_bit = !BigInt::<128, 2>::is_zero(&bitand::<128, 2, { BigInt::<128, 2>::WORD_COUNT }>(
            &raw const (*this).mantissa,
            &raw const sticky_mask,
        ));
        let round_and_sticky = round_bit as i32 * 2 + sticky_bit as i32;
        let mut d_lo = 0.0f64;
        if exp_lo <= 0 {
            // d_lo is denormal, but the output is normal.
            let scale_up_exponent: i32 = 1i32.wrapping_sub(exp_lo);
            let scale_up_factor = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
                &FPRepImplIEEE754Binary64::create_value(
                    Sign::POS,
                    FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS.wrapping_add(scale_up_exponent)
                        as usize,
                    implicit_mask,
                ),
            );
            let scale_down_factor = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
                &FPRepImplIEEE754Binary64::create_value(
                    Sign::POS,
                    FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS.wrapping_sub(scale_up_exponent)
                        as usize,
                    implicit_mask,
                ),
            );
            d_lo = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
                &FPRepImplIEEE754Binary64::create_value(
                    (*this).sign,
                    exp_lo.wrapping_add(scale_up_exponent) as usize,
                    implicit_mask,
                ),
            );
            return crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add(
                d_lo,
                round_and_sticky as f64,
                d_hi * scale_up_factor,
            ) * scale_down_factor;
        }
        d_lo = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
            &FPRepImplIEEE754Binary64::create_value((*this).sign, exp_lo as usize, implicit_mask),
        );
        // Still correct without FMA instructions if `d_lo` is not underflow.
        let r = crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add(
            d_lo,
            round_and_sticky as f64,
            d_hi,
        );
        if denorm {
            // Exponent before rounding is in denormal range, simply clear the
            // exponent field.
            let clear_exp = (exp_hi as usize) << FPLayoutIEEE754Binary64::SIG_LEN;
            let mut r_bits = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(r)
                .base
                .uintval()
                .wrapping_sub(clear_exp);
            if (r_bits & FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_MASK) == 0 {
                // Output is denormal after rounding, clear the implicit bit for
                // 80-bit long double.
                r_bits -= implicit_mask;
            }
            // Underflow exception and ERANGE are signaled when an unrounded result
            // in the denormal range is inexact, even if destination rounding rounds
            // it up to min_normal.
            return FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&FPBits::<
                f64,
                { FPType::IEEE754_Binary64 as i32 },
                usize,
            >::from_usize(
                r_bits
            ));
        }
        r
    }

    #[inline]
    pub unsafe fn neg(this: *const Self) -> Self {
        rt::local!(v = Self::construct_with_s((*this).sign.negate(), (*this).exponent, (*this).mantissa));
        *v
    }
}

impl DyadicFloat<256, 4> {
    #[inline]
    pub unsafe fn construct_with_s(this: *mut Self, s: Sign, e: i32, m: *const BigInt<256, 4>) {
        (*this).sign = s;
        (*this).exponent = e;
        (*this).mantissa = *m;
        Self::normalize(this);
    }

    #[inline]
    pub unsafe fn fast_as(this: *const Self) -> f64 {
        if BigInt::<256, 4>::is_zero(&raw const (*this).mantissa) {
            return FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&FPRepSemIEEE754Binary64::zero(
                (*this).sign,
            ));
        }
        // Assume that it is normalized, and output is also normal.
        let precision = (FPLayoutIEEE754Binary64::FRACTION_LEN + 1) as u32;
        let implicit_mask = FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::SIG_MASK
            - FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::FRACTION_MASK;
        let mut exp_hi = (*this).exponent.wrapping_add(
            (256 - 1 + FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS as usize) as i32,
        );
        if exp_hi > 2 * FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS {
            // Results overflow.
            return FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&FPRepSemIEEE754Binary64::inf(
                (*this).sign,
            ));
        }
        let mut denorm = false;
        let mut shift = (256 - (FPLayoutIEEE754Binary64::FRACTION_LEN + 1) as u32 as usize) as u32;
        if exp_hi <= 0 {
            // Output is denormal.
            denorm = true;
            shift = (256 - (FPLayoutIEEE754Binary64::FRACTION_LEN + 1) as u32 as usize
                + 1i32.wrapping_sub(exp_hi) as u32 as usize) as u32;
            exp_hi = FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS;
        }
        let exp_lo = exp_hi.wrapping_sub(precision as i32).wrapping_sub(1);
        let mut m_hi = rt::room!(BigInt<256, 4>);
        if shift as usize >= BigInt::<256, 4>::BITS {
            BigInt::<256, 4>::construct_from_v::<{ BigInt::<256, 4>::WORD_COUNT }>(&raw mut m_hi, 0);
        } else {
            m_hi = BigInt::<256, 4>::shr(&raw const (*this).mantissa, shift as usize);
        }
        let d_hi = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
            &FPRepImplIEEE754Binary64::create_value(
                (*this).sign,
                exp_hi as usize,
                (BigInt::<256, 4>::to_usize(&raw const m_hi)
                    & FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::SIG_MASK)
                    | implicit_mask,
            ),
        );
        let mut round_mask = rt::room!(BigInt<256, 4>);
        {
            let mut t = rt::room!(BigInt<256, 4>);
            if shift.wrapping_sub(1) as usize >= BigInt::<256, 4>::BITS {
                BigInt::<256, 4>::construct_from_v::<{ BigInt::<256, 4>::WORD_COUNT }>(&raw mut round_mask, 0);
            } else {
                BigInt::<256, 4>::construct_from_v::<{ BigInt::<256, 4>::WORD_COUNT }>(&raw mut t, 1);
                round_mask = BigInt::<256, 4>::shl(&raw mut t, shift.wrapping_sub(1) as usize);
            }
        }
        let sticky_mask: BigInt<256, 4> = {
            let mut t = rt::room!(BigInt<256, 4>);
            BigInt::<256, 4>::construct_from_v::<{ BigInt::<256, 4>::WORD_COUNT }>(&raw mut t, 1);
            BigInt::<256, 4>::sub(&raw const round_mask, &raw mut t)
        };
        let round_bit = !BigInt::<256, 4>::is_zero(&bitand::<256, 4, { BigInt::<256, 4>::WORD_COUNT }>(
            &raw const (*this).mantissa,
            &raw const round_mask,
        ));
        let sticky_bit = !BigInt::<256, 4>::is_zero(&bitand::<256, 4, { BigInt::<256, 4>::WORD_COUNT }>(
            &raw const (*this).mantissa,
            &raw const sticky_mask,
        ));
        let round_and_sticky = round_bit as i32 * 2 + sticky_bit as i32;
        let mut d_lo = 0.0f64;
        if exp_lo <= 0 {
            // d_lo is denormal, but the output is normal.
            let scale_up_exponent: i32 = 1i32.wrapping_sub(exp_lo);
            let scale_up_factor = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
                &FPRepImplIEEE754Binary64::create_value(
                    Sign::POS,
                    FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS.wrapping_add(scale_up_exponent)
                        as usize,
                    implicit_mask,
                ),
            );
            let scale_down_factor = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
                &FPRepImplIEEE754Binary64::create_value(
                    Sign::POS,
                    FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS.wrapping_sub(scale_up_exponent)
                        as usize,
                    implicit_mask,
                ),
            );
            d_lo = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
                &FPRepImplIEEE754Binary64::create_value(
                    (*this).sign,
                    exp_lo.wrapping_add(scale_up_exponent) as usize,
                    implicit_mask,
                ),
            );
            return crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add(
                d_lo,
                round_and_sticky as f64,
                d_hi * scale_up_factor,
            ) * scale_down_factor;
        }
        d_lo = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
            &FPRepImplIEEE754Binary64::create_value((*this).sign, exp_lo as usize, implicit_mask),
        );
        // Still correct without FMA instructions if `d_lo` is not underflow.
        let r = crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add(
            d_lo,
            round_and_sticky as f64,
            d_hi,
        );
        if denorm {
            // Exponent before rounding is in denormal range, simply clear the
            // exponent field.
            let clear_exp = (exp_hi as usize) << FPLayoutIEEE754Binary64::SIG_LEN;
            let mut r_bits = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(r)
                .base
                .uintval()
                .wrapping_sub(clear_exp);
            if (r_bits & FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_MASK) == 0 {
                // Output is denormal after rounding, clear the implicit bit for
                // 80-bit long double.
                r_bits -= implicit_mask;
            }
            // Underflow exception and ERANGE are signaled when an unrounded result
            // in the denormal range is inexact, even if destination rounding rounds
            // it up to min_normal.
            return FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&FPBits::<
                f64,
                { FPType::IEEE754_Binary64 as i32 },
                usize,
            >::from_usize(
                r_bits
            ));
        }
        r
    }

    #[inline]
    pub unsafe fn neg(this: *const Self) -> Self {
        rt::local!(v = Self::construct_with_s((*this).sign.negate(), (*this).exponent, &raw const (*this).mantissa));
        *v
    }
}

rt::forward!(DyadicFloat<128, 2> as FastAs: fast_as(this: *const Self) -> f64 = DyadicFloat::<128, 2>::fast_as);
rt::forward!(DyadicFloat<256, 4> as FastAs: fast_as(this: *const Self) -> f64 = DyadicFloat::<256, 4>::fast_as);

pub trait FastAs: Sized {
    unsafe fn fast_as(this: *const Self) -> f64;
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
        DyadicFloat::<128, 2>::shift_right::<128, { BigInt::<128, 2>::WORD_COUNT }>(
            &raw mut b,
            a.exponent.wrapping_sub(b.exponent) as u32,
        );
    } else if b.exponent > a.exponent {
        DyadicFloat::<128, 2>::shift_right::<128, { BigInt::<128, 2>::WORD_COUNT }>(
            &raw mut a,
            b.exponent.wrapping_sub(a.exponent) as u32,
        );
    }
    rt::local!(DyadicFloat<128, 2>, result = DyadicFloat::<128, 2>::construct::<{ BigInt::<128, 2>::WORD_COUNT }>());
    if eq(a.sign, b.sign) {
        // Addition
        (*result).sign = a.sign;
        (*result).exponent = a.exponent;
        (*result).mantissa = a.mantissa;
        if BigInt::<128, 2>::add_overflow(&raw mut (*result).mantissa, &raw const b.mantissa) != 0 {
            // Mantissa addition overflow.
            DyadicFloat::<128, 2>::shift_right::<128, { BigInt::<128, 2>::WORD_COUNT }>(result, 1);
            *array::<2>::index_mut(&raw mut (*result).mantissa.val, BigInt::<128, 2>::WORD_COUNT - 1) |= 1 << 63;
        }
        // Result is already normalized.
        return *result;
    }
    // Subtraction
    if ge::<128, 2, { BigInt::<128, 2>::WORD_COUNT }>(&raw const a.mantissa, &raw const b.mantissa) {
        (*result).sign = a.sign;
        (*result).exponent = a.exponent;
        (*result).mantissa = a.mantissa.sub_copy(&raw const b.mantissa);
    } else {
        (*result).sign = b.sign;
        (*result).exponent = b.exponent;
        (*result).mantissa = b.mantissa.sub_copy(&raw const a.mantissa);
    }
    *DyadicFloat::<128, 2>::normalize(result)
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
        DyadicFloat::<256, 4>::shift_right::<256, { BigInt::<256, 4>::WORD_COUNT }>(
            &raw mut b,
            a.exponent.wrapping_sub(b.exponent) as u32,
        );
    } else if b.exponent > a.exponent {
        DyadicFloat::<256, 4>::shift_right::<256, { BigInt::<256, 4>::WORD_COUNT }>(
            &raw mut a,
            b.exponent.wrapping_sub(a.exponent) as u32,
        );
    }
    rt::local!(DyadicFloat<256, 4>, result = DyadicFloat::<256, 4>::construct::<{ BigInt::<256, 4>::WORD_COUNT }>());
    if eq(a.sign, b.sign) {
        // Addition
        (*result).sign = a.sign;
        (*result).exponent = a.exponent;
        (*result).mantissa = a.mantissa;
        if BigInt::<256, 4>::add_overflow(&raw mut (*result).mantissa, &raw const b.mantissa) != 0 {
            // Mantissa addition overflow.
            DyadicFloat::<256, 4>::shift_right::<256, { BigInt::<256, 4>::WORD_COUNT }>(result, 1);
            *array::<4>::index_mut(&raw mut (*result).mantissa.val, BigInt::<256, 4>::WORD_COUNT - 1) |= 1 << 63;
        }
        // Result is already normalized.
        return *result;
    }
    // Subtraction
    if ge::<256, 4, { BigInt::<256, 4>::WORD_COUNT }>(&raw const a.mantissa, &raw const b.mantissa) {
        (*result).sign = a.sign;
        (*result).exponent = a.exponent;
        (*result).mantissa = BigInt::<256, 4>::sub_copy(&raw const a.mantissa, &raw const b.mantissa);
    } else {
        (*result).sign = b.sign;
        (*result).exponent = b.exponent;
        (*result).mantissa = BigInt::<256, 4>::sub_copy(&raw const b.mantissa, &raw const a.mantissa);
    }
    *DyadicFloat::<256, 4>::normalize(result)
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
pub unsafe fn quick_mul<const BITS: usize, const N: usize, const M: usize, const K: i32, const L: u32>(
    a: *const DyadicFloat<BITS, N>,
    b: *const DyadicFloat<BITS, N>,
) -> DyadicFloat<BITS, N>
where
    *mut array<N>: QuickMulHi<N>,
    array<N>: Shift,
{
    rt::local!(DyadicFloat<BITS, N>, result = DyadicFloat::<BITS, N>::construct::<M>());
    (*result).sign = if ne((*a).sign, (*b).sign) { Sign::NEG } else { Sign::POS };
    (*result).exponent = (*a).exponent.wrapping_add((*b).exponent).wrapping_add(K);
    if !(BigInt::<BITS, N>::is_zero(&raw const (*a).mantissa) || BigInt::<BITS, N>::is_zero(&raw const (*b).mantissa)) {
        (*result).mantissa = BigInt::<BITS, N>::quick_mul_hi(&raw const (*a).mantissa, &raw const (*b).mantissa);
        // Check the leading bit directly, should be faster than using clz in
        // normalize().
        if *array::<N>::index_mut(&raw mut (*result).mantissa.val, M - 1) >> (WORD_SIZE - 1) == 0 {
            DyadicFloat::<BITS, N>::shift_left::<L, M>(result, 1);
        }
    } else {
        {
            let mut t = rt::room::<BigInt<BITS, N>>();
            BigInt::<BITS, N>::construct_from_v::<M>(&raw mut t, 0);
            (*result).mantissa = t;
        }
    }
    *result
}

/// Simple polynomial approximation.
#[inline]
pub unsafe fn multiply_add(
    a: *const DyadicFloat<128, 2>,
    b: *const DyadicFloat<128, 2>,
    c: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    quick_add_128(*c, quick_mul::<128, 2, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(a, b))
}
