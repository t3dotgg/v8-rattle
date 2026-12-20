// Copyright 2017 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/numerics/clamped_math.h

use crate::src::base::numerics::clamped_math_impl::ClampedMulOp_i32_u32;
use crate::src::base::numerics::safe_conversions::{
    saturated_cast_i32_SaturationDefaultLimits_u32, saturated_cast_u32_SaturationDefaultLimits_u32,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClampedNumeric_u32 {
    pub value_: u32,
}

impl ClampedNumeric_u32 {
    // This is not an explicit constructor because we implicitly upgrade regular
    // numerics to ClampedNumerics to make them easier to use.
    #[inline]
    pub unsafe fn new_u32(value: u32) -> Self { Self { value_: saturated_cast_u32_SaturationDefaultLimits_u32(value) } }

    // These perform the actual math operations on the ClampedNumerics.
    // Binary arithmetic operations.
    #[inline]
    pub unsafe fn MathOp_ClampedMulOp_i32_u32(lhs: i32, rhs: u32) -> Self {
        Self::new_u32(ClampedMulOp_i32_u32::Do_u32(
            ClampedNumeric_u32_Wrapper_i32::value(lhs),
            ClampedNumeric_u32_Wrapper_u32::value(rhs),
        ))
    }

    #[inline]
    pub unsafe fn to_i32_i32(self) -> i32 { saturated_cast_i32_SaturationDefaultLimits_u32(self.value_) }
}

// These wrappers allow us to handle state the same way for both
// ClampedNumeric and POD arithmetic types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClampedNumeric_u32_Wrapper_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClampedNumeric_u32_Wrapper_u32 {
    pub _empty: u8,
}

impl ClampedNumeric_u32_Wrapper_i32 {
    #[inline]
    pub unsafe fn value(value: i32) -> i32 { value }
}

impl ClampedNumeric_u32_Wrapper_u32 {
    #[inline]
    pub unsafe fn value(value: u32) -> u32 { value }
}

// These implement the variadic wrapper for the math operations.
#[inline]
pub unsafe fn ClampMathOp_ClampedMulOp_i32_u32(lhs: i32, rhs: u32) -> ClampedNumeric_u32 {
    ClampedNumeric_u32::MathOp_ClampedMulOp_i32_u32(lhs, rhs)
}

#[inline]
pub unsafe fn ClampMul_i32_u32(lhs: i32, rhs: u32) -> ClampedNumeric_u32 { ClampMathOp_ClampedMulOp_i32_u32(lhs, rhs) }
