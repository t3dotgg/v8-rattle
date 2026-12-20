// Copyright 2014 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/numerics/safe_conversions_impl.h

use crate::src::base::numerics::safe_conversions_impl::{
    NarrowingRange, RangeCheck, internal_DstRangeRelationToSrcRangeImpl_161c7,
    internal_DstRangeRelationToSrcRangeImpl_ac319, internal_kIsMaxInRangeForNumericType_7c659,
    internal_kIsMaxInRangeForNumericType_ce41c, kIsMinInRangeForNumericType, kMaxExponent_f32, kMaxExponent_i32,
    kMaxExponent_u32,
};

impl NarrowingRange<i32, f32> {
    /// Computes the mask required to make an accurate comparison between types.
    pub const internal_kShift_fc95a: i32 = if kMaxExponent_f32 > kMaxExponent_i32 { 31 - 24 } else { 0 };
}

impl NarrowingRange<u32, f32> {
    pub const internal_kShift_84eb5: i32 = if kMaxExponent_f32 > kMaxExponent_u32 { 32 - 24 } else { 0 };
}

impl internal_DstRangeRelationToSrcRangeImpl_ac319<i32, f32> {
    #[inline]
    pub unsafe fn internal_Check_f32_489e9(value: f32) -> RangeCheck {
        RangeCheck::new(
            value
                >= NarrowingRange::<i32, f32>::internal_lowest_829a9::<
                    { NarrowingRange::<i32, f32>::internal_kShift_fc95a },
                >() as f32,
            value
                <= NarrowingRange::<i32, f32>::internal_max_b40a5::<{ NarrowingRange::<i32, f32>::internal_kShift_fc95a }>(
                ) as f32,
        )
    }
}

impl internal_DstRangeRelationToSrcRangeImpl_161c7<u32, f32> {
    #[inline]
    pub unsafe fn internal_Check_f32_a85d7(value: f32) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero = value > -1.0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange::<u32, f32>::internal_lowest_2dfdf::<
                    { NarrowingRange::<u32, f32>::internal_kShift_84eb5 },
                >() == 0
                    || rt::f32_to_u32(value)
                        >= NarrowingRange::<u32, f32>::internal_lowest_2dfdf::<
                            { NarrowingRange::<u32, f32>::internal_kShift_84eb5 },
                        >()),
            f32::MAX
                <= NarrowingRange::<u32, f32>::internal_max_1de39::<{ NarrowingRange::<u32, f32>::internal_kShift_84eb5 }>(
                ) as f32
                || value
                    <= NarrowingRange::<u32, f32>::internal_max_1de39::<
                        { NarrowingRange::<u32, f32>::internal_kShift_84eb5 },
                    >() as f32,
        )
    }
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_i32_numeric_limits_f32(value: f32) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_ac319::<i32, f32>::internal_Check_f32_489e9(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_u32_numeric_limits_f32(value: f32) -> RangeCheck {
    internal_DstRangeRelationToSrcRangeImpl_161c7::<u32, f32>::internal_Check_f32_a85d7(value)
}

/// as_unsigned<> returns the supplied integral value (or integral castable
/// Numeric template) cast as an unsigned integral of equivalent precision.
/// I.e. it's mostly an alias for: static_cast<std::make_unsigned_t<T>>(t)
#[inline]
pub unsafe fn as_unsigned_i16_u16(value: i16) -> u16 { value as u16 }

pub const kCommonMax_i16_i32: i16 = if internal_kIsMaxInRangeForNumericType_ce41c { i32::MAX as i16 } else { i16::MAX };

pub const kCommonMax_i16_isize: i16 =
    if internal_kIsMaxInRangeForNumericType_ce41c { isize::MAX as i16 } else { i16::MAX };

pub const kCommonMax_i16_u8: i16 = if internal_kIsMaxInRangeForNumericType_7c659 { u8::MAX as i16 } else { i16::MAX };

pub const kCommonMax_i8_i16: i8 = if internal_kIsMaxInRangeForNumericType_ce41c { i16::MAX as i8 } else { i8::MAX };

pub const kCommonMax_u8_i16: u8 = if internal_kIsMaxInRangeForNumericType_ce41c { i16::MAX as u8 } else { u8::MAX };

pub const kCommonMax_u16_i32: u16 = if internal_kIsMaxInRangeForNumericType_ce41c { i32::MAX as u16 } else { u16::MAX };

pub const kCommonMin_i16_i32: i16 = if kIsMinInRangeForNumericType { i32::MIN as i16 } else { i16::MIN };

pub const kCommonMin_i16_isize: i16 = if kIsMinInRangeForNumericType { isize::MIN as i16 } else { i16::MIN };

pub const kCommonMin_i8_i16: i8 = if kIsMinInRangeForNumericType { i16::MIN as i8 } else { i8::MIN };

pub const kCommonMin_u8_i16: u8 = if kIsMinInRangeForNumericType { i16::MIN as u8 } else { u8::MIN };

pub const kCommonMin_u16_i32: u16 = if kIsMinInRangeForNumericType { i32::MIN as u16 } else { u16::MIN };

/// This is a wrapper to generate return the max or min for a supplied type.
/// If the argument is false, the returned value is the maximum. If true the
/// returned value is the minimum.
#[inline]
pub unsafe fn CommonMaxOrMin_i8_i16(is_min: bool) -> i8 { if is_min { kCommonMin_i8_i16 } else { kCommonMax_i8_i16 } }

#[inline]
pub unsafe fn CommonMaxOrMin_u16_i32(is_min: bool) -> u16 {
    if is_min { kCommonMin_u16_i32 } else { kCommonMax_u16_i32 }
}
