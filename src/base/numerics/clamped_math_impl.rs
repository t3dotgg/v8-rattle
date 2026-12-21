// Copyright 2017 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/numerics/clamped_math_impl.h

use crate::src::base::numerics::checked_math_impl::CheckedMulOp;
use crate::src::base::numerics::safe_conversions_impl::{common_max_or_min_u32, is_value_negative, is_value_negative_i32};
use crate::src::base::numerics::safe_math_clang_gcc_impl::ClampedMulFastOp;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClampedMulOp {
    pub _empty: u8,
}

impl ClampedMulOp {
    #[inline]
    pub unsafe fn do_(x: i32, y: u32) -> u32 {
        if ClampedMulFastOp::IS_SUPPORTED {
            return ClampedMulFastOp::do_(x, y);
        }
        let mut result: u32 = 0;
        let saturated = common_max_or_min_u32(is_value_negative_i32(x) ^ is_value_negative(y));
        if CheckedMulOp::do_(x, y, result.p()) {
            return result;
        }
        saturated
    }
}
