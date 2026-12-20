// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bounds.h

use crate::src::parsing::keywords_gen::Enum;

/// Checks if value is in range [lower_limit, higher_limit] using a single
/// branch.
#[inline]
pub unsafe fn base_IsInRange_T_T_T_20_32219(value: i8, lower_limit: i8, higher_limit: i8) -> bool {
    // Use static_cast to support enum classes.
    (value as u8).wrapping_sub(lower_limit as u8) <= (higher_limit as u8).wrapping_sub(lower_limit as u8)
}

#[inline]
pub unsafe fn IsInRange_i32_i8(value: i32, lower_limit: i8, higher_limit: i8) -> bool {
    // Use static_cast to support enum classes.
    (value as u32).wrapping_sub(lower_limit as u32) <= (higher_limit as u32).wrapping_sub(lower_limit as u32)
}

#[inline]
pub unsafe fn base_IsInRange_T_T_T_20_45e13(value: i32, lower_limit: i32, higher_limit: i32) -> bool {
    // Use static_cast to support enum classes.
    (value as u32).wrapping_sub(lower_limit as u32) <= (higher_limit as u32).wrapping_sub(lower_limit as u32)
}

#[inline]
pub unsafe fn IsInRange_i32_Enum(value: i32, lower_limit: Enum, higher_limit: Enum) -> bool {
    // Use static_cast to support enum classes.
    (value as u32).wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn IsInRange_isize_isize(value: isize, lower_limit: isize, higher_limit: isize) -> bool {
    // Use static_cast to support enum classes.
    (value as usize).wrapping_sub(lower_limit as usize) <= (higher_limit as usize).wrapping_sub(lower_limit as usize)
}

#[inline]
pub unsafe fn IsInRange_u8_i8(value: u8, lower_limit: i8, higher_limit: i8) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit as u8) <= (higher_limit as u8).wrapping_sub(lower_limit as u8)
}

#[inline]
pub unsafe fn base_IsInRange_T_T_T_20_971a3(value: u8, lower_limit: u8, higher_limit: u8) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn IsInRange_u32_i8(value: u32, lower_limit: i8, higher_limit: i8) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit as u32) <= (higher_limit as u32).wrapping_sub(lower_limit as u32)
}

#[inline]
pub unsafe fn IsInRange_u32_i32(value: u32, lower_limit: i32, higher_limit: i32) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit as u32) <= (higher_limit as u32).wrapping_sub(lower_limit as u32)
}

#[inline]
pub unsafe fn base_IsInRange_T_T_T_20_3e54d(value: u32, lower_limit: u32, higher_limit: u32) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn IsInRange_usize_usize(value: usize, lower_limit: usize, higher_limit: usize) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn IsInRange_u16_i8(value: u16, lower_limit: i8, higher_limit: i8) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit as u16) <= (higher_limit as u16).wrapping_sub(lower_limit as u16)
}

#[inline]
pub unsafe fn base_IsInRange_T_T_T_20_87e67(value: u16, lower_limit: u16, higher_limit: u16) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

/// Overload IsInRange for pointers. This can't be constexpr because of
/// reinterpret_cast.
#[inline]
pub unsafe fn IsInRange(value: *mut rt::c_void, lower_limit: *mut rt::c_void, higher_limit: *mut rt::c_void) -> bool {
    IsInRange_usize_usize(value as usize, lower_limit as usize, higher_limit as usize)
}

/// Like IsInRange but for the half-open range [lower_limit, higher_limit).
#[inline]
pub unsafe fn IsInHalfOpenRange_i32_i32(value: i32, lower_limit: i32, higher_limit: i32) -> bool {
    // Use static_cast to support enum classes.
    (value as u32).wrapping_sub(lower_limit as u32) < (higher_limit as u32).wrapping_sub(lower_limit as u32)
}

#[inline]
pub unsafe fn IsInHalfOpenRange_i32_u32(value: i32, lower_limit: u32, higher_limit: u32) -> bool {
    // Use static_cast to support enum classes.
    (value as u32).wrapping_sub(lower_limit) < higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn IsInHalfOpenRange_usize_usize(value: usize, lower_limit: usize, higher_limit: usize) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) < higher_limit.wrapping_sub(lower_limit)
}

/// Checks if [index, index+length) is in range [0, max). Note that this check
/// works even if {index+length} would wrap around.
#[inline]
pub unsafe fn IsInBounds_u32(index: u32, length: u32, max: u32) -> bool {
    length <= max && index <= max.wrapping_sub(length)
}

#[inline]
pub unsafe fn IsInBounds_usize(index: usize, length: usize, max: usize) -> bool {
    length <= max && index <= max.wrapping_sub(length)
}
