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

/// FPStorage derives useful constants from the FPLayout above.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPStorage<const FP_TYPE: i32, T> {
    /// The floating point number representation as an unsigned integer.
    pub bits: T,
}

impl FPStorage<1, u32> {
    /// The exponent bias. Always positive.
    pub const internal_EXP_BIAS_9ae97: i32 = ((1u32 << (FPLayout_1::EXP_LEN as u32 - 1)) - 1) as i32;

    /// The bit pattern that keeps only the *significand* part.
    pub const internal_SIG_MASK_ce3e9: u32 = 0x7fffff;

    /// The bit pattern that keeps only the *exponent* part.
    pub const internal_EXP_MASK_3fa08: u32 = 0x7f800000;

    /// The bit pattern that keeps only the *sign* part.
    pub const internal_SIGN_MASK_13314: u32 = 2147483648;

    /// The bit pattern that keeps only the *exponent + significand* part.
    pub const internal_EXP_SIG_MASK_d13a0: u32 = 0x7fffffff;

    #[inline]
    pub unsafe fn internal_encode_BiasedExponent_67322(exp: FPStorage_BiasedExponent<1>) -> u32 {
        exp.base.internal_to_storage_type_const_cf02f().wrapping_shl(FPLayout_1::SIG_LEN as u32)
            & Self::internal_EXP_MASK_3fa08
    }

    #[inline]
    pub unsafe fn internal_new_d6720() -> Self { Self { bits: 0 } }

    /// Observers
    #[inline]
    pub unsafe fn internal_exp_bits_const_3e3b6(self) -> u32 { self.bits & Self::internal_EXP_MASK_3fa08 }

    #[inline]
    pub unsafe fn internal_sig_bits_const_35f17(self) -> u32 { self.bits & Self::internal_SIG_MASK_ce3e9 }

    #[inline]
    pub unsafe fn internal_exp_sig_bits_const_1eefb(self) -> u32 { self.bits & Self::internal_EXP_SIG_MASK_d13a0 }

    /// Parts
    #[inline]
    pub unsafe fn internal_biased_exponent_const_faaad(self) -> FPStorage_BiasedExponent<1> {
        FPStorage_BiasedExponent::<1>::new(
            self.internal_exp_bits_const_3e3b6().wrapping_shr(FPLayout_1::SIG_LEN as u32),
        )
    }

    #[inline]
    pub unsafe fn internal_sign_const_029e3(self) -> Sign {
        if (self.bits & Self::internal_SIGN_MASK_13314) != 0 { Sign::NEG } else { Sign::POS }
    }
}

impl FPStorage<2, usize> {
    pub const internal_EXP_BIAS_a0991: i32 = ((1u32 << (FPLayout_2::EXP_LEN as u32 - 1)) - 1) as i32;

    pub const internal_SIG_MASK_b8ba2: usize = 0xfffffffffffff;

    pub const internal_EXP_MASK_ff9c6: usize = 0x7ff0000000000000;

    pub const internal_SIGN_MASK_d8c36: usize = 9223372036854775808;

    pub const internal_EXP_SIG_MASK_53066: usize = 0x7fffffffffffffff;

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
    pub unsafe fn internal_encode_BiasedExponent_7909a(exp: FPStorage_BiasedExponent<2>) -> usize {
        exp.base.internal_to_storage_type_const_1dc9a().wrapping_shl(FPLayout_2::SIG_LEN as u32)
            & Self::internal_EXP_MASK_ff9c6
    }

    #[inline]
    pub unsafe fn encode(value: FPStorage_2_Significand) -> usize {
        value.base.internal_to_storage_type_const_cf02f() & Self::internal_SIG_MASK_b8ba2
    }

    #[inline]
    pub unsafe fn encode_BiasedExponent_Significand(
        exp: FPStorage_BiasedExponent<2>,
        sig: FPStorage_2_Significand,
    ) -> usize {
        Self::internal_encode_BiasedExponent_7909a(exp) | Self::encode(sig)
    }

    #[inline]
    pub unsafe fn encode_Sign(sign: Sign, exp: FPStorage_BiasedExponent<2>, sig: FPStorage_2_Significand) -> usize {
        if sign.is_neg() {
            return Self::internal_SIGN_MASK_d8c36 | Self::encode_BiasedExponent_Significand(exp, sig);
        }
        Self::encode_BiasedExponent_Significand(exp, sig)
    }

    #[inline]
    pub unsafe fn internal_new_ed989() -> Self { Self { bits: 0 } }

    #[inline]
    pub unsafe fn new_usize(value: usize) -> Self { Self { bits: value } }

    #[inline]
    pub unsafe fn internal_exp_bits_const_43247(self) -> usize { self.bits & Self::internal_EXP_MASK_ff9c6 }

    #[inline]
    pub unsafe fn internal_sig_bits_const_f00ab(self) -> usize { self.bits & Self::internal_SIG_MASK_b8ba2 }

    #[inline]
    pub unsafe fn internal_exp_sig_bits_const_ec19c(self) -> usize { self.bits & Self::internal_EXP_SIG_MASK_53066 }

    #[inline]
    pub unsafe fn internal_biased_exponent_const_04386(self) -> FPStorage_BiasedExponent<2> {
        FPStorage_BiasedExponent::<2>::new(
            self.internal_exp_bits_const_43247().wrapping_shr(FPLayout_2::SIG_LEN as u32) as u32,
        )
    }

    #[inline]
    pub unsafe fn set_biased_exponent(this: *mut Self, biased: FPStorage_BiasedExponent<2>) {
        (*this).bits = Self::merge(
            (*this).bits,
            Self::internal_encode_BiasedExponent_7909a(biased),
            Self::internal_EXP_MASK_ff9c6,
        );
    }

    #[inline]
    pub unsafe fn internal_sign_const_a8b5d(self) -> Sign {
        if (self.bits & Self::internal_SIGN_MASK_d8c36) != 0 { Sign::NEG } else { Sign::POS }
    }
}

/// A stongly typed integer that prevents mixing and matching integers with
/// different semantics.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPStorage_TypedInt<const FP_TYPE: i32, T> {
    pub value: T,
}

impl<const FP_TYPE: i32, T: Copy> FPStorage_TypedInt<FP_TYPE, T> {
    #[inline]
    pub unsafe fn new(value: T) -> Self { Self { value } }

    #[inline]
    pub unsafe fn internal_to_storage_type_const_cf02f(self) -> T { self.value }
}

impl<const FP_TYPE: i32> FPStorage_TypedInt<FP_TYPE, i32> {
    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.value }
}

impl FPStorage_TypedInt<2, u32> {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.value }

    #[inline]
    pub unsafe fn internal_to_storage_type_const_1dc9a(self) -> usize { self.value as usize }
}

#[inline]
pub unsafe fn op_eq<const FP_TYPE: i32>(
    a: FPStorage_TypedInt<FP_TYPE, i32>,
    b: FPStorage_TypedInt<FP_TYPE, i32>,
) -> bool {
    a.value == b.value
}

/// An opaque type to store a floating point exponent.
/// We define special values but it is valid to create arbitrary values as long
/// as they are in the range [min, max].
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPStorage_Exponent<const FP_TYPE: i32> {
    pub base: FPStorage_TypedInt<FP_TYPE, i32>,
}

impl<const FP_TYPE: i32> FPStorage_Exponent<FP_TYPE> {
    #[inline]
    pub unsafe fn new(p1: i32) -> Self { Self { base: FPStorage_TypedInt::<FP_TYPE, i32>::new(p1) } }

    #[inline]
    pub unsafe fn subnormal<const N: i32>() -> Self { Self::new(-N) }

    #[inline]
    pub unsafe fn min<const N: i32>() -> Self { Self::new(1 - N) }

    #[inline]
    pub unsafe fn zero() -> Self { Self::new(0) }
}

impl FPStorage_Exponent<2> {
    #[inline]
    pub unsafe fn max() -> Self { Self::new(FPStorage::<2, usize>::internal_EXP_BIAS_a0991) }

    #[inline]
    pub unsafe fn inf() -> Self { Self::new(FPStorage::<2, usize>::internal_EXP_BIAS_a0991 + 1) }
}

/// An opaque type to store a floating point biased exponent.
/// We define special values but it is valid to create arbitrary values as long
/// as they are in the range [zero, bits_all_ones].
/// Values greater than bits_all_ones are truncated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPStorage_BiasedExponent<const FP_TYPE: i32> {
    pub base: FPStorage_TypedInt<FP_TYPE, u32>,
}

impl<const FP_TYPE: i32> FPStorage_BiasedExponent<FP_TYPE> {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: FPStorage_TypedInt::<FP_TYPE, u32>::new(p1) } }

    #[inline]
    pub unsafe fn new_Exponent<const N: i32>(exp: FPStorage_Exponent<FP_TYPE>) -> Self {
        Self { base: FPStorage_TypedInt::<FP_TYPE, u32>::new(exp.base.to_i32().wrapping_add(N) as u32) }
    }

    /// Cast operator to get convert from BiasedExponent to Exponent.
    #[inline]
    pub unsafe fn to_Exponent<const N: i32>(self) -> FPStorage_Exponent<FP_TYPE> {
        FPStorage_Exponent::<FP_TYPE>::new((self.base.value as i32).wrapping_sub(N))
    }
}

/// An opaque type to store a floating point significand.
/// We define special values but it is valid to create arbitrary values as long
/// as they are in the range [zero, bits_all_ones].
/// Note that the semantics of the Significand are implementation dependent.
/// Values greater than bits_all_ones are truncated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPStorage_2_Significand {
    pub base: FPStorage_TypedInt<2, usize>,
}

impl FPStorage_2_Significand {
    #[inline]
    pub unsafe fn new(p1: usize) -> Self { Self { base: FPStorage_TypedInt::<2, usize>::new(p1) } }

    #[inline]
    pub unsafe fn zero() -> Self { Self::new(0) }

    #[inline]
    pub unsafe fn msb() -> Self { Self::new(1 << (FPLayout_2::SIG_LEN - 1)) }

    #[inline]
    pub unsafe fn bits_all_ones() -> Self { Self::new(FPStorage::<2, usize>::internal_SIG_MASK_b8ba2) }
}

#[inline]
pub unsafe fn op_or(a: FPStorage_2_Significand, b: FPStorage_2_Significand) -> FPStorage_2_Significand {
    FPStorage_2_Significand::new(
        a.base.internal_to_storage_type_const_cf02f() | b.base.internal_to_storage_type_const_cf02f(),
    )
}

/// This layer defines all functions that are specific to how the the floating
/// point type is encoded. It enables constructions, modification and observation
/// of values manipulated as 'StorageType'.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FPRepSem<const FP_TYPE: i32, RetT, T> {
    pub base: FPStorage<FP_TYPE, T>,
    pub _of: std::marker::PhantomData<RetT>,
}

pub type FPRepSem_1_FPBits_f32 = FPRepSem<1, FPBits_f32, u32>;

impl FPRepSem_1_FPBits_f32 {
    #[inline]
    pub unsafe fn internal_new_957a0() -> Self {
        Self { base: FPStorage::<1, u32>::internal_new_d6720(), _of: std::marker::PhantomData }
    }

    /// Observers
    #[inline]
    pub unsafe fn internal_is_zero_const_4b248(self) -> bool { self.base.internal_exp_sig_bits_const_1eefb() == 0 }

    #[inline]
    pub unsafe fn internal_is_subnormal_const_b2366(self) -> bool {
        self.base.internal_exp_bits_const_3e3b6()
            == FPStorage::<1, u32>::internal_encode_BiasedExponent_67322(FPStorage_BiasedExponent::<1>::new_Exponent::<
                { FPStorage::<1, u32>::internal_EXP_BIAS_9ae97 },
            >(
                FPStorage_Exponent::<1>::subnormal::<{ FPStorage::<1, u32>::internal_EXP_BIAS_9ae97 }>(),
            ))
    }

    /// Returns the mantissa with the implicit bit set iff the current
    /// value is a valid normal number.
    #[inline]
    pub unsafe fn internal_get_explicit_mantissa_const_e3c95(self) -> u32 {
        if self.internal_is_subnormal_const_b2366() {
            return self.base.internal_sig_bits_const_35f17();
        }
        (1 << FPLayout_1::SIG_LEN) | self.base.internal_sig_bits_const_35f17()
    }
}

pub type FPRepSem_2_FPBits_f64 = FPRepSem<2, FPBits_f64, usize>;

impl FPRepSem_2_FPBits_f64 {
    #[inline]
    pub unsafe fn internal_new_25984() -> Self {
        Self { base: FPStorage::<2, usize>::internal_new_ed989(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_usize(p1: usize) -> Self {
        Self { base: FPStorage::<2, usize>::new_usize(p1), _of: std::marker::PhantomData }
    }

    /// Builders
    #[inline]
    pub unsafe fn zero(sign: Sign) -> FPBits_f64 {
        FPBits_f64::new_usize_0(FPStorage::<2, usize>::encode_Sign(
            sign,
            FPStorage_BiasedExponent::<2>::new_Exponent::<{ FPStorage::<2, usize>::internal_EXP_BIAS_a0991 }>(
                FPStorage_Exponent::<2>::subnormal::<{ FPStorage::<2, usize>::internal_EXP_BIAS_a0991 }>(),
            ),
            FPStorage_2_Significand::zero(),
        ))
    }

    #[inline]
    pub unsafe fn one(sign: Sign) -> FPBits_f64 {
        FPBits_f64::new_usize_0(FPStorage::<2, usize>::encode_Sign(
            sign,
            FPStorage_BiasedExponent::<2>::new_Exponent::<{ FPStorage::<2, usize>::internal_EXP_BIAS_a0991 }>(
                FPStorage_Exponent::<2>::zero(),
            ),
            FPStorage_2_Significand::zero(),
        ))
    }

    #[inline]
    pub unsafe fn min_normal(sign: Sign) -> FPBits_f64 {
        FPBits_f64::new_usize_0(FPStorage::<2, usize>::encode_Sign(
            sign,
            FPStorage_BiasedExponent::<2>::new_Exponent::<{ FPStorage::<2, usize>::internal_EXP_BIAS_a0991 }>(
                FPStorage_Exponent::<2>::min::<{ FPStorage::<2, usize>::internal_EXP_BIAS_a0991 }>(),
            ),
            FPStorage_2_Significand::zero(),
        ))
    }

    #[inline]
    pub unsafe fn max_normal(sign: Sign) -> FPBits_f64 {
        FPBits_f64::new_usize_0(FPStorage::<2, usize>::encode_Sign(
            sign,
            FPStorage_BiasedExponent::<2>::new_Exponent::<{ FPStorage::<2, usize>::internal_EXP_BIAS_a0991 }>(
                FPStorage_Exponent::<2>::max(),
            ),
            FPStorage_2_Significand::bits_all_ones(),
        ))
    }

    #[inline]
    pub unsafe fn inf(sign: Sign) -> FPBits_f64 {
        FPBits_f64::new_usize_0(FPStorage::<2, usize>::encode_Sign(
            sign,
            FPStorage_BiasedExponent::<2>::new_Exponent::<{ FPStorage::<2, usize>::internal_EXP_BIAS_a0991 }>(
                FPStorage_Exponent::<2>::inf(),
            ),
            FPStorage_2_Significand::zero(),
        ))
    }

    #[inline]
    pub unsafe fn quiet_nan(sign: Sign, v: usize) -> FPBits_f64 {
        FPBits_f64::new_usize_0(FPStorage::<2, usize>::encode_Sign(
            sign,
            FPStorage_BiasedExponent::<2>::new_Exponent::<{ FPStorage::<2, usize>::internal_EXP_BIAS_a0991 }>(
                FPStorage_Exponent::<2>::inf(),
            ),
            op_or(FPStorage_2_Significand::msb(), FPStorage_2_Significand::new(v)),
        ))
    }

    #[inline]
    pub unsafe fn internal_is_zero_const_8cafa(self) -> bool { self.base.internal_exp_sig_bits_const_ec19c() == 0 }

    #[inline]
    pub unsafe fn is_nan(self) -> bool {
        self.base.internal_exp_sig_bits_const_ec19c()
            > FPStorage::<2, usize>::encode_BiasedExponent_Significand(
                FPStorage_BiasedExponent::<2>::new_Exponent::<{ FPStorage::<2, usize>::internal_EXP_BIAS_a0991 }>(
                    FPStorage_Exponent::<2>::inf(),
                ),
                FPStorage_2_Significand::zero(),
            )
    }

    #[inline]
    pub unsafe fn is_quiet_nan(self) -> bool {
        self.base.internal_exp_sig_bits_const_ec19c()
            >= FPStorage::<2, usize>::encode_BiasedExponent_Significand(
                FPStorage_BiasedExponent::<2>::new_Exponent::<{ FPStorage::<2, usize>::internal_EXP_BIAS_a0991 }>(
                    FPStorage_Exponent::<2>::inf(),
                ),
                FPStorage_2_Significand::msb(),
            )
    }

    #[inline]
    pub unsafe fn is_signaling_nan(self) -> bool { self.is_nan() && !self.is_quiet_nan() }

    #[inline]
    pub unsafe fn is_inf(self) -> bool {
        self.base.internal_exp_sig_bits_const_ec19c()
            == FPStorage::<2, usize>::encode_BiasedExponent_Significand(
                FPStorage_BiasedExponent::<2>::new_Exponent::<{ FPStorage::<2, usize>::internal_EXP_BIAS_a0991 }>(
                    FPStorage_Exponent::<2>::inf(),
                ),
                FPStorage_2_Significand::zero(),
            )
    }

    #[inline]
    pub unsafe fn is_finite(self) -> bool {
        self.base.internal_exp_bits_const_43247()
            != FPStorage::<2, usize>::internal_encode_BiasedExponent_7909a(
                FPStorage_BiasedExponent::<2>::new_Exponent::<{ FPStorage::<2, usize>::internal_EXP_BIAS_a0991 }>(
                    FPStorage_Exponent::<2>::inf(),
                ),
            )
    }

    #[inline]
    pub unsafe fn internal_is_subnormal_const_17ca5(self) -> bool {
        self.base.internal_exp_bits_const_43247()
            == FPStorage::<2, usize>::internal_encode_BiasedExponent_7909a(
                FPStorage_BiasedExponent::<2>::new_Exponent::<{ FPStorage::<2, usize>::internal_EXP_BIAS_a0991 }>(
                    FPStorage_Exponent::<2>::subnormal::<{ FPStorage::<2, usize>::internal_EXP_BIAS_a0991 }>(),
                ),
            )
    }

    #[inline]
    pub unsafe fn is_normal(self) -> bool { self.is_finite() && !self.internal_is_subnormal_const_17ca5() }

    #[inline]
    pub unsafe fn internal_get_explicit_mantissa_const_17ea5(self) -> usize {
        if self.internal_is_subnormal_const_17ca5() {
            return self.base.internal_sig_bits_const_f00ab();
        }
        (1 << FPLayout_2::SIG_LEN) | self.base.internal_sig_bits_const_f00ab()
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
pub struct FPRepImpl<const FP_TYPE: i32, RetT, T> {
    pub base: FPRepSem<FP_TYPE, RetT, T>,
    pub _of: std::marker::PhantomData<RetT>,
}

pub type FPRepImpl_1_FPBits_f32 = FPRepImpl<1, FPBits_f32, u32>;

pub type FPRepImpl_2_FPBits_f64 = FPRepImpl<2, FPBits_f64, usize>;

impl FPRepImpl_1_FPBits_f32 {
    /// CTors
    #[inline]
    pub unsafe fn internal_new_01cb6() -> Self {
        Self { base: FPRepSem_1_FPBits_f32::internal_new_957a0(), _of: std::marker::PhantomData }
    }

    /// If the number is subnormal, the exponent is treated as if it were the
    /// minimum exponent for a normal number. This is to keep continuity between
    /// the normal and subnormal ranges, but it causes problems for functions where
    /// values are calculated from the exponent, since just subtracting the bias
    /// will give a slightly incorrect result. Additionally, zero has an exponent
    /// of zero, and that should actually be treated as zero.
    #[inline]
    pub unsafe fn internal_get_explicit_exponent_const_1b004(self) -> i32 {
        let mut exponent = self
            .base
            .base
            .internal_biased_exponent_const_faaad()
            .to_Exponent::<{ FPStorage::<1, u32>::internal_EXP_BIAS_9ae97 }>();
        if self.base.internal_is_zero_const_4b248() {
            exponent = FPStorage_Exponent::<1>::zero();
        }
        if op_eq::<1>(
            exponent.base,
            FPStorage_Exponent::<1>::subnormal::<{ FPStorage::<1, u32>::internal_EXP_BIAS_9ae97 }>().base,
        ) {
            exponent = FPStorage_Exponent::<1>::min::<{ FPStorage::<1, u32>::internal_EXP_BIAS_9ae97 }>();
        }
        exponent.base.to_i32()
    }
}

impl FPRepImpl_2_FPBits_f64 {
    #[inline]
    pub unsafe fn internal_new_7916f() -> Self {
        Self { base: FPRepSem_2_FPBits_f64::internal_new_25984(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_usize(x: usize) -> Self {
        Self { base: FPRepSem_2_FPBits_f64::new_usize(x), _of: std::marker::PhantomData }
    }

    /// Representation
    #[inline]
    pub unsafe fn uintval(self) -> usize { self.base.base.bits & FPStorage::<2, usize>::FP_MASK }

    /// Modifiers
    #[inline]
    pub unsafe fn abs(self) -> FPBits_f64 {
        FPBits_f64::new_usize_0(self.base.base.bits & FPStorage::<2, usize>::internal_EXP_SIG_MASK_53066)
    }

    #[inline]
    pub unsafe fn is_inf_or_nan(self) -> bool { !self.base.is_finite() }

    #[inline]
    pub unsafe fn is_neg(self) -> bool { self.base.base.internal_sign_const_a8b5d().is_neg() }

    #[inline]
    pub unsafe fn is_pos(self) -> bool { self.base.base.internal_sign_const_a8b5d().is_pos() }

    #[inline]
    pub unsafe fn get_biased_exponent(self) -> u16 {
        self.base.base.internal_biased_exponent_const_04386().base.to_u32() as u16
    }

    #[inline]
    pub unsafe fn set_biased_exponent(this: *mut Self, biased: usize) {
        FPStorage::<2, usize>::set_biased_exponent(
            this as *mut FPStorage<2, usize>,
            FPStorage_BiasedExponent::<2>::new(biased as u32),
        );
    }

    #[inline]
    pub unsafe fn get_exponent(self) -> i32 {
        self.base
            .base
            .internal_biased_exponent_const_04386()
            .to_Exponent::<{ FPStorage::<2, usize>::internal_EXP_BIAS_a0991 }>()
            .base
            .to_i32()
    }

    #[inline]
    pub unsafe fn internal_get_explicit_exponent_const_46ead(self) -> i32 {
        let mut exponent = self
            .base
            .base
            .internal_biased_exponent_const_04386()
            .to_Exponent::<{ FPStorage::<2, usize>::internal_EXP_BIAS_a0991 }>();
        if self.base.internal_is_zero_const_8cafa() {
            exponent = FPStorage_Exponent::<2>::zero();
        }
        if op_eq::<2>(
            exponent.base,
            FPStorage_Exponent::<2>::subnormal::<{ FPStorage::<2, usize>::internal_EXP_BIAS_a0991 }>().base,
        ) {
            exponent = FPStorage_Exponent::<2>::min::<{ FPStorage::<2, usize>::internal_EXP_BIAS_a0991 }>();
        }
        exponent.base.to_i32()
    }

    #[inline]
    pub unsafe fn get_mantissa(self) -> usize { self.base.base.bits & FPStorage::<2, usize>::FRACTION_MASK }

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
    pub unsafe fn create_value(sign: Sign, biased_exp: usize, mantissa: usize) -> FPBits_f64 {
        FPBits_f64::new_usize_0(FPStorage::<2, usize>::encode_Sign(
            sign,
            FPStorage_BiasedExponent::<2>::new(biased_exp as u32),
            FPStorage_2_Significand::new(mantissa),
        ))
    }
}

/// Comparison
#[inline]
pub unsafe fn op_eq_FPRepImpl_2_FPBits_f64(a: FPRepImpl_2_FPBits_f64, b: FPRepImpl_2_FPBits_f64) -> bool {
    a.uintval() == b.uintval()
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
pub struct FPBits<T, const N: i32, U> {
    pub base: FPRepImpl<N, FPBits<T, N, U>, U>,
    pub _of: std::marker::PhantomData<T>,
}

pub type FPBits_f64 = FPBits<f64, 2, usize>;

pub type FPBits_f32 = FPBits<f32, 1, u32>;

impl FPBits_f64 {
    #[inline]
    pub unsafe fn new_f64_0(x: f64) -> Self {
        let mut this = Self { base: FPRepImpl_2_FPBits_f64::internal_new_7916f(), _of: std::marker::PhantomData };
        this.base.base.base.bits = bit_cast::<f64, usize>(&raw const x);
        this
    }

    #[inline]
    pub unsafe fn new_usize_0(x: usize) -> Self {
        Self { base: FPRepImpl_2_FPBits_f64::new_usize(x), _of: std::marker::PhantomData }
    }

    /// Floating-point conversions.
    #[inline]
    pub unsafe fn get_val(this: *const Self) -> f64 { bit_cast::<usize, f64>(&raw const (*this).base.base.base.bits) }
}

impl FPBits_f32 {
    #[inline]
    pub unsafe fn new_f32_0(x: f32) -> Self {
        let mut this = Self { base: FPRepImpl_1_FPBits_f32::internal_new_01cb6(), _of: std::marker::PhantomData };
        this.base.base.base.bits = bit_cast::<f32, u32>(&raw const x);
        this
    }
}
