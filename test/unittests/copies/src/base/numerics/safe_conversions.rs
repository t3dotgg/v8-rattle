// Copyright 2014 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/numerics/safe_conversions.h

use crate::src::base::numerics::safe_conversions::{
    IsValueInRangeForNumericType, IsValueInRangeForNumericType_i32_f64, IsValueInRangeForNumericType_u32_f64,
    SaturationDefaultLimits, internal_IsValueInRangeFastOp_376b3, internal_IsValueInRangeFastOp_6658b,
    internal_IsValueInRangeFastOp_a74c5, internal_SaturateFastOp_10ebf, internal_SaturateFastOp_baa83,
    internal_is_supported_2abb5, internal_is_supported_2bdda, internal_is_supported_5ed1e, internal_is_supported_64d47,
    internal_is_supported_ed883,
};
use crate::src::base::numerics::safe_conversions_impl::{
    CheckOnFailure, DstRangeRelationToSrcRange_isize, IsValueNegative_i16, IsValueNegative_i32, IsValueNegative_isize,
    RangeCheck, internal_CommonMaxOrMin_bool_691_27dd5, internal_CommonMaxOrMin_bool_691_4b453,
    internal_DstRangeRelationToSrcRange_f64_329_5ce6f, internal_DstRangeRelationToSrcRange_i16_329_172d3,
    internal_DstRangeRelationToSrcRange_i16_329_b169d, internal_DstRangeRelationToSrcRange_i32_329_69f27,
    internal_DstRangeRelationToSrcRange_i32_329_a4199, internal_kIsMaxInRangeForNumericType_ce41c,
    kIsMinInRangeForNumericType,
};
use crate::test_::unittests::copies::src::base::numerics::safe_conversions_impl::{
    CommonMaxOrMin_i8_i16, CommonMaxOrMin_u16_i32, DstRangeRelationToSrcRange_i32_numeric_limits_f32,
    DstRangeRelationToSrcRange_u32_numeric_limits_f32, as_unsigned_i16_u16, kCommonMax_i16_i32, kCommonMax_i16_isize,
    kCommonMax_i16_u8, kCommonMax_u8_i16, kCommonMin_i16_i32, kCommonMin_i16_isize, kCommonMin_u8_i16,
};

impl internal_IsValueInRangeFastOp_a74c5<i16, i32> {
    #[inline]
    pub unsafe fn Do_i32(value: i32) -> bool {
        // Just downcast to the smaller type, sign extend it back to the original
        // type, and then see if it matches the original value.
        value == value as i16 as i32
    }
}

impl internal_IsValueInRangeFastOp_a74c5<i16, isize> {
    #[inline]
    pub unsafe fn internal_Do_isize_e459d(value: isize) -> bool {
        // Just downcast to the smaller type, sign extend it back to the original
        // type, and then see if it matches the original value.
        value == value as i16 as isize
    }
}

impl internal_IsValueInRangeFastOp_a74c5<i8, i16> {
    #[inline]
    pub unsafe fn Do(value: i16) -> bool {
        // Just downcast to the smaller type, sign extend it back to the original
        // type, and then see if it matches the original value.
        value as i32 == value as i8 as i32
    }
}

impl internal_IsValueInRangeFastOp_376b3<u8, i16> {
    #[inline]
    pub unsafe fn Do(value: i16) -> bool {
        // We cast a signed as unsigned to overflow negative values to the top,
        // then compare against whichever maximum is smaller, as our upper bound.
        as_unsigned_i16_u16(value) <= as_unsigned_i16_u16(kCommonMax_i16_u8)
    }
}

/// Convenience function that returns true if the supplied value is in range
/// for the destination type.
#[inline]
pub unsafe fn IsValueInRangeForNumericType_i32_f32(value: f32) -> bool {
    let underlying_value = value;
    if internal_is_supported_2bdda {
        internal_IsValueInRangeFastOp_6658b::<i32, f32>::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_i32_numeric_limits_f32(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_i16_i32(value: i32) -> bool {
    let underlying_value = value;
    if internal_is_supported_2abb5 {
        internal_IsValueInRangeFastOp_a74c5::<i16, i32>::Do_i32(underlying_value)
    } else {
        internal_DstRangeRelationToSrcRange_i32_329_a4199(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_i16_isize(value: isize) -> bool {
    let underlying_value = value;
    if internal_is_supported_2abb5 {
        internal_IsValueInRangeFastOp_a74c5::<i16, isize>::internal_Do_isize_e459d(underlying_value)
    } else {
        DstRangeRelationToSrcRange_isize(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_i8_i16(value: i16) -> bool {
    let underlying_value = value;
    if internal_is_supported_2abb5 {
        internal_IsValueInRangeFastOp_a74c5::<i8, i16>::Do(underlying_value)
    } else {
        internal_DstRangeRelationToSrcRange_i16_329_172d3(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_u8_i16(value: i16) -> bool {
    let underlying_value = value;
    if internal_is_supported_ed883 {
        internal_IsValueInRangeFastOp_376b3::<u8, i16>::Do(underlying_value)
    } else {
        internal_DstRangeRelationToSrcRange_i16_329_b169d(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_u32_f32(value: f32) -> bool {
    let underlying_value = value;
    if internal_is_supported_2bdda {
        internal_IsValueInRangeFastOp_6658b::<u32, f32>::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_u32_numeric_limits_f32(underlying_value).IsValid()
    }
}

/// checked_cast<> is analogous to static_cast<> for numeric types,
/// except that it CHECKs that the specified numeric conversion will not
/// overflow or underflow. NaN source will always trigger a CHECK.
#[inline]
pub unsafe fn checked_cast_i32_CheckOnFailure_f64(value: f64) -> i32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_i32_f64(value) {
        return rt::f64_to_i32(value);
    }
    CheckOnFailure::HandleFailure::<i32>()
}

#[inline]
pub unsafe fn checked_cast_i32_CheckOnFailure_f32(value: f32) -> i32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_i32_f32(value) {
        return rt::f32_to_i32(value);
    }
    CheckOnFailure::HandleFailure::<i32>()
}

#[inline]
pub unsafe fn checked_cast_u32_CheckOnFailure_f64(value: f64) -> u32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_u32_f64(value) {
        return rt::f64_to_u32(value);
    }
    CheckOnFailure::HandleFailure::<u32>()
}

#[inline]
pub unsafe fn checked_cast_u32_CheckOnFailure_f32(value: f32) -> u32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_u32_f32(value) {
        return rt::f32_to_u32(value);
    }
    CheckOnFailure::HandleFailure::<u32>()
}

impl SaturationDefaultLimits<u32> {
    #[inline]
    pub unsafe fn internal_NaN_2189c() -> u32 { 0 }
}

impl SaturationDefaultLimits<i16> {
    #[inline]
    pub unsafe fn internal_Overflow_bd87c() -> i16 { i16::MAX }

    #[inline]
    pub unsafe fn internal_Underflow_e408b() -> i16 { i16::MIN }
}

impl SaturationDefaultLimits<i8> {
    #[inline]
    pub unsafe fn internal_Overflow_c2b6e() -> i8 { i8::MAX }

    #[inline]
    pub unsafe fn internal_Underflow_29b0e() -> i8 { i8::MIN }
}

impl SaturationDefaultLimits<u16> {
    #[inline]
    pub unsafe fn internal_Overflow_6a48d() -> u16 { u16::MAX }

    #[inline]
    pub unsafe fn internal_Underflow_54833() -> u16 { u16::MIN }
}

#[inline]
pub unsafe fn saturated_cast_impl_i16_SaturationDefaultLimits_i32(value: i32, constraint: RangeCheck) -> i16 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() {
            value as i16
        } else {
            SaturationDefaultLimits::<i16>::internal_Underflow_e408b()
        }
    } else {
        SaturationDefaultLimits::<i16>::internal_Overflow_bd87c()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_i16_f37a(value: isize, constraint: RangeCheck) -> i16 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() {
            value as i16
        } else {
            SaturationDefaultLimits::<i16>::internal_Underflow_e408b()
        }
    } else {
        SaturationDefaultLimits::<i16>::internal_Overflow_bd87c()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_i8_SaturationDefaultLimits_i16(value: i16, constraint: RangeCheck) -> i8 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() {
            value as i8
        } else {
            SaturationDefaultLimits::<i8>::internal_Underflow_29b0e()
        }
    } else {
        SaturationDefaultLimits::<i8>::internal_Overflow_c2b6e()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_u8_SaturationDefaultLimits_i16(value: i16, constraint: RangeCheck) -> u8 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() {
            value as u8
        } else {
            SaturationDefaultLimits::<u8>::internal_Underflow_d8f7a()
        }
    } else {
        SaturationDefaultLimits::<u8>::internal_Overflow_b7f3b()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_u32_SaturationDefaultLimits_f64(value: f64, constraint: RangeCheck) -> u32 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() {
            rt::f64_to_u32(value)
        } else {
            SaturationDefaultLimits::<u32>::internal_Underflow_a7ad3()
        }
    } else if !constraint.IsUnderflowFlagSet() {
        SaturationDefaultLimits::<u32>::internal_Overflow_bb64e()
    } else {
        SaturationDefaultLimits::<u32>::internal_NaN_2189c()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_u16_SaturationDefaultLimits_i32(value: i32, constraint: RangeCheck) -> u16 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() {
            value as u16
        } else {
            SaturationDefaultLimits::<u16>::internal_Underflow_54833()
        }
    } else {
        SaturationDefaultLimits::<u16>::internal_Overflow_6a48d()
    }
}

impl internal_SaturateFastOp_baa83<i16, i32> {
    #[inline]
    pub unsafe fn internal_Do_i32_77d8d(value: i32) -> i16 {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated = internal_CommonMaxOrMin_bool_691_4b453::<{ kCommonMin_i16_i32 }, { kCommonMax_i16_i32 }>(
            internal_kIsMaxInRangeForNumericType_ce41c || (!kIsMinInRangeForNumericType && IsValueNegative_i32(value)),
        );
        if IsValueInRangeForNumericType_i16_i32(value) {
            return value as i16;
        }
        saturated
    }
}

impl internal_SaturateFastOp_baa83<i16, isize> {
    #[inline]
    pub unsafe fn Do_isize(value: isize) -> i16 {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated = internal_CommonMaxOrMin_bool_691_4b453::<{ kCommonMin_i16_isize }, { kCommonMax_i16_isize }>(
            internal_kIsMaxInRangeForNumericType_ce41c
                || (!kIsMinInRangeForNumericType && IsValueNegative_isize(value)),
        );
        if IsValueInRangeForNumericType_i16_isize(value) {
            return value as i16;
        }
        saturated
    }
}

impl internal_SaturateFastOp_baa83<i8, i16> {
    #[inline]
    pub unsafe fn internal_Do_i16_38216(value: i16) -> i8 {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated = CommonMaxOrMin_i8_i16(
            internal_kIsMaxInRangeForNumericType_ce41c || (!kIsMinInRangeForNumericType && IsValueNegative_i16(value)),
        );
        if IsValueInRangeForNumericType_i8_i16(value) {
            return value as i8;
        }
        saturated
    }
}

impl internal_SaturateFastOp_baa83<u8, i16> {
    #[inline]
    pub unsafe fn internal_Do_i16_677b0(value: i16) -> u8 {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated = internal_CommonMaxOrMin_bool_691_27dd5::<{ kCommonMin_u8_i16 }, { kCommonMax_u8_i16 }>(
            internal_kIsMaxInRangeForNumericType_ce41c || (!kIsMinInRangeForNumericType && IsValueNegative_i16(value)),
        );
        if IsValueInRangeForNumericType_u8_i16(value) {
            return value as u8;
        }
        saturated
    }
}

impl internal_SaturateFastOp_baa83<u16, i32> {
    #[inline]
    pub unsafe fn internal_Do_i32_bdf7f(value: i32) -> u16 {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated = CommonMaxOrMin_u16_i32(
            internal_kIsMaxInRangeForNumericType_ce41c || (!kIsMinInRangeForNumericType && IsValueNegative_i32(value)),
        );
        if IsValueInRangeForNumericType(value) {
            return value as u16;
        }
        saturated
    }
}

/// saturated_cast<> is analogous to static_cast<> for numeric types, except
/// that the specified numeric conversion will saturate by default rather than
/// overflow or underflow, and NaN assignment to an integral will return 0.
/// All boundary condition behaviors can be overridden with a custom handler.
#[inline]
pub unsafe fn saturated_cast_i16_SaturationDefaultLimits_i32(value: i32) -> i16 {
    let underlying_value = value;
    if internal_is_supported_5ed1e {
        internal_SaturateFastOp_baa83::<i16, i32>::internal_Do_i32_77d8d(underlying_value)
    } else {
        saturated_cast_impl_i16_SaturationDefaultLimits_i32(
            underlying_value,
            internal_DstRangeRelationToSrcRange_i32_329_a4199(underlying_value),
        )
    }
}

#[inline]
pub unsafe fn saturated_cast_i16_5783(value: isize) -> i16 {
    let underlying_value = value;
    if internal_is_supported_5ed1e {
        internal_SaturateFastOp_baa83::<i16, isize>::Do_isize(underlying_value)
    } else {
        saturated_cast_impl_i16_f37a(underlying_value, DstRangeRelationToSrcRange_isize(underlying_value))
    }
}

#[inline]
pub unsafe fn saturated_cast_i8_SaturationDefaultLimits_i16(value: i16) -> i8 {
    let underlying_value = value;
    if internal_is_supported_5ed1e {
        internal_SaturateFastOp_baa83::<i8, i16>::internal_Do_i16_38216(underlying_value)
    } else {
        saturated_cast_impl_i8_SaturationDefaultLimits_i16(
            underlying_value,
            internal_DstRangeRelationToSrcRange_i16_329_172d3(underlying_value),
        )
    }
}

#[inline]
pub unsafe fn saturated_cast_u8_SaturationDefaultLimits_i16(value: i16) -> u8 {
    let underlying_value = value;
    if internal_is_supported_5ed1e {
        internal_SaturateFastOp_baa83::<u8, i16>::internal_Do_i16_677b0(underlying_value)
    } else {
        saturated_cast_impl_u8_SaturationDefaultLimits_i16(
            underlying_value,
            internal_DstRangeRelationToSrcRange_i16_329_b169d(underlying_value),
        )
    }
}

#[inline]
pub unsafe fn saturated_cast_u32_SaturationDefaultLimits_f64(value: f64) -> u32 {
    let underlying_value = value;
    if internal_is_supported_64d47 {
        internal_SaturateFastOp_10ebf::<u32>::Do(underlying_value)
    } else {
        saturated_cast_impl_u32_SaturationDefaultLimits_f64(
            underlying_value,
            internal_DstRangeRelationToSrcRange_f64_329_5ce6f(underlying_value),
        )
    }
}

#[inline]
pub unsafe fn saturated_cast_u16_SaturationDefaultLimits_i32(value: i32) -> u16 {
    let underlying_value = value;
    if internal_is_supported_5ed1e {
        internal_SaturateFastOp_baa83::<u16, i32>::internal_Do_i32_bdf7f(underlying_value)
    } else {
        saturated_cast_impl_u16_SaturationDefaultLimits_i32(
            underlying_value,
            internal_DstRangeRelationToSrcRange_i32_329_69f27(underlying_value),
        )
    }
}
