//===-- Abstract class for bit manipulation of float numbers. ---*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/FPUtil/FPBits.h

use crate::third_party::llvm_libc::src::src::__support::CPP::bit::bit_cast;
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;

// -----------------------------------------------------------------------------
//                               **** WARNING ****
// This file is shared with libc++. You should also be careful when adding
// dependencies to this file, since it needs to build for all libc++ targets.
// -----------------------------------------------------------------------------

/// The supported floating point types.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FPType {
    IEEE754_Binary16,
    IEEE754_Binary32,
    IEEE754_Binary64,
    IEEE754_Binary128,
    X86_Binary80,
    BFloat16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPLayoutIEEE754Binary32 {
    pub _empty: u8,
}

impl FPLayoutIEEE754Binary32 {
    pub const EXP_LEN: i32 = 8;

    pub const SIG_LEN: i32 = 23;

    pub const FRACTION_LEN: i32 = Self::SIG_LEN;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPLayoutIEEE754Binary64 {
    pub _empty: u8,
}

impl FPLayoutIEEE754Binary64 {
    pub const EXP_LEN: i32 = 11;

    pub const SIG_LEN: i32 = 52;

    pub const FRACTION_LEN: i32 = Self::SIG_LEN;
}

/// FPStorage derives useful constants from the FPLayout above.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPStorage<const FP_TYPE: i32, T = u32> {
    /// The floating point number representation as an unsigned integer.
    pub bits: T,
}

/// A stongly typed integer that prevents mixing and matching integers with
/// different semantics.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedInt<const FP_TYPE: i32, T> {
    pub value: T,
}

impl<const FP_TYPE: i32, T: Copy> TypedInt<FP_TYPE, T> {
    #[inline]
    pub unsafe fn new(value: T) -> Self { Self { value } }

    #[inline]
    pub unsafe fn to_storage_type(self) -> T { self.value }
}

impl<const FP_TYPE: i32> TypedInt<FP_TYPE, i32> {
    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.value }
}

impl TypedInt<{ FPType::IEEE754_Binary64 as i32 }, u32> {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.value }

    #[inline]
    pub unsafe fn to_storage_type_u32(self) -> usize { self.value as usize }
}

#[inline]
pub unsafe fn eq<const FP_TYPE: i32>(a: TypedInt<FP_TYPE, i32>, b: TypedInt<FP_TYPE, i32>) -> bool {
    a.value == b.value
}

/// An opaque type to store a floating point exponent.
/// We define special values but it is valid to create arbitrary values as long
/// as they are in the range [min, max].
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPStorageExponent<const FP_TYPE: i32> {
    pub base: TypedInt<FP_TYPE, i32>,
}

impl<const FP_TYPE: i32> FPStorageExponent<FP_TYPE> {
    #[inline]
    pub unsafe fn subnormal<const N: i32>() -> Self { Self::new(-N) }

    #[inline]
    pub unsafe fn min<const N: i32>() -> Self { Self::new(1 - N) }

    #[inline]
    pub unsafe fn zero() -> Self { Self::new(0) }

    #[inline]
    pub unsafe fn new(p1: i32) -> Self { Self { base: TypedInt::<FP_TYPE, i32>::new(p1) } }
}

impl FPStorageExponent<{ FPType::IEEE754_Binary64 as i32 }> {
    #[inline]
    pub unsafe fn max() -> Self { Self::new(FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS) }

    #[inline]
    pub unsafe fn inf() -> Self { Self::new(FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS + 1) }
}

/// An opaque type to store a floating point biased exponent.
/// We define special values but it is valid to create arbitrary values as long
/// as they are in the range [zero, bits_all_ones].
/// Values greater than bits_all_ones are truncated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BiasedExponent<const FP_TYPE: i32> {
    pub base: TypedInt<FP_TYPE, u32>,
}

impl BiasedExponent<{ FPType::IEEE754_Binary32 as i32 }> {
    #[inline]
    pub unsafe fn from_fp_storage_exponent_ieee754_binary32(
        exp: FPStorageExponent<{ FPType::IEEE754_Binary32 as i32 }>,
    ) -> Self {
        Self {
            base: TypedInt::<{ FPType::IEEE754_Binary32 as i32 }, u32>::new(
                exp.base.to_i32().wrapping_add(<FPStorage<{ FPType::IEEE754_Binary32 as i32 }>>::EXP_BIAS) as u32,
            ),
        }
    }
}

impl BiasedExponent<{ FPType::IEEE754_Binary64 as i32 }> {
    #[inline]
    pub unsafe fn from_fp_storage_exponent_ieee754_binary64(
        exp: FPStorageExponent<{ FPType::IEEE754_Binary64 as i32 }>,
    ) -> Self {
        Self {
            base: TypedInt::<{ FPType::IEEE754_Binary64 as i32 }, u32>::new(
                exp.base.to_i32().wrapping_add(FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS)
                    as u32,
            ),
        }
    }
}

impl<const FP_TYPE: i32> BiasedExponent<FP_TYPE> {
    /// Cast operator to get convert from BiasedExponent to Exponent.
    #[inline]
    pub unsafe fn to_fp_storage_exponent<const N: i32>(self) -> FPStorageExponent<FP_TYPE> {
        FPStorageExponent::<FP_TYPE>::new((self.base.value as i32).wrapping_sub(N))
    }

    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: TypedInt::<FP_TYPE, u32>::new(p1) } }
}

/// An opaque type to store a floating point significand.
/// We define special values but it is valid to create arbitrary values as long
/// as they are in the range [zero, bits_all_ones].
/// Note that the semantics of the Significand are implementation dependent.
/// Values greater than bits_all_ones are truncated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPStorageSignificand {
    pub base: TypedInt<{ FPType::IEEE754_Binary64 as i32 }, usize>,
}

#[inline]
pub unsafe fn bitor(a: FPStorageSignificand, b: FPStorageSignificand) -> FPStorageSignificand {
    FPStorageSignificand::new(a.base.to_storage_type() | b.base.to_storage_type())
}

impl FPStorageSignificand {
    #[inline]
    pub unsafe fn zero() -> Self { Self::new(0) }

    #[inline]
    pub unsafe fn msb() -> Self { Self::new(1 << (FPLayoutIEEE754Binary64::SIG_LEN - 1)) }

    #[inline]
    pub unsafe fn bits_all_ones() -> Self {
        Self::new(FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::SIG_MASK)
    }

    #[inline]
    pub unsafe fn new(p1: usize) -> Self {
        Self { base: TypedInt::<{ FPType::IEEE754_Binary64 as i32 }, usize>::new(p1) }
    }
}

impl FPStorage<{ FPType::IEEE754_Binary32 as i32 }> {
    /// The exponent bias. Always positive.
    pub const EXP_BIAS: i32 = ((1u32 << (FPLayoutIEEE754Binary32::EXP_LEN as u32 - 1)) - 1) as i32;

    /// The bit pattern that keeps only the *significand* part.
    pub const SIG_MASK: u32 = 0x7fffff;

    /// The bit pattern that keeps only the *exponent* part.
    pub const EXP_MASK: u32 = 0x7f800000;

    /// The bit pattern that keeps only the *sign* part.
    pub const SIGN_MASK: u32 = 2147483648;

    /// The bit pattern that keeps only the *exponent + significand* part.
    pub const EXP_SIG_MASK: u32 = 0x7fffffff;

    #[inline]
    pub unsafe fn encode(exp: BiasedExponent<{ FPType::IEEE754_Binary32 as i32 }>) -> u32 {
        (exp.base.to_storage_type() << FPLayoutIEEE754Binary32::SIG_LEN) & Self::EXP_MASK
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { bits: 0 } }

    /// Observers
    #[inline]
    pub unsafe fn exp_bits(self) -> u32 { self.bits & Self::EXP_MASK }

    #[inline]
    pub unsafe fn sig_bits(self) -> u32 { self.bits & Self::SIG_MASK }

    #[inline]
    pub unsafe fn exp_sig_bits(self) -> u32 { self.bits & Self::EXP_SIG_MASK }

    /// Parts
    #[inline]
    pub unsafe fn biased_exponent(self) -> BiasedExponent<{ FPType::IEEE754_Binary32 as i32 }> {
        BiasedExponent::<{ FPType::IEEE754_Binary32 as i32 }>::new(self.exp_bits() >> FPLayoutIEEE754Binary32::SIG_LEN)
    }

    #[inline]
    pub unsafe fn sign(self) -> Sign { if (self.bits & Self::SIGN_MASK) != 0 { Sign::NEG } else { Sign::POS } }
}

impl FPStorage<{ FPType::IEEE754_Binary64 as i32 }, usize> {
    pub const EXP_BIAS: i32 = ((1u32 << (FPLayoutIEEE754Binary64::EXP_LEN as u32 - 1)) - 1) as i32;

    pub const SIG_MASK: usize = 0xfffffffffffff;

    pub const EXP_MASK: usize = 0x7ff0000000000000;

    pub const SIGN_MASK: usize = 9223372036854775808;

    pub const EXP_SIG_MASK: usize = 0x7fffffffffffffff;

    /// The bit pattern that keeps only the *sign + exponent + significand* part.
    pub const FP_MASK: usize = usize::MAX;

    /// The bit pattern that keeps only the *fraction* part.
    /// i.e., the *significand* without the leading one.
    pub const FRACTION_MASK: usize = 0xfffffffffffff;

    /// Merge bits from 'a' and 'b' values according to 'mask'.
    /// Use 'a' bits when corresponding 'mask' bits are zeroes and 'b' bits when
    /// corresponding bits are ones.
    #[inline]
    pub unsafe fn merge(a: usize, b: usize, mask: usize) -> usize {
        // https://graphics.stanford.edu/~seander/bithacks.html#MaskedMerge
        a ^ ((a ^ b) & mask)
    }

    #[inline]
    pub unsafe fn encode(exp: BiasedExponent<{ FPType::IEEE754_Binary64 as i32 }>) -> usize {
        (exp.base.to_storage_type_u32() << FPLayoutIEEE754Binary64::SIG_LEN) & Self::EXP_MASK
    }

    #[inline]
    pub unsafe fn encode_fp_storage_significand(value: FPStorageSignificand) -> usize {
        value.base.to_storage_type() & Self::SIG_MASK
    }

    #[inline]
    pub unsafe fn encode_with_sig(
        exp: BiasedExponent<{ FPType::IEEE754_Binary64 as i32 }>,
        sig: FPStorageSignificand,
    ) -> usize {
        Self::encode(exp) | Self::encode_fp_storage_significand(sig)
    }

    #[inline]
    pub unsafe fn encode_sign(
        sign: Sign,
        exp: BiasedExponent<{ FPType::IEEE754_Binary64 as i32 }>,
        sig: FPStorageSignificand,
    ) -> usize {
        if sign.is_neg() {
            return Self::SIGN_MASK | Self::encode_with_sig(exp, sig);
        }
        Self::encode_with_sig(exp, sig)
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { bits: 0 } }

    #[inline]
    pub unsafe fn from_usize(value: usize) -> Self { Self { bits: value } }

    #[inline]
    pub unsafe fn exp_bits(self) -> usize { self.bits & Self::EXP_MASK }

    #[inline]
    pub unsafe fn sig_bits(self) -> usize { self.bits & Self::SIG_MASK }

    #[inline]
    pub unsafe fn exp_sig_bits(self) -> usize { self.bits & Self::EXP_SIG_MASK }

    #[inline]
    pub unsafe fn biased_exponent(self) -> BiasedExponent<{ FPType::IEEE754_Binary64 as i32 }> {
        BiasedExponent::<{ FPType::IEEE754_Binary64 as i32 }>::new(
            (self.exp_bits() >> FPLayoutIEEE754Binary64::SIG_LEN) as u32,
        )
    }

    #[inline]
    pub unsafe fn set_biased_exponent(this: *mut Self, biased: BiasedExponent<{ FPType::IEEE754_Binary64 as i32 }>) {
        (*this).bits = Self::merge((*this).bits, Self::encode(biased), Self::EXP_MASK);
    }

    #[inline]
    pub unsafe fn sign(self) -> Sign { if (self.bits & Self::SIGN_MASK) != 0 { Sign::NEG } else { Sign::POS } }
}

rt::forward!(FPStorage<{ FPType::IEEE754_Binary32 as i32 }> as New: new() -> Self = <FPStorage<{ FPType::IEEE754_Binary32 as i32 }>>::new);
rt::forward!(FPStorage<{ FPType::IEEE754_Binary64 as i32 }, usize> as New: new() -> Self = FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::new);

pub trait New: Sized {
    unsafe fn new() -> Self;
}

/// This layer defines all functions that are specific to how the the floating
/// point type is encoded. It enables constructions, modification and observation
/// of values manipulated as 'StorageType'.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPRepSem<const FP_TYPE: i32, RetT, T = u32> {
    pub base: FPStorage<FP_TYPE, T>,
    pub _of: std::marker::PhantomData<RetT>,
}

impl<const FP_TYPE: i32, T: Copy, U: Copy> FPRepSem<FP_TYPE, FPBits<T, FP_TYPE, U>, U> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        FPStorage<FP_TYPE, U>: New,
    {
        Self { base: <FPStorage<FP_TYPE, U> as New>::new(), _of: std::marker::PhantomData }
    }
}

pub type FPRepSemIEEE754Binary64 =
    FPRepSem<{ FPType::IEEE754_Binary64 as i32 }, FPBits<f64, { FPType::IEEE754_Binary64 as i32 }, usize>, usize>;

impl FPRepSemIEEE754Binary64 {
    #[inline]
    pub unsafe fn from_usize(p1: usize) -> Self {
        Self {
            base: FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::from_usize(p1),
            _of: std::marker::PhantomData,
        }
    }

    /// Builders
    #[inline]
    pub unsafe fn zero(sign: Sign) -> FPBits<f64, { FPType::IEEE754_Binary64 as i32 }, usize> {
        FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::from_usize(FPStorage::<
            { FPType::IEEE754_Binary64 as i32 },
            usize,
        >::encode_sign(
            sign,
            BiasedExponent::<{ FPType::IEEE754_Binary64 as i32 }>::from_fp_storage_exponent_ieee754_binary64(
                FPStorageExponent::<{ FPType::IEEE754_Binary64 as i32 }>::subnormal::<
                    { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS },
                >(),
            ),
            FPStorageSignificand::zero(),
        ))
    }

    #[inline]
    pub unsafe fn one(sign: Sign) -> FPBits<f64, { FPType::IEEE754_Binary64 as i32 }, usize> {
        FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::from_usize(FPStorage::<
            { FPType::IEEE754_Binary64 as i32 },
            usize,
        >::encode_sign(
            sign,
            BiasedExponent::<{ FPType::IEEE754_Binary64 as i32 }>::from_fp_storage_exponent_ieee754_binary64(
                FPStorageExponent::<{ FPType::IEEE754_Binary64 as i32 }>::zero(),
            ),
            FPStorageSignificand::zero(),
        ))
    }

    #[inline]
    pub unsafe fn min_normal(sign: Sign) -> FPBits<f64, { FPType::IEEE754_Binary64 as i32 }, usize> {
        FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::from_usize(FPStorage::<
            { FPType::IEEE754_Binary64 as i32 },
            usize,
        >::encode_sign(
            sign,
            BiasedExponent::<{ FPType::IEEE754_Binary64 as i32 }>::from_fp_storage_exponent_ieee754_binary64(
                FPStorageExponent::<{ FPType::IEEE754_Binary64 as i32 }>::min::<
                    { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS },
                >(),
            ),
            FPStorageSignificand::zero(),
        ))
    }

    #[inline]
    pub unsafe fn max_normal(sign: Sign) -> FPBits<f64, { FPType::IEEE754_Binary64 as i32 }, usize> {
        FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::from_usize(FPStorage::<
            { FPType::IEEE754_Binary64 as i32 },
            usize,
        >::encode_sign(
            sign,
            BiasedExponent::<{ FPType::IEEE754_Binary64 as i32 }>::from_fp_storage_exponent_ieee754_binary64(
                FPStorageExponent::<{ FPType::IEEE754_Binary64 as i32 }>::max(),
            ),
            FPStorageSignificand::bits_all_ones(),
        ))
    }

    #[inline]
    pub unsafe fn inf(sign: Sign) -> FPBits<f64, { FPType::IEEE754_Binary64 as i32 }, usize> {
        FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::from_usize(FPStorage::<
            { FPType::IEEE754_Binary64 as i32 },
            usize,
        >::encode_sign(
            sign,
            BiasedExponent::<{ FPType::IEEE754_Binary64 as i32 }>::from_fp_storage_exponent_ieee754_binary64(
                FPStorageExponent::<{ FPType::IEEE754_Binary64 as i32 }>::inf(),
            ),
            FPStorageSignificand::zero(),
        ))
    }

    #[inline]
    pub unsafe fn quiet_nan(sign: Sign, v: usize) -> FPBits<f64, { FPType::IEEE754_Binary64 as i32 }, usize> {
        FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::from_usize(FPStorage::<
            { FPType::IEEE754_Binary64 as i32 },
            usize,
        >::encode_sign(
            sign,
            BiasedExponent::<{ FPType::IEEE754_Binary64 as i32 }>::from_fp_storage_exponent_ieee754_binary64(
                FPStorageExponent::<{ FPType::IEEE754_Binary64 as i32 }>::inf(),
            ),
            bitor(FPStorageSignificand::msb(), FPStorageSignificand::new(v)),
        ))
    }

    /// Observers
    #[inline]
    pub unsafe fn is_zero(self) -> bool { self.base.exp_sig_bits() == 0 }

    #[inline]
    pub unsafe fn is_nan(self) -> bool {
        self.base.exp_sig_bits()
            > FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::encode_with_sig(
                BiasedExponent::<{ FPType::IEEE754_Binary64 as i32 }>::from_fp_storage_exponent_ieee754_binary64(
                    FPStorageExponent::<{ FPType::IEEE754_Binary64 as i32 }>::inf(),
                ),
                FPStorageSignificand::zero(),
            )
    }

    #[inline]
    pub unsafe fn is_quiet_nan(self) -> bool {
        self.base.exp_sig_bits()
            >= FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::encode_with_sig(
                BiasedExponent::<{ FPType::IEEE754_Binary64 as i32 }>::from_fp_storage_exponent_ieee754_binary64(
                    FPStorageExponent::<{ FPType::IEEE754_Binary64 as i32 }>::inf(),
                ),
                FPStorageSignificand::msb(),
            )
    }

    #[inline]
    pub unsafe fn is_signaling_nan(self) -> bool { self.is_nan() && !self.is_quiet_nan() }

    #[inline]
    pub unsafe fn is_inf(self) -> bool {
        self.base.exp_sig_bits()
            == FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::encode_with_sig(
                BiasedExponent::<{ FPType::IEEE754_Binary64 as i32 }>::from_fp_storage_exponent_ieee754_binary64(
                    FPStorageExponent::<{ FPType::IEEE754_Binary64 as i32 }>::inf(),
                ),
                FPStorageSignificand::zero(),
            )
    }

    #[inline]
    pub unsafe fn is_finite(self) -> bool {
        self.base.exp_bits()
            != FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::encode(
                BiasedExponent::<{ FPType::IEEE754_Binary64 as i32 }>::from_fp_storage_exponent_ieee754_binary64(
                    FPStorageExponent::<{ FPType::IEEE754_Binary64 as i32 }>::inf(),
                ),
            )
    }

    #[inline]
    pub unsafe fn is_subnormal(self) -> bool {
        self.base.exp_bits()
            == FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::encode(
                BiasedExponent::<{ FPType::IEEE754_Binary64 as i32 }>::from_fp_storage_exponent_ieee754_binary64(
                    FPStorageExponent::<{ FPType::IEEE754_Binary64 as i32 }>::subnormal::<
                        { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS },
                    >(),
                ),
            )
    }

    #[inline]
    pub unsafe fn is_normal(self) -> bool { self.is_finite() && !self.is_subnormal() }

    /// Returns the mantissa with the implicit bit set iff the current
    /// value is a valid normal number.
    #[inline]
    pub unsafe fn get_explicit_mantissa(self) -> usize {
        if self.is_subnormal() {
            return self.base.sig_bits();
        }
        (1 << FPLayoutIEEE754Binary64::SIG_LEN) | self.base.sig_bits()
    }
}

impl FPRepSem<{ FPType::IEEE754_Binary32 as i32 }, FPBits<f32, { FPType::IEEE754_Binary32 as i32 }>> {
    #[inline]
    pub unsafe fn is_zero(self) -> bool { self.base.exp_sig_bits() == 0 }

    #[inline]
    pub unsafe fn is_subnormal(self) -> bool {
        self.base.exp_bits()
            == <FPStorage<{ FPType::IEEE754_Binary32 as i32 }>>::encode(BiasedExponent::<
                { FPType::IEEE754_Binary32 as i32 },
            >::from_fp_storage_exponent_ieee754_binary32(
                FPStorageExponent::<{ FPType::IEEE754_Binary32 as i32 }>::subnormal::<
                    { <FPStorage<{ FPType::IEEE754_Binary32 as i32 }>>::EXP_BIAS },
                >(),
            ))
    }

    #[inline]
    pub unsafe fn get_explicit_mantissa(self) -> u32 {
        if self.is_subnormal() {
            return self.base.sig_bits();
        }
        (1 << FPLayoutIEEE754Binary32::SIG_LEN) | self.base.sig_bits()
    }
}

/// 'FPRepImpl' is the bottom of the class hierarchy that only deals with
/// 'FPType'. The operations dealing with specific float semantics are
/// implemented by 'FPRepSem' above and specialized when needed.
///
/// The 'RetT' type is being propagated up to 'FPRepSem' so that the functions
/// creating new values (Builders) can return the appropriate type. That is, when
/// creating a value through 'FPBits' below the builder will return an 'FPBits'
/// value.
/// FPBits<float>::zero(); // returns an FPBits<>
///
/// When we don't care about specific C++ floating point type we can use
/// 'FPRep' and specify the 'FPType' directly.
/// FPRep<FPType::IEEE754_Binary32:>::zero() // returns an FPRep<>
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPRepImpl<const FP_TYPE: i32, RetT, T = u32> {
    pub base: FPRepSem<FP_TYPE, RetT, T>,
    pub _of: std::marker::PhantomData<RetT>,
}

pub type FPRepImplIEEE754Binary64 =
    FPRepImpl<{ FPType::IEEE754_Binary64 as i32 }, FPBits<f64, { FPType::IEEE754_Binary64 as i32 }, usize>, usize>;

impl<const FP_TYPE: i32, T: Copy, U: Copy> FPRepImpl<FP_TYPE, FPBits<T, FP_TYPE, U>, U> {
    /// CTors
    #[inline]
    pub unsafe fn new() -> Self
    where
        FPStorage<FP_TYPE, U>: New,
    {
        Self { base: FPRepSem::<FP_TYPE, FPBits<T, FP_TYPE, U>, U>::new(), _of: std::marker::PhantomData }
    }
}

impl FPRepImplIEEE754Binary64 {
    #[inline]
    pub unsafe fn with_x(x: usize) -> Self {
        Self { base: FPRepSemIEEE754Binary64::from_usize(x), _of: std::marker::PhantomData }
    }

    /// Representation
    #[inline]
    pub unsafe fn uintval(self) -> usize {
        self.base.base.bits & FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::FP_MASK
    }

    /// Modifiers
    #[inline]
    pub unsafe fn abs(self) -> FPBits<f64, { FPType::IEEE754_Binary64 as i32 }, usize> {
        FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::from_usize(
            self.base.base.bits & FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_SIG_MASK,
        )
    }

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
        FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::set_biased_exponent(
            this as *mut FPStorage<{ FPType::IEEE754_Binary64 as i32 }, usize>,
            BiasedExponent::<{ FPType::IEEE754_Binary64 as i32 }>::new(biased as u32),
        );
    }

    #[inline]
    pub unsafe fn get_exponent(self) -> i32 {
        self.base
            .base
            .biased_exponent()
            .to_fp_storage_exponent::<{ FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS }>()
            .base
            .to_i32()
    }

    /// If the number is subnormal, the exponent is treated as if it were the
    /// minimum exponent for a normal number. This is to keep continuity between
    /// the normal and subnormal ranges, but it causes problems for functions where
    /// values are calculated from the exponent, since just subtracting the bias
    /// will give a slightly incorrect result. Additionally, zero has an exponent
    /// of zero, and that should actually be treated as zero.
    #[inline]
    pub unsafe fn get_explicit_exponent(self) -> i32 {
        let mut exponent = self
            .base
            .base
            .biased_exponent()
            .to_fp_storage_exponent::<{ FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS }>();
        if self.base.is_zero() {
            exponent = FPStorageExponent::<{ FPType::IEEE754_Binary64 as i32 }>::zero();
        }
        if eq::<{ FPType::IEEE754_Binary64 as i32 }>(
            exponent.base,
            FPStorageExponent::<{ FPType::IEEE754_Binary64 as i32 }>::subnormal::<
                { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS },
            >()
            .base,
        ) {
            exponent = FPStorageExponent::<{ FPType::IEEE754_Binary64 as i32 }>::min::<
                { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS },
            >();
        }
        exponent.base.to_i32()
    }

    #[inline]
    pub unsafe fn get_mantissa(self) -> usize {
        self.base.base.bits & FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::FRACTION_MASK
    }

    /// Unsafe function to create a floating point representation.
    /// It simply packs the sign, biased exponent and mantissa values without
    /// checking bound nor normalization.
    ///
    /// WARNING: For X86 Extended Precision, implicit bit needs to be set correctly
    /// in the 'mantissa' by the caller.  This function will not check for its
    /// validity.
    ///
    /// FIXME: Use an uint32_t for 'biased_exp'.
    #[inline]
    pub unsafe fn create_value(
        sign: Sign,
        biased_exp: usize,
        mantissa: usize,
    ) -> FPBits<f64, { FPType::IEEE754_Binary64 as i32 }, usize> {
        FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::from_usize(FPStorage::<
            { FPType::IEEE754_Binary64 as i32 },
            usize,
        >::encode_sign(
            sign,
            BiasedExponent::<{ FPType::IEEE754_Binary64 as i32 }>::new(biased_exp as u32),
            FPStorageSignificand::new(mantissa),
        ))
    }
}

/// Comparison
#[inline]
pub unsafe fn eq_fp_rep_impl(a: FPRepImplIEEE754Binary64, b: FPRepImplIEEE754Binary64) -> bool {
    a.uintval() == b.uintval()
}

impl FPRepImpl<{ FPType::IEEE754_Binary32 as i32 }, FPBits<f32, { FPType::IEEE754_Binary32 as i32 }>> {
    #[inline]
    pub unsafe fn get_explicit_exponent(self) -> i32 {
        let mut exponent = self
            .base
            .base
            .biased_exponent()
            .to_fp_storage_exponent::<{ <FPStorage<{ FPType::IEEE754_Binary32 as i32 }>>::EXP_BIAS }>();
        if self.base.is_zero() {
            exponent = FPStorageExponent::<{ FPType::IEEE754_Binary32 as i32 }>::zero();
        }
        if eq::<{ FPType::IEEE754_Binary32 as i32 }>(
            exponent.base,
            FPStorageExponent::<{ FPType::IEEE754_Binary32 as i32 }>::subnormal::<
                { <FPStorage<{ FPType::IEEE754_Binary32 as i32 }>>::EXP_BIAS },
            >()
            .base,
        ) {
            exponent = FPStorageExponent::<{ FPType::IEEE754_Binary32 as i32 }>::min::<
                { <FPStorage<{ FPType::IEEE754_Binary32 as i32 }>>::EXP_BIAS },
            >();
        }
        exponent.base.to_i32()
    }
}

/// -----------------------------------------------------------------------------
///                               **** WARNING ****
/// This interface is shared with libc++, if you change this interface you need
/// to update it in both libc and libc++. You should also be careful when adding
/// dependencies to this file, since it needs to build for all libc++ targets.
/// -----------------------------------------------------------------------------
/// A generic class to manipulate C++ floating point formats.
/// It derives its functionality to FPRepImpl above.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPBits<T, const N: i32, U = u32> {
    pub base: FPRepImpl<N, FPBits<T, N, U>, U>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy, const N: i32, U: Copy> FPBits<T, N, U> {
    #[inline]
    pub unsafe fn new(x: T) -> Self
    where
        FPStorage<N, U>: New,
    {
        let mut this = Self { base: FPRepImpl::<N, FPBits<T, N, U>, U>::new(), _of: std::marker::PhantomData };
        this.base.base.base.bits = bit_cast::<T, U>(&raw const x);
        this
    }
}

impl FPBits<f64, { FPType::IEEE754_Binary64 as i32 }, usize> {
    #[inline]
    pub unsafe fn from_usize(x: usize) -> Self {
        Self { base: FPRepImplIEEE754Binary64::with_x(x), _of: std::marker::PhantomData }
    }

    /// Floating-point conversions.
    #[inline]
    pub unsafe fn get_val(this: *const Self) -> f64 { bit_cast::<usize, f64>(&raw const (*this).base.base.base.bits) }
}
