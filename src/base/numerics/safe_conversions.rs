// Copyright 2014 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/numerics/safe_conversions.h

use crate::src::base::numerics::safe_conversions_impl::{
    CheckOnFailure, DstRangeRelationToSrcRange_f32_numeric_limits_f64,
    DstRangeRelationToSrcRange_f64_numeric_limits_f64, DstRangeRelationToSrcRange_i16_numeric_limits_f64,
    DstRangeRelationToSrcRange_i32_numeric_limits_i32, DstRangeRelationToSrcRange_i32_numeric_limits_isize,
    DstRangeRelationToSrcRange_i8_numeric_limits_f64, DstRangeRelationToSrcRange_isize_numeric_limits_f32,
    DstRangeRelationToSrcRange_isize_numeric_limits_usize, DstRangeRelationToSrcRange_u16_numeric_limits_f64,
    DstRangeRelationToSrcRange_u32_numeric_limits_i32, DstRangeRelationToSrcRange_u32_numeric_limits_usize,
    DstRangeRelationToSrcRange_u8_numeric_limits_f64, DstRangeRelationToSrcRange_u8_numeric_limits_isize,
    DstRangeRelationToSrcRange_u8_numeric_limits_usize, DstRangeRelationToSrcRange_usize_numeric_limits_f32,
    DstRangeRelationToSrcRange_usize_numeric_limits_i32, IsValueNegative_i32, RangeCheck, as_unsigned_i32_u32,
    as_unsigned_isize_usize, internal_CommonMaxOrMin_bool_691_27dd5, internal_DstRangeRelationToSrcRange_f64_329_5ce6f,
    internal_DstRangeRelationToSrcRange_f64_329_6a133, internal_DstRangeRelationToSrcRange_f64_329_a54e1,
    internal_DstRangeRelationToSrcRange_f64_329_e96b9, internal_DstRangeRelationToSrcRange_i32_329_69f27,
    internal_DstRangeRelationToSrcRange_i32_329_8f089, internal_DstRangeRelationToSrcRange_u32_329_5ac71,
    internal_DstRangeRelationToSrcRange_u32_329_658eb, internal_DstRangeRelationToSrcRange_usize_329_14695,
    internal_DstRangeRelationToSrcRange_usize_329_bf669, internal_kIsMaxInRangeForNumericType_ce41c,
    kCommonMax_i32_u16, kCommonMax_i32_u32, kCommonMax_i32_u8, kCommonMax_i32_usize, kCommonMax_isize_u8,
    kCommonMax_u8_i32, kCommonMin_u8_i32, kIsMinInRangeForNumericType,
};

/// The following special case a few specific integer conversions where we can
/// eke out better performance than range checking.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IsValueInRangeFastOp_6658b<Dst, Src> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Dst, Src)>,
}

pub const internal_is_supported_2bdda: bool = false;

impl<Dst: Copy, Src: Copy> internal_IsValueInRangeFastOp_6658b<Dst, Src> {
    #[inline]
    pub unsafe fn Do(p1: Src) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure::<bool>()
    }
}

/// Signed to signed range comparison.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IsValueInRangeFastOp_a74c5<Dst, Src> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Dst, Src)>,
}

pub const internal_is_supported_2abb5: bool = true;

impl internal_IsValueInRangeFastOp_a74c5<i32, isize> {
    #[inline]
    pub unsafe fn internal_Do_isize_dc23c(value: isize) -> bool {
        // Just downcast to the smaller type, sign extend it back to the original
        // type, and then see if it matches the original value.
        value == value as i32 as isize
    }
}

/// Signed to unsigned range comparison.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IsValueInRangeFastOp_376b3<Dst, Src> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Dst, Src)>,
}

pub const internal_is_supported_ed883: bool = true;

impl<Dst: Copy> internal_IsValueInRangeFastOp_376b3<Dst, i32> {
    #[inline]
    pub unsafe fn Do_i32<const N: i32>(value: i32) -> bool {
        // We cast a signed as unsigned to overflow negative values to the top,
        // then compare against whichever maximum is smaller, as our upper bound.
        as_unsigned_i32_u32(value) <= as_unsigned_i32_u32(N)
    }
}

impl internal_IsValueInRangeFastOp_376b3<u8, isize> {
    #[inline]
    pub unsafe fn Do_isize(value: isize) -> bool {
        // We cast a signed as unsigned to overflow negative values to the top,
        // then compare against whichever maximum is smaller, as our upper bound.
        as_unsigned_isize_usize(value) <= as_unsigned_isize_usize(kCommonMax_isize_u8)
    }
}

/// Convenience function that returns true if the supplied value is in range
/// for the destination type.
#[inline]
pub unsafe fn IsValueInRangeForNumericType_f64_f64(value: f64) -> bool {
    let underlying_value = value;
    if internal_is_supported_2bdda {
        internal_IsValueInRangeFastOp_6658b::<f64, f64>::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_f64_numeric_limits_f64(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_f32_f64(value: f64) -> bool {
    let underlying_value = value;
    if internal_is_supported_2bdda {
        internal_IsValueInRangeFastOp_6658b::<f32, f64>::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_f32_numeric_limits_f64(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_i32_f64(value: f64) -> bool {
    let underlying_value = value;
    if internal_is_supported_2bdda {
        internal_IsValueInRangeFastOp_6658b::<i32, f64>::Do(underlying_value)
    } else {
        internal_DstRangeRelationToSrcRange_f64_329_6a133(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_i32_i32(value: i32) -> bool {
    let underlying_value = value;
    if internal_is_supported_2bdda {
        internal_IsValueInRangeFastOp_6658b::<i32, i32>::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_i32_numeric_limits_i32(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_i32_isize(value: isize) -> bool {
    let underlying_value = value;
    if internal_is_supported_2abb5 {
        internal_IsValueInRangeFastOp_a74c5::<i32, isize>::internal_Do_isize_dc23c(underlying_value)
    } else {
        DstRangeRelationToSrcRange_i32_numeric_limits_isize(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_i32_u32(value: u32) -> bool {
    let underlying_value = value;
    if internal_is_supported_2bdda {
        internal_IsValueInRangeFastOp_6658b::<i32, u32>::Do(underlying_value)
    } else {
        internal_DstRangeRelationToSrcRange_u32_329_5ac71(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_i32_usize(value: usize) -> bool {
    let underlying_value = value;
    if internal_is_supported_2bdda {
        internal_IsValueInRangeFastOp_6658b::<i32, usize>::Do(underlying_value)
    } else {
        internal_DstRangeRelationToSrcRange_usize_329_bf669(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_isize_f64(value: f64) -> bool {
    let underlying_value = value;
    if internal_is_supported_2bdda {
        internal_IsValueInRangeFastOp_6658b::<isize, f64>::Do(underlying_value)
    } else {
        internal_DstRangeRelationToSrcRange_f64_329_e96b9(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_isize_f32(value: f32) -> bool {
    let underlying_value = value;
    if internal_is_supported_2bdda {
        internal_IsValueInRangeFastOp_6658b::<isize, f32>::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_isize_numeric_limits_f32(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_isize_usize(value: usize) -> bool {
    let underlying_value = value;
    if internal_is_supported_2bdda {
        internal_IsValueInRangeFastOp_6658b::<isize, usize>::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_isize_numeric_limits_usize(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_i16_f64(value: f64) -> bool {
    let underlying_value = value;
    if internal_is_supported_2bdda {
        internal_IsValueInRangeFastOp_6658b::<i16, f64>::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_i16_numeric_limits_f64(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_i8_f64(value: f64) -> bool {
    let underlying_value = value;
    if internal_is_supported_2bdda {
        internal_IsValueInRangeFastOp_6658b::<i8, f64>::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_i8_numeric_limits_f64(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_u8_f64(value: f64) -> bool {
    let underlying_value = value;
    if internal_is_supported_2bdda {
        internal_IsValueInRangeFastOp_6658b::<u8, f64>::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_u8_numeric_limits_f64(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_u8_i32(value: i32) -> bool {
    let underlying_value = value;
    if internal_is_supported_ed883 {
        internal_IsValueInRangeFastOp_376b3::<u8, i32>::Do_i32::<{ kCommonMax_i32_u8 }>(underlying_value)
    } else {
        internal_DstRangeRelationToSrcRange_i32_329_8f089(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_u8_isize(value: isize) -> bool {
    let underlying_value = value;
    if internal_is_supported_ed883 {
        internal_IsValueInRangeFastOp_376b3::<u8, isize>::Do_isize(underlying_value)
    } else {
        DstRangeRelationToSrcRange_u8_numeric_limits_isize(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_u8_usize(value: usize) -> bool {
    let underlying_value = value;
    if internal_is_supported_2bdda {
        internal_IsValueInRangeFastOp_6658b::<u8, usize>::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_u8_numeric_limits_usize(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_u32_f64(value: f64) -> bool {
    let underlying_value = value;
    if internal_is_supported_2bdda {
        internal_IsValueInRangeFastOp_6658b::<u32, f64>::Do(underlying_value)
    } else {
        internal_DstRangeRelationToSrcRange_f64_329_5ce6f(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_u32_i32(value: i32) -> bool {
    let underlying_value = value;
    if internal_is_supported_ed883 {
        internal_IsValueInRangeFastOp_376b3::<u32, i32>::Do_i32::<{ kCommonMax_i32_u32 }>(underlying_value)
    } else {
        DstRangeRelationToSrcRange_u32_numeric_limits_i32(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_u32_u32(value: u32) -> bool {
    let underlying_value = value;
    if internal_is_supported_2bdda {
        internal_IsValueInRangeFastOp_6658b::<u32, u32>::Do(underlying_value)
    } else {
        internal_DstRangeRelationToSrcRange_u32_329_658eb(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_u32_usize(value: usize) -> bool {
    let underlying_value = value;
    if internal_is_supported_2bdda {
        internal_IsValueInRangeFastOp_6658b::<u32, usize>::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_u32_numeric_limits_usize(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_usize_f64(value: f64) -> bool {
    let underlying_value = value;
    if internal_is_supported_2bdda {
        internal_IsValueInRangeFastOp_6658b::<usize, f64>::Do(underlying_value)
    } else {
        internal_DstRangeRelationToSrcRange_f64_329_a54e1(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_usize_f32(value: f32) -> bool {
    let underlying_value = value;
    if internal_is_supported_2bdda {
        internal_IsValueInRangeFastOp_6658b::<usize, f32>::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_usize_numeric_limits_f32(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_usize_i32(value: i32) -> bool {
    let underlying_value = value;
    if internal_is_supported_ed883 {
        internal_IsValueInRangeFastOp_376b3::<usize, i32>::Do_i32::<{ kCommonMax_i32_usize }>(underlying_value)
    } else {
        DstRangeRelationToSrcRange_usize_numeric_limits_i32(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_usize_usize(value: usize) -> bool {
    let underlying_value = value;
    if internal_is_supported_2bdda {
        internal_IsValueInRangeFastOp_6658b::<usize, usize>::Do(underlying_value)
    } else {
        internal_DstRangeRelationToSrcRange_usize_329_14695(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_u16_f64(value: f64) -> bool {
    let underlying_value = value;
    if internal_is_supported_2bdda {
        internal_IsValueInRangeFastOp_6658b::<u16, f64>::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_u16_numeric_limits_f64(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType(value: i32) -> bool {
    let underlying_value = value;
    if internal_is_supported_ed883 {
        internal_IsValueInRangeFastOp_376b3::<u16, i32>::Do_i32::<{ kCommonMax_i32_u16 }>(underlying_value)
    } else {
        internal_DstRangeRelationToSrcRange_i32_329_69f27(underlying_value).IsValid()
    }
}

/// checked_cast<> is analogous to static_cast<> for numeric types,
/// except that it CHECKs that the specified numeric conversion will not
/// overflow or underflow. NaN source will always trigger a CHECK.
#[inline]
pub unsafe fn checked_cast_i32_CheckOnFailure_i32(value: i32) -> i32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_i32_i32(value) {
        return value;
    }
    CheckOnFailure::HandleFailure::<i32>()
}

#[inline]
pub unsafe fn checked_cast_i32_CheckOnFailure_isize(value: isize) -> i32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_i32_isize(value) {
        return value as i32;
    }
    CheckOnFailure::HandleFailure::<i32>()
}

#[inline]
pub unsafe fn checked_cast_i32_CheckOnFailure_u32(value: u32) -> i32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_i32_u32(value) {
        return value as i32;
    }
    CheckOnFailure::HandleFailure::<i32>()
}

#[inline]
pub unsafe fn checked_cast_i32_CheckOnFailure_usize(value: usize) -> i32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_i32_usize(value) {
        return value as i32;
    }
    CheckOnFailure::HandleFailure::<i32>()
}

#[inline]
pub unsafe fn checked_cast_isize_CheckOnFailure_usize(value: usize) -> isize {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_isize_usize(value) {
        return value as isize;
    }
    CheckOnFailure::HandleFailure::<isize>()
}

#[inline]
pub unsafe fn checked_cast_u8_CheckOnFailure_i32(value: i32) -> u8 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_u8_i32(value) {
        return value as u8;
    }
    CheckOnFailure::HandleFailure::<u8>()
}

#[inline]
pub unsafe fn checked_cast_u8_CheckOnFailure_isize(value: isize) -> u8 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_u8_isize(value) {
        return value as u8;
    }
    CheckOnFailure::HandleFailure::<u8>()
}

#[inline]
pub unsafe fn checked_cast_u8_CheckOnFailure_usize(value: usize) -> u8 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_u8_usize(value) {
        return value as u8;
    }
    CheckOnFailure::HandleFailure::<u8>()
}

#[inline]
pub unsafe fn checked_cast_u32_CheckOnFailure_i32(value: i32) -> u32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_u32_i32(value) {
        return value as u32;
    }
    CheckOnFailure::HandleFailure::<u32>()
}

#[inline]
pub unsafe fn checked_cast_u32_CheckOnFailure_usize(value: usize) -> u32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_u32_usize(value) {
        return value as u32;
    }
    CheckOnFailure::HandleFailure::<u32>()
}

#[inline]
pub unsafe fn checked_cast_usize_CheckOnFailure_i32(value: i32) -> usize {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_usize_i32(value) {
        return value as usize;
    }
    CheckOnFailure::HandleFailure::<usize>()
}

#[inline]
pub unsafe fn checked_cast(value: i32) -> u16 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType(value) {
        return value as u16;
    }
    CheckOnFailure::HandleFailure::<u16>()
}

/// Default boundaries for integral/float: max/infinity, lowest/-infinity, 0/NaN.
/// You may provide your own limits (e.g. to saturated_cast) so long as you
/// implement all of the static constexpr member functions in the class below.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturationDefaultLimits<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl SaturationDefaultLimits<i32> {
    #[inline]
    pub unsafe fn internal_NaN_db58c() -> i32 { 0 }

    #[inline]
    pub unsafe fn internal_Overflow_3939a() -> i32 { i32::MAX }

    #[inline]
    pub unsafe fn internal_Underflow_b28fb() -> i32 { i32::MIN }
}

impl SaturationDefaultLimits<isize> {
    #[inline]
    pub unsafe fn internal_NaN_bd504() -> isize { 0 }

    #[inline]
    pub unsafe fn internal_Overflow_4722f() -> isize { isize::MAX }

    #[inline]
    pub unsafe fn internal_Underflow_a3296() -> isize { isize::MIN }
}

impl SaturationDefaultLimits<usize> {
    #[inline]
    pub unsafe fn internal_NaN_a726c() -> usize { 0 }

    #[inline]
    pub unsafe fn internal_Overflow_3e481() -> usize { usize::MAX }

    #[inline]
    pub unsafe fn internal_Underflow_5e000() -> usize { usize::MIN }
}

impl SaturationDefaultLimits<u8> {
    #[inline]
    pub unsafe fn internal_Overflow_b7f3b() -> u8 { u8::MAX }

    #[inline]
    pub unsafe fn internal_Underflow_d8f7a() -> u8 { u8::MIN }
}

impl SaturationDefaultLimits<u32> {
    #[inline]
    pub unsafe fn internal_Overflow_bb64e() -> u32 { u32::MAX }

    #[inline]
    pub unsafe fn internal_Underflow_a7ad3() -> u32 { u32::MIN }
}

#[inline]
pub unsafe fn saturated_cast_impl_i32_SaturationDefaultLimits_f64(value: f64, constraint: RangeCheck) -> i32 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() {
            rt::f64_to_i32(value)
        } else {
            SaturationDefaultLimits::<i32>::internal_Underflow_b28fb()
        }
    } else if !constraint.IsUnderflowFlagSet() {
        SaturationDefaultLimits::<i32>::internal_Overflow_3939a()
    } else {
        SaturationDefaultLimits::<i32>::internal_NaN_db58c()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_i32_SaturationDefaultLimits_u32(value: u32, constraint: RangeCheck) -> i32 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() {
            value as i32
        } else {
            SaturationDefaultLimits::<i32>::internal_Underflow_b28fb()
        }
    } else {
        SaturationDefaultLimits::<i32>::internal_Overflow_3939a()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_i32_7dab(value: usize, constraint: RangeCheck) -> i32 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() {
            value as i32
        } else {
            SaturationDefaultLimits::<i32>::internal_Underflow_b28fb()
        }
    } else {
        SaturationDefaultLimits::<i32>::internal_Overflow_3939a()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_isize_561b(value: f64, constraint: RangeCheck) -> isize {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() {
            rt::f64_to_isize(value)
        } else {
            SaturationDefaultLimits::<isize>::internal_Underflow_a3296()
        }
    } else if !constraint.IsUnderflowFlagSet() {
        SaturationDefaultLimits::<isize>::internal_Overflow_4722f()
    } else {
        SaturationDefaultLimits::<isize>::internal_NaN_bd504()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_u8_SaturationDefaultLimits_i32(value: i32, constraint: RangeCheck) -> u8 {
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
pub unsafe fn saturated_cast_impl_u32_SaturationDefaultLimits_u32(value: u32, constraint: RangeCheck) -> u32 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() {
            value
        } else {
            SaturationDefaultLimits::<u32>::internal_Underflow_a7ad3()
        }
    } else {
        SaturationDefaultLimits::<u32>::internal_Overflow_bb64e()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_usize_bab2(value: f64, constraint: RangeCheck) -> usize {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() {
            rt::f64_to_usize(value)
        } else {
            SaturationDefaultLimits::<usize>::internal_Underflow_5e000()
        }
    } else if !constraint.IsUnderflowFlagSet() {
        SaturationDefaultLimits::<usize>::internal_Overflow_3e481()
    } else {
        SaturationDefaultLimits::<usize>::internal_NaN_a726c()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_usize_4776(value: usize, constraint: RangeCheck) -> usize {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() {
            value
        } else {
            SaturationDefaultLimits::<usize>::internal_Underflow_5e000()
        }
    } else {
        SaturationDefaultLimits::<usize>::internal_Overflow_3e481()
    }
}

/// We can reduce the number of conditions and get slightly better performance
/// for normal signed and unsigned integer ranges. And in the specific case of
/// Arm, we can use the optimized saturation instructions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SaturateFastOp_10ebf<Dst> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Dst>,
}

pub const internal_is_supported_64d47: bool = false;

impl<Dst: Copy> internal_SaturateFastOp_10ebf<Dst> {
    #[inline]
    pub unsafe fn Do(p1: f64) -> Dst {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure::<Dst>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SaturateFastOp_baa83<Dst, Src> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Dst, Src)>,
}

pub const internal_is_supported_5ed1e: bool = true;

impl internal_SaturateFastOp_baa83<i32, u32> {
    #[inline]
    pub unsafe fn internal_Do_u32_65a10(value: u32) -> i32 {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated: i32 = i32::MAX;
        if IsValueInRangeForNumericType_i32_u32(value) {
            return value as i32;
        }
        saturated
    }
}

impl internal_SaturateFastOp_baa83<i32, usize> {
    #[inline]
    pub unsafe fn internal_Do_usize_2951f(value: usize) -> i32 {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated: i32 = i32::MAX;
        if IsValueInRangeForNumericType_i32_usize(value) {
            return value as i32;
        }
        saturated
    }
}

impl internal_SaturateFastOp_baa83<u8, i32> {
    #[inline]
    pub unsafe fn internal_Do_i32_ea801(value: i32) -> u8 {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated = internal_CommonMaxOrMin_bool_691_27dd5::<{ kCommonMin_u8_i32 }, { kCommonMax_u8_i32 }>(
            internal_kIsMaxInRangeForNumericType_ce41c || (!kIsMinInRangeForNumericType && IsValueNegative_i32(value)),
        );
        if IsValueInRangeForNumericType_u8_i32(value) {
            return value as u8;
        }
        saturated
    }
}

impl internal_SaturateFastOp_baa83<u32, u32> {
    #[inline]
    pub unsafe fn internal_Do_u32_8b8f8(value: u32) -> u32 {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated: u32 = 0;
        if IsValueInRangeForNumericType_u32_u32(value) {
            return value;
        }
        saturated
    }
}

impl internal_SaturateFastOp_baa83<usize, usize> {
    #[inline]
    pub unsafe fn internal_Do_usize_0489e(value: usize) -> usize {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated: usize = 0;
        if IsValueInRangeForNumericType_usize_usize(value) {
            return value;
        }
        saturated
    }
}

/// saturated_cast<> is analogous to static_cast<> for numeric types, except
/// that the specified numeric conversion will saturate by default rather than
/// overflow or underflow, and NaN assignment to an integral will return 0.
/// All boundary condition behaviors can be overridden with a custom handler.
#[inline]
pub unsafe fn saturated_cast_i32_SaturationDefaultLimits_f64(value: f64) -> i32 {
    let underlying_value = value;
    if internal_is_supported_64d47 {
        internal_SaturateFastOp_10ebf::<i32>::Do(underlying_value)
    } else {
        saturated_cast_impl_i32_SaturationDefaultLimits_f64(
            underlying_value,
            internal_DstRangeRelationToSrcRange_f64_329_6a133(underlying_value),
        )
    }
}

#[inline]
pub unsafe fn saturated_cast_i32_SaturationDefaultLimits_u32(value: u32) -> i32 {
    let underlying_value = value;
    if internal_is_supported_5ed1e {
        internal_SaturateFastOp_baa83::<i32, u32>::internal_Do_u32_65a10(underlying_value)
    } else {
        saturated_cast_impl_i32_SaturationDefaultLimits_u32(
            underlying_value,
            internal_DstRangeRelationToSrcRange_u32_329_5ac71(underlying_value),
        )
    }
}

#[inline]
pub unsafe fn saturated_cast_i32_1c89(value: usize) -> i32 {
    let underlying_value = value;
    if internal_is_supported_5ed1e {
        internal_SaturateFastOp_baa83::<i32, usize>::internal_Do_usize_2951f(underlying_value)
    } else {
        saturated_cast_impl_i32_7dab(
            underlying_value,
            internal_DstRangeRelationToSrcRange_usize_329_bf669(underlying_value),
        )
    }
}

#[inline]
pub unsafe fn saturated_cast_isize_0f68(value: f64) -> isize {
    let underlying_value = value;
    if internal_is_supported_64d47 {
        internal_SaturateFastOp_10ebf::<isize>::Do(underlying_value)
    } else {
        saturated_cast_impl_isize_561b(
            underlying_value,
            internal_DstRangeRelationToSrcRange_f64_329_e96b9(underlying_value),
        )
    }
}

#[inline]
pub unsafe fn saturated_cast_u8_SaturationDefaultLimits_i32(value: i32) -> u8 {
    let underlying_value = value;
    if internal_is_supported_5ed1e {
        internal_SaturateFastOp_baa83::<u8, i32>::internal_Do_i32_ea801(underlying_value)
    } else {
        saturated_cast_impl_u8_SaturationDefaultLimits_i32(
            underlying_value,
            internal_DstRangeRelationToSrcRange_i32_329_8f089(underlying_value),
        )
    }
}

#[inline]
pub unsafe fn saturated_cast_u32_SaturationDefaultLimits_u32(value: u32) -> u32 {
    let underlying_value = value;
    if internal_is_supported_5ed1e {
        internal_SaturateFastOp_baa83::<u32, u32>::internal_Do_u32_8b8f8(underlying_value)
    } else {
        saturated_cast_impl_u32_SaturationDefaultLimits_u32(
            underlying_value,
            internal_DstRangeRelationToSrcRange_u32_329_658eb(underlying_value),
        )
    }
}

#[inline]
pub unsafe fn saturated_cast_usize_9ae6(value: f64) -> usize {
    let underlying_value = value;
    if internal_is_supported_64d47 {
        internal_SaturateFastOp_10ebf::<usize>::Do(underlying_value)
    } else {
        saturated_cast_impl_usize_bab2(
            underlying_value,
            internal_DstRangeRelationToSrcRange_f64_329_a54e1(underlying_value),
        )
    }
}

#[inline]
pub unsafe fn saturated_cast_usize_eab3(value: usize) -> usize {
    let underlying_value = value;
    if internal_is_supported_5ed1e {
        internal_SaturateFastOp_baa83::<usize, usize>::internal_Do_usize_0489e(underlying_value)
    } else {
        saturated_cast_impl_usize_4776(
            underlying_value,
            internal_DstRangeRelationToSrcRange_usize_329_14695(underlying_value),
        )
    }
}

/// strict_cast<> is analogous to static_cast<> for numeric types, except that
/// it will cause a compile failure if the destination type is not large enough
/// to contain any value in the source type. It performs no runtime checking.
#[inline]
pub unsafe fn strict_cast_f64_f64_f64(value: f64) -> f64 { value }

#[inline]
pub unsafe fn strict_cast_f64_f32_f32(value: f32) -> f64 { value as f64 }

#[inline]
pub unsafe fn strict_cast_f64_u32_u32(value: u32) -> f64 { value as f64 }

#[inline]
pub unsafe fn strict_cast_i32_i16_i16(value: i16) -> i32 { value as i32 }

#[inline]
pub unsafe fn strict_cast_i32_i8_i8(value: i8) -> i32 { value as i32 }

#[inline]
pub unsafe fn strict_cast_i32_u8_u8(value: u8) -> i32 { value as i32 }

#[inline]
pub unsafe fn strict_cast_i32_u16_u16(value: u16) -> i32 { value as i32 }

/// StrictNumeric implements compile time range checking between numeric types by
/// wrapping assignment operations in a strict_cast. This class is intended to be
/// used for function arguments and return types, to ensure the destination type
/// can always contain the source type. This is essentially the same as enforcing
/// -Wconversion in gcc and C4302 warnings on MSVC, but it can be applied
/// incrementally at API boundaries, making it easier to convert code so that it
/// compiles cleanly with truncation warnings enabled.
/// This template should introduce no runtime overhead, but it also provides no
/// runtime checking of any of the associated mathematical operations. Use
/// CheckedNumeric for runtime range checks of the actual value being assigned.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictNumeric<T> {
    pub value_: T,
}

impl<T: Copy> StrictNumeric<T> {
    /// This is not an explicit constructor because we implicitly upgrade regular
    /// numerics to StrictNumerics to make them easier to use.
    #[inline]
    pub unsafe fn new(value: T) -> Self { Self { value_: value } }
}

impl StrictNumeric<i32> {
    /// If you got here from a compiler error, it's because you tried to assign
    /// from a source type to a destination type that has insufficient range.
    /// The solution may be to change the destination type you're assigning to,
    /// and use one large enough to represent the source.
    /// If you're assigning from a CheckedNumeric<> class, you may be able to use
    /// the AssignIfValid() member function, specify a narrower destination type to
    /// the member value functions (e.g. val.template ValueOrDie<Dst>()), use one
    /// of the value helper functions (e.g. ValueOrDieForType<Dst>(val)).
    /// If you've encountered an _ambiguous overload_ you can use a static_cast<>
    /// to explicitly cast the result to the destination type.
    /// If none of that works, you may be better served with the checked_cast<> or
    /// saturated_cast<> template functions for your particular use case.
    #[inline]
    pub unsafe fn to_i32_i32(self) -> i32 {
        // NOLINT(runtime/explicit)
        self.value_
    }
}

impl StrictNumeric<usize> {
    #[inline]
    pub unsafe fn to_usize_usize(self) -> usize {
        // NOLINT(runtime/explicit)
        self.value_
    }
}
