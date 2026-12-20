// Copyright 2017 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/numerics/checked_math.h

use crate::src::base::numerics::checked_math_impl::{
    CheckedAddOp_i32_i32, CheckedAddOp_i32_u32, CheckedLshOp_i32_i32, CheckedMulOp_i32_i32, CheckedMulOp_u32_usize,
    CheckedMulOp_usize_usize, CheckedNumericState_i32_0, CheckedNumericState_u32_0, CheckedNumericState_usize_0,
};
use crate::src::base::numerics::safe_conversions::{
    IsValueInRangeForNumericType_i32_i32, IsValueInRangeForNumericType_u32_u32,
    IsValueInRangeForNumericType_usize_usize, SizeT, StrictNumeric_i32, checked_cast_i32_CheckOnFailure_i32,
};
use crate::src::base::numerics::safe_conversions_impl::CheckOnFailure;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedNumeric_i32 {
    pub state_: CheckedNumericState_i32_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedNumeric_u32 {
    pub state_: CheckedNumericState_u32_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedNumeric_usize {
    pub state_: CheckedNumericState_usize_0,
}

impl CheckedNumeric_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { state_: CheckedNumericState_i32_0::new_i32(0, true) } }

    // This is not an explicit constructor because we implicitly upgrade regular
    // numerics to CheckedNumerics to make them easier to use.
    #[inline]
    pub unsafe fn new_i32(value: i32) -> Self { Self { state_: CheckedNumericState_i32_0::new_i32(value, true) } }
}

impl CheckedNumeric_u32 {
    #[inline]
    pub unsafe fn new_u32(value: u32) -> Self { Self { state_: CheckedNumericState_u32_0::new_u32(value, true) } }
}

impl CheckedNumeric_i32 {
    // IsValid() - The public API to test if a CheckedNumeric is currently valid.
    // A range checked destination type can be supplied using the Dst template
    // parameter.
    #[inline]
    pub unsafe fn IsValid_i32(self) -> bool {
        self.state_.is_valid() && IsValueInRangeForNumericType_i32_i32(self.state_.value())
    }
}

impl CheckedNumeric_u32 {
    #[inline]
    pub unsafe fn IsValid_u32(self) -> bool {
        self.state_.is_valid() && IsValueInRangeForNumericType_u32_u32(self.state_.value())
    }
}

impl CheckedNumeric_usize {
    #[inline]
    pub unsafe fn IsValid_usize(self) -> bool {
        self.state_.is_valid() && IsValueInRangeForNumericType_usize_usize(self.state_.value())
    }
}

impl CheckedNumeric_i32 {
    // AssignIfValid(Dst) - Assigns the underlying value if it is currently valid
    // and is within the range supported by the destination type. Returns true if
    // successful and false otherwise.
    #[inline]
    pub unsafe fn AssignIfValid_i32(self, result: *mut i32) -> bool {
        if self.IsValid_i32() {
            *result = self.state_.value();
            return true;
        }
        false
    }
}

impl CheckedNumeric_u32 {
    #[inline]
    pub unsafe fn AssignIfValid_u32(self, result: *mut u32) -> bool {
        if self.IsValid_u32() {
            *result = self.state_.value();
            return true;
        }
        false
    }
}

impl CheckedNumeric_i32 {
    // ValueOrDie() - The primary accessor for the underlying value. If the
    // current state is not valid it will CHECK and crash.
    // A range checked destination type can be supplied using the Dst template
    // parameter, which will trigger a CHECK if the value is not in bounds for
    // the destination.
    // The CHECK behavior can be overridden by supplying a handler as a
    // template parameter, for test code, etc. However, the handler cannot access
    // the underlying value, and it is not available through other means.
    #[inline]
    pub unsafe fn ValueOrDie_i32_CheckOnFailure(self) -> StrictNumeric_i32 {
        if self.IsValid_i32() {
            return StrictNumeric_i32::new_i32(self.state_.value());
        }
        StrictNumeric_i32::new_i32(CheckOnFailure::HandleFailure_i32())
    }
}

impl CheckedNumeric_usize {
    #[inline]
    pub unsafe fn ValueOrDie_usize_CheckOnFailure(self) -> SizeT {
        if self.IsValid_usize() {
            return SizeT::new_usize(self.state_.value());
        }
        SizeT::new_usize(CheckOnFailure::HandleFailure_usize())
    }
}

impl CheckedNumeric_i32 {
    // ValueOrDefault(T default_value) - A convenience method that returns the
    // current value if the state is valid, and the supplied default_value for
    // any other state.
    // A range checked destination type can be supplied using the Dst template
    // parameter. WARNING: This function may fail to compile or CHECK at runtime
    // if the supplied default_value is not within range of the destination type.
    #[inline]
    pub unsafe fn ValueOrDefault_i32_i32(self, default_value: i32) -> StrictNumeric_i32 {
        if self.IsValid_i32() {
            return StrictNumeric_i32::new_i32(self.state_.value());
        }
        StrictNumeric_i32::new_i32(checked_cast_i32_CheckOnFailure_i32(default_value))
    }

    // These perform the actual math operations on the CheckedNumerics.
    // Binary arithmetic operations.
    #[inline]
    pub unsafe fn MathOp_CheckedAddOp_756e(lhs: Self, rhs: i32) -> Self {
        let mut result: i32 = 0;
        let is_valid: bool = CheckedNumeric_i32_Wrapper_CheckedNumeric_i32::is_valid(lhs)
            && CheckedNumeric_i32_Wrapper_i32::is_valid(rhs)
            && CheckedAddOp_i32_i32::Do_i32(
                CheckedNumeric_i32_Wrapper_CheckedNumeric_i32::value(lhs),
                CheckedNumeric_i32_Wrapper_i32::value(rhs),
                &raw mut result,
            );
        Self::new_i32_bool(result, is_valid)
    }

    #[inline]
    pub unsafe fn MathOp_CheckedLshOp_5bcc(lhs: Self, rhs: i32) -> Self {
        let mut result: i32 = 0;
        let is_valid: bool = CheckedNumeric_i32_Wrapper_CheckedNumeric_i32::is_valid(lhs)
            && CheckedNumeric_i32_Wrapper_i32::is_valid(rhs)
            && CheckedLshOp_i32_i32::Do_i32(
                CheckedNumeric_i32_Wrapper_CheckedNumeric_i32::value(lhs),
                CheckedNumeric_i32_Wrapper_i32::value(rhs),
                &raw mut result,
            );
        Self::new_i32_bool(result, is_valid)
    }

    #[inline]
    pub unsafe fn MathOp_CheckedMulOp_93d0(lhs: Self, rhs: i32) -> Self {
        let mut result: i32 = 0;
        let is_valid: bool = CheckedNumeric_i32_Wrapper_CheckedNumeric_i32::is_valid(lhs)
            && CheckedNumeric_i32_Wrapper_i32::is_valid(rhs)
            && CheckedMulOp_i32_i32::Do_i32(
                CheckedNumeric_i32_Wrapper_CheckedNumeric_i32::value(lhs),
                CheckedNumeric_i32_Wrapper_i32::value(rhs),
                &raw mut result,
            );
        Self::new_i32_bool(result, is_valid)
    }
}

impl CheckedNumeric_usize {
    #[inline]
    pub unsafe fn MathOp_CheckedMulOp_usize_usize(lhs: usize, rhs: usize) -> Self {
        let mut result: usize = 0;
        let is_valid: bool = CheckedNumeric_usize_Wrapper_usize::is_valid(lhs)
            && CheckedNumeric_usize_Wrapper_usize::is_valid(rhs)
            && CheckedMulOp_usize_usize::Do_usize(
                CheckedNumeric_usize_Wrapper_usize::value(lhs),
                CheckedNumeric_usize_Wrapper_usize::value(rhs),
                &raw mut result,
            );
        Self::new_usize(result, is_valid)
    }
}

impl CheckedNumeric_i32 {
    // Assignment arithmetic operations.
    #[inline]
    pub unsafe fn MathOp_CheckedAddOp_i32(this: *mut Self, rhs: i32) -> *mut Self {
        let mut result: i32 = 0;
        let is_valid: bool = (*this).state_.is_valid()
            && CheckedNumeric_i32_Wrapper_i32::is_valid(rhs)
            && CheckedAddOp_i32_i32::Do_i32(
                (*this).state_.value(),
                CheckedNumeric_i32_Wrapper_i32::value(rhs),
                &raw mut result,
            );
        *this = Self::new_i32_bool(result, is_valid);
        this
    }

    #[inline]
    pub unsafe fn MathOp_CheckedAddOp_u32(this: *mut Self, rhs: u32) -> *mut Self {
        let mut result: i32 = 0;
        let is_valid: bool = (*this).state_.is_valid()
            && CheckedNumeric_i32_Wrapper_u32::is_valid(rhs)
            && CheckedAddOp_i32_u32::Do_i32(
                (*this).state_.value(),
                CheckedNumeric_i32_Wrapper_u32::value(rhs),
                &raw mut result,
            );
        *this = Self::new_i32_bool(result, is_valid);
        this
    }
}

impl CheckedNumeric_u32 {
    #[inline]
    pub unsafe fn MathOp_CheckedMulOp_usize(this: *mut Self, rhs: usize) -> *mut Self {
        let mut result: u32 = 0;
        let is_valid: bool = (*this).state_.is_valid()
            && CheckedNumeric_u32_Wrapper_usize::is_valid(rhs)
            && CheckedMulOp_u32_usize::Do_u32(
                (*this).state_.value(),
                CheckedNumeric_u32_Wrapper_usize::value(rhs),
                &raw mut result,
            );
        *this = Self::new_u32_bool(result, is_valid);
        this
    }
}

impl CheckedNumeric_i32 {
    #[inline]
    pub unsafe fn new_i32_bool(value: i32, is_valid: bool) -> Self {
        Self { state_: CheckedNumericState_i32_0::new_i32(value, is_valid) }
    }
}

impl CheckedNumeric_u32 {
    #[inline]
    pub unsafe fn new_u32_bool(value: u32, is_valid: bool) -> Self {
        Self { state_: CheckedNumericState_u32_0::new_u32(value, is_valid) }
    }
}

impl CheckedNumeric_usize {
    #[inline]
    pub unsafe fn new_usize(value: usize, is_valid: bool) -> Self {
        Self { state_: CheckedNumericState_usize_0::new_usize(value, is_valid) }
    }
}

// These wrappers allow us to handle state the same way for both
// CheckedNumeric and POD arithmetic types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedNumeric_i32_Wrapper_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedNumeric_i32_Wrapper_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedNumeric_u32_Wrapper_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedNumeric_usize_Wrapper_usize {
    pub _empty: u8,
}

impl CheckedNumeric_i32_Wrapper_i32 {
    #[inline]
    pub unsafe fn is_valid(p1: i32) -> bool { true }
}

impl CheckedNumeric_i32_Wrapper_u32 {
    #[inline]
    pub unsafe fn is_valid(p1: u32) -> bool { true }
}

impl CheckedNumeric_u32_Wrapper_usize {
    #[inline]
    pub unsafe fn is_valid(p1: usize) -> bool { true }
}

impl CheckedNumeric_usize_Wrapper_usize {
    #[inline]
    pub unsafe fn is_valid(p1: usize) -> bool { true }
}

impl CheckedNumeric_i32_Wrapper_i32 {
    #[inline]
    pub unsafe fn value(value: i32) -> i32 { value }
}

impl CheckedNumeric_i32_Wrapper_u32 {
    #[inline]
    pub unsafe fn value(value: u32) -> u32 { value }
}

impl CheckedNumeric_u32_Wrapper_usize {
    #[inline]
    pub unsafe fn value(value: usize) -> usize { value }
}

impl CheckedNumeric_usize_Wrapper_usize {
    #[inline]
    pub unsafe fn value(value: usize) -> usize { value }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedNumeric_i32_Wrapper_CheckedNumeric_i32 {
    pub _empty: u8,
}

impl CheckedNumeric_i32_Wrapper_CheckedNumeric_i32 {
    #[inline]
    pub unsafe fn is_valid(v: CheckedNumeric_i32) -> bool { v.IsValid_i32() }

    #[inline]
    pub unsafe fn value(v: CheckedNumeric_i32) -> i32 { v.state_.value() }
}

// These implement the variadic wrapper for the math operations.
#[inline]
pub unsafe fn CheckMathOp_CheckedMulOp_usize_usize(lhs: usize, rhs: usize) -> CheckedNumeric_usize {
    CheckedNumeric_usize::MathOp_CheckedMulOp_usize_usize(lhs, rhs)
}

impl CheckedNumeric_i32 {
    #[inline]
    pub unsafe fn op_add_assign_i32(this: *mut Self, rhs: i32) -> *mut Self { Self::MathOp_CheckedAddOp_i32(this, rhs) }

    #[inline]
    pub unsafe fn op_add_assign_u32(this: *mut Self, rhs: u32) -> *mut Self { Self::MathOp_CheckedAddOp_u32(this, rhs) }
}

#[inline]
pub unsafe fn op_add_CheckedNumeric_i32_i32(lhs: CheckedNumeric_i32, rhs: i32) -> CheckedNumeric_i32 {
    CheckedNumeric_i32::MathOp_CheckedAddOp_756e(lhs, rhs)
}

#[inline]
pub unsafe fn CheckMul_usize_usize(lhs: usize, rhs: usize) -> CheckedNumeric_usize {
    CheckMathOp_CheckedMulOp_usize_usize(lhs, rhs)
}

impl CheckedNumeric_u32 {
    #[inline]
    pub unsafe fn op_mul_assign_usize(this: *mut Self, rhs: usize) -> *mut Self {
        Self::MathOp_CheckedMulOp_usize(this, rhs)
    }
}

#[inline]
pub unsafe fn op_mul_CheckedNumeric_i32_i32(lhs: CheckedNumeric_i32, rhs: i32) -> CheckedNumeric_i32 {
    CheckedNumeric_i32::MathOp_CheckedMulOp_93d0(lhs, rhs)
}

#[inline]
pub unsafe fn op_shl_CheckedNumeric_i32_i32(lhs: CheckedNumeric_i32, rhs: i32) -> CheckedNumeric_i32 {
    CheckedNumeric_i32::MathOp_CheckedLshOp_5bcc(lhs, rhs)
}
