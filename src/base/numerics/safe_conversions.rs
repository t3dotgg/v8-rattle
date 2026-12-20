// Copyright 2014 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/numerics/safe_conversions.h

use crate::src::base::numerics::safe_conversions_impl::{
    CheckOnFailure, CommonMaxOrMin_u8_i32, DstRangeRelationToSrcRange_f32_numeric_limits_f64,
    DstRangeRelationToSrcRange_f64_numeric_limits_f64, DstRangeRelationToSrcRange_i16_numeric_limits_f64,
    DstRangeRelationToSrcRange_i32_SaturationDefaultLimits_f64,
    DstRangeRelationToSrcRange_i32_SaturationDefaultLimits_u32, DstRangeRelationToSrcRange_i32_aba8,
    DstRangeRelationToSrcRange_i32_numeric_limits_f64, DstRangeRelationToSrcRange_i32_numeric_limits_i32,
    DstRangeRelationToSrcRange_i32_numeric_limits_isize, DstRangeRelationToSrcRange_i32_numeric_limits_u32,
    DstRangeRelationToSrcRange_i32_numeric_limits_usize, DstRangeRelationToSrcRange_i8_numeric_limits_f64,
    DstRangeRelationToSrcRange_isize_4b8a, DstRangeRelationToSrcRange_isize_numeric_limits_f32,
    DstRangeRelationToSrcRange_isize_numeric_limits_f64, DstRangeRelationToSrcRange_isize_numeric_limits_usize,
    DstRangeRelationToSrcRange_u16_numeric_limits_f64, DstRangeRelationToSrcRange_u16_numeric_limits_i32,
    DstRangeRelationToSrcRange_u32_SaturationDefaultLimits_u32, DstRangeRelationToSrcRange_u32_numeric_limits_f64,
    DstRangeRelationToSrcRange_u32_numeric_limits_i32, DstRangeRelationToSrcRange_u32_numeric_limits_u32,
    DstRangeRelationToSrcRange_u32_numeric_limits_usize, DstRangeRelationToSrcRange_u8_SaturationDefaultLimits_i32,
    DstRangeRelationToSrcRange_u8_numeric_limits_f64, DstRangeRelationToSrcRange_u8_numeric_limits_i32,
    DstRangeRelationToSrcRange_u8_numeric_limits_isize, DstRangeRelationToSrcRange_u8_numeric_limits_usize,
    DstRangeRelationToSrcRange_usize_1105, DstRangeRelationToSrcRange_usize_4aea,
    DstRangeRelationToSrcRange_usize_numeric_limits_f32, DstRangeRelationToSrcRange_usize_numeric_limits_f64,
    DstRangeRelationToSrcRange_usize_numeric_limits_i32, DstRangeRelationToSrcRange_usize_numeric_limits_usize,
    IsValueNegative_i32, RangeCheck, as_unsigned_i32_u32, as_unsigned_isize_usize, kCommonMax_i32_u16,
    kCommonMax_i32_u32, kCommonMax_i32_u8, kCommonMax_i32_usize, kCommonMax_isize_u8,
    kIsMaxInRangeForNumericType_u8_i32, kIsMinInRangeForNumericType_u8_i32,
};
use crate::src::builtins::builtins::Builtin;

// The following special case a few specific integer conversions where we can
// eke out better performance than range checking.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_f64_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_f32_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_i32_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_i32_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_i32_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_isize_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_isize_f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_isize_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_i16_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_i8_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_u8_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_u8_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_u32_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_u32_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_u32_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_usize_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_usize_f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_usize_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_u16_f64 {
    pub _empty: u8,
}

impl IsValueInRangeFastOp_f64_f64 {
    pub const is_supported: bool = false;
}

impl IsValueInRangeFastOp_f32_f64 {
    pub const is_supported: bool = false;
}

impl IsValueInRangeFastOp_i32_f64 {
    pub const is_supported: bool = false;
}

impl IsValueInRangeFastOp_i32_i32 {
    pub const is_supported: bool = false;
}

impl IsValueInRangeFastOp_i32_u32 {
    pub const is_supported: bool = false;
}

impl IsValueInRangeFastOp_i32_usize {
    pub const is_supported: bool = false;
}

impl IsValueInRangeFastOp_isize_f64 {
    pub const is_supported: bool = false;
}

impl IsValueInRangeFastOp_isize_f32 {
    pub const is_supported: bool = false;
}

impl IsValueInRangeFastOp_isize_usize {
    pub const is_supported: bool = false;
}

impl IsValueInRangeFastOp_i16_f64 {
    pub const is_supported: bool = false;
}

impl IsValueInRangeFastOp_i8_f64 {
    pub const is_supported: bool = false;
}

impl IsValueInRangeFastOp_u8_f64 {
    pub const is_supported: bool = false;
}

impl IsValueInRangeFastOp_u8_usize {
    pub const is_supported: bool = false;
}

impl IsValueInRangeFastOp_u32_f64 {
    pub const is_supported: bool = false;
}

impl IsValueInRangeFastOp_u32_u32 {
    pub const is_supported: bool = false;
}

impl IsValueInRangeFastOp_u32_usize {
    pub const is_supported: bool = false;
}

impl IsValueInRangeFastOp_usize_f64 {
    pub const is_supported: bool = false;
}

impl IsValueInRangeFastOp_usize_f32 {
    pub const is_supported: bool = false;
}

impl IsValueInRangeFastOp_usize_usize {
    pub const is_supported: bool = false;
}

impl IsValueInRangeFastOp_u16_f64 {
    pub const is_supported: bool = false;
}

impl IsValueInRangeFastOp_f64_f64 {
    #[inline]
    pub unsafe fn Do(p1: f64) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

impl IsValueInRangeFastOp_f32_f64 {
    #[inline]
    pub unsafe fn Do(p1: f64) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

impl IsValueInRangeFastOp_i32_f64 {
    #[inline]
    pub unsafe fn Do(p1: f64) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

impl IsValueInRangeFastOp_i32_i32 {
    #[inline]
    pub unsafe fn Do(p1: i32) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

impl IsValueInRangeFastOp_i32_u32 {
    #[inline]
    pub unsafe fn Do(p1: u32) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

impl IsValueInRangeFastOp_i32_usize {
    #[inline]
    pub unsafe fn Do(p1: usize) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

impl IsValueInRangeFastOp_isize_f64 {
    #[inline]
    pub unsafe fn Do(p1: f64) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

impl IsValueInRangeFastOp_isize_f32 {
    #[inline]
    pub unsafe fn Do(p1: f32) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

impl IsValueInRangeFastOp_isize_usize {
    #[inline]
    pub unsafe fn Do(p1: usize) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

impl IsValueInRangeFastOp_i16_f64 {
    #[inline]
    pub unsafe fn Do(p1: f64) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

impl IsValueInRangeFastOp_i8_f64 {
    #[inline]
    pub unsafe fn Do(p1: f64) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

impl IsValueInRangeFastOp_u8_f64 {
    #[inline]
    pub unsafe fn Do(p1: f64) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

impl IsValueInRangeFastOp_u8_usize {
    #[inline]
    pub unsafe fn Do(p1: usize) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

impl IsValueInRangeFastOp_u32_f64 {
    #[inline]
    pub unsafe fn Do(p1: f64) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

impl IsValueInRangeFastOp_u32_u32 {
    #[inline]
    pub unsafe fn Do(p1: u32) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

impl IsValueInRangeFastOp_u32_usize {
    #[inline]
    pub unsafe fn Do(p1: usize) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

impl IsValueInRangeFastOp_usize_f64 {
    #[inline]
    pub unsafe fn Do(p1: f64) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

impl IsValueInRangeFastOp_usize_f32 {
    #[inline]
    pub unsafe fn Do(p1: f32) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

impl IsValueInRangeFastOp_usize_usize {
    #[inline]
    pub unsafe fn Do(p1: usize) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

impl IsValueInRangeFastOp_u16_f64 {
    #[inline]
    pub unsafe fn Do(p1: f64) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

// Signed to signed range comparison.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_i32_isize {
    pub _empty: u8,
}

impl IsValueInRangeFastOp_i32_isize {
    pub const is_supported: bool = true;

    #[inline]
    pub unsafe fn Do(value: isize) -> bool {
        // Just downcast to the smaller type, sign extend it back to the original
        // type, and then see if it matches the original value.
        value == value as i32 as isize
    }
}

// Signed to unsigned range comparison.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_u8_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_u8_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_u32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_usize_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_u16_i32 {
    pub _empty: u8,
}

impl IsValueInRangeFastOp_u8_i32 {
    pub const is_supported: bool = true;
}

impl IsValueInRangeFastOp_u8_isize {
    pub const is_supported: bool = true;
}

impl IsValueInRangeFastOp_u32_i32 {
    pub const is_supported: bool = true;
}

impl IsValueInRangeFastOp_usize_i32 {
    pub const is_supported: bool = true;
}

impl IsValueInRangeFastOp_u16_i32 {
    pub const is_supported: bool = true;
}

impl IsValueInRangeFastOp_u8_i32 {
    #[inline]
    pub unsafe fn Do(value: i32) -> bool {
        // We cast a signed as unsigned to overflow negative values to the top,
        // then compare against whichever maximum is smaller, as our upper bound.
        as_unsigned_i32_u32(value) <= as_unsigned_i32_u32(kCommonMax_i32_u8)
    }
}

impl IsValueInRangeFastOp_u8_isize {
    #[inline]
    pub unsafe fn Do(value: isize) -> bool {
        // We cast a signed as unsigned to overflow negative values to the top,
        // then compare against whichever maximum is smaller, as our upper bound.
        as_unsigned_isize_usize(value) <= as_unsigned_isize_usize(kCommonMax_isize_u8)
    }
}

impl IsValueInRangeFastOp_u32_i32 {
    #[inline]
    pub unsafe fn Do(value: i32) -> bool {
        // We cast a signed as unsigned to overflow negative values to the top,
        // then compare against whichever maximum is smaller, as our upper bound.
        as_unsigned_i32_u32(value) <= as_unsigned_i32_u32(kCommonMax_i32_u32)
    }
}

impl IsValueInRangeFastOp_usize_i32 {
    #[inline]
    pub unsafe fn Do(value: i32) -> bool {
        // We cast a signed as unsigned to overflow negative values to the top,
        // then compare against whichever maximum is smaller, as our upper bound.
        as_unsigned_i32_u32(value) <= as_unsigned_i32_u32(kCommonMax_i32_usize)
    }
}

impl IsValueInRangeFastOp_u16_i32 {
    #[inline]
    pub unsafe fn Do(value: i32) -> bool {
        // We cast a signed as unsigned to overflow negative values to the top,
        // then compare against whichever maximum is smaller, as our upper bound.
        as_unsigned_i32_u32(value) <= as_unsigned_i32_u32(kCommonMax_i32_u16)
    }
}

// Convenience function that returns true if the supplied value is in range
// for the destination type.
#[inline]
pub unsafe fn IsValueInRangeForNumericType_f64_f64(value: f64) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_f64_f64::is_supported {
        IsValueInRangeFastOp_f64_f64::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_f64_numeric_limits_f64(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_f32_f64(value: f64) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_f32_f64::is_supported {
        IsValueInRangeFastOp_f32_f64::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_f32_numeric_limits_f64(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_i32_f64(value: f64) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_i32_f64::is_supported {
        IsValueInRangeFastOp_i32_f64::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_i32_numeric_limits_f64(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_i32_i32(value: i32) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_i32_i32::is_supported {
        IsValueInRangeFastOp_i32_i32::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_i32_numeric_limits_i32(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_i32_isize(value: isize) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_i32_isize::is_supported {
        IsValueInRangeFastOp_i32_isize::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_i32_numeric_limits_isize(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_i32_u32(value: u32) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_i32_u32::is_supported {
        IsValueInRangeFastOp_i32_u32::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_i32_numeric_limits_u32(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_i32_usize(value: usize) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_i32_usize::is_supported {
        IsValueInRangeFastOp_i32_usize::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_i32_numeric_limits_usize(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_isize_f64(value: f64) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_isize_f64::is_supported {
        IsValueInRangeFastOp_isize_f64::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_isize_numeric_limits_f64(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_isize_f32(value: f32) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_isize_f32::is_supported {
        IsValueInRangeFastOp_isize_f32::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_isize_numeric_limits_f32(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_isize_usize(value: usize) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_isize_usize::is_supported {
        IsValueInRangeFastOp_isize_usize::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_isize_numeric_limits_usize(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_i16_f64(value: f64) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_i16_f64::is_supported {
        IsValueInRangeFastOp_i16_f64::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_i16_numeric_limits_f64(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_i8_f64(value: f64) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_i8_f64::is_supported {
        IsValueInRangeFastOp_i8_f64::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_i8_numeric_limits_f64(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_u8_f64(value: f64) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_u8_f64::is_supported {
        IsValueInRangeFastOp_u8_f64::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_u8_numeric_limits_f64(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_u8_i32(value: i32) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_u8_i32::is_supported {
        IsValueInRangeFastOp_u8_i32::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_u8_numeric_limits_i32(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_u8_isize(value: isize) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_u8_isize::is_supported {
        IsValueInRangeFastOp_u8_isize::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_u8_numeric_limits_isize(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_u8_usize(value: usize) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_u8_usize::is_supported {
        IsValueInRangeFastOp_u8_usize::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_u8_numeric_limits_usize(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_u32_f64(value: f64) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_u32_f64::is_supported {
        IsValueInRangeFastOp_u32_f64::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_u32_numeric_limits_f64(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_u32_i32(value: i32) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_u32_i32::is_supported {
        IsValueInRangeFastOp_u32_i32::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_u32_numeric_limits_i32(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_u32_u32(value: u32) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_u32_u32::is_supported {
        IsValueInRangeFastOp_u32_u32::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_u32_numeric_limits_u32(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_u32_usize(value: usize) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_u32_usize::is_supported {
        IsValueInRangeFastOp_u32_usize::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_u32_numeric_limits_usize(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_usize_f64(value: f64) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_usize_f64::is_supported {
        IsValueInRangeFastOp_usize_f64::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_usize_numeric_limits_f64(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_usize_f32(value: f32) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_usize_f32::is_supported {
        IsValueInRangeFastOp_usize_f32::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_usize_numeric_limits_f32(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_usize_i32(value: i32) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_usize_i32::is_supported {
        IsValueInRangeFastOp_usize_i32::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_usize_numeric_limits_i32(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_usize_usize(value: usize) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_usize_usize::is_supported {
        IsValueInRangeFastOp_usize_usize::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_usize_numeric_limits_usize(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_u16_f64(value: f64) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_u16_f64::is_supported {
        IsValueInRangeFastOp_u16_f64::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_u16_numeric_limits_f64(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_u16_i32(value: i32) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_u16_i32::is_supported {
        IsValueInRangeFastOp_u16_i32::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_u16_numeric_limits_i32(underlying_value).IsValid()
    }
}

#[inline]
pub unsafe fn IsValueInRangeForNumericType_u16_Builtin(value: Builtin) -> bool {
    let underlying_value = value;
    if IsValueInRangeFastOp_u16_i32::is_supported {
        IsValueInRangeFastOp_u16_i32::Do(underlying_value)
    } else {
        DstRangeRelationToSrcRange_u16_numeric_limits_i32(underlying_value).IsValid()
    }
}

// checked_cast<> is analogous to static_cast<> for numeric types,
// except that it CHECKs that the specified numeric conversion will not
// overflow or underflow. NaN source will always trigger a CHECK.
#[inline]
pub unsafe fn checked_cast_i32_CheckOnFailure_i32(value: i32) -> i32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_i32_i32(value) {
        return value;
    }
    CheckOnFailure::HandleFailure_i32()
}

#[inline]
pub unsafe fn checked_cast_i32_CheckOnFailure_isize(value: isize) -> i32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_i32_isize(value) {
        return value as i32;
    }
    CheckOnFailure::HandleFailure_i32()
}

#[inline]
pub unsafe fn checked_cast_i32_CheckOnFailure_u32(value: u32) -> i32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_i32_u32(value) {
        return value as i32;
    }
    CheckOnFailure::HandleFailure_i32()
}

#[inline]
pub unsafe fn checked_cast_i32_CheckOnFailure_usize(value: usize) -> i32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_i32_usize(value) {
        return value as i32;
    }
    CheckOnFailure::HandleFailure_i32()
}

#[inline]
pub unsafe fn checked_cast_isize_CheckOnFailure_usize(value: usize) -> isize {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_isize_usize(value) {
        return value as isize;
    }
    CheckOnFailure::HandleFailure_isize()
}

#[inline]
pub unsafe fn checked_cast_u8_CheckOnFailure_i32(value: i32) -> u8 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_u8_i32(value) {
        return value as u8;
    }
    CheckOnFailure::HandleFailure_u8()
}

#[inline]
pub unsafe fn checked_cast_u8_CheckOnFailure_isize(value: isize) -> u8 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_u8_isize(value) {
        return value as u8;
    }
    CheckOnFailure::HandleFailure_u8()
}

#[inline]
pub unsafe fn checked_cast_u8_CheckOnFailure_usize(value: usize) -> u8 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_u8_usize(value) {
        return value as u8;
    }
    CheckOnFailure::HandleFailure_u8()
}

#[inline]
pub unsafe fn checked_cast_u32_CheckOnFailure_i32(value: i32) -> u32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_u32_i32(value) {
        return value as u32;
    }
    CheckOnFailure::HandleFailure_u32()
}

#[inline]
pub unsafe fn checked_cast_u32_CheckOnFailure_usize(value: usize) -> u32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_u32_usize(value) {
        return value as u32;
    }
    CheckOnFailure::HandleFailure_u32()
}

#[inline]
pub unsafe fn checked_cast_usize_CheckOnFailure_i32(value: i32) -> usize {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_usize_i32(value) {
        return value as usize;
    }
    CheckOnFailure::HandleFailure_usize()
}

#[inline]
pub unsafe fn checked_cast_u16_CheckOnFailure_i32(value: i32) -> u16 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_u16_i32(value) {
        return value as u16;
    }
    CheckOnFailure::HandleFailure_u16()
}

#[inline]
pub unsafe fn checked_cast_u16_CheckOnFailure_Builtin(value: Builtin) -> u16 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if IsValueInRangeForNumericType_u16_Builtin(value) {
        return value as u16;
    }
    CheckOnFailure::HandleFailure_u16()
}

// Default boundaries for integral/float: max/infinity, lowest/-infinity, 0/NaN.
// You may provide your own limits (e.g. to saturated_cast) so long as you
// implement all of the static constexpr member functions in the class below.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturationDefaultLimits_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturationDefaultLimits_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturationDefaultLimits_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturationDefaultLimits_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturationDefaultLimits_usize {
    pub _empty: u8,
}

impl SaturationDefaultLimits_i32 {
    #[inline]
    pub unsafe fn NaN() -> i32 { 0 }
}

impl SaturationDefaultLimits_isize {
    #[inline]
    pub unsafe fn NaN() -> isize { 0 }
}

impl SaturationDefaultLimits_usize {
    #[inline]
    pub unsafe fn NaN() -> usize { 0 }
}

impl SaturationDefaultLimits_i32 {
    #[inline]
    pub unsafe fn Overflow() -> i32 { i32::MAX }
}

impl SaturationDefaultLimits_isize {
    #[inline]
    pub unsafe fn Overflow() -> isize { isize::MAX }
}

impl SaturationDefaultLimits_u8 {
    #[inline]
    pub unsafe fn Overflow() -> u8 { u8::MAX }
}

impl SaturationDefaultLimits_u32 {
    #[inline]
    pub unsafe fn Overflow() -> u32 { u32::MAX }
}

impl SaturationDefaultLimits_usize {
    #[inline]
    pub unsafe fn Overflow() -> usize { usize::MAX }
}

impl SaturationDefaultLimits_i32 {
    #[inline]
    pub unsafe fn Underflow() -> i32 { i32::MIN }
}

impl SaturationDefaultLimits_isize {
    #[inline]
    pub unsafe fn Underflow() -> isize { isize::MIN }
}

impl SaturationDefaultLimits_u8 {
    #[inline]
    pub unsafe fn Underflow() -> u8 { u8::MIN }
}

impl SaturationDefaultLimits_u32 {
    #[inline]
    pub unsafe fn Underflow() -> u32 { u32::MIN }
}

impl SaturationDefaultLimits_usize {
    #[inline]
    pub unsafe fn Underflow() -> usize { usize::MIN }
}

#[inline]
pub unsafe fn saturated_cast_impl_i32_SaturationDefaultLimits_f64(value: f64, constraint: RangeCheck) -> i32 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() { rt::f64_to_i32(value) } else { SaturationDefaultLimits_i32::Underflow() }
    } else if !constraint.IsUnderflowFlagSet() {
        SaturationDefaultLimits_i32::Overflow()
    } else {
        SaturationDefaultLimits_i32::NaN()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_i32_SaturationDefaultLimits_u32(value: u32, constraint: RangeCheck) -> i32 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() { value as i32 } else { SaturationDefaultLimits_i32::Underflow() }
    } else {
        SaturationDefaultLimits_i32::Overflow()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_i32_7dab(value: usize, constraint: RangeCheck) -> i32 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() { value as i32 } else { SaturationDefaultLimits_i32::Underflow() }
    } else {
        SaturationDefaultLimits_i32::Overflow()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_isize_561b(value: f64, constraint: RangeCheck) -> isize {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() {
            rt::f64_to_isize(value)
        } else {
            SaturationDefaultLimits_isize::Underflow()
        }
    } else if !constraint.IsUnderflowFlagSet() {
        SaturationDefaultLimits_isize::Overflow()
    } else {
        SaturationDefaultLimits_isize::NaN()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_u8_SaturationDefaultLimits_i32(value: i32, constraint: RangeCheck) -> u8 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() { value as u8 } else { SaturationDefaultLimits_u8::Underflow() }
    } else {
        SaturationDefaultLimits_u8::Overflow()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_u32_SaturationDefaultLimits_u32(value: u32, constraint: RangeCheck) -> u32 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() { value } else { SaturationDefaultLimits_u32::Underflow() }
    } else {
        SaturationDefaultLimits_u32::Overflow()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_usize_bab2(value: f64, constraint: RangeCheck) -> usize {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() {
            rt::f64_to_usize(value)
        } else {
            SaturationDefaultLimits_usize::Underflow()
        }
    } else if !constraint.IsUnderflowFlagSet() {
        SaturationDefaultLimits_usize::Overflow()
    } else {
        SaturationDefaultLimits_usize::NaN()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_usize_4776(value: usize, constraint: RangeCheck) -> usize {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    if !constraint.IsOverflowFlagSet() {
        if !constraint.IsUnderflowFlagSet() { value } else { SaturationDefaultLimits_usize::Underflow() }
    } else {
        SaturationDefaultLimits_usize::Overflow()
    }
}

// We can reduce the number of conditions and get slightly better performance
// for normal signed and unsigned integer ranges. And in the specific case of
// Arm, we can use the optimized saturation instructions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturateFastOp_i32_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturateFastOp_isize_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturateFastOp_usize_f64 {
    pub _empty: u8,
}

impl SaturateFastOp_i32_f64 {
    pub const is_supported: bool = false;
}

impl SaturateFastOp_isize_f64 {
    pub const is_supported: bool = false;
}

impl SaturateFastOp_usize_f64 {
    pub const is_supported: bool = false;
}

impl SaturateFastOp_i32_f64 {
    #[inline]
    pub unsafe fn Do(p1: f64) -> i32 {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_i32()
    }
}

impl SaturateFastOp_isize_f64 {
    #[inline]
    pub unsafe fn Do(p1: f64) -> isize {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_isize()
    }
}

impl SaturateFastOp_usize_f64 {
    #[inline]
    pub unsafe fn Do(p1: f64) -> usize {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_usize()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturateFastOp_i32_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturateFastOp_i32_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturateFastOp_u8_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturateFastOp_u32_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturateFastOp_usize_usize {
    pub _empty: u8,
}

impl SaturateFastOp_i32_u32 {
    pub const is_supported: bool = true;
}

impl SaturateFastOp_i32_usize {
    pub const is_supported: bool = true;
}

impl SaturateFastOp_u8_i32 {
    pub const is_supported: bool = true;
}

impl SaturateFastOp_u32_u32 {
    pub const is_supported: bool = true;
}

impl SaturateFastOp_usize_usize {
    pub const is_supported: bool = true;
}

impl SaturateFastOp_i32_u32 {
    #[inline]
    pub unsafe fn Do(value: u32) -> i32 {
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

impl SaturateFastOp_i32_usize {
    #[inline]
    pub unsafe fn Do(value: usize) -> i32 {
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

impl SaturateFastOp_u8_i32 {
    #[inline]
    pub unsafe fn Do(value: i32) -> u8 {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated = CommonMaxOrMin_u8_i32(
            kIsMaxInRangeForNumericType_u8_i32 || (!kIsMinInRangeForNumericType_u8_i32 && IsValueNegative_i32(value)),
        );
        if IsValueInRangeForNumericType_u8_i32(value) {
            return value as u8;
        }
        saturated
    }
}

impl SaturateFastOp_u32_u32 {
    #[inline]
    pub unsafe fn Do(value: u32) -> u32 {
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

impl SaturateFastOp_usize_usize {
    #[inline]
    pub unsafe fn Do(value: usize) -> usize {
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

// saturated_cast<> is analogous to static_cast<> for numeric types, except
// that the specified numeric conversion will saturate by default rather than
// overflow or underflow, and NaN assignment to an integral will return 0.
// All boundary condition behaviors can be overridden with a custom handler.
#[inline]
pub unsafe fn saturated_cast_i32_SaturationDefaultLimits_f64(value: f64) -> i32 {
    let underlying_value = value;
    if SaturateFastOp_i32_f64::is_supported {
        SaturateFastOp_i32_f64::Do(underlying_value)
    } else {
        saturated_cast_impl_i32_SaturationDefaultLimits_f64(
            underlying_value,
            DstRangeRelationToSrcRange_i32_SaturationDefaultLimits_f64(underlying_value),
        )
    }
}

#[inline]
pub unsafe fn saturated_cast_i32_SaturationDefaultLimits_u32(value: u32) -> i32 {
    let underlying_value = value;
    if SaturateFastOp_i32_u32::is_supported {
        SaturateFastOp_i32_u32::Do(underlying_value)
    } else {
        saturated_cast_impl_i32_SaturationDefaultLimits_u32(
            underlying_value,
            DstRangeRelationToSrcRange_i32_SaturationDefaultLimits_u32(underlying_value),
        )
    }
}

#[inline]
pub unsafe fn saturated_cast_i32_1c89(value: usize) -> i32 {
    let underlying_value = value;
    if SaturateFastOp_i32_usize::is_supported {
        SaturateFastOp_i32_usize::Do(underlying_value)
    } else {
        saturated_cast_impl_i32_7dab(underlying_value, DstRangeRelationToSrcRange_i32_aba8(underlying_value))
    }
}

#[inline]
pub unsafe fn saturated_cast_isize_0f68(value: f64) -> isize {
    let underlying_value = value;
    if SaturateFastOp_isize_f64::is_supported {
        SaturateFastOp_isize_f64::Do(underlying_value)
    } else {
        saturated_cast_impl_isize_561b(underlying_value, DstRangeRelationToSrcRange_isize_4b8a(underlying_value))
    }
}

#[inline]
pub unsafe fn saturated_cast_u8_SaturationDefaultLimits_i32(value: i32) -> u8 {
    let underlying_value = value;
    if SaturateFastOp_u8_i32::is_supported {
        SaturateFastOp_u8_i32::Do(underlying_value)
    } else {
        saturated_cast_impl_u8_SaturationDefaultLimits_i32(
            underlying_value,
            DstRangeRelationToSrcRange_u8_SaturationDefaultLimits_i32(underlying_value),
        )
    }
}

#[inline]
pub unsafe fn saturated_cast_u32_SaturationDefaultLimits_u32(value: u32) -> u32 {
    let underlying_value = value;
    if SaturateFastOp_u32_u32::is_supported {
        SaturateFastOp_u32_u32::Do(underlying_value)
    } else {
        saturated_cast_impl_u32_SaturationDefaultLimits_u32(
            underlying_value,
            DstRangeRelationToSrcRange_u32_SaturationDefaultLimits_u32(underlying_value),
        )
    }
}

#[inline]
pub unsafe fn saturated_cast_usize_9ae6(value: f64) -> usize {
    let underlying_value = value;
    if SaturateFastOp_usize_f64::is_supported {
        SaturateFastOp_usize_f64::Do(underlying_value)
    } else {
        saturated_cast_impl_usize_bab2(underlying_value, DstRangeRelationToSrcRange_usize_4aea(underlying_value))
    }
}

#[inline]
pub unsafe fn saturated_cast_usize_eab3(value: usize) -> usize {
    let underlying_value = value;
    if SaturateFastOp_usize_usize::is_supported {
        SaturateFastOp_usize_usize::Do(underlying_value)
    } else {
        saturated_cast_impl_usize_4776(underlying_value, DstRangeRelationToSrcRange_usize_1105(underlying_value))
    }
}

// strict_cast<> is analogous to static_cast<> for numeric types, except that
// it will cause a compile failure if the destination type is not large enough
// to contain any value in the source type. It performs no runtime checking.
#[inline]
pub unsafe fn strict_cast_f64_f64_f64(value: f64) -> f64 { value }

#[inline]
pub unsafe fn strict_cast_f64_f32_f32(value: f32) -> f64 { value as f64 }

#[inline]
pub unsafe fn strict_cast_f64_u32_u32(value: u32) -> f64 { value as f64 }

#[inline]
pub unsafe fn strict_cast_i32_i32_i32(value: i32) -> i32 { value }

#[inline]
pub unsafe fn strict_cast_i32_i16_i16(value: i16) -> i32 { value as i32 }

#[inline]
pub unsafe fn strict_cast_i32_i8_i8(value: i8) -> i32 { value as i32 }

#[inline]
pub unsafe fn strict_cast_i32_u8_u8(value: u8) -> i32 { value as i32 }

#[inline]
pub unsafe fn strict_cast_i32_u16_u16(value: u16) -> i32 { value as i32 }

#[inline]
pub unsafe fn strict_cast_usize_usize_usize(value: usize) -> usize { value }

// StrictNumeric implements compile time range checking between numeric types by
// wrapping assignment operations in a strict_cast. This class is intended to be
// used for function arguments and return types, to ensure the destination type
// can always contain the source type. This is essentially the same as enforcing
// -Wconversion in gcc and C4302 warnings on MSVC, but it can be applied
// incrementally at API boundaries, making it easier to convert code so that it
// compiles cleanly with truncation warnings enabled.
// This template should introduce no runtime overhead, but it also provides no
// runtime checking of any of the associated mathematical operations. Use
// CheckedNumeric for runtime range checks of the actual value being assigned.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictNumeric_i32 {
    pub value_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SizeT {
    pub value_: usize,
}

impl StrictNumeric_i32 {
    // This is not an explicit constructor because we implicitly upgrade regular
    // numerics to StrictNumerics to make them easier to use.
    #[inline]
    pub unsafe fn new_i32(value: i32) -> Self { Self { value_: strict_cast_i32_i32_i32(value) } }
}

impl SizeT {
    #[inline]
    pub unsafe fn new_usize(value: usize) -> Self { Self { value_: strict_cast_usize_usize_usize(value) } }
}

impl StrictNumeric_i32 {
    // If you got here from a compiler error, it's because you tried to assign
    // from a source type to a destination type that has insufficient range.
    // The solution may be to change the destination type you're assigning to,
    // and use one large enough to represent the source.
    // If you're assigning from a CheckedNumeric<> class, you may be able to use
    // the AssignIfValid() member function, specify a narrower destination type to
    // the member value functions (e.g. val.template ValueOrDie<Dst>()), use one
    // of the value helper functions (e.g. ValueOrDieForType<Dst>(val)).
    // If you've encountered an _ambiguous overload_ you can use a static_cast<>
    // to explicitly cast the result to the destination type.
    // If none of that works, you may be better served with the checked_cast<> or
    // saturated_cast<> template functions for your particular use case.
    #[inline]
    pub unsafe fn to_i32_i32(self) -> i32 { self.value_ }
}

impl SizeT {
    #[inline]
    pub unsafe fn to_usize_usize(self) -> usize { self.value_ }
}
