//===-- A class to store high precision floating point numbers --*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/FPUtil/dyadic_float.h

use crate::third_party::llvm_libc::src::src::__support::sign;
use crate::third_party::llvm_libc::src::src::__support::CPP::array::array;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{
    BiasedExponent_2, FPBits, FPLayoutIEEE754Binary64, FPRepImplIEEE754Binary64, FPRepSem, FPRepSemIEEE754Binary64,
    FPStorage, FPType, IsZero, New,
};
use crate::third_party::llvm_libc::src::src::__support::big_int::{
    BigInt, QuickMulHi, Shift, Shift_2, WORD_SIZE, bitand, countl_zero_bigint, ge,
};
use crate::third_party::llvm_libc::src::src::__support::sign::{eq, ne};
use rt::{Place as _, Ptr, Text as _};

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
    pub sign: sign::Sign,
    pub exponent: i32,
    pub mantissa: BigInt<BITS, N>,
}

impl<const BITS: usize, const N: usize> DyadicFloat<BITS, N> {
    #[inline]
    pub unsafe fn construct<const M: usize>(&self) {
        self.m().sign = sign::Sign::POS;
        self.m().exponent = 0;
        self.mantissa.construct_from_value::<M>(0);
    }

    #[inline]
    pub unsafe fn construct_from_value<
        T: Copy,
        const M: usize,
        const K: i32,
        U: Copy,
        const L: i32,
        const N2: i32,
        const N2_2: usize,
    >(
        &self,
        x: T,
    ) where
        FPStorage<K, U>: New + Sign + BiasedExponent_2<K>,
        FPRepSem<K, FPBits<T, K, U>, U>: IsZero + GetExplicitMantissa<U>,
        BigInt<BITS, N>: Construct<U, N2_2>,
        array<N>: Shift,
    {
        self.m().sign = sign::Sign::POS;
        self.m().exponent = 0;
        self.mantissa.construct_from_value::<M>(0);
        let x_bits = FPBits::<T, K, U>::new(x);
        self.m().sign = <FPStorage<K, U> as Sign>::sign(&x_bits);
        self.m().exponent = x_bits.get_explicit_exponent::<L>().wrapping_sub(N2);
        {
            let t = rt::room::<BigInt<BITS, N>>();
            <BigInt<BITS, N> as Construct<U, N2_2>>::construct(
                &t,
                <FPRepSem<K, FPBits<T, K, U>, U> as GetExplicitMantissa<U>>::get_explicit_mantissa(&x_bits),
            );
            self.m().mantissa = t;
        }
        self.normalize();
    }

    /// Normalizing the mantissa, bringing the leading 1 bit to the most
    /// significant bit.
    #[inline]
    pub unsafe fn normalize(&self) -> Ptr<Self>
    where
        array<N>: Shift,
    {
        if !self.mantissa.is_zero() {
            let shift_length = countl_zero_bigint(self.mantissa.p());
            self.m().exponent = self.exponent.wrapping_sub(shift_length);
            self.mantissa.shl_assign(shift_length as usize);
        }
        self.p()
    }

    /// Used for aligning exponents.  Output might not be normalized.
    #[inline]
    pub unsafe fn shift_left<const M: u32, const K: usize>(&self, shift_length: u32) -> Ptr<Self>
    where
        array<N>: Shift,
    {
        self.m().exponent = self.exponent.wrapping_sub(shift_length as i32);
        if shift_length < M {
            self.mantissa.shl_assign(shift_length as usize);
        } else {
            let t = rt::room::<BigInt<BITS, N>>();
            t.construct_from_value::<K>(0);
            self.m().mantissa = t;
        }
        self.p()
    }

    /// Used for aligning exponents.  Output might not be normalized.
    #[inline]
    pub unsafe fn shift_right<const M: u32, const K: usize>(&self, shift_length: u32) -> Ptr<Self>
    where
        array<N>: Shift_2,
    {
        self.m().exponent = self.exponent.wrapping_add(shift_length as i32);
        if shift_length < M {
            self.mantissa.shr_assign(shift_length as usize);
        } else {
            let t = rt::room::<BigInt<BITS, N>>();
            t.construct_from_value::<K>(0);
            self.m().mantissa = t;
        }
        self.p()
    }

    /// Assume that it is already normalized.
    /// Output is rounded correctly with respect to the current rounding mode.
    #[inline]
    pub unsafe fn as_(&self) -> f64
    where
        Self: FastAs,
    {
        <Self as FastAs>::fast_as(self)
    }

    #[inline]
    pub unsafe fn to_value(&self) -> f64
    where
        Self: FastAs,
    {
        // ShouldSignalExceptions=
        self.as_()
    }
}

impl DyadicFloat<128, 2> {
    #[inline]
    pub unsafe fn construct_with_sign(&self, s: sign::Sign, e: i32, m: BigInt<128, 2>) {
        self.m().sign = s;
        self.m().exponent = e;
        self.m().mantissa = m;
        self.normalize();
    }

    #[inline]
    pub unsafe fn fast_as(&self) -> f64 {
        if self.mantissa.is_zero() {
            return FPRepSemIEEE754Binary64::zero(self.sign).get_val();
        }
        // Assume that it is normalized, and output is also normal.
        let precision = (FPLayoutIEEE754Binary64::FRACTION_LEN + 1) as u32;
        let implicit_mask = FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::SIG_MASK
            - FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::FRACTION_MASK;
        let mut exp_hi = self.exponent.wrapping_add(
            (128 - 1 + FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS as usize) as i32,
        );
        if exp_hi > 2 * FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS {
            // Results overflow.
            return FPRepSemIEEE754Binary64::inf(self.sign).get_val();
        }
        let mut denorm = false;
        let mut shift = (128 - (FPLayoutIEEE754Binary64::FRACTION_LEN + 1) as u32 as usize) as u32;
        if exp_hi <= 0 {
            // Output is denormal.
            denorm = true;
            shift = (128 - (FPLayoutIEEE754Binary64::FRACTION_LEN + 1) as u32 as usize)
                .wrapping_add(1i32.wrapping_sub(exp_hi) as u32 as usize) as u32;
            exp_hi = FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS;
        }
        let exp_lo = exp_hi.wrapping_sub(precision as i32).wrapping_sub(1);
        let mut m_hi = rt::room!(BigInt<128, 2>);
        if shift as usize >= BigInt::<128, 2>::BITS {
            m_hi.construct_from_value::<{ BigInt::<128, 2>::WORD_COUNT }>(0);
        } else {
            m_hi = self.mantissa.shr(shift as usize);
        }
        let d_hi = FPRepImplIEEE754Binary64::create_value(
            self.sign,
            exp_hi as usize,
            (m_hi.to_value() & FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::SIG_MASK) | implicit_mask,
        )
        .get_val();
        let mut round_mask = rt::room!(BigInt<128, 2>);
        {
            let mut t = rt::room!(BigInt<128, 2>);
            if shift.wrapping_sub(1) as usize >= BigInt::<128, 2>::BITS {
                round_mask.construct_from_value::<{ BigInt::<128, 2>::WORD_COUNT }>(0);
            } else {
                t.construct_from_value::<{ BigInt::<128, 2>::WORD_COUNT }>(1);
                round_mask = t.shl(shift.wrapping_sub(1) as usize);
            }
        }
        let sticky_mask: BigInt<128, 2> = {
            let mut t = rt::room!(BigInt<128, 2>);
            t.construct_from_value::<{ BigInt::<128, 2>::WORD_COUNT }>(1);
            round_mask.sub(t.p())
        };
        let round_bit = !bitand::<_, _, { BigInt::<128, 2>::WORD_COUNT }>(self.mantissa.p(), round_mask.p()).is_zero();
        let sticky_bit =
            !bitand::<_, _, { BigInt::<128, 2>::WORD_COUNT }>(self.mantissa.p(), sticky_mask.p()).is_zero();
        let round_and_sticky = round_bit as i32 * 2 + sticky_bit as i32;
        let mut d_lo = 0.0f64;
        if exp_lo <= 0 {
            // d_lo is denormal, but the output is normal.
            let scale_up_exponent: i32 = 1i32.wrapping_sub(exp_lo);
            let scale_up_factor = FPRepImplIEEE754Binary64::create_value(
                sign::Sign::POS,
                FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS.wrapping_add(scale_up_exponent)
                    as usize,
                implicit_mask,
            )
            .get_val();
            let scale_down_factor = FPRepImplIEEE754Binary64::create_value(
                sign::Sign::POS,
                FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS.wrapping_sub(scale_up_exponent)
                    as usize,
                implicit_mask,
            )
            .get_val();
            d_lo = FPRepImplIEEE754Binary64::create_value(
                self.sign,
                exp_lo.wrapping_add(scale_up_exponent) as usize,
                implicit_mask,
            )
            .get_val();
            return crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add(
                d_lo,
                round_and_sticky as f64,
                d_hi * scale_up_factor,
            ) * scale_down_factor;
        }
        d_lo = FPRepImplIEEE754Binary64::create_value(self.sign, exp_lo as usize, implicit_mask).get_val();
        // Still correct without FMA instructions if `d_lo` is not underflow.
        let r = crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add(
            d_lo,
            round_and_sticky as f64,
            d_hi,
        );
        if denorm {
            // Exponent before rounding is in denormal range, simply clear the
            // exponent field.
            let clear_exp = (exp_hi as usize).wrapping_shl(FPLayoutIEEE754Binary64::SIG_LEN as u32);
            let mut r_bits =
                FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(r).uintval().wrapping_sub(clear_exp);
            if (r_bits & FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_MASK) == 0 {
                // Output is denormal after rounding, clear the implicit bit for
                // 80-bit long double.
                r_bits = r_bits.wrapping_sub(implicit_mask);
            }
            // Underflow exception and ERANGE are signaled when an unrounded result
            // in the denormal range is inexact, even if destination rounding rounds
            // it up to min_normal.
            return FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::from_usize(r_bits).get_val();
        }
        r
    }

    #[inline]
    pub unsafe fn neg(&self) -> Self {
        rt::local!(v = Self::construct_with_sign(self.sign.negate(), self.exponent, self.mantissa));
        *v
    }
}

impl DyadicFloat<256, 4> {
    #[inline]
    pub unsafe fn construct_with_sign(&self, s: sign::Sign, e: i32, m: Ptr<BigInt<256, 4>>) {
        self.m().sign = s;
        self.m().exponent = e;
        self.m().mantissa = *m;
        self.normalize();
    }

    #[inline]
    pub unsafe fn fast_as(&self) -> f64 {
        if self.mantissa.is_zero() {
            return FPRepSemIEEE754Binary64::zero(self.sign).get_val();
        }
        // Assume that it is normalized, and output is also normal.
        let precision = (FPLayoutIEEE754Binary64::FRACTION_LEN + 1) as u32;
        let implicit_mask = FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::SIG_MASK
            - FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::FRACTION_MASK;
        let mut exp_hi = self.exponent.wrapping_add(
            (256 - 1 + FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS as usize) as i32,
        );
        if exp_hi > 2 * FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS {
            // Results overflow.
            return FPRepSemIEEE754Binary64::inf(self.sign).get_val();
        }
        let mut denorm = false;
        let mut shift = (256 - (FPLayoutIEEE754Binary64::FRACTION_LEN + 1) as u32 as usize) as u32;
        if exp_hi <= 0 {
            // Output is denormal.
            denorm = true;
            shift = (256 - (FPLayoutIEEE754Binary64::FRACTION_LEN + 1) as u32 as usize)
                .wrapping_add(1i32.wrapping_sub(exp_hi) as u32 as usize) as u32;
            exp_hi = FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS;
        }
        let exp_lo = exp_hi.wrapping_sub(precision as i32).wrapping_sub(1);
        let mut m_hi = rt::room!(BigInt<256, 4>);
        if shift as usize >= BigInt::<256, 4>::BITS {
            m_hi.construct_from_value::<{ BigInt::<256, 4>::WORD_COUNT }>(0);
        } else {
            m_hi = self.mantissa.shr(shift as usize);
        }
        let d_hi = FPRepImplIEEE754Binary64::create_value(
            self.sign,
            exp_hi as usize,
            (m_hi.to_value() & FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::SIG_MASK) | implicit_mask,
        )
        .get_val();
        let mut round_mask = rt::room!(BigInt<256, 4>);
        {
            let mut t = rt::room!(BigInt<256, 4>);
            if shift.wrapping_sub(1) as usize >= BigInt::<256, 4>::BITS {
                round_mask.construct_from_value::<{ BigInt::<256, 4>::WORD_COUNT }>(0);
            } else {
                t.construct_from_value::<{ BigInt::<256, 4>::WORD_COUNT }>(1);
                round_mask = t.shl(shift.wrapping_sub(1) as usize);
            }
        }
        let sticky_mask: BigInt<256, 4> = {
            let mut t = rt::room!(BigInt<256, 4>);
            round_mask.sub({
                t.construct_from_value::<{ BigInt::<256, 4>::WORD_COUNT }>(1);
                t.p()
            })
        };
        let round_bit = !bitand::<_, _, { BigInt::<256, 4>::WORD_COUNT }>(self.mantissa.p(), round_mask.p()).is_zero();
        let sticky_bit =
            !bitand::<_, _, { BigInt::<256, 4>::WORD_COUNT }>(self.mantissa.p(), sticky_mask.p()).is_zero();
        let round_and_sticky = round_bit as i32 * 2 + sticky_bit as i32;
        let mut d_lo = 0.0f64;
        if exp_lo <= 0 {
            // d_lo is denormal, but the output is normal.
            let scale_up_exponent: i32 = 1i32.wrapping_sub(exp_lo);
            let scale_up_factor = FPRepImplIEEE754Binary64::create_value(
                sign::Sign::POS,
                FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS.wrapping_add(scale_up_exponent)
                    as usize,
                implicit_mask,
            )
            .get_val();
            let scale_down_factor = FPRepImplIEEE754Binary64::create_value(
                sign::Sign::POS,
                FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS.wrapping_sub(scale_up_exponent)
                    as usize,
                implicit_mask,
            )
            .get_val();
            d_lo = FPRepImplIEEE754Binary64::create_value(
                self.sign,
                exp_lo.wrapping_add(scale_up_exponent) as usize,
                implicit_mask,
            )
            .get_val();
            return crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add(
                d_lo,
                round_and_sticky as f64,
                d_hi * scale_up_factor,
            ) * scale_down_factor;
        }
        d_lo = FPRepImplIEEE754Binary64::create_value(self.sign, exp_lo as usize, implicit_mask).get_val();
        // Still correct without FMA instructions if `d_lo` is not underflow.
        let r = crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add(
            d_lo,
            round_and_sticky as f64,
            d_hi,
        );
        if denorm {
            // Exponent before rounding is in denormal range, simply clear the
            // exponent field.
            let clear_exp = (exp_hi as usize).wrapping_shl(FPLayoutIEEE754Binary64::SIG_LEN as u32);
            let mut r_bits =
                FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(r).uintval().wrapping_sub(clear_exp);
            if (r_bits & FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_MASK) == 0 {
                // Output is denormal after rounding, clear the implicit bit for
                // 80-bit long double.
                r_bits = r_bits.wrapping_sub(implicit_mask);
            }
            // Underflow exception and ERANGE are signaled when an unrounded result
            // in the denormal range is inexact, even if destination rounding rounds
            // it up to min_normal.
            return FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::from_usize(r_bits).get_val();
        }
        r
    }

    #[inline]
    pub unsafe fn neg(&self) -> Self {
        rt::local!(v = Self::construct_with_sign(self.sign.negate(), self.exponent, self.mantissa.p()));
        *v
    }
}

pub trait Sign: Sized {
    unsafe fn sign(&self) -> sign::Sign;
}

pub trait GetExplicitMantissa<T>: Sized {
    unsafe fn get_explicit_mantissa(&self) -> T;
}

pub trait Construct<T, const N: usize>: Sized {
    unsafe fn construct(&self, v: T);
}

rt::forward!(DyadicFloat<128, 2> as FastAs: fast_as(&self) -> f64 = Self::fast_as);
rt::forward!(DyadicFloat<256, 4> as FastAs: fast_as(&self) -> f64 = Self::fast_as);

pub trait FastAs: Sized {
    unsafe fn fast_as(&self) -> f64;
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
pub unsafe fn quick_add<const BITS: usize, const N: usize, const M: u32, const K: usize>(
    a: DyadicFloat<BITS, N>,
    b: DyadicFloat<BITS, N>,
) -> DyadicFloat<BITS, N>
where
    array<N>: Shift_2 + Shift,
    BigInt<BITS, N>: Sub,
{
    if a.mantissa.is_zero() {
        return b;
    }
    if b.mantissa.is_zero() {
        return a;
    }
    // Align exponents
    if a.exponent > b.exponent {
        b.shift_right::<M, K>(a.exponent.wrapping_sub(b.exponent) as u32);
    } else if b.exponent > a.exponent {
        a.shift_right::<M, K>(b.exponent.wrapping_sub(a.exponent) as u32);
    }
    rt::local!(DyadicFloat<BITS, N>, result = DyadicFloat::<BITS, N>::construct::<K>());
    if eq(a.sign, b.sign) {
        // Addition
        result.m().sign = a.sign;
        result.m().exponent = a.exponent;
        result.m().mantissa = a.mantissa;
        if result.mantissa.add_overflow(b.mantissa.p()) != 0 {
            // Mantissa addition overflow.
            result.shift_right::<M, K>(1);
            *result.mantissa.val.index_mut(K - 1).m() |= 1 << 63;
        }
        // Result is already normalized.
        return *result;
    }
    // Subtraction
    if ge::<_, _, K>(a.mantissa.p(), b.mantissa.p()) {
        result.m().sign = a.sign;
        result.m().exponent = a.exponent;
        result.m().mantissa = <BigInt<BITS, N> as Sub>::sub(&a.mantissa, b.mantissa.p());
    } else {
        result.m().sign = b.sign;
        result.m().exponent = b.exponent;
        result.m().mantissa = <BigInt<BITS, N> as Sub>::sub(&b.mantissa, a.mantissa.p());
    }
    *result.normalize()
}

pub trait Sub: Sized {
    unsafe fn sub(&self, other: Ptr<Self>) -> Self;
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
    a: Ptr<DyadicFloat<BITS, N>>,
    b: Ptr<DyadicFloat<BITS, N>>,
) -> DyadicFloat<BITS, N>
where
    Ptr<array<N>>: QuickMulHi,
    array<N>: Shift,
{
    rt::local!(DyadicFloat<BITS, N>, result = DyadicFloat::<BITS, N>::construct::<M>());
    result.m().sign = if ne(a.sign, b.sign) { sign::Sign::NEG } else { sign::Sign::POS };
    result.m().exponent = a.exponent.wrapping_add(b.exponent).wrapping_add(K);
    if !(a.mantissa.is_zero() || b.mantissa.is_zero()) {
        result.m().mantissa = a.mantissa.quick_mul_hi(b.mantissa.p());
        // Check the leading bit directly, should be faster than using clz in
        // normalize().
        if (*result.mantissa.val.index_mut(M - 1)).wrapping_shr((WORD_SIZE - 1) as u32) == 0 {
            result.shift_left::<L, M>(1);
        }
    } else {
        let t = rt::room::<BigInt<BITS, N>>();
        t.construct_from_value::<M>(0);
        result.m().mantissa = t;
    }
    *result
}

/// Simple polynomial approximation.
#[inline]
pub unsafe fn multiply_add(
    a: Ptr<DyadicFloat<128, 2>>,
    b: Ptr<DyadicFloat<128, 2>>,
    c: Ptr<DyadicFloat<128, 2>>,
) -> DyadicFloat<128, 2> {
    quick_add::<_, _, 128, { BigInt::<128, 2>::WORD_COUNT }>(
        *c,
        quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(a, b),
    )
}
