// Copyright 2017 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/numerics/clamped_math_impl.h

use crate::src::base::numerics::checked_math_impl::CheckedMulOp_i32_u32;
use crate::src::base::numerics::safe_conversions_impl::{CommonMaxOrMin_u32_u32, IsValueNegative_i32, IsValueNegative_u32};
use crate::src::base::numerics::safe_math_clang_gcc_impl::ClampedMulFastOp_i32_u32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClampedMulOp_i32_u32 {
    pub _empty: u8,
}

impl ClampedMulOp_i32_u32 {
    #[inline]
    pub unsafe fn Do_u32(x: i32, y: u32) -> u32 {
        if ClampedMulFastOp_i32_u32::is_supported {
            return ClampedMulFastOp_i32_u32::Do_u32(x, y);
        }
        let mut result: u32 = 0;
        let saturated = CommonMaxOrMin_u32_u32(IsValueNegative_i32(x) ^ IsValueNegative_u32(y));
        if CheckedMulOp_i32_u32::Do_u32(x, y, &raw mut result) {
            return result;
        }
        saturated
    }
}
