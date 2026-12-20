//===-- Abstract class for bit manipulation of float numbers. ---*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/FPUtil/FPBits.h

use crate::third_party::llvm_libc::src::src::__support::CPP::bit::{
    bit_cast_f64_usize, bit_cast_u32_f32, bit_cast_usize_f64,
};
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPLayout_1 {
    pub _empty: u8,
}

impl FPLayout_1 {
    pub const EXP_LEN: i32 = 8;

    pub const SIG_LEN: i32 = 23;

    pub const FRACTION_LEN: i32 = Self::SIG_LEN;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPLayout_2 {
    pub _empty: u8,
}

impl FPLayout_2 {
    pub const EXP_LEN: i32 = 11;

    pub const SIG_LEN: i32 = 52;

    pub const FRACTION_LEN: i32 = Self::SIG_LEN;
}

// FPStorage derives useful constants from the FPLayout above.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPStorage_1 {
    // The floating point number representation as an unsigned integer.
    pub bits: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPStorage_2 {
    // The floating point number representation as an unsigned integer.
    pub bits: usize,
}

impl FPStorage_1 {
    pub const EXP_BIAS: i32 = ((1u32 << (FPLayout_1::EXP_LEN as u32 - 1)) - 1) as i32;
}

impl FPStorage_2 {
    pub const EXP_BIAS: i32 = ((1u32 << (FPLayout_2::EXP_LEN as u32 - 1)) - 1) as i32;
}

impl FPStorage_1 {
    pub const SIG_MASK: u32 = 0x7fffff;
}

impl FPStorage_2 {
    pub const SIG_MASK: usize = 0xfffffffffffff;
}

impl FPStorage_1 {
    pub const EXP_MASK: u32 = 0x7f800000;
}

impl FPStorage_2 {
    pub const EXP_MASK: usize = 0x7ff0000000000000;
}

impl FPStorage_1 {
    pub const SIGN_MASK: u32 = 2147483648;
}

impl FPStorage_2 {
    pub const SIGN_MASK: usize = 9223372036854775808;
}

impl FPStorage_1 {
    pub const EXP_SIG_MASK: u32 = 0x7fffffff;
}

impl FPStorage_2 {
    pub const EXP_SIG_MASK: usize = 0x7fffffffffffffff;

    pub const FP_MASK: usize = usize::MAX;

    pub const FRACTION_MASK: usize = 0xfffffffffffff;

    #[inline]
    pub unsafe fn merge(a: usize, b: usize, mask: usize) -> usize {
        // https://graphics.stanford.edu/~seander/bithacks.html#MaskedMerge
        a ^ ((a ^ b) & mask)
    }
}

// A stongly typed integer that prevents mixing and matching integers with
// different semantics.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPStorage_1_TypedInt_i32 {
    pub value: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPStorage_1_TypedInt_u32 {
    pub value: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPStorage_2_TypedInt_i32 {
    pub value: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPStorage_2_TypedInt_u32 {
    pub value: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPStorage_2_TypedInt_usize {
    pub value: usize,
}

impl FPStorage_1_TypedInt_i32 {
    #[inline]
    pub unsafe fn new(value: i32) -> Self { Self { value } }
}

impl FPStorage_1_TypedInt_u32 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value } }
}

impl FPStorage_2_TypedInt_i32 {
    #[inline]
    pub unsafe fn new(value: i32) -> Self { Self { value } }
}

impl FPStorage_2_TypedInt_u32 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value } }
}

impl FPStorage_2_TypedInt_usize {
    #[inline]
    pub unsafe fn new(value: usize) -> Self { Self { value } }
}

impl FPStorage_1_TypedInt_i32 {
    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.value }
}

impl FPStorage_2_TypedInt_i32 {
    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.value }
}

impl FPStorage_2_TypedInt_u32 {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.value }
}

impl FPStorage_1_TypedInt_u32 {
    #[inline]
    pub unsafe fn to_storage_type(self) -> u32 { self.value }
}

impl FPStorage_2_TypedInt_u32 {
    #[inline]
    pub unsafe fn to_storage_type(self) -> usize { self.value as usize }
}

impl FPStorage_2_TypedInt_usize {
    #[inline]
    pub unsafe fn to_storage_type(self) -> usize { self.value }
}

#[inline]
pub unsafe fn internal_op_eq_TypedInt_i32_TypedInt_i32_332e5(
    a: FPStorage_2_TypedInt_i32,
    b: FPStorage_2_TypedInt_i32,
) -> bool {
    a.value == b.value
}

#[inline]
pub unsafe fn internal_op_eq_TypedInt_i32_TypedInt_i32_0325f(
    a: FPStorage_1_TypedInt_i32,
    b: FPStorage_1_TypedInt_i32,
) -> bool {
    a.value == b.value
}

// An opaque type to store a floating point exponent.
// We define special values but it is valid to create arbitrary values as long
// as they are in the range [min, max].
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPStorage_1_Exponent {
    pub base: FPStorage_1_TypedInt_i32,
}

impl FPStorage_1_Exponent {
    #[inline]
    pub unsafe fn new(p1: i32) -> Self { Self { base: FPStorage_1_TypedInt_i32::new(p1) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPStorage_2_Exponent {
    pub base: FPStorage_2_TypedInt_i32,
}

impl FPStorage_2_Exponent {
    #[inline]
    pub unsafe fn new(p1: i32) -> Self { Self { base: FPStorage_2_TypedInt_i32::new(p1) } }
}

impl FPStorage_1_Exponent {
    #[inline]
    pub unsafe fn subnormal() -> Self { Self::new(-FPStorage_1::EXP_BIAS) }
}

impl FPStorage_2_Exponent {
    #[inline]
    pub unsafe fn subnormal() -> Self { Self::new(-FPStorage_2::EXP_BIAS) }
}

impl FPStorage_1_Exponent {
    #[inline]
    pub unsafe fn min() -> Self { Self::new(1 - FPStorage_1::EXP_BIAS) }
}

impl FPStorage_2_Exponent {
    #[inline]
    pub unsafe fn min() -> Self { Self::new(1 - FPStorage_2::EXP_BIAS) }
}

impl FPStorage_1_Exponent {
    #[inline]
    pub unsafe fn zero() -> Self { Self::new(0) }
}

impl FPStorage_2_Exponent {
    #[inline]
    pub unsafe fn zero() -> Self { Self::new(0) }

    #[inline]
    pub unsafe fn max() -> Self { Self::new(FPStorage_2::EXP_BIAS) }

    #[inline]
    pub unsafe fn inf() -> Self { Self::new(FPStorage_2::EXP_BIAS + 1) }
}

// An opaque type to store a floating point biased exponent.
// We define special values but it is valid to create arbitrary values as long
// as they are in the range [zero, bits_all_ones].
// Values greater than bits_all_ones are truncated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPStorage_1_BiasedExponent {
    pub base: FPStorage_1_TypedInt_u32,
}

impl FPStorage_1_BiasedExponent {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: FPStorage_1_TypedInt_u32::new(p1) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPStorage_2_BiasedExponent {
    pub base: FPStorage_2_TypedInt_u32,
}

impl FPStorage_2_BiasedExponent {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: FPStorage_2_TypedInt_u32::new(p1) } }
}

impl FPStorage_1_BiasedExponent {
    #[inline]
    pub unsafe fn new_Exponent(exp: FPStorage_1_Exponent) -> Self {
        Self { base: FPStorage_1_TypedInt_u32::new(exp.base.to_i32().wrapping_add(FPStorage_1::EXP_BIAS) as u32) }
    }
}

impl FPStorage_2_BiasedExponent {
    #[inline]
    pub unsafe fn new_Exponent(exp: FPStorage_2_Exponent) -> Self {
        Self { base: FPStorage_2_TypedInt_u32::new(exp.base.to_i32().wrapping_add(FPStorage_2::EXP_BIAS) as u32) }
    }
}

impl FPStorage_1_BiasedExponent {
    #[inline]
    pub unsafe fn to_Exponent(self) -> FPStorage_1_Exponent {
        FPStorage_1_Exponent::new(self.base.value.wrapping_sub(FPStorage_1::EXP_BIAS as u32) as i32)
    }
}

impl FPStorage_2_BiasedExponent {
    #[inline]
    pub unsafe fn to_Exponent(self) -> FPStorage_2_Exponent {
        FPStorage_2_Exponent::new(self.base.value.wrapping_sub(FPStorage_2::EXP_BIAS as u32) as i32)
    }
}

// An opaque type to store a floating point significand.
// We define special values but it is valid to create arbitrary values as long
// as they are in the range [zero, bits_all_ones].
// Note that the semantics of the Significand are implementation dependent.
// Values greater than bits_all_ones are truncated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPStorage_2_Significand {
    pub base: FPStorage_2_TypedInt_usize,
}

impl FPStorage_2_Significand {
    #[inline]
    pub unsafe fn new(p1: usize) -> Self { Self { base: FPStorage_2_TypedInt_usize::new(p1) } }
}

#[inline]
pub unsafe fn op_or(a: FPStorage_2_Significand, b: FPStorage_2_Significand) -> FPStorage_2_Significand {
    FPStorage_2_Significand::new(a.base.to_storage_type() | b.base.to_storage_type())
}

impl FPStorage_2_Significand {
    #[inline]
    pub unsafe fn zero() -> Self { Self::new(0) }

    #[inline]
    pub unsafe fn msb() -> Self { Self::new(1 << (FPLayout_2::SIG_LEN - 1)) }

    #[inline]
    pub unsafe fn bits_all_ones() -> Self { Self::new(FPStorage_2::SIG_MASK) }
}

impl FPStorage_1 {
    #[inline]
    pub unsafe fn encode(exp: FPStorage_1_BiasedExponent) -> u32 {
        exp.base.to_storage_type().wrapping_shl(FPLayout_1::SIG_LEN as u32) & Self::EXP_MASK
    }
}

impl FPStorage_2 {
    #[inline]
    pub unsafe fn encode_BiasedExponent(exp: FPStorage_2_BiasedExponent) -> usize {
        exp.base.to_storage_type().wrapping_shl(FPLayout_2::SIG_LEN as u32) & Self::EXP_MASK
    }

    #[inline]
    pub unsafe fn encode(value: FPStorage_2_Significand) -> usize { value.base.to_storage_type() & Self::SIG_MASK }

    #[inline]
    pub unsafe fn encode_BiasedExponent_Significand(
        exp: FPStorage_2_BiasedExponent,
        sig: FPStorage_2_Significand,
    ) -> usize {
        Self::encode_BiasedExponent(exp) | Self::encode(sig)
    }

    #[inline]
    pub unsafe fn encode_Sign(sign: Sign, exp: FPStorage_2_BiasedExponent, sig: FPStorage_2_Significand) -> usize {
        if sign.is_neg() {
            return Self::SIGN_MASK | Self::encode_BiasedExponent_Significand(exp, sig);
        }
        Self::encode_BiasedExponent_Significand(exp, sig)
    }
}

impl FPStorage_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits: 0 } }
}

impl FPStorage_2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits: 0 } }

    #[inline]
    pub unsafe fn new_usize(value: usize) -> Self { Self { bits: value } }
}

impl FPStorage_1 {
    #[inline]
    pub unsafe fn exp_bits(self) -> u32 { self.bits & Self::EXP_MASK }
}

impl FPStorage_2 {
    #[inline]
    pub unsafe fn exp_bits(self) -> usize { self.bits & Self::EXP_MASK }
}

impl FPStorage_1 {
    #[inline]
    pub unsafe fn sig_bits(self) -> u32 { self.bits & Self::SIG_MASK }
}

impl FPStorage_2 {
    #[inline]
    pub unsafe fn sig_bits(self) -> usize { self.bits & Self::SIG_MASK }
}

impl FPStorage_1 {
    #[inline]
    pub unsafe fn exp_sig_bits(self) -> u32 { self.bits & Self::EXP_SIG_MASK }
}

impl FPStorage_2 {
    #[inline]
    pub unsafe fn exp_sig_bits(self) -> usize { self.bits & Self::EXP_SIG_MASK }
}

impl FPStorage_1 {
    #[inline]
    pub unsafe fn biased_exponent(self) -> FPStorage_1_BiasedExponent {
        FPStorage_1_BiasedExponent::new(self.exp_bits().wrapping_shr(FPLayout_1::SIG_LEN as u32))
    }
}

impl FPStorage_2 {
    #[inline]
    pub unsafe fn biased_exponent(self) -> FPStorage_2_BiasedExponent {
        FPStorage_2_BiasedExponent::new(self.exp_bits().wrapping_shr(FPLayout_2::SIG_LEN as u32) as u32)
    }

    #[inline]
    pub unsafe fn set_biased_exponent(this: *mut Self, biased: FPStorage_2_BiasedExponent) {
        (*this).bits = Self::merge((*this).bits, Self::encode_BiasedExponent(biased), Self::EXP_MASK);
    }
}

impl FPStorage_1 {
    #[inline]
    pub unsafe fn sign(self) -> Sign { if (self.bits & Self::SIGN_MASK) != 0 { Sign::NEG } else { Sign::POS } }
}

impl FPStorage_2 {
    #[inline]
    pub unsafe fn sign(self) -> Sign { if (self.bits & Self::SIGN_MASK) != 0 { Sign::NEG } else { Sign::POS } }
}

// This layer defines all functions that are specific to how the the floating
// point type is encoded. It enables constructions, modification and observation
// of values manipulated as 'StorageType'.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPRepSem_1_FPBits_f32 {
    pub base: FPStorage_1,
}

impl FPRepSem_1_FPBits_f32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: FPStorage_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPRepSem_2_FPBits_f64 {
    pub base: FPStorage_2,
}

impl FPRepSem_2_FPBits_f64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: FPStorage_2::new() } }

    #[inline]
    pub unsafe fn new_usize(p1: usize) -> Self { Self { base: FPStorage_2::new_usize(p1) } }

    #[inline]
    pub unsafe fn zero(sign: Sign) -> FPBits_f64 {
        FPBits_f64::new_usize_0(FPStorage_2::encode_Sign(
            sign,
            FPStorage_2_BiasedExponent::new_Exponent(FPStorage_2_Exponent::subnormal()),
            FPStorage_2_Significand::zero(),
        ))
    }

    #[inline]
    pub unsafe fn one(sign: Sign) -> FPBits_f64 {
        FPBits_f64::new_usize_0(FPStorage_2::encode_Sign(
            sign,
            FPStorage_2_BiasedExponent::new_Exponent(FPStorage_2_Exponent::zero()),
            FPStorage_2_Significand::zero(),
        ))
    }

    #[inline]
    pub unsafe fn min_normal(sign: Sign) -> FPBits_f64 {
        FPBits_f64::new_usize_0(FPStorage_2::encode_Sign(
            sign,
            FPStorage_2_BiasedExponent::new_Exponent(FPStorage_2_Exponent::min()),
            FPStorage_2_Significand::zero(),
        ))
    }

    #[inline]
    pub unsafe fn max_normal(sign: Sign) -> FPBits_f64 {
        FPBits_f64::new_usize_0(FPStorage_2::encode_Sign(
            sign,
            FPStorage_2_BiasedExponent::new_Exponent(FPStorage_2_Exponent::max()),
            FPStorage_2_Significand::bits_all_ones(),
        ))
    }

    #[inline]
    pub unsafe fn inf(sign: Sign) -> FPBits_f64 {
        FPBits_f64::new_usize_0(FPStorage_2::encode_Sign(
            sign,
            FPStorage_2_BiasedExponent::new_Exponent(FPStorage_2_Exponent::inf()),
            FPStorage_2_Significand::zero(),
        ))
    }

    #[inline]
    pub unsafe fn quiet_nan(sign: Sign, v: usize) -> FPBits_f64 {
        FPBits_f64::new_usize_0(FPStorage_2::encode_Sign(
            sign,
            FPStorage_2_BiasedExponent::new_Exponent(FPStorage_2_Exponent::inf()),
            op_or(FPStorage_2_Significand::msb(), FPStorage_2_Significand::new(v)),
        ))
    }
}

impl FPRepSem_1_FPBits_f32 {
    #[inline]
    pub unsafe fn is_zero(self) -> bool { self.base.exp_sig_bits() == 0 }
}

impl FPRepSem_2_FPBits_f64 {
    #[inline]
    pub unsafe fn is_zero(self) -> bool { self.base.exp_sig_bits() == 0 }

    #[inline]
    pub unsafe fn is_nan(self) -> bool {
        self.base.exp_sig_bits()
            > FPStorage_2::encode_BiasedExponent_Significand(
                FPStorage_2_BiasedExponent::new_Exponent(FPStorage_2_Exponent::inf()),
                FPStorage_2_Significand::zero(),
            )
    }

    #[inline]
    pub unsafe fn is_quiet_nan(self) -> bool {
        self.base.exp_sig_bits()
            >= FPStorage_2::encode_BiasedExponent_Significand(
                FPStorage_2_BiasedExponent::new_Exponent(FPStorage_2_Exponent::inf()),
                FPStorage_2_Significand::msb(),
            )
    }

    #[inline]
    pub unsafe fn is_signaling_nan(self) -> bool { self.is_nan() && !self.is_quiet_nan() }

    #[inline]
    pub unsafe fn is_inf(self) -> bool {
        self.base.exp_sig_bits()
            == FPStorage_2::encode_BiasedExponent_Significand(
                FPStorage_2_BiasedExponent::new_Exponent(FPStorage_2_Exponent::inf()),
                FPStorage_2_Significand::zero(),
            )
    }

    #[inline]
    pub unsafe fn is_finite(self) -> bool {
        self.base.exp_bits()
            != FPStorage_2::encode_BiasedExponent(FPStorage_2_BiasedExponent::new_Exponent(FPStorage_2_Exponent::inf()))
    }
}

impl FPRepSem_1_FPBits_f32 {
    #[inline]
    pub unsafe fn is_subnormal(self) -> bool {
        self.base.exp_bits()
            == FPStorage_1::encode(FPStorage_1_BiasedExponent::new_Exponent(FPStorage_1_Exponent::subnormal()))
    }
}

impl FPRepSem_2_FPBits_f64 {
    #[inline]
    pub unsafe fn is_subnormal(self) -> bool {
        self.base.exp_bits()
            == FPStorage_2::encode_BiasedExponent(FPStorage_2_BiasedExponent::new_Exponent(
                FPStorage_2_Exponent::subnormal(),
            ))
    }

    #[inline]
    pub unsafe fn is_normal(self) -> bool { self.is_finite() && !self.is_subnormal() }
}

impl FPRepSem_1_FPBits_f32 {
    #[inline]
    pub unsafe fn get_explicit_mantissa(self) -> u32 {
        if self.is_subnormal() {
            return self.base.sig_bits();
        }
        (1 << FPLayout_1::SIG_LEN) | self.base.sig_bits()
    }
}

impl FPRepSem_2_FPBits_f64 {
    #[inline]
    pub unsafe fn get_explicit_mantissa(self) -> usize {
        if self.is_subnormal() {
            return self.base.sig_bits();
        }
        (1 << FPLayout_2::SIG_LEN) | self.base.sig_bits()
    }
}

// 'FPRepImpl' is the bottom of the class hierarchy that only deals with
// 'FPType'. The operations dealing with specific float semantics are
// implemented by 'FPRepSem' above and specialized when needed.
//
// The 'RetT' type is being propagated up to 'FPRepSem' so that the functions
// creating new values (Builders) can return the appropriate type. That is, when
// creating a value through 'FPBits' below the builder will return an 'FPBits'
// value.
// FPBits<float>::zero(); // returns an FPBits<>
//
// When we don't care about specific C++ floating point type we can use
// 'FPRep' and specify the 'FPType' directly.
// FPRep<FPType::IEEE754_Binary32:>::zero() // returns an FPRep<>
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPRepImpl_1_FPBits_f32 {
    pub base: FPRepSem_1_FPBits_f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPRepImpl_2_FPBits_f64 {
    pub base: FPRepSem_2_FPBits_f64,
}

impl FPRepImpl_1_FPBits_f32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: FPRepSem_1_FPBits_f32::new() } }
}

impl FPRepImpl_2_FPBits_f64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: FPRepSem_2_FPBits_f64::new() } }

    #[inline]
    pub unsafe fn new_usize(x: usize) -> Self { Self { base: FPRepSem_2_FPBits_f64::new_usize(x) } }
}

#[inline]
pub unsafe fn op_eq_FPRepImpl_2_FPBits_f64(a: FPRepImpl_2_FPBits_f64, b: FPRepImpl_2_FPBits_f64) -> bool {
    a.uintval() == b.uintval()
}

impl FPRepImpl_2_FPBits_f64 {
    #[inline]
    pub unsafe fn uintval(self) -> usize { self.base.base.bits & FPStorage_2::FP_MASK }

    #[inline]
    pub unsafe fn abs(self) -> FPBits_f64 { FPBits_f64::new_usize_0(self.base.base.bits & FPStorage_2::EXP_SIG_MASK) }

    #[inline]
    pub unsafe fn is_inf_or_nan(self) -> bool { !self.base.is_finite() }

    #[inline]
    pub unsafe fn is_neg(self) -> bool { self.base.base.sign().is_neg() }

    #[inline]
    pub unsafe fn is_pos(self) -> bool { self.base.base.sign().is_pos() }

    #[inline]
    pub unsafe fn get_biased_exponent(self) -> u16 { self.base.base.biased_exponent().base.to_u32() as u16 }

    #[inline]
    pub unsafe fn set_biased_exponent(this: *mut Self, biased: usize) {
        FPStorage_2::set_biased_exponent(this as *mut FPStorage_2, FPStorage_2_BiasedExponent::new(biased as u32));
    }

    #[inline]
    pub unsafe fn get_exponent(self) -> i32 { self.base.base.biased_exponent().to_Exponent().base.to_i32() }
}

impl FPRepImpl_1_FPBits_f32 {
    #[inline]
    pub unsafe fn get_explicit_exponent(self) -> i32 {
        let mut exponent: FPStorage_1_Exponent = self.base.base.biased_exponent().to_Exponent();
        if self.base.is_zero() {
            exponent = FPStorage_1_Exponent::zero();
        }
        if internal_op_eq_TypedInt_i32_TypedInt_i32_0325f(exponent.base, FPStorage_1_Exponent::subnormal().base) {
            exponent = FPStorage_1_Exponent::min();
        }
        exponent.base.to_i32()
    }
}

impl FPRepImpl_2_FPBits_f64 {
    #[inline]
    pub unsafe fn get_explicit_exponent(self) -> i32 {
        let mut exponent: FPStorage_2_Exponent = self.base.base.biased_exponent().to_Exponent();
        if self.base.is_zero() {
            exponent = FPStorage_2_Exponent::zero();
        }
        if internal_op_eq_TypedInt_i32_TypedInt_i32_332e5(exponent.base, FPStorage_2_Exponent::subnormal().base) {
            exponent = FPStorage_2_Exponent::min();
        }
        exponent.base.to_i32()
    }

    #[inline]
    pub unsafe fn get_mantissa(self) -> usize { self.base.base.bits & FPStorage_2::FRACTION_MASK }

    #[inline]
    pub unsafe fn create_value(sign: Sign, biased_exp: usize, mantissa: usize) -> FPBits_f64 {
        FPBits_f64::new_usize_0(FPStorage_2::encode_Sign(
            sign,
            FPStorage_2_BiasedExponent::new(biased_exp as u32),
            FPStorage_2_Significand::new(mantissa),
        ))
    }
}

// -----------------------------------------------------------------------------
//                               **** WARNING ****
// This interface is shared with libc++, if you change this interface you need
// to update it in both libc and libc++. You should also be careful when adding
// dependencies to this file, since it needs to build for all libc++ targets.
// -----------------------------------------------------------------------------
// A generic class to manipulate C++ floating point formats.
// It derives its functionality to FPRepImpl above.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPBits_f64 {
    pub base: FPRepImpl_2_FPBits_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPBits_f32 {
    pub base: FPRepImpl_1_FPBits_f32,
}

impl FPBits_f64 {
    #[inline]
    pub unsafe fn new_f64_0(x: f64) -> Self {
        let mut this = Self { base: FPRepImpl_2_FPBits_f64::new() };
        this.base.base.base.bits = bit_cast_usize_f64(&raw const x);
        this
    }
}

impl FPBits_f32 {
    #[inline]
    pub unsafe fn new_f32_0(x: f32) -> Self {
        let mut this = Self { base: FPRepImpl_1_FPBits_f32::new() };
        this.base.base.base.bits = bit_cast_u32_f32(&raw const x);
        this
    }
}

impl FPBits_f64 {
    #[inline]
    pub unsafe fn new_usize_0(x: usize) -> Self { Self { base: FPRepImpl_2_FPBits_f64::new_usize(x) } }

    #[inline]
    pub unsafe fn get_val(this: *const Self) -> f64 { bit_cast_f64_usize(&raw const (*this).base.base.base.bits) }
}
