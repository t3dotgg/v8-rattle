// Copyright 2017 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/numerics/checked_math.h

use crate::src::base::numerics::checked_math_impl;
use crate::src::base::numerics::checked_math_impl::{CheckedAddOp, CheckedLshOp, CheckedMulOp, CheckedNumericState};
use crate::src::base::numerics::safe_conversions::{
    IS_SUPPORTED, IsValueInRangeFastOp, StrictNumeric, checked_cast_i32_i32, is_value_in_range_for_numeric_type,
};
use crate::src::base::numerics::safe_conversions_impl::{
    Check, CheckOnFailure, DstRangeRelationToSrcRangeImpl_2, IntegerRepresentation,
};
use crate::src::base::numerics::safe_math_clang_gcc_impl::CheckedAddFastOp;

// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedNumeric<T> {
    pub state: CheckedNumericState<T>,
}

/// These wrappers allow us to handle state the same way for both
/// CheckedNumeric and POD arithmetic types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedNumericWrapper<T, Src> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, Src)>,
}

impl<T: Copy, Src: Copy> CheckedNumericWrapper<T, Src> {
    #[inline]
    pub unsafe fn is_valid(p1: Src) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedNumericWrapperCheckedNumeric {
    pub _empty: u8,
}

impl CheckedNumericWrapperCheckedNumeric {
    #[inline]
    pub unsafe fn is_valid(v: CheckedNumeric<i32>) -> bool { v.is_valid::<{ IntegerRepresentation::Signed as i32 }>() }

    #[inline]
    pub unsafe fn value(v: CheckedNumeric<i32>) -> i32 { v.state.value() }
}

impl CheckedNumeric<i32> {
    #[inline]
    pub unsafe fn new() -> Self { Self { state: CheckedNumericState::<i32>::new(0, true) } }

    /// value_or_default(T default_value) - A convenience method that returns the
    /// current value if the state is valid, and the supplied default_value for
    /// any other state.
    /// A range checked destination type can be supplied using the Dst template
    /// parameter. WARNING: This function may fail to compile or CHECK at runtime
    /// if the supplied default_value is not within range of the destination type.
    #[inline]
    pub unsafe fn value_or_default(self, default_value: i32) -> StrictNumeric<i32> {
        if self.is_valid::<{ IntegerRepresentation::Signed as i32 }>() {
            return StrictNumeric::new(self.state.value());
        }
        StrictNumeric::new(checked_cast_i32_i32(default_value))
    }
}

impl<T: Copy> CheckedNumeric<T> {
    /// This is not an explicit constructor because we implicitly upgrade regular
    /// numerics to CheckedNumerics to make them easier to use.
    #[inline]
    pub unsafe fn from_value(value: T) -> Self
    where
        CheckedNumericState<T>: New<T>,
    {
        Self { state: <CheckedNumericState<T> as New<T>>::new(value, true) }
    }

    /// is_valid() - The public API to test if a CheckedNumeric is currently valid.
    /// A range checked destination type can be supplied using the Dst template
    /// parameter.
    #[inline]
    pub unsafe fn is_valid<const N: i32>(self) -> bool
    where
        DstRangeRelationToSrcRangeImpl_2<T, N>: Check<T>,
    {
        self.state.is_valid()
            && is_value_in_range_for_numeric_type::<
                T,
                { IS_SUPPORTED },
                IsValueInRangeFastOp<T, T>,
                0,
                DstRangeRelationToSrcRangeImpl_2<T, N>,
            >(self.state.value())
    }

    /// assign_if_valid(Dst) - Assigns the underlying value if it is currently valid
    /// and is within the range supported by the destination type. Returns true if
    /// successful and false otherwise.
    #[inline]
    pub unsafe fn assign_if_valid<const N: i32>(self, result: *mut T) -> bool
    where
        DstRangeRelationToSrcRangeImpl_2<T, N>: Check<T>,
    {
        if self.is_valid::<N>() {
            *result = self.state.value();
            return true;
        }
        false
    }

    /// value_or_die() - The primary accessor for the underlying value. If the
    /// current state is not valid it will CHECK and crash.
    /// A range checked destination type can be supplied using the Dst template
    /// parameter, which will trigger a CHECK if the value is not in bounds for
    /// the destination.
    /// The CHECK behavior can be overridden by supplying a handler as a
    /// template parameter, for test code, etc. However, the handler cannot access
    /// the underlying value, and it is not available through other means.
    #[inline]
    pub unsafe fn value_or_die<const N: i32>(self) -> StrictNumeric<T>
    where
        DstRangeRelationToSrcRangeImpl_2<T, N>: Check<T>,
    {
        if self.is_valid::<N>() {
            return StrictNumeric::new(self.state.value());
        }
        StrictNumeric::new(CheckOnFailure::handle_failure::<T>())
    }

    #[inline]
    pub unsafe fn with_value(value: T, is_valid: bool) -> Self
    where
        CheckedNumericState<T>: New<T>,
    {
        Self { state: <CheckedNumericState<T> as New<T>>::new(value, is_valid) }
    }
}

impl CheckedNumeric<i32> {
    /// These perform the actual math operations on the CheckedNumerics.
    /// Binary arithmetic operations.
    #[inline]
    pub unsafe fn math_op_with_rhs<T: Copy>(lhs: Self, rhs: i32) -> Self
    where
        T: Do<i32, i32, i32>,
    {
        let mut result: i32 = 0;
        let is_valid = CheckedNumericWrapperCheckedNumeric::is_valid(lhs)
            && CheckedNumericWrapper::<i32, i32>::is_valid(rhs)
            && <T as Do<i32, i32, i32>>::do_(CheckedNumericWrapperCheckedNumeric::value(lhs), rhs, &raw mut result);
        Self::with_value(result, is_valid)
    }

    /// Assignment arithmetic operations.
    #[inline]
    pub unsafe fn math_op<R: Copy>(this: *mut Self, rhs: R) -> *mut Self
    where
        CheckedAddFastOp<R>: checked_math_impl::Do<R>,
    {
        let mut result: i32 = 0; // Using T as the destination saves a range check.
        let is_valid = (*this).state.is_valid()
            && CheckedNumericWrapper::<i32, R>::is_valid(rhs)
            && CheckedAddOp::<R>::do_((*this).state.value(), rhs, &raw mut result);
        *this = Self::with_value(result, is_valid);
        this
    }

    /// Prototypes for the supported arithmetic operator overloads.
    #[inline]
    pub unsafe fn add_assign<Src: Copy>(this: *mut Self, rhs: Src) -> *mut Self
    where
        CheckedAddFastOp<Src>: checked_math_impl::Do<Src>,
    {
        Self::math_op::<Src>(this, rhs)
    }
}

impl CheckedNumeric<usize> {
    #[inline]
    pub unsafe fn math_op_with_rhs(lhs: usize, rhs: usize) -> Self {
        let mut result: usize = 0;
        let is_valid = CheckedNumericWrapper::<usize, usize>::is_valid(lhs)
            && CheckedNumericWrapper::<usize, usize>::is_valid(rhs)
            && CheckedMulOp::<usize, usize>::do_::<usize>(lhs, rhs, &raw mut result);
        Self::with_value(result, is_valid)
    }
}

impl CheckedNumeric<u32> {
    #[inline]
    pub unsafe fn math_op(this: *mut Self, rhs: usize) -> *mut Self {
        let mut result: u32 = 0; // Using T as the destination saves a range check.
        let is_valid = (*this).state.is_valid()
            && CheckedNumericWrapper::<u32, usize>::is_valid(rhs)
            && CheckedMulOp::<u32, usize>::do_::<u32>((*this).state.value(), rhs, &raw mut result);
        *this = Self::with_value(result, is_valid);
        this
    }

    #[inline]
    pub unsafe fn mul_assign(this: *mut Self, rhs: usize) -> *mut Self { Self::math_op(this, rhs) }
}

pub trait New<T>: Sized {
    unsafe fn new(value: T, is_valid: bool) -> Self;
}

pub trait Do<T, U, V>: Sized {
    unsafe fn do_(x: T, y: U, result: *mut V) -> bool;
}

/// These implement the variadic wrapper for the math operations.
#[inline]
pub unsafe fn check_math_op(lhs: usize, rhs: usize) -> CheckedNumeric<usize> {
    CheckedNumeric::<usize>::math_op_with_rhs(lhs, rhs)
}

#[inline]
pub unsafe fn add(lhs: CheckedNumeric<i32>, rhs: i32) -> CheckedNumeric<i32> {
    CheckedNumeric::<i32>::math_op_with_rhs::<CheckedAddOp<i32>>(lhs, rhs)
}

#[inline]
pub unsafe fn check_mul(lhs: usize, rhs: usize) -> CheckedNumeric<usize> { check_math_op(lhs, rhs) }

#[inline]
pub unsafe fn mul(lhs: CheckedNumeric<i32>, rhs: i32) -> CheckedNumeric<i32> {
    CheckedNumeric::<i32>::math_op_with_rhs::<CheckedMulOp<i32, i32>>(lhs, rhs)
}

#[inline]
pub unsafe fn shl(lhs: CheckedNumeric<i32>, rhs: i32) -> CheckedNumeric<i32> {
    CheckedNumeric::<i32>::math_op_with_rhs::<CheckedLshOp>(lhs, rhs)
}
