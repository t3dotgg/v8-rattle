// Copyright 2014 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/numerics/safe_conversions_impl.h

use crate::src::base::numerics::safe_conversions_impl::{
    ConditionalNegate_i32, ConditionalNegate_u32, IsValueNegative_i16, IsValueNegative_i32, IsValueNegative_i8,
    IsValueNegative_u16, IsValueNegative_u32, IsValueNegative_u8, RangeCheck, SafeUnsignedAbs_i16, SafeUnsignedAbs_i32,
    SafeUnsignedAbs_i8, SafeUnsignedAbs_u16, SafeUnsignedAbs_u32, SafeUnsignedAbs_u8, kMaxExponent_f32,
    kMaxExponent_i32, kMaxExponent_u32,
};

// The following helper template addresses a corner case in range checks for
// conversion from a floating-point type to an integral type of smaller range
// but larger precision (e.g. float -> unsigned). The problem is as follows:
//   1. Integral maximum is always one less than a power of two, so it must be
//      truncated to fit the mantissa of the floating point. The direction of
//      rounding is implementation defined, but by default it's always IEEE
//      floats, which round to nearest and thus result in a value of larger
//      magnitude than the integral value.
//      Example: float f = UINT_MAX; // f is 4294967296f but UINT_MAX
//                                   // is 4294967295u.
//   2. If the floating point value is equal to the promoted integral maximum
//      value, a range check will erroneously pass.
//      Example: (4294967296f <= 4294967295u) // This is true due to a precision
//                                            // loss in rounding up to float.
//   3. When the floating point value is then converted to an integral, the
//      resulting value is out of range for the target integral type and
//      thus is implementation defined.
//      Example: unsigned u = (float)INT_MAX; // u will typically overflow to 0.
// To fix this bug we manually truncate the maximum value when the destination
// type is an integral of larger precision than the source floating-point type,
// such that the resulting maximum is represented exactly as a floating point.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_i32_f32_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_i16_i32_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_i16_i32_SaturationDefaultLimits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_i16_isize_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_i16_isize_d9d0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_i8_i16_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_i8_i16_SaturationDefaultLimits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_u8_i16_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_u8_i16_SaturationDefaultLimits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_u32_f64_SaturationDefaultLimits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_u32_f32_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_u16_i32_SaturationDefaultLimits {
    pub _empty: u8,
}

impl NarrowingRange_i32_f32_numeric_limits {
    // Computes the mask required to make an accurate comparison between types.
    pub const kShift: i32 = if kMaxExponent_f32 > kMaxExponent_i32 { 31 - 24 } else { 0 };
}

impl NarrowingRange_i16_i32_numeric_limits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_i16_i32_SaturationDefaultLimits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_i16_isize_numeric_limits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_i16_isize_d9d0 {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_i8_i16_numeric_limits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_i8_i16_SaturationDefaultLimits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_u8_i16_numeric_limits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_u8_i16_SaturationDefaultLimits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_u32_f64_SaturationDefaultLimits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_u32_f32_numeric_limits {
    pub const kShift: i32 = if kMaxExponent_f32 > kMaxExponent_u32 { 32 - 24 } else { 0 };
}

impl NarrowingRange_u16_i32_SaturationDefaultLimits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_i32_f32_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_i32(value: i32) -> i32 {
        ConditionalNegate_u32(SafeUnsignedAbs_i32(value) & !((1 << Self::kShift) - 1), IsValueNegative_i32(value))
    }
}

impl NarrowingRange_i16_i32_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_i16(value: i16) -> i16 {
        ConditionalNegate_i32(
            SafeUnsignedAbs_i16(value) as i32 & !((1 << Self::kShift) - 1),
            IsValueNegative_i16(value),
        ) as i16
    }
}

impl NarrowingRange_i16_i32_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn Adjust_i16(value: i16) -> i16 {
        ConditionalNegate_i32(
            SafeUnsignedAbs_i16(value) as i32 & !((1 << Self::kShift) - 1),
            IsValueNegative_i16(value),
        ) as i16
    }
}

impl NarrowingRange_i16_isize_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_i16(value: i16) -> i16 {
        ConditionalNegate_i32(
            SafeUnsignedAbs_i16(value) as i32 & !((1 << Self::kShift) - 1),
            IsValueNegative_i16(value),
        ) as i16
    }
}

impl NarrowingRange_i16_isize_d9d0 {
    #[inline]
    pub unsafe fn Adjust_i16(value: i16) -> i16 {
        ConditionalNegate_i32(
            SafeUnsignedAbs_i16(value) as i32 & !((1 << Self::kShift) - 1),
            IsValueNegative_i16(value),
        ) as i16
    }
}

impl NarrowingRange_i8_i16_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_i8(value: i8) -> i8 {
        ConditionalNegate_i32(SafeUnsignedAbs_i8(value) as i32 & !((1 << Self::kShift) - 1), IsValueNegative_i8(value))
            as i8
    }
}

impl NarrowingRange_i8_i16_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn Adjust_i8(value: i8) -> i8 {
        ConditionalNegate_i32(SafeUnsignedAbs_i8(value) as i32 & !((1 << Self::kShift) - 1), IsValueNegative_i8(value))
            as i8
    }
}

impl NarrowingRange_u8_i16_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_u8(value: u8) -> u8 {
        ConditionalNegate_i32(SafeUnsignedAbs_u8(value) as i32 & !((1 << Self::kShift) - 1), IsValueNegative_u8(value))
            as u8
    }
}

impl NarrowingRange_u8_i16_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn Adjust_u8(value: u8) -> u8 {
        ConditionalNegate_i32(SafeUnsignedAbs_u8(value) as i32 & !((1 << Self::kShift) - 1), IsValueNegative_u8(value))
            as u8
    }
}

impl NarrowingRange_u32_f64_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn Adjust_u32(value: u32) -> u32 {
        ConditionalNegate_u32(SafeUnsignedAbs_u32(value) & !((1 << Self::kShift) - 1), IsValueNegative_u32(value))
            as u32
    }
}

impl NarrowingRange_u32_f32_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_u32(value: u32) -> u32 {
        ConditionalNegate_u32(SafeUnsignedAbs_u32(value) & !((1 << Self::kShift) - 1), IsValueNegative_u32(value))
            as u32
    }
}

impl NarrowingRange_u16_i32_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn Adjust_u16(value: u16) -> u16 {
        ConditionalNegate_i32(
            SafeUnsignedAbs_u16(value) as i32 & !((1 << Self::kShift) - 1),
            IsValueNegative_u16(value),
        ) as u16
    }
}

impl NarrowingRange_i32_f32_numeric_limits {
    #[inline]
    pub unsafe fn max() -> i32 { Self::Adjust_i32(i32::MAX) }
}

impl NarrowingRange_i16_i32_numeric_limits {
    #[inline]
    pub unsafe fn max() -> i16 { Self::Adjust_i16(i16::MAX) }
}

impl NarrowingRange_i16_i32_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn max() -> i16 { Self::Adjust_i16(i16::MAX) }
}

impl NarrowingRange_i16_isize_numeric_limits {
    #[inline]
    pub unsafe fn max() -> i16 { Self::Adjust_i16(i16::MAX) }
}

impl NarrowingRange_i16_isize_d9d0 {
    #[inline]
    pub unsafe fn max() -> i16 { Self::Adjust_i16(i16::MAX) }
}

impl NarrowingRange_i8_i16_numeric_limits {
    #[inline]
    pub unsafe fn max() -> i8 { Self::Adjust_i8(i8::MAX) }
}

impl NarrowingRange_i8_i16_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn max() -> i8 { Self::Adjust_i8(i8::MAX) }
}

impl NarrowingRange_u8_i16_numeric_limits {
    #[inline]
    pub unsafe fn max() -> u8 { Self::Adjust_u8(u8::MAX) }
}

impl NarrowingRange_u8_i16_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn max() -> u8 { Self::Adjust_u8(u8::MAX) }
}

impl NarrowingRange_u32_f64_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn max() -> u32 { Self::Adjust_u32(u32::MAX) }
}

impl NarrowingRange_u32_f32_numeric_limits {
    #[inline]
    pub unsafe fn max() -> u32 { Self::Adjust_u32(u32::MAX) }
}

impl NarrowingRange_u16_i32_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn max() -> u16 { Self::Adjust_u16(u16::MAX) }
}

impl NarrowingRange_i32_f32_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> i32 { Self::Adjust_i32(i32::MIN) }
}

impl NarrowingRange_i16_i32_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> i16 { Self::Adjust_i16(i16::MIN) }
}

impl NarrowingRange_i16_i32_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn lowest() -> i16 { Self::Adjust_i16(i16::MIN) }
}

impl NarrowingRange_i16_isize_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> i16 { Self::Adjust_i16(i16::MIN) }
}

impl NarrowingRange_i16_isize_d9d0 {
    #[inline]
    pub unsafe fn lowest() -> i16 { Self::Adjust_i16(i16::MIN) }
}

impl NarrowingRange_i8_i16_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> i8 { Self::Adjust_i8(i8::MIN) }
}

impl NarrowingRange_i8_i16_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn lowest() -> i8 { Self::Adjust_i8(i8::MIN) }
}

impl NarrowingRange_u8_i16_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> u8 { Self::Adjust_u8(u8::MIN) }
}

impl NarrowingRange_u8_i16_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn lowest() -> u8 { Self::Adjust_u8(u8::MIN) }
}

impl NarrowingRange_u32_f64_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn lowest() -> u32 { Self::Adjust_u32(u32::MIN) }
}

impl NarrowingRange_u32_f32_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> u32 { Self::Adjust_u32(u32::MIN) }
}

impl NarrowingRange_u16_i32_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn lowest() -> u16 { Self::Adjust_u16(u16::MIN) }
}

// Signed to signed narrowing: Both the upper and lower boundaries may be
// exceeded for standard limits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_i32_f32_numeric_limits_1_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_i16_i32_numeric_limits_1_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_i16_i32_c57d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_i16_isize_numeric_limits_1_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_i16_isize_f60e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_i8_i16_numeric_limits_1_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_i8_i16_6494 {
    pub _empty: u8,
}

impl DstRangeRelationToSrcRangeImpl_i32_f32_numeric_limits_1_1_0 {
    #[inline]
    pub unsafe fn Check(value: f32) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange_i32_f32_numeric_limits::lowest() as f32,
            value <= NarrowingRange_i32_f32_numeric_limits::max() as f32,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_i16_i32_numeric_limits_1_1_0 {
    #[inline]
    pub unsafe fn Check(value: i32) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange_i16_i32_numeric_limits::lowest() as i32,
            value <= NarrowingRange_i16_i32_numeric_limits::max() as i32,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_i16_i32_c57d {
    #[inline]
    pub unsafe fn Check(value: i32) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange_i16_i32_SaturationDefaultLimits::lowest() as i32,
            value <= NarrowingRange_i16_i32_SaturationDefaultLimits::max() as i32,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_i16_isize_numeric_limits_1_1_0 {
    #[inline]
    pub unsafe fn Check(value: isize) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange_i16_isize_numeric_limits::lowest() as isize,
            value <= NarrowingRange_i16_isize_numeric_limits::max() as isize,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_i16_isize_f60e {
    #[inline]
    pub unsafe fn Check(value: isize) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange_i16_isize_d9d0::lowest() as isize,
            value <= NarrowingRange_i16_isize_d9d0::max() as isize,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_i8_i16_numeric_limits_1_1_0 {
    #[inline]
    pub unsafe fn Check(value: i16) -> RangeCheck {
        RangeCheck::new(
            value as i32 >= NarrowingRange_i8_i16_numeric_limits::lowest() as i32,
            value as i32 <= NarrowingRange_i8_i16_numeric_limits::max() as i32,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_i8_i16_6494 {
    #[inline]
    pub unsafe fn Check(value: i16) -> RangeCheck {
        RangeCheck::new(
            value as i32 >= NarrowingRange_i8_i16_SaturationDefaultLimits::lowest() as i32,
            value as i32 <= NarrowingRange_i8_i16_SaturationDefaultLimits::max() as i32,
        )
    }
}

// Signed to unsigned: The upper boundary may be exceeded for a narrower Dst,
// and any negative value exceeds the lower boundary for standard limits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_u8_i16_numeric_limits_0_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_u8_i16_74a1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_u32_f64_ced3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_u32_f32_numeric_limits_0_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_u16_i32_ead5 {
    pub _empty: u8,
}

impl DstRangeRelationToSrcRangeImpl_u8_i16_numeric_limits_0_1_0 {
    #[inline]
    pub unsafe fn Check(value: i16) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero: bool = value >= 0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange_u8_i16_numeric_limits::lowest() == 0
                    || value as u8 >= NarrowingRange_u8_i16_numeric_limits::lowest()),
            i16::MAX as i32 <= NarrowingRange_u8_i16_numeric_limits::max() as i32
                || value as i32 <= NarrowingRange_u8_i16_numeric_limits::max() as i32,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_u8_i16_74a1 {
    #[inline]
    pub unsafe fn Check(value: i16) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero: bool = value >= 0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange_u8_i16_SaturationDefaultLimits::lowest() == 0
                    || value as u8 >= NarrowingRange_u8_i16_SaturationDefaultLimits::lowest()),
            i16::MAX as i32 <= NarrowingRange_u8_i16_SaturationDefaultLimits::max() as i32
                || value as i32 <= NarrowingRange_u8_i16_SaturationDefaultLimits::max() as i32,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_u32_f64_ced3 {
    #[inline]
    pub unsafe fn Check(value: f64) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero: bool = value > -1.0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange_u32_f64_SaturationDefaultLimits::lowest() == 0
                    || rt::f64_to_u32(value) >= NarrowingRange_u32_f64_SaturationDefaultLimits::lowest()),
            f64::MAX <= NarrowingRange_u32_f64_SaturationDefaultLimits::max() as f64
                || value <= NarrowingRange_u32_f64_SaturationDefaultLimits::max() as f64,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_u32_f32_numeric_limits_0_1_0 {
    #[inline]
    pub unsafe fn Check(value: f32) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero: bool = value > -1.0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange_u32_f32_numeric_limits::lowest() == 0
                    || rt::f32_to_u32(value) >= NarrowingRange_u32_f32_numeric_limits::lowest()),
            f32::MAX <= NarrowingRange_u32_f32_numeric_limits::max() as f32
                || value <= NarrowingRange_u32_f32_numeric_limits::max() as f32,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_u16_i32_ead5 {
    #[inline]
    pub unsafe fn Check(value: i32) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero: bool = value >= 0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange_u16_i32_SaturationDefaultLimits::lowest() == 0
                    || value as u16 >= NarrowingRange_u16_i32_SaturationDefaultLimits::lowest()),
            i32::MAX <= NarrowingRange_u16_i32_SaturationDefaultLimits::max() as i32
                || value <= NarrowingRange_u16_i32_SaturationDefaultLimits::max() as i32,
        )
    }
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_i32_numeric_limits_f32(value: f32) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_i32_f32_numeric_limits_1_1_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_i16_numeric_limits_i32(value: i32) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_i16_i32_numeric_limits_1_1_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_i16_numeric_limits_isize(value: isize) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_i16_isize_numeric_limits_1_1_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_i16_SaturationDefaultLimits_i32(value: i32) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_i16_i32_c57d::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_i16_4626(value: isize) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_i16_isize_f60e::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_i8_numeric_limits_i16(value: i16) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_i8_i16_numeric_limits_1_1_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_i8_SaturationDefaultLimits_i16(value: i16) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_i8_i16_6494::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_u8_numeric_limits_i16(value: i16) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_u8_i16_numeric_limits_0_1_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_u8_SaturationDefaultLimits_i16(value: i16) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_u8_i16_74a1::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_u32_numeric_limits_f32(value: f32) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_u32_f32_numeric_limits_0_1_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_u32_SaturationDefaultLimits_f64(value: f64) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_u32_f64_ced3::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_u16_SaturationDefaultLimits_i32(value: i32) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_u16_i32_ead5::Check(value)
}

// as_unsigned<> returns the supplied integral value (or integral castable
// Numeric template) cast as an unsigned integral of equivalent precision.
// I.e. it's mostly an alias for: static_cast<std::make_unsigned_t<T>>(t)
#[inline]
pub unsafe fn as_unsigned_i16_u16(value: i16) -> u16 { value as u16 }

pub const kIsMaxInRangeForNumericType_i16_i32: bool = false;

pub const kIsMaxInRangeForNumericType_i16_isize: bool = false;

pub const kIsMaxInRangeForNumericType_i16_u8: bool = true;

pub const kIsMaxInRangeForNumericType_i8_i16: bool = false;

pub const kIsMaxInRangeForNumericType_u8_i16: bool = false;

pub const kIsMaxInRangeForNumericType_u16_i32: bool = false;

pub const kIsMinInRangeForNumericType_i16_i32: bool = false;

pub const kIsMinInRangeForNumericType_i16_isize: bool = false;

pub const kIsMinInRangeForNumericType_i8_i16: bool = false;

pub const kIsMinInRangeForNumericType_u8_i16: bool = false;

pub const kIsMinInRangeForNumericType_u16_i32: bool = false;

pub const kCommonMax_i16_i32: i16 = if kIsMaxInRangeForNumericType_i16_i32 { i32::MAX as i16 } else { i16::MAX };

pub const kCommonMax_i16_isize: i16 = if kIsMaxInRangeForNumericType_i16_isize { isize::MAX as i16 } else { i16::MAX };

pub const kCommonMax_i16_u8: i16 = if kIsMaxInRangeForNumericType_i16_u8 { u8::MAX as i16 } else { i16::MAX };

pub const kCommonMax_i8_i16: i8 = if kIsMaxInRangeForNumericType_i8_i16 { i16::MAX as i8 } else { i8::MAX };

pub const kCommonMax_u8_i16: u8 = if kIsMaxInRangeForNumericType_u8_i16 { i16::MAX as u8 } else { u8::MAX };

pub const kCommonMax_u16_i32: u16 = if kIsMaxInRangeForNumericType_u16_i32 { i32::MAX as u16 } else { u16::MAX };

pub const kCommonMin_i16_i32: i16 = if kIsMinInRangeForNumericType_i16_i32 { i32::MIN as i16 } else { i16::MIN };

pub const kCommonMin_i16_isize: i16 = if kIsMinInRangeForNumericType_i16_isize { isize::MIN as i16 } else { i16::MIN };

pub const kCommonMin_i8_i16: i8 = if kIsMinInRangeForNumericType_i8_i16 { i16::MIN as i8 } else { i8::MIN };

pub const kCommonMin_u8_i16: u8 = if kIsMinInRangeForNumericType_u8_i16 { i16::MIN as u8 } else { u8::MIN };

pub const kCommonMin_u16_i32: u16 = if kIsMinInRangeForNumericType_u16_i32 { i32::MIN as u16 } else { u16::MIN };

// This is a wrapper to generate return the max or min for a supplied type.
// If the argument is false, the returned value is the maximum. If true the
// returned value is the minimum.
#[inline]
pub unsafe fn CommonMaxOrMin_i16_i32(is_min: bool) -> i16 {
    if is_min { kCommonMin_i16_i32 } else { kCommonMax_i16_i32 }
}

#[inline]
pub unsafe fn CommonMaxOrMin_i16_isize(is_min: bool) -> i16 {
    if is_min { kCommonMin_i16_isize } else { kCommonMax_i16_isize }
}

#[inline]
pub unsafe fn CommonMaxOrMin_i8_i16(is_min: bool) -> i8 { if is_min { kCommonMin_i8_i16 } else { kCommonMax_i8_i16 } }

#[inline]
pub unsafe fn CommonMaxOrMin_u8_i16(is_min: bool) -> u8 { if is_min { kCommonMin_u8_i16 } else { kCommonMax_u8_i16 } }

#[inline]
pub unsafe fn CommonMaxOrMin_u16_i32(is_min: bool) -> u16 {
    if is_min { kCommonMin_u16_i32 } else { kCommonMax_u16_i32 }
}
