// Copyright 2014 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/numerics/safe_conversions_impl.h

// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.

// IWYU pragma: private, include "src/base/numerics/safe_conversions.h"

/// The std library doesn't provide a binary max_exponent for integers, however
/// we can compute an analog using std::numeric_limits<>::digits.
pub const kMaxExponent_f64: i32 = 1024;

pub const kMaxExponent_f32: i32 = 128;

pub const kMaxExponent_i32: i32 = 31 + 1;

pub const kMaxExponent_isize: i32 = 63 + 1;

pub const kMaxExponent_u32: i32 = 32 + 1;

pub const kMaxExponent_usize: i32 = 64 + 1;

/// Determines if a numeric value is negative without throwing compiler
/// warnings on: unsigned(value) < 0.
#[inline]
pub unsafe fn IsValueNegative_i32(value: i32) -> bool { value < 0 }

#[inline]
pub unsafe fn IsValueNegative_isize(value: isize) -> bool { value < 0 }

#[inline]
pub unsafe fn IsValueNegative_i16(value: i16) -> bool { value < 0 }

#[inline]
pub unsafe fn IsValueNegative_i8(value: i8) -> bool { value < 0 }

#[inline]
pub unsafe fn IsValueNegative<T: Copy>(value: T) -> bool { false }

/// This performs a fast negation, returning a signed value. It works on unsigned
/// arguments, but probably doesn't do what you want for any unsigned value
/// larger than max / 2 + 1 (i.e. signed min cast to unsigned).
#[inline]
pub unsafe fn ConditionalNegate_i32(x: i32, is_negative: bool) -> i32 {
    (x ^ (is_negative as i32).wrapping_neg()).wrapping_add(is_negative as i32)
}

#[inline]
pub unsafe fn ConditionalNegate_u32(x: u32, is_negative: bool) -> i32 {
    (x as i32 ^ (is_negative as i32).wrapping_neg()).wrapping_add(is_negative as i32)
}

#[inline]
pub unsafe fn ConditionalNegate_usize(x: usize, is_negative: bool) -> isize {
    (x as isize ^ (is_negative as isize).wrapping_neg()).wrapping_add(is_negative as isize)
}

/// This performs a safe, absolute value via unsigned overflow.
#[inline]
pub unsafe fn SafeUnsignedAbs_i32(value: i32) -> u32 {
    if IsValueNegative_i32(value) { 0u32.wrapping_sub(value as u32) } else { value as u32 }
}

#[inline]
pub unsafe fn SafeUnsignedAbs_isize(value: isize) -> usize {
    if IsValueNegative_isize(value) { 0usize.wrapping_sub(value as usize) } else { value as usize }
}

#[inline]
pub unsafe fn SafeUnsignedAbs_i16(value: i16) -> u16 {
    if IsValueNegative_i16(value) { 0u32.wrapping_sub(value as u16 as u32) as u16 } else { value as u16 }
}

#[inline]
pub unsafe fn SafeUnsignedAbs_i8(value: i8) -> u8 {
    if IsValueNegative_i8(value) { 0u32.wrapping_sub(value as u8 as u32) as u8 } else { value as u8 }
}

#[inline]
pub unsafe fn SafeUnsignedAbs_u8(value: u8) -> u8 {
    if IsValueNegative::<u8>(value) { 0u32.wrapping_sub(value as u32) as u8 } else { value }
}

#[inline]
pub unsafe fn SafeUnsignedAbs_u32(value: u32) -> u32 {
    if IsValueNegative::<u32>(value) { 0u32.wrapping_sub(value) } else { value }
}

#[inline]
pub unsafe fn SafeUnsignedAbs_usize(value: usize) -> usize {
    if IsValueNegative::<usize>(value) { 0usize.wrapping_sub(value) } else { value }
}

#[inline]
pub unsafe fn SafeUnsignedAbs_u16(value: u16) -> u16 {
    if IsValueNegative::<u16>(value) { 0u32.wrapping_sub(value as u32) as u16 } else { value }
}

/// Forces a crash, like a NOTREACHED(). Used for numeric boundary errors.
/// Also used in a constexpr template to trigger a compilation failure on
/// an error condition.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckOnFailure {
    pub _empty: u8,
}

impl CheckOnFailure {
    #[inline]
    pub unsafe fn HandleFailure<T: Copy>() -> T { rt::trap() }
}

/// This class wraps the range constraints as separate booleans so the compiler
/// can identify constants and eliminate unused code paths.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeCheck {
    /// Do not change the order of these member variables. The integral conversion
    /// optimization depends on this exact order.
    pub is_underflow_: bool,
    pub is_overflow_: bool,
}

impl RangeCheck {
    #[inline]
    pub unsafe fn new(is_in_lower_bound: bool, is_in_upper_bound: bool) -> Self {
        Self { is_underflow_: !is_in_lower_bound, is_overflow_: !is_in_upper_bound }
    }

    #[inline]
    pub unsafe fn IsValid(self) -> bool { !self.is_overflow_ && !self.is_underflow_ }

    #[inline]
    pub unsafe fn IsOverflowFlagSet(self) -> bool { self.is_overflow_ }

    #[inline]
    pub unsafe fn IsUnderflowFlagSet(self) -> bool { self.is_underflow_ }
}

/// The following helper template addresses a corner case in range checks for
/// conversion from a floating-point type to an integral type of smaller range
/// but larger precision (e.g. float -> unsigned). The problem is as follows:
///   1. Integral maximum is always one less than a power of two, so it must be
///      truncated to fit the mantissa of the floating point. The direction of
///      rounding is implementation defined, but by default it's always IEEE
///      floats, which round to nearest and thus result in a value of larger
///      magnitude than the integral value.
///      Example: float f = UINT_MAX; // f is 4294967296f but UINT_MAX
///                                   // is 4294967295u.
///   2. If the floating point value is equal to the promoted integral maximum
///      value, a range check will erroneously pass.
///      Example: (4294967296f <= 4294967295u) // This is true due to a precision
///                                            // loss in rounding up to float.
///   3. When the floating point value is then converted to an integral, the
///      resulting value is out of range for the target integral type and
///      thus is implementation defined.
///      Example: unsigned u = (float)INT_MAX; // u will typically overflow to 0.
/// To fix this bug we manually truncate the maximum value when the destination
/// type is an integral of larger precision than the source floating-point type,
/// such that the resulting maximum is represented exactly as a floating point.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange<Dst, Src> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Dst, Src)>,
}

/// Computes the mask required to make an accurate comparison between types.
pub const internal_kShift_ff038: i32 = 0;

pub const internal_kShift_b3920: i32 = if kMaxExponent_f64 > kMaxExponent_isize { 63 - 53 } else { 0 };

impl NarrowingRange<isize, f32> {
    pub const internal_kShift_034ca: i32 = if kMaxExponent_f32 > kMaxExponent_isize { 63 - 24 } else { 0 };
}

impl NarrowingRange<u32, i32> {
    pub const internal_kShift_b4788: i32 = if kMaxExponent_i32 > kMaxExponent_u32 { 32 - 31 } else { 0 };
}

pub const internal_kShift_1fea4: i32 = if kMaxExponent_f64 > kMaxExponent_usize { 64 - 53 } else { 0 };

impl NarrowingRange<usize, f32> {
    pub const internal_kShift_27a12: i32 = if kMaxExponent_f32 > kMaxExponent_usize { 64 - 24 } else { 0 };
}

impl NarrowingRange<usize, i32> {
    pub const internal_kShift_31d78: i32 = if kMaxExponent_i32 > kMaxExponent_usize { 64 - 31 } else { 0 };
}

impl<Dst: Copy> NarrowingRange<Dst, f64> {
    #[inline]
    pub unsafe fn Adjust(value: Dst) -> Dst { value }
}

impl<Src: Copy> NarrowingRange<i32, Src> {
    #[inline]
    pub unsafe fn Adjust_i32<const N: i32>(value: i32) -> i32 {
        ConditionalNegate_u32(SafeUnsignedAbs_i32(value) & !((1 << N) - 1), IsValueNegative_i32(value))
    }

    #[inline]
    pub unsafe fn internal_max_b40a5<const N: i32>() -> i32 { Self::Adjust_i32::<N>(i32::MAX) }

    #[inline]
    pub unsafe fn internal_lowest_829a9<const N: i32>() -> i32 { Self::Adjust_i32::<N>(i32::MIN) }
}

impl<Src: Copy> NarrowingRange<isize, Src> {
    #[inline]
    pub unsafe fn Adjust_isize<const N: i32>(value: isize) -> isize {
        ConditionalNegate_usize(SafeUnsignedAbs_isize(value) & !((1 << N) - 1), IsValueNegative_isize(value))
    }

    #[inline]
    pub unsafe fn internal_max_3a0f9<const N: i32>() -> isize { Self::Adjust_isize::<N>(isize::MAX) }

    #[inline]
    pub unsafe fn internal_lowest_1870f<const N: i32>() -> isize { Self::Adjust_isize::<N>(isize::MIN) }
}

impl<Src: Copy> NarrowingRange<i16, Src> {
    #[inline]
    pub unsafe fn Adjust_i16(value: i16) -> i16 {
        ConditionalNegate_i32(
            SafeUnsignedAbs_i16(value) as i32 & !((1 << internal_kShift_ff038) - 1),
            IsValueNegative_i16(value),
        ) as i16
    }

    #[inline]
    pub unsafe fn internal_max_e177d() -> i16 { Self::Adjust_i16(i16::MAX) }

    #[inline]
    pub unsafe fn internal_lowest_27361() -> i16 { Self::Adjust_i16(i16::MIN) }
}

impl<Src: Copy> NarrowingRange<i8, Src> {
    #[inline]
    pub unsafe fn Adjust_i8(value: i8) -> i8 {
        ConditionalNegate_i32(
            SafeUnsignedAbs_i8(value) as i32 & !((1 << internal_kShift_ff038) - 1),
            IsValueNegative_i8(value),
        ) as i8
    }

    #[inline]
    pub unsafe fn internal_max_f115f() -> i8 { Self::Adjust_i8(i8::MAX) }

    #[inline]
    pub unsafe fn internal_lowest_3587d() -> i8 { Self::Adjust_i8(i8::MIN) }
}

impl<Src: Copy> NarrowingRange<u8, Src> {
    #[inline]
    pub unsafe fn Adjust_u8(value: u8) -> u8 {
        ConditionalNegate_i32(
            SafeUnsignedAbs_u8(value) as i32 & !((1 << internal_kShift_ff038) - 1),
            IsValueNegative::<u8>(value),
        ) as u8
    }

    #[inline]
    pub unsafe fn internal_max_d517f() -> u8 { Self::Adjust_u8(u8::MAX) }

    #[inline]
    pub unsafe fn internal_lowest_2d193() -> u8 { Self::Adjust_u8(u8::MIN) }
}

impl<Src: Copy> NarrowingRange<u32, Src> {
    #[inline]
    pub unsafe fn Adjust_u32<const N: i32>(value: u32) -> u32 {
        ConditionalNegate_u32(SafeUnsignedAbs_u32(value) & !((1 << N) - 1), IsValueNegative::<u32>(value)) as u32
    }

    #[inline]
    pub unsafe fn internal_max_1de39<const N: i32>() -> u32 { Self::Adjust_u32::<N>(u32::MAX) }

    #[inline]
    pub unsafe fn internal_lowest_2dfdf<const N: i32>() -> u32 { Self::Adjust_u32::<N>(u32::MIN) }
}

impl<Src: Copy> NarrowingRange<usize, Src> {
    #[inline]
    pub unsafe fn Adjust_usize<const N: i32>(value: usize) -> usize {
        ConditionalNegate_usize(SafeUnsignedAbs_usize(value) & !((1 << N) - 1), IsValueNegative::<usize>(value))
            as usize
    }

    #[inline]
    pub unsafe fn internal_max_8505d<const N: i32>() -> usize { Self::Adjust_usize::<N>(usize::MAX) }

    #[inline]
    pub unsafe fn internal_lowest_1d9f5<const N: i32>() -> usize { Self::Adjust_usize::<N>(usize::MIN) }
}

impl<Src: Copy> NarrowingRange<u16, Src> {
    #[inline]
    pub unsafe fn Adjust_u16(value: u16) -> u16 {
        ConditionalNegate_i32(
            SafeUnsignedAbs_u16(value) as i32 & !((1 << internal_kShift_ff038) - 1),
            IsValueNegative::<u16>(value),
        ) as u16
    }

    #[inline]
    pub unsafe fn internal_max_74f8f() -> u16 { Self::Adjust_u16(u16::MAX) }

    #[inline]
    pub unsafe fn internal_lowest_f4ea9() -> u16 { Self::Adjust_u16(u16::MIN) }
}

impl NarrowingRange<f64, f64> {
    #[inline]
    pub unsafe fn internal_max_3cd67() -> f64 { Self::Adjust(f64::MAX) }

    #[inline]
    pub unsafe fn internal_lowest_62cf3() -> f64 { Self::Adjust(f64::MIN) }
}

impl NarrowingRange<f32, f64> {
    #[inline]
    pub unsafe fn internal_max_75926() -> f32 { Self::Adjust(f32::MAX) }

    #[inline]
    pub unsafe fn internal_lowest_22bb5() -> f32 { Self::Adjust(f32::MIN) }
}

// The following templates are for ranges that must be verified at runtime. We
// split it into checks based on signedness to avoid confusing casts and
// compiler warnings on signed an unsigned comparisons.

/// Default case, used for same sign narrowing: The range is contained for normal
/// limits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_DstRangeRelationToSrcRangeImpl_3ee25<Dst, const DstSign: i32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Dst>,
}

impl internal_DstRangeRelationToSrcRangeImpl_3ee25<f64, 1> {
    #[inline]
    pub unsafe fn Check(value: f64) -> RangeCheck {
        RangeCheck::new(
            f64::MIN >= NarrowingRange::<f64, f64>::internal_lowest_62cf3()
                || value >= NarrowingRange::<f64, f64>::internal_lowest_62cf3(),
            f64::MAX <= NarrowingRange::<f64, f64>::internal_max_3cd67()
                || value <= NarrowingRange::<f64, f64>::internal_max_3cd67(),
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_3ee25<i32, 1> {
    #[inline]
    pub unsafe fn Check_i32(value: i32) -> RangeCheck {
        RangeCheck::new(
            i32::MIN >= NarrowingRange::<i32, i32>::internal_lowest_829a9::<{ internal_kShift_ff038 }>()
                || value >= NarrowingRange::<i32, i32>::internal_lowest_829a9::<{ internal_kShift_ff038 }>(),
            i32::MAX <= NarrowingRange::<i32, i32>::internal_max_b40a5::<{ internal_kShift_ff038 }>()
                || value <= NarrowingRange::<i32, i32>::internal_max_b40a5::<{ internal_kShift_ff038 }>(),
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_3ee25<u32, 0> {
    #[inline]
    pub unsafe fn Check_u32(value: u32) -> RangeCheck {
        RangeCheck::new(
            u32::MIN >= NarrowingRange::<u32, u32>::internal_lowest_2dfdf::<{ internal_kShift_ff038 }>()
                || value >= NarrowingRange::<u32, u32>::internal_lowest_2dfdf::<{ internal_kShift_ff038 }>(),
            u32::MAX <= NarrowingRange::<u32, u32>::internal_max_1de39::<{ internal_kShift_ff038 }>()
                || value <= NarrowingRange::<u32, u32>::internal_max_1de39::<{ internal_kShift_ff038 }>(),
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_3ee25<usize, 0> {
    #[inline]
    pub unsafe fn Check_usize(value: usize) -> RangeCheck {
        RangeCheck::new(
            usize::MIN >= NarrowingRange::<usize, usize>::internal_lowest_1d9f5::<{ internal_kShift_ff038 }>()
                || value >= NarrowingRange::<usize, usize>::internal_lowest_1d9f5::<{ internal_kShift_ff038 }>(),
            usize::MAX <= NarrowingRange::<usize, usize>::internal_max_8505d::<{ internal_kShift_ff038 }>()
                || value <= NarrowingRange::<usize, usize>::internal_max_8505d::<{ internal_kShift_ff038 }>(),
        )
    }
}

/// Signed to signed narrowing: Both the upper and lower boundaries may be
/// exceeded for standard limits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_DstRangeRelationToSrcRangeImpl_ac319<Dst, Src> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Dst, Src)>,
}

impl internal_DstRangeRelationToSrcRangeImpl_ac319<f32, f64> {
    #[inline]
    pub unsafe fn internal_Check_f64_31c22(value: f64) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange::<f32, f64>::internal_lowest_22bb5() as f64,
            value <= NarrowingRange::<f32, f64>::internal_max_75926() as f64,
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_ac319<i32, f64> {
    #[inline]
    pub unsafe fn internal_Check_f64_70fab(value: f64) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange::<i32, f64>::internal_lowest_829a9::<{ internal_kShift_ff038 }>() as f64,
            value <= NarrowingRange::<i32, f64>::internal_max_b40a5::<{ internal_kShift_ff038 }>() as f64,
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_ac319<i32, isize> {
    #[inline]
    pub unsafe fn internal_Check_isize_624b5(value: isize) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange::<i32, isize>::internal_lowest_829a9::<{ internal_kShift_ff038 }>() as isize,
            value <= NarrowingRange::<i32, isize>::internal_max_b40a5::<{ internal_kShift_ff038 }>() as isize,
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_ac319<isize, f64> {
    #[inline]
    pub unsafe fn internal_Check_f64_35ecb(value: f64) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange::<isize, f64>::internal_lowest_1870f::<{ internal_kShift_b3920 }>() as f64,
            value <= NarrowingRange::<isize, f64>::internal_max_3a0f9::<{ internal_kShift_b3920 }>() as f64,
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_ac319<isize, f32> {
    #[inline]
    pub unsafe fn internal_Check_f32_daa7d(value: f32) -> RangeCheck {
        RangeCheck::new(
            value
                >= NarrowingRange::<isize, f32>::internal_lowest_1870f::<
                    { NarrowingRange::<isize, f32>::internal_kShift_034ca },
                >() as f32,
            value
                <= NarrowingRange::<isize, f32>::internal_max_3a0f9::<
                    { NarrowingRange::<isize, f32>::internal_kShift_034ca },
                >() as f32,
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_ac319<i16, f64> {
    #[inline]
    pub unsafe fn internal_Check_f64_a466a(value: f64) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange::<i16, f64>::internal_lowest_27361() as i32 as f64,
            value <= NarrowingRange::<i16, f64>::internal_max_e177d() as i32 as f64,
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_ac319<i16, i32> {
    #[inline]
    pub unsafe fn Check_i32(value: i32) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange::<i16, i32>::internal_lowest_27361() as i32,
            value <= NarrowingRange::<i16, i32>::internal_max_e177d() as i32,
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_ac319<i16, isize> {
    #[inline]
    pub unsafe fn internal_Check_isize_8ecaf(value: isize) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange::<i16, isize>::internal_lowest_27361() as isize,
            value <= NarrowingRange::<i16, isize>::internal_max_e177d() as isize,
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_ac319<i8, f64> {
    #[inline]
    pub unsafe fn internal_Check_f64_89bcb(value: f64) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange::<i8, f64>::internal_lowest_3587d() as i32 as f64,
            value <= NarrowingRange::<i8, f64>::internal_max_f115f() as i32 as f64,
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_ac319<i8, i16> {
    #[inline]
    pub unsafe fn Check_i16(value: i16) -> RangeCheck {
        RangeCheck::new(
            value as i32 >= NarrowingRange::<i8, i16>::internal_lowest_3587d() as i32,
            value as i32 <= NarrowingRange::<i8, i16>::internal_max_f115f() as i32,
        )
    }
}

/// Unsigned to unsigned narrowing: Only the upper bound can be exceeded for
/// standard limits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_DstRangeRelationToSrcRangeImpl_f5fbd<Dst> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Dst>,
}

impl internal_DstRangeRelationToSrcRangeImpl_f5fbd<u8> {
    #[inline]
    pub unsafe fn internal_Check_usize_41041(value: usize) -> RangeCheck {
        RangeCheck::new(
            NarrowingRange::<u8, usize>::internal_lowest_2d193() == 0
                || value >= NarrowingRange::<u8, usize>::internal_lowest_2d193() as usize,
            value <= NarrowingRange::<u8, usize>::internal_max_d517f() as usize,
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_f5fbd<u32> {
    #[inline]
    pub unsafe fn internal_Check_usize_c353a(value: usize) -> RangeCheck {
        RangeCheck::new(
            NarrowingRange::<u32, usize>::internal_lowest_2dfdf::<{ internal_kShift_ff038 }>() == 0
                || value >= NarrowingRange::<u32, usize>::internal_lowest_2dfdf::<{ internal_kShift_ff038 }>() as usize,
            value <= NarrowingRange::<u32, usize>::internal_max_1de39::<{ internal_kShift_ff038 }>() as usize,
        )
    }
}

/// Unsigned to signed: Only the upper bound can be exceeded for standard limits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_DstRangeRelationToSrcRangeImpl_c7ddd<Dst, Src> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Dst, Src)>,
}

impl internal_DstRangeRelationToSrcRangeImpl_c7ddd<i32, u32> {
    #[inline]
    pub unsafe fn Check(value: u32) -> RangeCheck {
        RangeCheck::new(
            NarrowingRange::<i32, u32>::internal_lowest_829a9::<{ internal_kShift_ff038 }>() <= 0
                || value >= NarrowingRange::<i32, u32>::internal_lowest_829a9::<{ internal_kShift_ff038 }>() as u32,
            value <= NarrowingRange::<i32, u32>::internal_max_b40a5::<{ internal_kShift_ff038 }>() as u32,
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_c7ddd<i32, usize> {
    #[inline]
    pub unsafe fn internal_Check_usize_f2ea3(value: usize) -> RangeCheck {
        RangeCheck::new(
            NarrowingRange::<i32, usize>::internal_lowest_829a9::<{ internal_kShift_ff038 }>() <= 0
                || value >= NarrowingRange::<i32, usize>::internal_lowest_829a9::<{ internal_kShift_ff038 }>() as usize,
            value <= NarrowingRange::<i32, usize>::internal_max_b40a5::<{ internal_kShift_ff038 }>() as usize,
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_c7ddd<isize, usize> {
    #[inline]
    pub unsafe fn internal_Check_usize_d50c4(value: usize) -> RangeCheck {
        RangeCheck::new(
            NarrowingRange::<isize, usize>::internal_lowest_1870f::<{ internal_kShift_ff038 }>() <= 0
                || value
                    >= NarrowingRange::<isize, usize>::internal_lowest_1870f::<{ internal_kShift_ff038 }>() as usize,
            value <= NarrowingRange::<isize, usize>::internal_max_3a0f9::<{ internal_kShift_ff038 }>() as usize,
        )
    }
}

/// Signed to unsigned: The upper boundary may be exceeded for a narrower Dst,
/// and any negative value exceeds the lower boundary for standard limits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_DstRangeRelationToSrcRangeImpl_161c7<Dst, Src> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Dst, Src)>,
}

impl internal_DstRangeRelationToSrcRangeImpl_161c7<u8, f64> {
    #[inline]
    pub unsafe fn internal_Check_f64_15f0a(value: f64) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero = value > -1.0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange::<u8, f64>::internal_lowest_2d193() == 0
                    || rt::f64_to_u8(value) >= NarrowingRange::<u8, f64>::internal_lowest_2d193()),
            f64::MAX <= NarrowingRange::<u8, f64>::internal_max_d517f() as f64
                || value <= NarrowingRange::<u8, f64>::internal_max_d517f() as f64,
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_161c7<u8, i32> {
    #[inline]
    pub unsafe fn internal_Check_i32_27821(value: i32) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero = value >= 0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange::<u8, i32>::internal_lowest_2d193() == 0
                    || value as u8 >= NarrowingRange::<u8, i32>::internal_lowest_2d193()),
            i32::MAX <= NarrowingRange::<u8, i32>::internal_max_d517f() as i32
                || value <= NarrowingRange::<u8, i32>::internal_max_d517f() as i32,
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_161c7<u8, isize> {
    #[inline]
    pub unsafe fn Check_isize(value: isize) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero = value >= 0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange::<u8, isize>::internal_lowest_2d193() == 0
                    || value as u8 >= NarrowingRange::<u8, isize>::internal_lowest_2d193()),
            isize::MAX <= NarrowingRange::<u8, isize>::internal_max_d517f() as isize
                || value <= NarrowingRange::<u8, isize>::internal_max_d517f() as isize,
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_161c7<u8, i16> {
    #[inline]
    pub unsafe fn Check_i16(value: i16) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero = value >= 0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange::<u8, i16>::internal_lowest_2d193() == 0
                    || value as u8 >= NarrowingRange::<u8, i16>::internal_lowest_2d193()),
            i16::MAX as i32 <= NarrowingRange::<u8, i16>::internal_max_d517f() as i32
                || value as i32 <= NarrowingRange::<u8, i16>::internal_max_d517f() as i32,
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_161c7<u32, f64> {
    #[inline]
    pub unsafe fn internal_Check_f64_246b7(value: f64) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero = value > -1.0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange::<u32, f64>::internal_lowest_2dfdf::<{ internal_kShift_ff038 }>() == 0
                    || rt::f64_to_u32(value)
                        >= NarrowingRange::<u32, f64>::internal_lowest_2dfdf::<{ internal_kShift_ff038 }>()),
            f64::MAX <= NarrowingRange::<u32, f64>::internal_max_1de39::<{ internal_kShift_ff038 }>() as f64
                || value <= NarrowingRange::<u32, f64>::internal_max_1de39::<{ internal_kShift_ff038 }>() as f64,
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_161c7<u32, i32> {
    #[inline]
    pub unsafe fn internal_Check_i32_0f791(value: i32) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero = value >= 0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange::<u32, i32>::internal_lowest_2dfdf::<
                    { NarrowingRange::<u32, i32>::internal_kShift_b4788 },
                >() == 0
                    || value as u32
                        >= NarrowingRange::<u32, i32>::internal_lowest_2dfdf::<
                            { NarrowingRange::<u32, i32>::internal_kShift_b4788 },
                        >()),
            i32::MAX as u32
                <= NarrowingRange::<u32, i32>::internal_max_1de39::<
                    { NarrowingRange::<u32, i32>::internal_kShift_b4788 },
                >()
                || value as u32
                    <= NarrowingRange::<u32, i32>::internal_max_1de39::<
                        { NarrowingRange::<u32, i32>::internal_kShift_b4788 },
                    >(),
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_161c7<usize, f64> {
    #[inline]
    pub unsafe fn internal_Check_f64_a8771(value: f64) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero = value > -1.0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange::<usize, f64>::internal_lowest_1d9f5::<{ internal_kShift_1fea4 }>() == 0
                    || rt::f64_to_usize(value)
                        >= NarrowingRange::<usize, f64>::internal_lowest_1d9f5::<{ internal_kShift_1fea4 }>()),
            f64::MAX <= NarrowingRange::<usize, f64>::internal_max_8505d::<{ internal_kShift_1fea4 }>() as f64
                || value <= NarrowingRange::<usize, f64>::internal_max_8505d::<{ internal_kShift_1fea4 }>() as f64,
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_161c7<usize, f32> {
    #[inline]
    pub unsafe fn internal_Check_f32_2eb36(value: f32) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero = value > -1.0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange::<usize, f32>::internal_lowest_1d9f5::<
                    { NarrowingRange::<usize, f32>::internal_kShift_27a12 },
                >() == 0
                    || rt::f32_to_usize(value)
                        >= NarrowingRange::<usize, f32>::internal_lowest_1d9f5::<
                            { NarrowingRange::<usize, f32>::internal_kShift_27a12 },
                        >()),
            f32::MAX
                <= NarrowingRange::<usize, f32>::internal_max_8505d::<
                    { NarrowingRange::<usize, f32>::internal_kShift_27a12 },
                >() as f32
                || value
                    <= NarrowingRange::<usize, f32>::internal_max_8505d::<
                        { NarrowingRange::<usize, f32>::internal_kShift_27a12 },
                    >() as f32,
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_161c7<usize, i32> {
    #[inline]
    pub unsafe fn internal_Check_i32_ce964(value: i32) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero = value >= 0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange::<usize, i32>::internal_lowest_1d9f5::<
                    { NarrowingRange::<usize, i32>::internal_kShift_31d78 },
                >() == 0
                    || value as usize
                        >= NarrowingRange::<usize, i32>::internal_lowest_1d9f5::<
                            { NarrowingRange::<usize, i32>::internal_kShift_31d78 },
                        >()),
            i32::MAX as usize
                <= NarrowingRange::<usize, i32>::internal_max_8505d::<
                    { NarrowingRange::<usize, i32>::internal_kShift_31d78 },
                >()
                || value as usize
                    <= NarrowingRange::<usize, i32>::internal_max_8505d::<
                        { NarrowingRange::<usize, i32>::internal_kShift_31d78 },
                    >(),
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_161c7<u16, f64> {
    #[inline]
    pub unsafe fn internal_Check_f64_a1afd(value: f64) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero = value > -1.0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange::<u16, f64>::internal_lowest_f4ea9() == 0
                    || rt::f64_to_u16(value) >= NarrowingRange::<u16, f64>::internal_lowest_f4ea9()),
            f64::MAX <= NarrowingRange::<u16, f64>::internal_max_74f8f() as f64
                || value <= NarrowingRange::<u16, f64>::internal_max_74f8f() as f64,
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_161c7<u16, i32> {
    #[inline]
    pub unsafe fn internal_Check_i32_a179f(value: i32) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero = value >= 0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange::<u16, i32>::internal_lowest_f4ea9() == 0
                    || value as u16 >= NarrowingRange::<u16, i32>::internal_lowest_f4ea9()),
            i32::MAX <= NarrowingRange::<u16, i32>::internal_max_74f8f() as i32
                || value <= NarrowingRange::<u16, i32>::internal_max_74f8f() as i32,
        )
    }
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_f64_numeric_limits_f64(value: f64) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_3ee25::<f64, 1>::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_f32_numeric_limits_f64(value: f64) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_ac319::<f32, f64>::internal_Check_f64_31c22(value)
}

#[inline]
pub unsafe fn internal_DstRangeRelationToSrcRange_f64_329_6a133(value: f64) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_ac319::<i32, f64>::internal_Check_f64_70fab(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_i32_numeric_limits_i32(value: i32) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_3ee25::<i32, 1>::Check_i32(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_i32_numeric_limits_isize(value: isize) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_ac319::<i32, isize>::internal_Check_isize_624b5(value)
}

#[inline]
pub unsafe fn internal_DstRangeRelationToSrcRange_u32_329_5ac71(value: u32) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_c7ddd::<i32, u32>::Check(value)
}

#[inline]
pub unsafe fn internal_DstRangeRelationToSrcRange_usize_329_bf669(value: usize) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_c7ddd::<i32, usize>::internal_Check_usize_f2ea3(value)
}

#[inline]
pub unsafe fn internal_DstRangeRelationToSrcRange_f64_329_e96b9(value: f64) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_ac319::<isize, f64>::internal_Check_f64_35ecb(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_isize_numeric_limits_f32(value: f32) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_ac319::<isize, f32>::internal_Check_f32_daa7d(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_isize_numeric_limits_usize(value: usize) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_c7ddd::<isize, usize>::internal_Check_usize_d50c4(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_i16_numeric_limits_f64(value: f64) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_ac319::<i16, f64>::internal_Check_f64_a466a(value)
}

#[inline]
pub unsafe fn internal_DstRangeRelationToSrcRange_i32_329_a4199(value: i32) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_ac319::<i16, i32>::Check_i32(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_isize(value: isize) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_ac319::<i16, isize>::internal_Check_isize_8ecaf(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_i8_numeric_limits_f64(value: f64) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_ac319::<i8, f64>::internal_Check_f64_89bcb(value)
}

#[inline]
pub unsafe fn internal_DstRangeRelationToSrcRange_i16_329_172d3(value: i16) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_ac319::<i8, i16>::Check_i16(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_u8_numeric_limits_f64(value: f64) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_161c7::<u8, f64>::internal_Check_f64_15f0a(value)
}

#[inline]
pub unsafe fn internal_DstRangeRelationToSrcRange_i32_329_8f089(value: i32) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_161c7::<u8, i32>::internal_Check_i32_27821(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_u8_numeric_limits_isize(value: isize) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_161c7::<u8, isize>::Check_isize(value)
}

#[inline]
pub unsafe fn internal_DstRangeRelationToSrcRange_i16_329_b169d(value: i16) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_161c7::<u8, i16>::Check_i16(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_u8_numeric_limits_usize(value: usize) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_f5fbd::<u8>::internal_Check_usize_41041(value)
}

#[inline]
pub unsafe fn internal_DstRangeRelationToSrcRange_f64_329_5ce6f(value: f64) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_161c7::<u32, f64>::internal_Check_f64_246b7(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_u32_numeric_limits_i32(value: i32) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_161c7::<u32, i32>::internal_Check_i32_0f791(value)
}

#[inline]
pub unsafe fn internal_DstRangeRelationToSrcRange_u32_329_658eb(value: u32) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_3ee25::<u32, 0>::Check_u32(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_u32_numeric_limits_usize(value: usize) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_f5fbd::<u32>::internal_Check_usize_c353a(value)
}

#[inline]
pub unsafe fn internal_DstRangeRelationToSrcRange_f64_329_a54e1(value: f64) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_161c7::<usize, f64>::internal_Check_f64_a8771(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_usize_numeric_limits_f32(value: f32) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_161c7::<usize, f32>::internal_Check_f32_2eb36(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_usize_numeric_limits_i32(value: i32) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_161c7::<usize, i32>::internal_Check_i32_ce964(value)
}

#[inline]
pub unsafe fn internal_DstRangeRelationToSrcRange_usize_329_14695(value: usize) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_3ee25::<usize, 0>::Check_usize(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_u16_numeric_limits_f64(value: f64) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_161c7::<u16, f64>::internal_Check_f64_a1afd(value)
}

#[inline]
pub unsafe fn internal_DstRangeRelationToSrcRange_i32_329_69f27(value: i32) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_161c7::<u16, i32>::internal_Check_i32_a179f(value)
}

/// as_unsigned<> returns the supplied integral value (or integral castable
/// Numeric template) cast as an unsigned integral of equivalent precision.
/// I.e. it's mostly an alias for: static_cast<std::make_unsigned_t<T>>(t)
#[inline]
pub unsafe fn as_unsigned_i32_u32(value: i32) -> u32 { value as u32 }

#[inline]
pub unsafe fn as_unsigned_isize_usize(value: isize) -> usize { value as usize }

pub const internal_kIsMaxInRangeForNumericType_7c659: bool = true;

pub const internal_kIsMaxInRangeForNumericType_ce41c: bool = false;

pub const kIsMinInRangeForNumericType: bool = false;

pub const kIsMinInRangeForNumericType_u32_u32: bool = true;

pub const kCommonMax_i32_u8: i32 = if internal_kIsMaxInRangeForNumericType_7c659 { u8::MAX as i32 } else { i32::MAX };

pub const kCommonMax_i32_u32: i32 = if internal_kIsMaxInRangeForNumericType_ce41c { u32::MAX as i32 } else { i32::MAX };

pub const kCommonMax_i32_usize: i32 =
    if internal_kIsMaxInRangeForNumericType_ce41c { usize::MAX as i32 } else { i32::MAX };

pub const kCommonMax_i32_u16: i32 = if internal_kIsMaxInRangeForNumericType_7c659 { u16::MAX as i32 } else { i32::MAX };

pub const kCommonMax_isize_u8: isize =
    if internal_kIsMaxInRangeForNumericType_7c659 { u8::MAX as isize } else { isize::MAX };

pub const kCommonMax_u8_i32: u8 = if internal_kIsMaxInRangeForNumericType_ce41c { i32::MAX as u8 } else { u8::MAX };

pub const kCommonMax_u32_u32: u32 = if internal_kIsMaxInRangeForNumericType_7c659 { u32::MAX } else { u32::MAX };

pub const kCommonMin_u8_i32: u8 = if kIsMinInRangeForNumericType { i32::MIN as u8 } else { u8::MIN };

pub const kCommonMin_u32_u32: u32 = if kIsMinInRangeForNumericType_u32_u32 { u32::MIN } else { u32::MIN };

/// This is a wrapper to generate return the max or min for a supplied type.
/// If the argument is false, the returned value is the maximum. If true the
/// returned value is the minimum.
#[inline]
pub unsafe fn internal_CommonMaxOrMin_bool_691_4b453<const N: i16, const M: i16>(is_min: bool) -> i16 {
    if is_min { N } else { M }
}

#[inline]
pub unsafe fn internal_CommonMaxOrMin_bool_691_27dd5<const N: u8, const M: u8>(is_min: bool) -> u8 {
    if is_min { N } else { M }
}

#[inline]
pub unsafe fn CommonMaxOrMin_u32_u32(is_min: bool) -> u32 {
    if is_min { kCommonMin_u32_u32 } else { kCommonMax_u32_u32 }
}
