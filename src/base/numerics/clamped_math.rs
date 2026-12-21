// Copyright 2017 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/numerics/clamped_math.h

use crate::src::base::numerics::clamped_math_impl::ClampedMulOp;
use crate::src::base::numerics::safe_conversions::{SATURATE_FAST_OP_IS_SUPPORTED_2, SaturateFastOp, saturated_cast};
use crate::src::base::numerics::safe_conversions_impl::{
    DstRangeRelationToSrcRangeImplSigned, DstRangeRelationToSrcRangeImpl_2, IntegerRepresentation,
};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClampedNumeric {
    pub value: u32,
}

impl ClampedNumeric {
    /// This is not an explicit constructor because we implicitly upgrade regular
    /// numerics to ClampedNumerics to make them easier to use.
    #[inline]
    pub unsafe fn new(value: u32) -> Self {
        Self {
            value: saturated_cast::<
                _,
                _,
                { SATURATE_FAST_OP_IS_SUPPORTED_2 },
                SaturateFastOp<u32, u32>,
                DstRangeRelationToSrcRangeImpl_2<u32, { IntegerRepresentation::Unsigned as i32 }>,
            >(value),
        }
    }

    /// These perform the actual math operations on the ClampedNumerics.
    /// Binary arithmetic operations.
    #[inline]
    pub unsafe fn math_op(lhs: i32, rhs: u32) -> Self { Self::new(ClampedMulOp::do_(lhs, rhs)) }

    #[inline]
    pub unsafe fn to_value(self) -> i32 {
        // NOLINT(runtime/explicit)
        saturated_cast::<
            _,
            _,
            { SATURATE_FAST_OP_IS_SUPPORTED_2 },
            SaturateFastOp<i32, u32>,
            DstRangeRelationToSrcRangeImplSigned<i32, u32>,
        >(self.value)
    }
}

/// These implement the variadic wrapper for the math operations.
#[inline]
pub unsafe fn clamp_math_op(lhs: i32, rhs: u32) -> ClampedNumeric { ClampedNumeric::math_op(lhs, rhs) }

#[inline]
pub unsafe fn clamp_mul(lhs: i32, rhs: u32) -> ClampedNumeric { clamp_math_op(lhs, rhs) }
