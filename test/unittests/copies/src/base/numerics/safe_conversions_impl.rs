// Copyright 2014 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/numerics/safe_conversions_impl.h

use crate::src::base::numerics::safe_conversions_impl::{
    DstRangeRelationToSrcRangeImpl, DstRangeRelationToSrcRangeImplUnsigned, IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE,
    IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE_2, IS_MIN_IN_RANGE_FOR_NUMERIC_TYPE, MAX_EXPONENT_F32, MAX_EXPONENT_I32,
    MAX_EXPONENT_U32, NarrowingRange, RangeCheck,
};
use rt::{Place as _, Ptr, Text as _};

impl NarrowingRange<i32, f32> {
    /// Computes the mask required to make an accurate comparison between types.
    pub const SHIFT: i32 = if MAX_EXPONENT_F32 > MAX_EXPONENT_I32 { 31 - 24 } else { 0 };
}

impl NarrowingRange<u32, f32> {
    pub const SHIFT: i32 = if MAX_EXPONENT_F32 > MAX_EXPONENT_U32 { 32 - 24 } else { 0 };
}

impl DstRangeRelationToSrcRangeImpl<i32, f32> {
    #[inline]
    pub unsafe fn check(value: f32) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange::<i32, f32>::lowest::<{ NarrowingRange::<i32, f32>::SHIFT }>() as f32,
            value <= NarrowingRange::<i32, f32>::max::<{ NarrowingRange::<i32, f32>::SHIFT }>() as f32,
        )
    }
}

impl DstRangeRelationToSrcRangeImplUnsigned<u32, f32> {
    #[inline]
    pub unsafe fn check(value: f32) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero = value > -1.0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange::<u32, f32>::lowest::<{ NarrowingRange::<u32, f32>::SHIFT }>() == 0
                    || rt::f32_to_u32(value)
                        >= NarrowingRange::<u32, f32>::lowest::<{ NarrowingRange::<u32, f32>::SHIFT }>()),
            f32::MAX <= NarrowingRange::<u32, f32>::max::<{ NarrowingRange::<u32, f32>::SHIFT }>() as f32
                || value <= NarrowingRange::<u32, f32>::max::<{ NarrowingRange::<u32, f32>::SHIFT }>() as f32,
        )
    }
}

/// as_unsigned<> returns the supplied integral value (or integral castable
/// Numeric template) cast as an unsigned integral of equivalent precision.
/// I.e. it's mostly an alias for: static_cast<std::make_unsigned_t<T>>(t)
#[inline]
pub unsafe fn as_unsigned(value: i16) -> u16 { value as u16 }

pub const COMMON_MAX_I16_I32: i16 = if IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE_2 { i32::MAX as i16 } else { i16::MAX };

pub const COMMON_MAX_I16_ISIZE: i16 = if IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE_2 { isize::MAX as i16 } else { i16::MAX };

pub const COMMON_MAX_I16_U8: i16 = if IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE { u8::MAX as i16 } else { i16::MAX };

pub const COMMON_MAX_I8: i8 = if IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE_2 { i16::MAX as i8 } else { i8::MAX };

pub const COMMON_MAX_U8: u8 = if IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE_2 { i16::MAX as u8 } else { u8::MAX };

pub const COMMON_MAX_U16: u16 = if IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE_2 { i32::MAX as u16 } else { u16::MAX };

pub const COMMON_MIN_I16_I32: i16 = if IS_MIN_IN_RANGE_FOR_NUMERIC_TYPE { i32::MIN as i16 } else { i16::MIN };

pub const COMMON_MIN_I16_ISIZE: i16 = if IS_MIN_IN_RANGE_FOR_NUMERIC_TYPE { isize::MIN as i16 } else { i16::MIN };

pub const COMMON_MIN_I8: i8 = if IS_MIN_IN_RANGE_FOR_NUMERIC_TYPE { i16::MIN as i8 } else { i8::MIN };

pub const COMMON_MIN_U8: u8 = if IS_MIN_IN_RANGE_FOR_NUMERIC_TYPE { i16::MIN as u8 } else { u8::MIN };

pub const COMMON_MIN_U16: u16 = if IS_MIN_IN_RANGE_FOR_NUMERIC_TYPE { i32::MIN as u16 } else { u16::MIN };

/// This is a wrapper to generate return the max or min for a supplied type.
/// If the argument is false, the returned value is the maximum. If true the
/// returned value is the minimum.
#[inline]
pub unsafe fn common_max_or_min_i8(is_min: bool) -> i8 { if is_min { COMMON_MIN_I8 } else { COMMON_MAX_I8 } }

#[inline]
pub unsafe fn common_max_or_min_u16(is_min: bool) -> u16 { if is_min { COMMON_MIN_U16 } else { COMMON_MAX_U16 } }
