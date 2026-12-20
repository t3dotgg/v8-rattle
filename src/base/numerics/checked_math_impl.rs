// Copyright 2017 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/numerics/checked_math_impl.h

use crate::src::base::numerics::safe_conversions::{
    IsValueInRangeForNumericType_i32_i32, IsValueInRangeForNumericType_u32_u32,
    IsValueInRangeForNumericType_usize_usize,
};
use crate::src::base::numerics::safe_conversions_impl::{IsValueNegative_i32, as_unsigned_i32_u32};
use crate::src::base::numerics::safe_math_clang_gcc_impl::{
    CheckedAddFastOp_i32_i32, CheckedAddFastOp_i32_u32, CheckedMulFastOp_i32_i32, CheckedMulFastOp_i32_u32,
    CheckedMulFastOp_u32_usize, CheckedMulFastOp_usize_usize,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedAddOp_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedAddOp_i32_u32 {
    pub _empty: u8,
}

impl CheckedAddOp_i32_i32 {
    #[inline]
    pub unsafe fn Do_i32(x: i32, y: i32, result: *mut i32) -> bool { CheckedAddFastOp_i32_i32::Do_i32(x, y, result) }
}

impl CheckedAddOp_i32_u32 {
    #[inline]
    pub unsafe fn Do_i32(x: i32, y: u32, result: *mut i32) -> bool { CheckedAddFastOp_i32_u32::Do_i32(x, y, result) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedMulOp_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedMulOp_i32_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedMulOp_u32_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedMulOp_usize_usize {
    pub _empty: u8,
}

impl CheckedMulOp_i32_i32 {
    #[inline]
    pub unsafe fn Do_i32(x: i32, y: i32, result: *mut i32) -> bool { CheckedMulFastOp_i32_i32::Do_i32(x, y, result) }
}

impl CheckedMulOp_i32_u32 {
    #[inline]
    pub unsafe fn Do_u32(x: i32, y: u32, result: *mut u32) -> bool { CheckedMulFastOp_i32_u32::Do_u32(x, y, result) }
}

impl CheckedMulOp_u32_usize {
    #[inline]
    pub unsafe fn Do_u32(x: u32, y: usize, result: *mut u32) -> bool {
        CheckedMulFastOp_u32_usize::Do_u32(x, y, result)
    }
}

impl CheckedMulOp_usize_usize {
    #[inline]
    pub unsafe fn Do_usize(x: usize, y: usize, result: *mut usize) -> bool {
        CheckedMulFastOp_usize_usize::Do_usize(x, y, result)
    }
}

// Left shift. Shifts less than 0 or greater than or equal to the number
// of bits in the promoted type are undefined. Shifts of negative values
// are undefined. Otherwise it is defined when the result fits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedLshOp_i32_i32 {
    pub _empty: u8,
}

impl CheckedLshOp_i32_i32 {
    #[inline]
    pub unsafe fn Do_i32(x: i32, shift: i32, result: *mut i32) -> bool {
        // Disallow negative numbers and verify the shift is in bounds.
        if !IsValueNegative_i32(x) && as_unsigned_i32_u32(shift) < as_unsigned_i32_u32(31) {
            // Shift as unsigned to avoid undefined behavior.
            *result = as_unsigned_i32_u32(x).wrapping_shl(shift as u32) as i32;
            // If the shift can be reversed, we know it was valid.
            return (*result).wrapping_shr(shift as u32) == x;
        }
        // Handle the legal corner-case of a full-width signed shift of zero.
        if x != 0 || as_unsigned_i32_u32(shift) != as_unsigned_i32_u32(31) {
            return false;
        }
        *result = 0;
        true
    }
}

// Integrals require quite a bit of additional housekeeping to manage state.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedNumericState_i32_0 {
    // is_valid_ precedes value_ because member initializers in the constructors
    // are evaluated in field order, and is_valid_ must be read when initializing
    // value_.
    pub is_valid_: bool,
    pub value_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedNumericState_u32_0 {
    // is_valid_ precedes value_ because member initializers in the constructors
    // are evaluated in field order, and is_valid_ must be read when initializing
    // value_.
    pub is_valid_: bool,
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedNumericState_usize_0 {
    // is_valid_ precedes value_ because member initializers in the constructors
    // are evaluated in field order, and is_valid_ must be read when initializing
    // value_.
    pub is_valid_: bool,
    pub value_: usize,
}

impl CheckedNumericState_i32_0 {
    #[inline]
    pub unsafe fn new_i32(value: i32, is_valid: bool) -> Self {
        let mut this = Self { is_valid_: is_valid && IsValueInRangeForNumericType_i32_i32(value), value_: 0 };
        this.value_ = Self::WellDefinedConversionOrZero_i32(value, this.is_valid_);
        this
    }
}

impl CheckedNumericState_u32_0 {
    #[inline]
    pub unsafe fn new_u32(value: u32, is_valid: bool) -> Self {
        let mut this = Self { is_valid_: is_valid && IsValueInRangeForNumericType_u32_u32(value), value_: 0 };
        this.value_ = Self::WellDefinedConversionOrZero_u32(value, this.is_valid_);
        this
    }
}

impl CheckedNumericState_usize_0 {
    #[inline]
    pub unsafe fn new_usize(value: usize, is_valid: bool) -> Self {
        let mut this = Self { is_valid_: is_valid && IsValueInRangeForNumericType_usize_usize(value), value_: 0 };
        this.value_ = Self::WellDefinedConversionOrZero_usize(value, this.is_valid_);
        this
    }
}

impl CheckedNumericState_i32_0 {
    #[inline]
    pub unsafe fn is_valid(self) -> bool { self.is_valid_ }
}

impl CheckedNumericState_u32_0 {
    #[inline]
    pub unsafe fn is_valid(self) -> bool { self.is_valid_ }
}

impl CheckedNumericState_usize_0 {
    #[inline]
    pub unsafe fn is_valid(self) -> bool { self.is_valid_ }
}

impl CheckedNumericState_i32_0 {
    #[inline]
    pub unsafe fn value(self) -> i32 { self.value_ }
}

impl CheckedNumericState_u32_0 {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl CheckedNumericState_usize_0 {
    #[inline]
    pub unsafe fn value(self) -> usize { self.value_ }
}

impl CheckedNumericState_i32_0 {
    // Ensures that a type conversion does not trigger undefined behavior.
    #[inline]
    pub unsafe fn WellDefinedConversionOrZero_i32(value: i32, is_valid: bool) -> i32 { value }
}

impl CheckedNumericState_u32_0 {
    #[inline]
    pub unsafe fn WellDefinedConversionOrZero_u32(value: u32, is_valid: bool) -> u32 { value }
}

impl CheckedNumericState_usize_0 {
    #[inline]
    pub unsafe fn WellDefinedConversionOrZero_usize(value: usize, is_valid: bool) -> usize { value }
}
