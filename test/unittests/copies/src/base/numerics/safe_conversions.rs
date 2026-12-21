// Copyright 2014 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/numerics/safe_conversions.h

use crate::src::base::numerics::safe_conversions::{
    IS_SUPPORTED, IS_VALUE_IN_RANGE_FAST_OP_IS_SUPPORTED, IS_VALUE_IN_RANGE_FAST_OP_IS_SUPPORTED_2,
    IsValueInRangeFastOp, IsValueInRangeFastOp_2, IsValueInRangeFastOp_3, SaturateFastOp, SaturationDefaultLimits,
    is_value_in_range_for_numeric_type,
};
use crate::src::base::numerics::safe_conversions_impl::{
    COMMON_MAX_U16, CheckOnFailure, DstRangeRelationToSrcRangeImpl, DstRangeRelationToSrcRangeImplUnsigned,
    IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE_2, IS_MIN_IN_RANGE_FOR_NUMERIC_TYPE, RangeCheck, common_max_or_min,
    common_max_or_min_u8, is_value_negative_i16, is_value_negative_i32, is_value_negative_isize,
};
use crate::test_::unittests::copies::src::base::numerics::safe_conversions_impl::{
    COMMON_MAX_I16_I32, COMMON_MAX_I16_ISIZE, COMMON_MAX_I16_U8, COMMON_MAX_U8, COMMON_MIN_I16_I32,
    COMMON_MIN_I16_ISIZE, COMMON_MIN_U8, as_unsigned, common_max_or_min_i8, common_max_or_min_u16,
};
use rt::{Place as _, Ptr, Text as _};

impl IsValueInRangeFastOp_3<i16, i32> {
    #[inline]
    pub unsafe fn do_(value: i32) -> bool {
        // Just downcast to the smaller type, sign extend it back to the original
        // type, and then see if it matches the original value.
        value == value as i16 as i32
    }
}

impl IsValueInRangeFastOp_3<i16, isize> {
    #[inline]
    pub unsafe fn do_(value: isize) -> bool {
        // Just downcast to the smaller type, sign extend it back to the original
        // type, and then see if it matches the original value.
        value == value as i16 as isize
    }
}

impl IsValueInRangeFastOp_3<i8, i16> {
    #[inline]
    pub unsafe fn do_(value: i16) -> bool {
        // Just downcast to the smaller type, sign extend it back to the original
        // type, and then see if it matches the original value.
        value as i32 == value as i8 as i32
    }
}

impl IsValueInRangeFastOp_2<u8, i16> {
    #[inline]
    pub unsafe fn do_(value: i16) -> bool {
        // We cast a signed as unsigned to overflow negative values to the top,
        // then compare against whichever maximum is smaller, as our upper bound.
        as_unsigned(value) <= as_unsigned(COMMON_MAX_I16_U8)
    }
}

/// checked_cast<> is analogous to static_cast<> for numeric types,
/// except that it CHECKs that the specified numeric conversion will not
/// overflow or underflow. NaN source will always trigger a CHECK.
#[inline]
pub unsafe fn checked_cast_i32_f64(value: f64) -> i32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if is_value_in_range_for_numeric_type::<
        _,
        { IS_SUPPORTED },
        IsValueInRangeFastOp<i32, f64>,
        _,
        DstRangeRelationToSrcRangeImpl<i32, f64>,
    >(value)
    {
        return rt::f64_to_i32(value);
    }
    CheckOnFailure::handle_failure::<i32>()
}

#[inline]
pub unsafe fn checked_cast_i32_f32(value: f32) -> i32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if is_value_in_range_for_numeric_type::<
        _,
        { IS_SUPPORTED },
        IsValueInRangeFastOp<i32, f32>,
        _,
        DstRangeRelationToSrcRangeImpl<i32, f32>,
    >(value)
    {
        return rt::f32_to_i32(value);
    }
    CheckOnFailure::handle_failure::<i32>()
}

#[inline]
pub unsafe fn checked_cast_u32_f64(value: f64) -> u32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if is_value_in_range_for_numeric_type::<
        _,
        { IS_SUPPORTED },
        IsValueInRangeFastOp<u32, f64>,
        _,
        DstRangeRelationToSrcRangeImplUnsigned<u32, f64>,
    >(value)
    {
        return rt::f64_to_u32(value);
    }
    CheckOnFailure::handle_failure::<u32>()
}

#[inline]
pub unsafe fn checked_cast_u32_f32(value: f32) -> u32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if is_value_in_range_for_numeric_type::<
        _,
        { IS_SUPPORTED },
        IsValueInRangeFastOp<u32, f32>,
        _,
        DstRangeRelationToSrcRangeImplUnsigned<u32, f32>,
    >(value)
    {
        return rt::f32_to_u32(value);
    }
    CheckOnFailure::handle_failure::<u32>()
}

impl SaturationDefaultLimits<u32> {
    #[inline]
    pub unsafe fn nan() -> u32 { 0 }
}

impl SaturationDefaultLimits<i16> {
    #[inline]
    pub unsafe fn overflow() -> i16 { i16::MAX }

    #[inline]
    pub unsafe fn underflow() -> i16 { i16::MIN }
}

impl SaturationDefaultLimits<i8> {
    #[inline]
    pub unsafe fn overflow() -> i8 { i8::MAX }

    #[inline]
    pub unsafe fn underflow() -> i8 { i8::MIN }
}

impl SaturationDefaultLimits<u16> {
    #[inline]
    pub unsafe fn overflow() -> u16 { u16::MAX }

    #[inline]
    pub unsafe fn underflow() -> u16 { u16::MIN }
}

#[inline]
pub unsafe fn saturated_cast_impl_i16_i32(value: i32, constraint: RangeCheck) -> i16 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.is_overflow_flag_set() {
        if !constraint.is_underflow_flag_set() { value as i16 } else { SaturationDefaultLimits::<i16>::underflow() }
    } else {
        SaturationDefaultLimits::<i16>::overflow()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_i16_isize(value: isize, constraint: RangeCheck) -> i16 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.is_overflow_flag_set() {
        if !constraint.is_underflow_flag_set() { value as i16 } else { SaturationDefaultLimits::<i16>::underflow() }
    } else {
        SaturationDefaultLimits::<i16>::overflow()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_i8(value: i16, constraint: RangeCheck) -> i8 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.is_overflow_flag_set() {
        if !constraint.is_underflow_flag_set() { value as i8 } else { SaturationDefaultLimits::<i8>::underflow() }
    } else {
        SaturationDefaultLimits::<i8>::overflow()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_u8(value: i16, constraint: RangeCheck) -> u8 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.is_overflow_flag_set() {
        if !constraint.is_underflow_flag_set() { value as u8 } else { SaturationDefaultLimits::<u8>::underflow() }
    } else {
        SaturationDefaultLimits::<u8>::overflow()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_u32(value: f64, constraint: RangeCheck) -> u32 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.is_overflow_flag_set() {
        if !constraint.is_underflow_flag_set() {
            rt::f64_to_u32(value)
        } else {
            SaturationDefaultLimits::<u32>::underflow()
        }
    } else if !constraint.is_underflow_flag_set() {
        SaturationDefaultLimits::<u32>::overflow()
    } else {
        SaturationDefaultLimits::<u32>::nan()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_u16(value: i32, constraint: RangeCheck) -> u16 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.is_overflow_flag_set() {
        if !constraint.is_underflow_flag_set() { value as u16 } else { SaturationDefaultLimits::<u16>::underflow() }
    } else {
        SaturationDefaultLimits::<u16>::overflow()
    }
}

impl SaturateFastOp<i16, i32> {
    #[inline]
    pub unsafe fn do_(value: i32) -> i16 {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated = common_max_or_min::<{ COMMON_MIN_I16_I32 }, { COMMON_MAX_I16_I32 }>(
            IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE_2 || (!IS_MIN_IN_RANGE_FOR_NUMERIC_TYPE && is_value_negative_i32(value)),
        );
        if is_value_in_range_for_numeric_type::<
            _,
            { IS_VALUE_IN_RANGE_FAST_OP_IS_SUPPORTED },
            IsValueInRangeFastOp_3<i16, i32>,
            _,
            DstRangeRelationToSrcRangeImpl<i16, i32>,
        >(value)
        {
            return value as i16;
        }
        saturated
    }
}

impl SaturateFastOp<i16, isize> {
    #[inline]
    pub unsafe fn do_(value: isize) -> i16 {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated = common_max_or_min::<{ COMMON_MIN_I16_ISIZE }, { COMMON_MAX_I16_ISIZE }>(
            IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE_2 || (!IS_MIN_IN_RANGE_FOR_NUMERIC_TYPE && is_value_negative_isize(value)),
        );
        if is_value_in_range_for_numeric_type::<
            _,
            { IS_VALUE_IN_RANGE_FAST_OP_IS_SUPPORTED },
            IsValueInRangeFastOp_3<i16, isize>,
            _,
            DstRangeRelationToSrcRangeImpl<i16, isize>,
        >(value)
        {
            return value as i16;
        }
        saturated
    }
}

impl SaturateFastOp<i8, i16> {
    #[inline]
    pub unsafe fn do_(value: i16) -> i8 {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated = common_max_or_min_i8(
            IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE_2 || (!IS_MIN_IN_RANGE_FOR_NUMERIC_TYPE && is_value_negative_i16(value)),
        );
        if is_value_in_range_for_numeric_type::<
            _,
            { IS_VALUE_IN_RANGE_FAST_OP_IS_SUPPORTED },
            IsValueInRangeFastOp_3<i8, i16>,
            _,
            DstRangeRelationToSrcRangeImpl<i8, i16>,
        >(value)
        {
            return value as i8;
        }
        saturated
    }
}

impl SaturateFastOp<u8, i16> {
    #[inline]
    pub unsafe fn do_(value: i16) -> u8 {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated = common_max_or_min_u8::<{ COMMON_MIN_U8 }, { COMMON_MAX_U8 }>(
            IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE_2 || (!IS_MIN_IN_RANGE_FOR_NUMERIC_TYPE && is_value_negative_i16(value)),
        );
        if is_value_in_range_for_numeric_type::<
            _,
            { IS_VALUE_IN_RANGE_FAST_OP_IS_SUPPORTED_2 },
            IsValueInRangeFastOp_2<u8, i16>,
            _,
            DstRangeRelationToSrcRangeImplUnsigned<u8, i16>,
        >(value)
        {
            return value as u8;
        }
        saturated
    }
}

impl SaturateFastOp<u16, i32> {
    #[inline]
    pub unsafe fn do_(value: i32) -> u16 {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated = common_max_or_min_u16(
            IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE_2 || (!IS_MIN_IN_RANGE_FOR_NUMERIC_TYPE && is_value_negative_i32(value)),
        );
        if is_value_in_range_for_numeric_type::<
            _,
            { IS_VALUE_IN_RANGE_FAST_OP_IS_SUPPORTED_2 },
            IsValueInRangeFastOp_2<u16, i32>,
            { COMMON_MAX_U16 },
            DstRangeRelationToSrcRangeImplUnsigned<u16, i32>,
        >(value)
        {
            return value as u16;
        }
        saturated
    }
}
