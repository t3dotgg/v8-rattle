// Copyright 2014 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/numerics/safe_conversions.h

use crate::src::base::numerics::safe_conversions::{
    IsValueInRangeForNumericType_i32_f64, IsValueInRangeForNumericType_u16_i32, IsValueInRangeForNumericType_u32_f64,
    SaturationDefaultLimits_u32, SaturationDefaultLimits_u8,
};
use crate::src::base::numerics::safe_conversions_impl::{
    CheckOnFailure, IsValueNegative_i16, IsValueNegative_i32, IsValueNegative_isize, RangeCheck,
};
use crate::test_::unittests::copies::src::base::numerics::safe_conversions_impl::{
    CommonMaxOrMin_i16_i32, CommonMaxOrMin_i16_isize, CommonMaxOrMin_i8_i16, CommonMaxOrMin_u16_i32,
    CommonMaxOrMin_u8_i16, DstRangeRelationToSrcRange_i16_4626,
    DstRangeRelationToSrcRange_i16_SaturationDefaultLimits_i32, DstRangeRelationToSrcRange_i16_numeric_limits_i32,
    DstRangeRelationToSrcRange_i16_numeric_limits_isize, DstRangeRelationToSrcRange_i32_numeric_limits_f32,
    DstRangeRelationToSrcRange_i8_SaturationDefaultLimits_i16, DstRangeRelationToSrcRange_i8_numeric_limits_i16,
    DstRangeRelationToSrcRange_u16_SaturationDefaultLimits_i32,
    DstRangeRelationToSrcRange_u32_SaturationDefaultLimits_f64, DstRangeRelationToSrcRange_u32_numeric_limits_f32,
    DstRangeRelationToSrcRange_u8_SaturationDefaultLimits_i16, DstRangeRelationToSrcRange_u8_numeric_limits_i16,
    as_unsigned_i16_u16, kCommonMax_i16_u8, kIsMaxInRangeForNumericType_i16_i32, kIsMaxInRangeForNumericType_i16_isize,
    kIsMaxInRangeForNumericType_i8_i16, kIsMaxInRangeForNumericType_u16_i32, kIsMaxInRangeForNumericType_u8_i16,
    kIsMinInRangeForNumericType_i16_i32, kIsMinInRangeForNumericType_i16_isize, kIsMinInRangeForNumericType_i8_i16,
    kIsMinInRangeForNumericType_u16_i32, kIsMinInRangeForNumericType_u8_i16,
};

// The following special case a few specific integer conversions where we can
// eke out better performance than range checking.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_i32_f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_u32_f32 {
    pub _empty: u8,
}

impl IsValueInRangeFastOp_i32_f32 {
    pub const is_supported: bool = false;
}

impl IsValueInRangeFastOp_u32_f32 {
    pub const is_supported: bool = false;
}

impl IsValueInRangeFastOp_i32_f32 {
    #[inline]
    pub unsafe fn Do(p1: f32) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

impl IsValueInRangeFastOp_u32_f32 {
    #[inline]
    pub unsafe fn Do(p1: f32) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

// Signed to signed range comparison.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_i16_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_i16_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_i8_i16 {
    pub _empty: u8,
}

impl IsValueInRangeFastOp_i16_i32 {
    pub const is_supported: bool = true;
}

impl IsValueInRangeFastOp_i16_isize {
    pub const is_supported: bool = true;
}

impl IsValueInRangeFastOp_i8_i16 {
    pub const is_supported: bool = true;
}

impl IsValueInRangeFastOp_i16_i32 {
    #[inline]
    pub unsafe fn Do(value: i32) -> bool {
        // Just downcast to the smaller type, sign extend it back to the original
        // type, and then see if it matches the original value.
        value == value as i16 as i32
    }
}

impl IsValueInRangeFastOp_i16_isize {
    #[inline]
    pub unsafe fn Do(value: isize) -> bool {
        // Just downcast to the smaller type, sign extend it back to the original
        // type, and then see if it matches the original value.
        value == value as i16 as isize
    }
}

impl IsValueInRangeFastOp_i8_i16 {
    #[inline]
    pub unsafe fn Do(value: i16) -> bool {
        // Just downcast to the smaller type, sign extend it back to the original
        // type, and then see if it matches the original value.
        value as i32 == value as i8 as i32
    }
}

// Signed to unsigned range comparison.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_u8_i16 {
    pub _empty: u8,
}

impl IsValueInRangeFastOp_u8_i16 {
    pub const is_supported: bool = true;

    #[inline]
    pub unsafe fn Do(value: i16) -> bool {
        // We cast a signed as unsigned to overflow negative values to the top,
        // then compare against whichever maximum is smaller, as our upper bound.
        as_unsigned_i16_u16(value) <= as_unsigned_i16_u16(kCommonMax_i16_u8)
    }
}

// Convenience function that returns true if the supplied value is in range
// for the destination type.
#[inline]
pub unsafe fn IsValueInRangeForNumericType_i32_f32(value: f32) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_i32_f32::is_supported {
        IsValueInRangeFastOp_i32_f32::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_i32_numeric_limits_f32(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_i16_i32(value: i32) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_i16_i32::is_supported {
        IsValueInRangeFastOp_i16_i32::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_i16_numeric_limits_i32(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_i16_isize(value: isize) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_i16_isize::is_supported {
        IsValueInRangeFastOp_i16_isize::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_i16_numeric_limits_isize(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_i8_i16(value: i16) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_i8_i16::is_supported {
        IsValueInRangeFastOp_i8_i16::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_i8_numeric_limits_i16(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_u8_i16(value: i16) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_u8_i16::is_supported {
        IsValueInRangeFastOp_u8_i16::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_u8_numeric_limits_i16(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_u32_f32(value: f32) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_u32_f32::is_supported {
        IsValueInRangeFastOp_u32_f32::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_u32_numeric_limits_f32(underlying_value).IsValid()
    }
}

// checked_cast<> is analogous to static_cast<> for numeric types,
// except that it CHECKs that the specified numeric conversion will not
// overflow or underflow. NaN source will always trigger a CHECK.
#[inline]
pub unsafe fn checked_cast_i32_CheckOnFailure_f64(value: f64) -> i32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_i32_f64(value) {
        return rt::f64_to_i32(value);
    }
    CheckOnFailure::HandleFailure_i32()
}

#[inline]
pub unsafe fn checked_cast_i32_CheckOnFailure_f32(value: f32) -> i32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_i32_f32(value) {
        return rt::f32_to_i32(value);
    }
    CheckOnFailure::HandleFailure_i32()
}

#[inline]
pub unsafe fn checked_cast_u32_CheckOnFailure_f64(value: f64) -> u32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_u32_f64(value) {
        return rt::f64_to_u32(value);
    }
    CheckOnFailure::HandleFailure_u32()
}

#[inline]
pub unsafe fn checked_cast_u32_CheckOnFailure_f32(value: f32) -> u32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_u32_f32(value) {
        return rt::f32_to_u32(value);
    }
    CheckOnFailure::HandleFailure_u32()
}

// Default boundaries for integral/float: max/infinity, lowest/-infinity, 0/NaN.
// You may provide your own limits (e.g. to saturated_cast) so long as you
// implement all of the static constexpr member functions in the class below.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturationDefaultLimits_i16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturationDefaultLimits_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturationDefaultLimits_u16 {
    pub _empty: u8,
}

impl SaturationDefaultLimits_u32 {
    #[inline]
    pub unsafe fn NaN() -> u32 { 0 }
}

impl SaturationDefaultLimits_i16 {
    #[inline]
    pub unsafe fn Overflow() -> i16 { i16::MAX }
}

impl SaturationDefaultLimits_i8 {
    #[inline]
    pub unsafe fn Overflow() -> i8 { i8::MAX }
}

impl SaturationDefaultLimits_u16 {
    #[inline]
    pub unsafe fn Overflow() -> u16 { u16::MAX }
}

impl SaturationDefaultLimits_i16 {
    #[inline]
    pub unsafe fn Underflow() -> i16 { i16::MIN }
}

impl SaturationDefaultLimits_i8 {
    #[inline]
    pub unsafe fn Underflow() -> i8 { i8::MIN }
}

impl SaturationDefaultLimits_u16 {
    #[inline]
    pub unsafe fn Underflow() -> u16 { u16::MIN }
}

#[inline]
pub unsafe fn saturated_cast_impl_i16_SaturationDefaultLimits_i32(value: i32, constraint: RangeCheck) -> i16 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() { value as i16 } else { SaturationDefaultLimits_i16::Underflow() }
    } else {
        SaturationDefaultLimits_i16::Overflow()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_i16_f37a(value: isize, constraint: RangeCheck) -> i16 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() { value as i16 } else { SaturationDefaultLimits_i16::Underflow() }
    } else {
        SaturationDefaultLimits_i16::Overflow()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_i8_SaturationDefaultLimits_i16(value: i16, constraint: RangeCheck) -> i8 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() { value as i8 } else { SaturationDefaultLimits_i8::Underflow() }
    } else {
        SaturationDefaultLimits_i8::Overflow()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_u8_SaturationDefaultLimits_i16(value: i16, constraint: RangeCheck) -> u8 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() { value as u8 } else { SaturationDefaultLimits_u8::Underflow() }
    } else {
        SaturationDefaultLimits_u8::Overflow()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_u32_SaturationDefaultLimits_f64(value: f64, constraint: RangeCheck) -> u32 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() { rt::f64_to_u32(value) } else { SaturationDefaultLimits_u32::Underflow() }
    } else if !constraint.IsUnderflowFlagSet() {
        SaturationDefaultLimits_u32::Overflow()
    } else {
        SaturationDefaultLimits_u32::NaN()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_u16_SaturationDefaultLimits_i32(value: i32, constraint: RangeCheck) -> u16 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() { value as u16 } else { SaturationDefaultLimits_u16::Underflow() }
    } else {
        SaturationDefaultLimits_u16::Overflow()
    }
}

// We can reduce the number of conditions and get slightly better performance
// for normal signed and unsigned integer ranges. And in the specific case of
// Arm, we can use the optimized saturation instructions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturateFastOp_u32_f64 {
    pub _empty: u8,
}

impl SaturateFastOp_u32_f64 {
    pub const is_supported: bool = false;

    #[inline]
    pub unsafe fn Do(p1: f64) -> u32 {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_u32()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturateFastOp_i16_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturateFastOp_i16_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturateFastOp_i8_i16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturateFastOp_u8_i16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturateFastOp_u16_i32 {
    pub _empty: u8,
}

impl SaturateFastOp_i16_i32 {
    pub const is_supported: bool = true;
}

impl SaturateFastOp_i16_isize {
    pub const is_supported: bool = true;
}

impl SaturateFastOp_i8_i16 {
    pub const is_supported: bool = true;
}

impl SaturateFastOp_u8_i16 {
    pub const is_supported: bool = true;
}

impl SaturateFastOp_u16_i32 {
    pub const is_supported: bool = true;
}

impl SaturateFastOp_i16_i32 {
    #[inline]
    pub unsafe fn Do(value: i32) -> i16 {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated = CommonMaxOrMin_i16_i32(
            kIsMaxInRangeForNumericType_i16_i32 || (!kIsMinInRangeForNumericType_i16_i32 && IsValueNegative_i32(value)),
        );
        if IsValueInRangeForNumericType_i16_i32(value) {
            return value as i16;
        }
        saturated
    }
}

impl SaturateFastOp_i16_isize {
    #[inline]
    pub unsafe fn Do(value: isize) -> i16 {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated = CommonMaxOrMin_i16_isize(
            kIsMaxInRangeForNumericType_i16_isize
                || (!kIsMinInRangeForNumericType_i16_isize && IsValueNegative_isize(value)),
        );
        if IsValueInRangeForNumericType_i16_isize(value) {
            return value as i16;
        }
        saturated
    }
}

impl SaturateFastOp_i8_i16 {
    #[inline]
    pub unsafe fn Do(value: i16) -> i8 {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated = CommonMaxOrMin_i8_i16(
            kIsMaxInRangeForNumericType_i8_i16 || (!kIsMinInRangeForNumericType_i8_i16 && IsValueNegative_i16(value)),
        );
        if IsValueInRangeForNumericType_i8_i16(value) {
            return value as i8;
        }
        saturated
    }
}

impl SaturateFastOp_u8_i16 {
    #[inline]
    pub unsafe fn Do(value: i16) -> u8 {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated = CommonMaxOrMin_u8_i16(
            kIsMaxInRangeForNumericType_u8_i16 || (!kIsMinInRangeForNumericType_u8_i16 && IsValueNegative_i16(value)),
        );
        if IsValueInRangeForNumericType_u8_i16(value) {
            return value as u8;
        }
        saturated
    }
}

impl SaturateFastOp_u16_i32 {
    #[inline]
    pub unsafe fn Do(value: i32) -> u16 {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated = CommonMaxOrMin_u16_i32(
            kIsMaxInRangeForNumericType_u16_i32 || (!kIsMinInRangeForNumericType_u16_i32 && IsValueNegative_i32(value)),
        );
        if IsValueInRangeForNumericType_u16_i32(value) {
            return value as u16;
        }
        saturated
    }
}

// saturated_cast<> is analogous to static_cast<> for numeric types, except
// that the specified numeric conversion will saturate by default rather than
// overflow or underflow, and NaN assignment to an integral will return 0.
// All boundary condition behaviors can be overridden with a custom handler.
#[inline]
pub unsafe fn saturated_cast_i16_SaturationDefaultLimits_i32(value: i32) -> i16 {
    let underlying_value = value;
    if SaturateFastOp_i16_i32::is_supported {
        SaturateFastOp_i16_i32::Do(underlying_value)
    } else {
        saturated_cast_impl_i16_SaturationDefaultLimits_i32(
            underlying_value,
            DstRangeRelationToSrcRange_i16_SaturationDefaultLimits_i32(underlying_value),
        )
    }
}

#[inline]
pub unsafe fn saturated_cast_i16_5783(value: isize) -> i16 {
    let underlying_value = value;
    if SaturateFastOp_i16_isize::is_supported {
        SaturateFastOp_i16_isize::Do(underlying_value)
    } else {
        saturated_cast_impl_i16_f37a(underlying_value, DstRangeRelationToSrcRange_i16_4626(underlying_value))
    }
}

#[inline]
pub unsafe fn saturated_cast_i8_SaturationDefaultLimits_i16(value: i16) -> i8 {
    let underlying_value = value;
    if SaturateFastOp_i8_i16::is_supported {
        SaturateFastOp_i8_i16::Do(underlying_value)
    } else {
        saturated_cast_impl_i8_SaturationDefaultLimits_i16(
            underlying_value,
            DstRangeRelationToSrcRange_i8_SaturationDefaultLimits_i16(underlying_value),
        )
    }
}

#[inline]
pub unsafe fn saturated_cast_u8_SaturationDefaultLimits_i16(value: i16) -> u8 {
    let underlying_value = value;
    if SaturateFastOp_u8_i16::is_supported {
        SaturateFastOp_u8_i16::Do(underlying_value)
    } else {
        saturated_cast_impl_u8_SaturationDefaultLimits_i16(
            underlying_value,
            DstRangeRelationToSrcRange_u8_SaturationDefaultLimits_i16(underlying_value),
        )
    }
}

#[inline]
pub unsafe fn saturated_cast_u32_SaturationDefaultLimits_f64(value: f64) -> u32 {
    let underlying_value = value;
    if SaturateFastOp_u32_f64::is_supported {
        SaturateFastOp_u32_f64::Do(underlying_value)
    } else {
        saturated_cast_impl_u32_SaturationDefaultLimits_f64(
            underlying_value,
            DstRangeRelationToSrcRange_u32_SaturationDefaultLimits_f64(underlying_value),
        )
    }
}

#[inline]
pub unsafe fn saturated_cast_u16_SaturationDefaultLimits_i32(value: i32) -> u16 {
    let underlying_value = value;
    if SaturateFastOp_u16_i32::is_supported {
        SaturateFastOp_u16_i32::Do(underlying_value)
    } else {
        saturated_cast_impl_u16_SaturationDefaultLimits_i32(
            underlying_value,
            DstRangeRelationToSrcRange_u16_SaturationDefaultLimits_i32(underlying_value),
        )
    }
}
