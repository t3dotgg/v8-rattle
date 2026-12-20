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
pub const MAX_EXPONENT_F64: i32 = 1024;

pub const MAX_EXPONENT_F32: i32 = 128;

pub const MAX_EXPONENT_I32: i32 = 31 + 1;

pub const MAX_EXPONENT_ISIZE: i32 = 63 + 1;

pub const MAX_EXPONENT_U32: i32 = 32 + 1;

pub const MAX_EXPONENT_USIZE: i32 = 64 + 1;

/// Determines if a numeric value is negative without throwing compiler
/// warnings on: unsigned(value) < 0.
#[inline]
pub unsafe fn is_value_negative_i32(value: i32) -> bool { value < 0 }

#[inline]
pub unsafe fn is_value_negative_isize(value: isize) -> bool { value < 0 }

#[inline]
pub unsafe fn is_value_negative_i16(value: i16) -> bool { value < 0 }

#[inline]
pub unsafe fn is_value_negative_i8(value: i8) -> bool { value < 0 }

#[inline]
pub unsafe fn is_value_negative<T: Copy>(value: T) -> bool { false }

/// This performs a fast negation, returning a signed value. It works on unsigned
/// arguments, but probably doesn't do what you want for any unsigned value
/// larger than max / 2 + 1 (i.e. signed min cast to unsigned).
#[inline]
pub unsafe fn conditional_negate_i32(x: i32, is_negative: bool) -> i32 {
    (x ^ -(is_negative as i32)).wrapping_add(is_negative as i32)
}

#[inline]
pub unsafe fn conditional_negate_u32(x: u32, is_negative: bool) -> i32 {
    (x as i32 ^ -(is_negative as i32)).wrapping_add(is_negative as i32)
}

#[inline]
pub unsafe fn conditional_negate_usize(x: usize, is_negative: bool) -> isize {
    (x as isize ^ -(is_negative as isize)).wrapping_add(is_negative as isize)
}

/// This performs a safe, absolute value via unsigned overflow.
#[inline]
pub unsafe fn safe_unsigned_abs_i32(value: i32) -> u32 {
    if is_value_negative_i32(value) { 0u32.wrapping_sub(value as u32) } else { value as u32 }
}

#[inline]
pub unsafe fn safe_unsigned_abs_isize(value: isize) -> usize {
    if is_value_negative_isize(value) { 0usize.wrapping_sub(value as usize) } else { value as usize }
}

#[inline]
pub unsafe fn safe_unsigned_abs_i16(value: i16) -> u16 {
    if is_value_negative_i16(value) { 0u32.wrapping_sub(value as u16 as u32) as u16 } else { value as u16 }
}

#[inline]
pub unsafe fn safe_unsigned_abs_i8(value: i8) -> u8 {
    if is_value_negative_i8(value) { 0u32.wrapping_sub(value as u8 as u32) as u8 } else { value as u8 }
}

#[inline]
pub unsafe fn safe_unsigned_abs_u8(value: u8) -> u8 {
    if is_value_negative::<u8>(value) { 0u32.wrapping_sub(value as u32) as u8 } else { value }
}

#[inline]
pub unsafe fn safe_unsigned_abs_u32(value: u32) -> u32 {
    if is_value_negative::<u32>(value) { 0u32.wrapping_sub(value) } else { value }
}

#[inline]
pub unsafe fn safe_unsigned_abs_usize(value: usize) -> usize {
    if is_value_negative::<usize>(value) { 0usize.wrapping_sub(value) } else { value }
}

#[inline]
pub unsafe fn safe_unsigned_abs_u16(value: u16) -> u16 {
    if is_value_negative::<u16>(value) { 0u32.wrapping_sub(value as u32) as u16 } else { value }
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
    pub unsafe fn handle_failure<T: Copy>() -> T { rt::trap() }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IntegerRepresentation {
    Unsigned,
    Signed,
}

/// This class wraps the range constraints as separate booleans so the compiler
/// can identify constants and eliminate unused code paths.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeCheck {
    /// Do not change the order of these member variables. The integral conversion
    /// optimization depends on this exact order.
    pub is_underflow: bool,
    pub is_overflow: bool,
}

impl RangeCheck {
    #[inline]
    pub unsafe fn new(is_in_lower_bound: bool, is_in_upper_bound: bool) -> Self {
        Self { is_underflow: !is_in_lower_bound, is_overflow: !is_in_upper_bound }
    }

    #[inline]
    pub unsafe fn is_valid(self) -> bool { !self.is_overflow && !self.is_underflow }

    #[inline]
    pub unsafe fn is_overflow_flag_set(self) -> bool { self.is_overflow }

    #[inline]
    pub unsafe fn is_underflow_flag_set(self) -> bool { self.is_underflow }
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
pub const NARROWING_RANGE_SHIFT: i32 = 0;

pub const NARROWING_RANGE_SHIFT_ISIZE: i32 = if MAX_EXPONENT_F64 > MAX_EXPONENT_ISIZE { 63 - 53 } else { 0 };

impl NarrowingRange<isize, f32> {
    pub const SHIFT: i32 = if MAX_EXPONENT_F32 > MAX_EXPONENT_ISIZE { 63 - 24 } else { 0 };
}

impl NarrowingRange<u32, i32> {
    pub const SHIFT: i32 = if MAX_EXPONENT_I32 > MAX_EXPONENT_U32 { 32 - 31 } else { 0 };
}

pub const NARROWING_RANGE_SHIFT_USIZE: i32 = if MAX_EXPONENT_F64 > MAX_EXPONENT_USIZE { 64 - 53 } else { 0 };

impl NarrowingRange<usize, f32> {
    pub const SHIFT: i32 = if MAX_EXPONENT_F32 > MAX_EXPONENT_USIZE { 64 - 24 } else { 0 };
}

impl NarrowingRange<usize, i32> {
    pub const SHIFT: i32 = if MAX_EXPONENT_I32 > MAX_EXPONENT_USIZE { 64 - 31 } else { 0 };
}

impl<Dst: Copy> NarrowingRange<Dst, f64> {
    #[inline]
    pub unsafe fn adjust(value: Dst) -> Dst { value }
}

impl<Src: Copy> NarrowingRange<i32, Src> {
    #[inline]
    pub unsafe fn adjust_i32<const N: i32>(value: i32) -> i32 {
        conditional_negate_u32(safe_unsigned_abs_i32(value) & !((1 << N) - 1), is_value_negative_i32(value))
    }

    #[inline]
    pub unsafe fn max_2<const N: i32>() -> i32 { Self::adjust_i32::<N>(i32::MAX) }

    #[inline]
    pub unsafe fn lowest_2<const N: i32>() -> i32 { Self::adjust_i32::<N>(i32::MIN) }
}

impl<Src: Copy> NarrowingRange<isize, Src> {
    #[inline]
    pub unsafe fn adjust_isize<const N: i32>(value: isize) -> isize {
        conditional_negate_usize(safe_unsigned_abs_isize(value) & !((1 << N) - 1), is_value_negative_isize(value))
    }

    #[inline]
    pub unsafe fn max_3<const N: i32>() -> isize { Self::adjust_isize::<N>(isize::MAX) }

    #[inline]
    pub unsafe fn lowest_3<const N: i32>() -> isize { Self::adjust_isize::<N>(isize::MIN) }
}

impl<Src: Copy> NarrowingRange<i16, Src> {
    #[inline]
    pub unsafe fn adjust_i16(value: i16) -> i16 {
        conditional_negate_i32(
            safe_unsigned_abs_i16(value) as i32 & !((1 << NARROWING_RANGE_SHIFT) - 1),
            is_value_negative_i16(value),
        ) as i16
    }

    #[inline]
    pub unsafe fn max_4() -> i16 { Self::adjust_i16(i16::MAX) }

    #[inline]
    pub unsafe fn lowest_4() -> i16 { Self::adjust_i16(i16::MIN) }
}

impl<Src: Copy> NarrowingRange<i8, Src> {
    #[inline]
    pub unsafe fn adjust_i8(value: i8) -> i8 {
        conditional_negate_i32(
            safe_unsigned_abs_i8(value) as i32 & !((1 << NARROWING_RANGE_SHIFT) - 1),
            is_value_negative_i8(value),
        ) as i8
    }

    #[inline]
    pub unsafe fn max_5() -> i8 { Self::adjust_i8(i8::MAX) }

    #[inline]
    pub unsafe fn lowest_5() -> i8 { Self::adjust_i8(i8::MIN) }
}

impl<Src: Copy> NarrowingRange<u8, Src> {
    #[inline]
    pub unsafe fn adjust_u8(value: u8) -> u8 {
        conditional_negate_i32(
            safe_unsigned_abs_u8(value) as i32 & !((1 << NARROWING_RANGE_SHIFT) - 1),
            is_value_negative::<u8>(value),
        ) as u8
    }

    #[inline]
    pub unsafe fn max() -> u8 { Self::adjust_u8(u8::MAX) }

    #[inline]
    pub unsafe fn lowest() -> u8 { Self::adjust_u8(u8::MIN) }
}

impl<Src: Copy> NarrowingRange<u32, Src> {
    #[inline]
    pub unsafe fn adjust_u32<const N: i32>(value: u32) -> u32 {
        conditional_negate_u32(safe_unsigned_abs_u32(value) & !((1 << N) - 1), is_value_negative::<u32>(value)) as u32
    }

    #[inline]
    pub unsafe fn max_6<const N: i32>() -> u32 { Self::adjust_u32::<N>(u32::MAX) }

    #[inline]
    pub unsafe fn lowest_6<const N: i32>() -> u32 { Self::adjust_u32::<N>(u32::MIN) }
}

impl<Src: Copy> NarrowingRange<usize, Src> {
    #[inline]
    pub unsafe fn adjust_usize<const N: i32>(value: usize) -> usize {
        conditional_negate_usize(safe_unsigned_abs_usize(value) & !((1 << N) - 1), is_value_negative::<usize>(value))
            as usize
    }

    #[inline]
    pub unsafe fn max_7<const N: i32>() -> usize { Self::adjust_usize::<N>(usize::MAX) }

    #[inline]
    pub unsafe fn lowest_7<const N: i32>() -> usize { Self::adjust_usize::<N>(usize::MIN) }
}

impl<Src: Copy> NarrowingRange<u16, Src> {
    #[inline]
    pub unsafe fn adjust_u16(value: u16) -> u16 {
        conditional_negate_i32(
            safe_unsigned_abs_u16(value) as i32 & !((1 << NARROWING_RANGE_SHIFT) - 1),
            is_value_negative::<u16>(value),
        ) as u16
    }

    #[inline]
    pub unsafe fn max_8() -> u16 { Self::adjust_u16(u16::MAX) }

    #[inline]
    pub unsafe fn lowest_8() -> u16 { Self::adjust_u16(u16::MIN) }
}

impl NarrowingRange<f64, f64> {
    #[inline]
    pub unsafe fn max_f64() -> f64 { Self::adjust(f64::MAX) }

    #[inline]
    pub unsafe fn lowest_f64() -> f64 { Self::adjust(f64::MIN) }
}

impl NarrowingRange<f32, f64> {
    #[inline]
    pub unsafe fn max_f32() -> f32 { Self::adjust(f32::MAX) }

    #[inline]
    pub unsafe fn lowest_f32() -> f32 { Self::adjust(f32::MIN) }
}

// The following templates are for ranges that must be verified at runtime. We
// split it into checks based on signedness to avoid confusing casts and
// compiler warnings on signed an unsigned comparisons.

/// Default case, used for same sign narrowing: The range is contained for normal
/// limits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_2<Dst, const DST_SIGN: i32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Dst>,
}

impl DstRangeRelationToSrcRangeImpl_2<f64, { IntegerRepresentation::Signed as i32 }> {
    #[inline]
    pub unsafe fn check(value: f64) -> RangeCheck {
        RangeCheck::new(
            f64::MIN >= NarrowingRange::<f64, f64>::lowest_f64() || value >= NarrowingRange::<f64, f64>::lowest_f64(),
            f64::MAX <= NarrowingRange::<f64, f64>::max_f64() || value <= NarrowingRange::<f64, f64>::max_f64(),
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_2<i32, { IntegerRepresentation::Signed as i32 }> {
    #[inline]
    pub unsafe fn check(value: i32) -> RangeCheck {
        RangeCheck::new(
            i32::MIN >= NarrowingRange::<i32, i32>::lowest_2::<{ NARROWING_RANGE_SHIFT }>()
                || value >= NarrowingRange::<i32, i32>::lowest_2::<{ NARROWING_RANGE_SHIFT }>(),
            i32::MAX <= NarrowingRange::<i32, i32>::max_2::<{ NARROWING_RANGE_SHIFT }>()
                || value <= NarrowingRange::<i32, i32>::max_2::<{ NARROWING_RANGE_SHIFT }>(),
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_2<u32, { IntegerRepresentation::Unsigned as i32 }> {
    #[inline]
    pub unsafe fn check(value: u32) -> RangeCheck {
        RangeCheck::new(
            u32::MIN >= NarrowingRange::<u32, u32>::lowest_6::<{ NARROWING_RANGE_SHIFT }>()
                || value >= NarrowingRange::<u32, u32>::lowest_6::<{ NARROWING_RANGE_SHIFT }>(),
            u32::MAX <= NarrowingRange::<u32, u32>::max_6::<{ NARROWING_RANGE_SHIFT }>()
                || value <= NarrowingRange::<u32, u32>::max_6::<{ NARROWING_RANGE_SHIFT }>(),
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_2<usize, { IntegerRepresentation::Unsigned as i32 }> {
    #[inline]
    pub unsafe fn check(value: usize) -> RangeCheck {
        RangeCheck::new(
            usize::MIN >= NarrowingRange::<usize, usize>::lowest_7::<{ NARROWING_RANGE_SHIFT }>()
                || value >= NarrowingRange::<usize, usize>::lowest_7::<{ NARROWING_RANGE_SHIFT }>(),
            usize::MAX <= NarrowingRange::<usize, usize>::max_7::<{ NARROWING_RANGE_SHIFT }>()
                || value <= NarrowingRange::<usize, usize>::max_7::<{ NARROWING_RANGE_SHIFT }>(),
        )
    }
}

pub trait Check<Src>: Sized {
    unsafe fn check(value: Src) -> RangeCheck;
}

impl Check<f64> for DstRangeRelationToSrcRangeImpl_2<f64, { IntegerRepresentation::Signed as i32 }> {
    #[inline(always)]
    unsafe fn check(value: f64) -> RangeCheck {
        DstRangeRelationToSrcRangeImpl_2::<f64, { IntegerRepresentation::Signed as i32 }>::check(value)
    }
}

impl Check<i32> for DstRangeRelationToSrcRangeImpl_2<i32, { IntegerRepresentation::Signed as i32 }> {
    #[inline(always)]
    unsafe fn check(value: i32) -> RangeCheck {
        DstRangeRelationToSrcRangeImpl_2::<i32, { IntegerRepresentation::Signed as i32 }>::check(value)
    }
}

impl Check<u32> for DstRangeRelationToSrcRangeImpl_2<u32, { IntegerRepresentation::Unsigned as i32 }> {
    #[inline(always)]
    unsafe fn check(value: u32) -> RangeCheck {
        DstRangeRelationToSrcRangeImpl_2::<u32, { IntegerRepresentation::Unsigned as i32 }>::check(value)
    }
}

impl Check<usize> for DstRangeRelationToSrcRangeImpl_2<usize, { IntegerRepresentation::Unsigned as i32 }> {
    #[inline(always)]
    unsafe fn check(value: usize) -> RangeCheck {
        DstRangeRelationToSrcRangeImpl_2::<usize, { IntegerRepresentation::Unsigned as i32 }>::check(value)
    }
}

/// Signed to signed narrowing: Both the upper and lower boundaries may be
/// exceeded for standard limits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl<Dst, Src> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Dst, Src)>,
}

impl DstRangeRelationToSrcRangeImpl<f32, f64> {
    #[inline]
    pub unsafe fn check(value: f64) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange::<f32, f64>::lowest_f32() as f64,
            value <= NarrowingRange::<f32, f64>::max_f32() as f64,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl<i32, f64> {
    #[inline]
    pub unsafe fn check(value: f64) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange::<i32, f64>::lowest_2::<{ NARROWING_RANGE_SHIFT }>() as f64,
            value <= NarrowingRange::<i32, f64>::max_2::<{ NARROWING_RANGE_SHIFT }>() as f64,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl<i32, isize> {
    #[inline]
    pub unsafe fn check(value: isize) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange::<i32, isize>::lowest_2::<{ NARROWING_RANGE_SHIFT }>() as isize,
            value <= NarrowingRange::<i32, isize>::max_2::<{ NARROWING_RANGE_SHIFT }>() as isize,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl<isize, f64> {
    #[inline]
    pub unsafe fn check(value: f64) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange::<isize, f64>::lowest_3::<{ NARROWING_RANGE_SHIFT_ISIZE }>() as f64,
            value <= NarrowingRange::<isize, f64>::max_3::<{ NARROWING_RANGE_SHIFT_ISIZE }>() as f64,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl<isize, f32> {
    #[inline]
    pub unsafe fn check(value: f32) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange::<isize, f32>::lowest_3::<{ NarrowingRange::<isize, f32>::SHIFT }>() as f32,
            value <= NarrowingRange::<isize, f32>::max_3::<{ NarrowingRange::<isize, f32>::SHIFT }>() as f32,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl<i16, f64> {
    #[inline]
    pub unsafe fn check(value: f64) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange::<i16, f64>::lowest_4() as i32 as f64,
            value <= NarrowingRange::<i16, f64>::max_4() as i32 as f64,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl<i16, i32> {
    #[inline]
    pub unsafe fn check(value: i32) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange::<i16, i32>::lowest_4() as i32,
            value <= NarrowingRange::<i16, i32>::max_4() as i32,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl<i16, isize> {
    #[inline]
    pub unsafe fn check(value: isize) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange::<i16, isize>::lowest_4() as isize,
            value <= NarrowingRange::<i16, isize>::max_4() as isize,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl<i8, f64> {
    #[inline]
    pub unsafe fn check(value: f64) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange::<i8, f64>::lowest_5() as i32 as f64,
            value <= NarrowingRange::<i8, f64>::max_5() as i32 as f64,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl<i8, i16> {
    #[inline]
    pub unsafe fn check(value: i16) -> RangeCheck {
        RangeCheck::new(
            value as i32 >= NarrowingRange::<i8, i16>::lowest_5() as i32,
            value as i32 <= NarrowingRange::<i8, i16>::max_5() as i32,
        )
    }
}

impl Check<f64> for DstRangeRelationToSrcRangeImpl<f32, f64> {
    #[inline(always)]
    unsafe fn check(value: f64) -> RangeCheck { DstRangeRelationToSrcRangeImpl::<f32, f64>::check(value) }
}

impl Check<f64> for DstRangeRelationToSrcRangeImpl<i32, f64> {
    #[inline(always)]
    unsafe fn check(value: f64) -> RangeCheck { DstRangeRelationToSrcRangeImpl::<i32, f64>::check(value) }
}

#[cfg(feature = "unittests")]
impl Check<f32> for DstRangeRelationToSrcRangeImpl<i32, f32> {
    #[inline(always)]
    unsafe fn check(value: f32) -> RangeCheck { DstRangeRelationToSrcRangeImpl::<i32, f32>::check(value) }
}

impl Check<isize> for DstRangeRelationToSrcRangeImpl<i32, isize> {
    #[inline(always)]
    unsafe fn check(value: isize) -> RangeCheck { DstRangeRelationToSrcRangeImpl::<i32, isize>::check(value) }
}

impl Check<f64> for DstRangeRelationToSrcRangeImpl<isize, f64> {
    #[inline(always)]
    unsafe fn check(value: f64) -> RangeCheck { DstRangeRelationToSrcRangeImpl::<isize, f64>::check(value) }
}

impl Check<f32> for DstRangeRelationToSrcRangeImpl<isize, f32> {
    #[inline(always)]
    unsafe fn check(value: f32) -> RangeCheck { DstRangeRelationToSrcRangeImpl::<isize, f32>::check(value) }
}

impl Check<f64> for DstRangeRelationToSrcRangeImpl<i16, f64> {
    #[inline(always)]
    unsafe fn check(value: f64) -> RangeCheck { DstRangeRelationToSrcRangeImpl::<i16, f64>::check(value) }
}

impl Check<i32> for DstRangeRelationToSrcRangeImpl<i16, i32> {
    #[inline(always)]
    unsafe fn check(value: i32) -> RangeCheck { DstRangeRelationToSrcRangeImpl::<i16, i32>::check(value) }
}

impl Check<isize> for DstRangeRelationToSrcRangeImpl<i16, isize> {
    #[inline(always)]
    unsafe fn check(value: isize) -> RangeCheck { DstRangeRelationToSrcRangeImpl::<i16, isize>::check(value) }
}

impl Check<f64> for DstRangeRelationToSrcRangeImpl<i8, f64> {
    #[inline(always)]
    unsafe fn check(value: f64) -> RangeCheck { DstRangeRelationToSrcRangeImpl::<i8, f64>::check(value) }
}

impl Check<i16> for DstRangeRelationToSrcRangeImpl<i8, i16> {
    #[inline(always)]
    unsafe fn check(value: i16) -> RangeCheck { DstRangeRelationToSrcRangeImpl::<i8, i16>::check(value) }
}

/// Unsigned to unsigned narrowing: Only the upper bound can be exceeded for
/// standard limits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImplUnsignedUsize<Dst> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Dst>,
}

impl DstRangeRelationToSrcRangeImplUnsignedUsize<u8> {
    #[inline]
    pub unsafe fn check(value: usize) -> RangeCheck {
        RangeCheck::new(
            NarrowingRange::<u8, usize>::lowest() == 0 || value >= NarrowingRange::<u8, usize>::lowest() as usize,
            value <= NarrowingRange::<u8, usize>::max() as usize,
        )
    }
}

impl DstRangeRelationToSrcRangeImplUnsignedUsize<u32> {
    #[inline]
    pub unsafe fn check(value: usize) -> RangeCheck {
        RangeCheck::new(
            NarrowingRange::<u32, usize>::lowest_6::<{ NARROWING_RANGE_SHIFT }>() == 0
                || value >= NarrowingRange::<u32, usize>::lowest_6::<{ NARROWING_RANGE_SHIFT }>() as usize,
            value <= NarrowingRange::<u32, usize>::max_6::<{ NARROWING_RANGE_SHIFT }>() as usize,
        )
    }
}

impl Check<usize> for DstRangeRelationToSrcRangeImplUnsignedUsize<u8> {
    #[inline(always)]
    unsafe fn check(value: usize) -> RangeCheck { DstRangeRelationToSrcRangeImplUnsignedUsize::<u8>::check(value) }
}

impl Check<usize> for DstRangeRelationToSrcRangeImplUnsignedUsize<u32> {
    #[inline(always)]
    unsafe fn check(value: usize) -> RangeCheck { DstRangeRelationToSrcRangeImplUnsignedUsize::<u32>::check(value) }
}

/// Unsigned to signed: Only the upper bound can be exceeded for standard limits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImplSigned<Dst, Src> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Dst, Src)>,
}

impl DstRangeRelationToSrcRangeImplSigned<i32, u32> {
    #[inline]
    pub unsafe fn check(value: u32) -> RangeCheck {
        RangeCheck::new(
            NarrowingRange::<i32, u32>::lowest_2::<{ NARROWING_RANGE_SHIFT }>() <= 0
                || value >= NarrowingRange::<i32, u32>::lowest_2::<{ NARROWING_RANGE_SHIFT }>() as u32,
            value <= NarrowingRange::<i32, u32>::max_2::<{ NARROWING_RANGE_SHIFT }>() as u32,
        )
    }
}

impl DstRangeRelationToSrcRangeImplSigned<i32, usize> {
    #[inline]
    pub unsafe fn check(value: usize) -> RangeCheck {
        RangeCheck::new(
            NarrowingRange::<i32, usize>::lowest_2::<{ NARROWING_RANGE_SHIFT }>() <= 0
                || value >= NarrowingRange::<i32, usize>::lowest_2::<{ NARROWING_RANGE_SHIFT }>() as usize,
            value <= NarrowingRange::<i32, usize>::max_2::<{ NARROWING_RANGE_SHIFT }>() as usize,
        )
    }
}

impl DstRangeRelationToSrcRangeImplSigned<isize, usize> {
    #[inline]
    pub unsafe fn check(value: usize) -> RangeCheck {
        RangeCheck::new(
            NarrowingRange::<isize, usize>::lowest_3::<{ NARROWING_RANGE_SHIFT }>() <= 0
                || value >= NarrowingRange::<isize, usize>::lowest_3::<{ NARROWING_RANGE_SHIFT }>() as usize,
            value <= NarrowingRange::<isize, usize>::max_3::<{ NARROWING_RANGE_SHIFT }>() as usize,
        )
    }
}

impl Check<u32> for DstRangeRelationToSrcRangeImplSigned<i32, u32> {
    #[inline(always)]
    unsafe fn check(value: u32) -> RangeCheck { DstRangeRelationToSrcRangeImplSigned::<i32, u32>::check(value) }
}

impl Check<usize> for DstRangeRelationToSrcRangeImplSigned<i32, usize> {
    #[inline(always)]
    unsafe fn check(value: usize) -> RangeCheck { DstRangeRelationToSrcRangeImplSigned::<i32, usize>::check(value) }
}

impl Check<usize> for DstRangeRelationToSrcRangeImplSigned<isize, usize> {
    #[inline(always)]
    unsafe fn check(value: usize) -> RangeCheck { DstRangeRelationToSrcRangeImplSigned::<isize, usize>::check(value) }
}

/// Signed to unsigned: The upper boundary may be exceeded for a narrower Dst,
/// and any negative value exceeds the lower boundary for standard limits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImplUnsigned<Dst, Src> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Dst, Src)>,
}

impl DstRangeRelationToSrcRangeImplUnsigned<u8, f64> {
    #[inline]
    pub unsafe fn check(value: f64) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero = value > -1.0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange::<u8, f64>::lowest() == 0
                    || rt::f64_to_u8(value) >= NarrowingRange::<u8, f64>::lowest()),
            f64::MAX <= NarrowingRange::<u8, f64>::max() as f64 || value <= NarrowingRange::<u8, f64>::max() as f64,
        )
    }
}

impl DstRangeRelationToSrcRangeImplUnsigned<u8, i32> {
    #[inline]
    pub unsafe fn check(value: i32) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero = value >= 0;
        RangeCheck::new(
            ge_zero && (NarrowingRange::<u8, i32>::lowest() == 0 || value as u8 >= NarrowingRange::<u8, i32>::lowest()),
            i32::MAX <= NarrowingRange::<u8, i32>::max() as i32 || value <= NarrowingRange::<u8, i32>::max() as i32,
        )
    }
}

impl DstRangeRelationToSrcRangeImplUnsigned<u8, isize> {
    #[inline]
    pub unsafe fn check(value: isize) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero = value >= 0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange::<u8, isize>::lowest() == 0 || value as u8 >= NarrowingRange::<u8, isize>::lowest()),
            isize::MAX <= NarrowingRange::<u8, isize>::max() as isize
                || value <= NarrowingRange::<u8, isize>::max() as isize,
        )
    }
}

impl DstRangeRelationToSrcRangeImplUnsigned<u8, i16> {
    #[inline]
    pub unsafe fn check(value: i16) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero = value >= 0;
        RangeCheck::new(
            ge_zero && (NarrowingRange::<u8, i16>::lowest() == 0 || value as u8 >= NarrowingRange::<u8, i16>::lowest()),
            i16::MAX as i32 <= NarrowingRange::<u8, i16>::max() as i32
                || value as i32 <= NarrowingRange::<u8, i16>::max() as i32,
        )
    }
}

impl DstRangeRelationToSrcRangeImplUnsigned<u32, f64> {
    #[inline]
    pub unsafe fn check(value: f64) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero = value > -1.0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange::<u32, f64>::lowest_6::<{ NARROWING_RANGE_SHIFT }>() == 0
                    || rt::f64_to_u32(value) >= NarrowingRange::<u32, f64>::lowest_6::<{ NARROWING_RANGE_SHIFT }>()),
            f64::MAX <= NarrowingRange::<u32, f64>::max_6::<{ NARROWING_RANGE_SHIFT }>() as f64
                || value <= NarrowingRange::<u32, f64>::max_6::<{ NARROWING_RANGE_SHIFT }>() as f64,
        )
    }
}

impl DstRangeRelationToSrcRangeImplUnsigned<u32, i32> {
    #[inline]
    pub unsafe fn check(value: i32) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero = value >= 0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange::<u32, i32>::lowest_6::<{ NarrowingRange::<u32, i32>::SHIFT }>() == 0
                    || value as u32 >= NarrowingRange::<u32, i32>::lowest_6::<{ NarrowingRange::<u32, i32>::SHIFT }>()),
            i32::MAX as u32 <= NarrowingRange::<u32, i32>::max_6::<{ NarrowingRange::<u32, i32>::SHIFT }>()
                || value as u32 <= NarrowingRange::<u32, i32>::max_6::<{ NarrowingRange::<u32, i32>::SHIFT }>(),
        )
    }
}

impl DstRangeRelationToSrcRangeImplUnsigned<usize, f64> {
    #[inline]
    pub unsafe fn check(value: f64) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero = value > -1.0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange::<usize, f64>::lowest_7::<{ NARROWING_RANGE_SHIFT_USIZE }>() == 0
                    || rt::f64_to_usize(value)
                        >= NarrowingRange::<usize, f64>::lowest_7::<{ NARROWING_RANGE_SHIFT_USIZE }>()),
            f64::MAX <= NarrowingRange::<usize, f64>::max_7::<{ NARROWING_RANGE_SHIFT_USIZE }>() as f64
                || value <= NarrowingRange::<usize, f64>::max_7::<{ NARROWING_RANGE_SHIFT_USIZE }>() as f64,
        )
    }
}

impl DstRangeRelationToSrcRangeImplUnsigned<usize, f32> {
    #[inline]
    pub unsafe fn check(value: f32) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero = value > -1.0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange::<usize, f32>::lowest_7::<{ NarrowingRange::<usize, f32>::SHIFT }>() == 0
                    || rt::f32_to_usize(value)
                        >= NarrowingRange::<usize, f32>::lowest_7::<{ NarrowingRange::<usize, f32>::SHIFT }>()),
            f32::MAX <= NarrowingRange::<usize, f32>::max_7::<{ NarrowingRange::<usize, f32>::SHIFT }>() as f32
                || value <= NarrowingRange::<usize, f32>::max_7::<{ NarrowingRange::<usize, f32>::SHIFT }>() as f32,
        )
    }
}

impl DstRangeRelationToSrcRangeImplUnsigned<usize, i32> {
    #[inline]
    pub unsafe fn check(value: i32) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero = value >= 0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange::<usize, i32>::lowest_7::<{ NarrowingRange::<usize, i32>::SHIFT }>() == 0
                    || value as usize
                        >= NarrowingRange::<usize, i32>::lowest_7::<{ NarrowingRange::<usize, i32>::SHIFT }>()),
            i32::MAX as usize <= NarrowingRange::<usize, i32>::max_7::<{ NarrowingRange::<usize, i32>::SHIFT }>()
                || value as usize <= NarrowingRange::<usize, i32>::max_7::<{ NarrowingRange::<usize, i32>::SHIFT }>(),
        )
    }
}

impl DstRangeRelationToSrcRangeImplUnsigned<u16, f64> {
    #[inline]
    pub unsafe fn check(value: f64) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero = value > -1.0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange::<u16, f64>::lowest_8() == 0
                    || rt::f64_to_u16(value) >= NarrowingRange::<u16, f64>::lowest_8()),
            f64::MAX <= NarrowingRange::<u16, f64>::max_8() as f64
                || value <= NarrowingRange::<u16, f64>::max_8() as f64,
        )
    }
}

impl DstRangeRelationToSrcRangeImplUnsigned<u16, i32> {
    #[inline]
    pub unsafe fn check(value: i32) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero = value >= 0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange::<u16, i32>::lowest_8() == 0
                    || value as u16 >= NarrowingRange::<u16, i32>::lowest_8()),
            i32::MAX <= NarrowingRange::<u16, i32>::max_8() as i32
                || value <= NarrowingRange::<u16, i32>::max_8() as i32,
        )
    }
}

impl Check<f64> for DstRangeRelationToSrcRangeImplUnsigned<u8, f64> {
    #[inline(always)]
    unsafe fn check(value: f64) -> RangeCheck { DstRangeRelationToSrcRangeImplUnsigned::<u8, f64>::check(value) }
}

impl Check<i32> for DstRangeRelationToSrcRangeImplUnsigned<u8, i32> {
    #[inline(always)]
    unsafe fn check(value: i32) -> RangeCheck { DstRangeRelationToSrcRangeImplUnsigned::<u8, i32>::check(value) }
}

impl Check<isize> for DstRangeRelationToSrcRangeImplUnsigned<u8, isize> {
    #[inline(always)]
    unsafe fn check(value: isize) -> RangeCheck { DstRangeRelationToSrcRangeImplUnsigned::<u8, isize>::check(value) }
}

impl Check<i16> for DstRangeRelationToSrcRangeImplUnsigned<u8, i16> {
    #[inline(always)]
    unsafe fn check(value: i16) -> RangeCheck { DstRangeRelationToSrcRangeImplUnsigned::<u8, i16>::check(value) }
}

impl Check<f64> for DstRangeRelationToSrcRangeImplUnsigned<u32, f64> {
    #[inline(always)]
    unsafe fn check(value: f64) -> RangeCheck { DstRangeRelationToSrcRangeImplUnsigned::<u32, f64>::check(value) }
}

#[cfg(feature = "unittests")]
impl Check<f32> for DstRangeRelationToSrcRangeImplUnsigned<u32, f32> {
    #[inline(always)]
    unsafe fn check(value: f32) -> RangeCheck { DstRangeRelationToSrcRangeImplUnsigned::<u32, f32>::check(value) }
}

impl Check<i32> for DstRangeRelationToSrcRangeImplUnsigned<u32, i32> {
    #[inline(always)]
    unsafe fn check(value: i32) -> RangeCheck { DstRangeRelationToSrcRangeImplUnsigned::<u32, i32>::check(value) }
}

impl Check<f64> for DstRangeRelationToSrcRangeImplUnsigned<usize, f64> {
    #[inline(always)]
    unsafe fn check(value: f64) -> RangeCheck { DstRangeRelationToSrcRangeImplUnsigned::<usize, f64>::check(value) }
}

impl Check<f32> for DstRangeRelationToSrcRangeImplUnsigned<usize, f32> {
    #[inline(always)]
    unsafe fn check(value: f32) -> RangeCheck { DstRangeRelationToSrcRangeImplUnsigned::<usize, f32>::check(value) }
}

impl Check<i32> for DstRangeRelationToSrcRangeImplUnsigned<usize, i32> {
    #[inline(always)]
    unsafe fn check(value: i32) -> RangeCheck { DstRangeRelationToSrcRangeImplUnsigned::<usize, i32>::check(value) }
}

impl Check<f64> for DstRangeRelationToSrcRangeImplUnsigned<u16, f64> {
    #[inline(always)]
    unsafe fn check(value: f64) -> RangeCheck { DstRangeRelationToSrcRangeImplUnsigned::<u16, f64>::check(value) }
}

impl Check<i32> for DstRangeRelationToSrcRangeImplUnsigned<u16, i32> {
    #[inline(always)]
    unsafe fn check(value: i32) -> RangeCheck { DstRangeRelationToSrcRangeImplUnsigned::<u16, i32>::check(value) }
}

#[inline]
pub unsafe fn dst_range_relation_to_src_range<Src: Copy, T: Copy>(value: Src) -> RangeCheck
where
    T: Check<Src>,
{
    <T as Check<Src>>::check(value)
}

/// as_unsigned<> returns the supplied integral value (or integral castable
/// Numeric template) cast as an unsigned integral of equivalent precision.
/// I.e. it's mostly an alias for: static_cast<std::make_unsigned_t<T>>(t)
#[inline]
pub unsafe fn as_unsigned_i32(value: i32) -> u32 { value as u32 }

#[inline]
pub unsafe fn as_unsigned_isize(value: isize) -> usize { value as usize }

pub const IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE: bool = true;

pub const IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE_2: bool = false;

pub const IS_MIN_IN_RANGE_FOR_NUMERIC_TYPE: bool = false;

pub const IS_MIN_IN_RANGE_FOR_NUMERIC_TYPE_U32: bool = true;

pub const COMMON_MAX_U8_I32: i32 = if IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE { u8::MAX as i32 } else { i32::MAX };

pub const COMMON_MAX_U32_I32: i32 = if IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE_2 { u32::MAX as i32 } else { i32::MAX };

pub const COMMON_MAX_USIZE: i32 = if IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE_2 { usize::MAX as i32 } else { i32::MAX };

pub const COMMON_MAX_U16: i32 = if IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE { u16::MAX as i32 } else { i32::MAX };

pub const COMMON_MAX_U8_ISIZE: isize = if IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE { u8::MAX as isize } else { isize::MAX };

pub const COMMON_MAX_I32: u8 = if IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE_2 { i32::MAX as u8 } else { u8::MAX };

pub const COMMON_MAX_U32_U32: u32 = if IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE { u32::MAX } else { u32::MAX };

pub const COMMON_MIN_U8: u8 = if IS_MIN_IN_RANGE_FOR_NUMERIC_TYPE { i32::MIN as u8 } else { u8::MIN };

pub const COMMON_MIN_U32: u32 = if IS_MIN_IN_RANGE_FOR_NUMERIC_TYPE_U32 { u32::MIN } else { u32::MIN };

/// This is a wrapper to generate return the max or min for a supplied type.
/// If the argument is false, the returned value is the maximum. If true the
/// returned value is the minimum.
#[inline]
pub unsafe fn common_max_or_min<const N: i16, const M: i16>(is_min: bool) -> i16 { if is_min { N } else { M } }

#[inline]
pub unsafe fn common_max_or_min_u8<const N: u8, const M: u8>(is_min: bool) -> u8 { if is_min { N } else { M } }

#[inline]
pub unsafe fn common_max_or_min_u32(is_min: bool) -> u32 { if is_min { COMMON_MIN_U32 } else { COMMON_MAX_U32_U32 } }
