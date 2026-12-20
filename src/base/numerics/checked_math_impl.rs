// Copyright 2017 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/numerics/checked_math_impl.h

use crate::src::base::numerics::safe_math_clang_gcc_impl;
use crate::src::base::numerics::safe_conversions::{IS_SUPPORTED, IsValueInRangeFastOp, is_value_in_range_for_numeric_type};
use crate::src::base::numerics::safe_conversions_impl::{
    DstRangeRelationToSrcRangeImpl_2, IntegerRepresentation, as_unsigned_i32, is_value_negative_i32,
};
use crate::src::base::numerics::safe_math_clang_gcc_impl::{CheckedAddFastOp, CheckedMulFastOp, Do_2};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedAddOp<U> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<U>,
}

impl<U: Copy> CheckedAddOp<U> {
    #[inline]
    pub unsafe fn do_(x: i32, y: U, result: *mut i32) -> bool
    where
        CheckedAddFastOp<U>: safe_math_clang_gcc_impl::Do<U>,
    {
        <CheckedAddFastOp<U> as safe_math_clang_gcc_impl::Do<U>>::do_(x, y, result)
    }
}

pub trait Do<T, U, V>: Sized {
    unsafe fn do_(x: T, y: U, result: *mut V) -> bool;
}

impl<U: Copy> Do<i32, U, i32> for CheckedAddOp<U>
where
    CheckedAddFastOp<U>: safe_math_clang_gcc_impl::Do<U>,
{
    #[inline(always)]
    unsafe fn do_(x: i32, y: U, result: *mut i32) -> bool { CheckedAddOp::<U>::do_(x, y, result) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedMulOp<T, U> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, U)>,
}

impl<T: Copy, U: Copy> CheckedMulOp<T, U> {
    #[inline]
    pub unsafe fn do_<V: Copy>(x: T, y: U, result: *mut V) -> bool
    where
        CheckedMulFastOp<T, U>: Do_2<T, U, V>,
    {
        <CheckedMulFastOp<T, U> as Do_2<T, U, V>>::do_(x, y, result)
    }
}

impl<T: Copy, U: Copy, V: Copy> Do<T, U, V> for CheckedMulOp<T, U>
where
    CheckedMulFastOp<T, U>: Do_2<T, U, V>,
{
    #[inline(always)]
    unsafe fn do_(x: T, y: U, result: *mut V) -> bool { CheckedMulOp::<T, U>::do_::<V>(x, y, result) }
}

/// Left shift. Shifts less than 0 or greater than or equal to the number
/// of bits in the promoted type are undefined. Shifts of negative values
/// are undefined. Otherwise it is defined when the result fits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedLshOp {
    pub _empty: u8,
}

impl CheckedLshOp {
    #[inline]
    pub unsafe fn do_(x: i32, shift: i32, result: *mut i32) -> bool {
        // Disallow negative numbers and verify the shift is in bounds.
        if !is_value_negative_i32(x) && as_unsigned_i32(shift) < as_unsigned_i32(31) {
            // Shift as unsigned to avoid undefined behavior.
            *result = as_unsigned_i32(x).wrapping_shl(shift as u32) as i32;
            // If the shift can be reversed, we know it was valid.
            return (*result).wrapping_shr(shift as u32) == x;
        }
        // Handle the legal corner-case of a full-width signed shift of zero.
        if x != 0 || as_unsigned_i32(shift) != as_unsigned_i32(31) {
            return false;
        }
        *result = 0;
        true
    }
}

impl Do<i32, i32, i32> for CheckedLshOp {
    #[inline(always)]
    unsafe fn do_(x: i32, shift: i32, result: *mut i32) -> bool { CheckedLshOp::do_(x, shift, result) }
}

/// Integrals require quite a bit of additional housekeeping to manage state.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedNumericState<T> {
    /// is_valid precedes value because member initializers in the constructors
    /// are evaluated in field order, and is_valid must be read when initializing
    /// value.
    pub is_valid: bool,
    pub value: T,
}

impl CheckedNumericState<i32> {
    #[inline]
    pub unsafe fn new(value: i32, is_valid: bool) -> Self {
        let mut this = Self {
            is_valid: is_valid
                && is_value_in_range_for_numeric_type::<
                    i32,
                    { IS_SUPPORTED },
                    IsValueInRangeFastOp<i32, i32>,
                    0,
                    DstRangeRelationToSrcRangeImpl_2<i32, { IntegerRepresentation::Signed as i32 }>,
                >(value),
            value: 0,
        };
        this.value = Self::well_defined_conversion_or_zero(value, this.is_valid);
        this
    }
}

impl CheckedNumericState<u32> {
    #[inline]
    pub unsafe fn new(value: u32, is_valid: bool) -> Self {
        let mut this = Self {
            is_valid: is_valid
                && is_value_in_range_for_numeric_type::<
                    u32,
                    { IS_SUPPORTED },
                    IsValueInRangeFastOp<u32, u32>,
                    0,
                    DstRangeRelationToSrcRangeImpl_2<u32, { IntegerRepresentation::Unsigned as i32 }>,
                >(value),
            value: 0,
        };
        this.value = Self::well_defined_conversion_or_zero(value, this.is_valid);
        this
    }
}

impl CheckedNumericState<usize> {
    #[inline]
    pub unsafe fn new(value: usize, is_valid: bool) -> Self {
        let mut this = Self {
            is_valid: is_valid
                && is_value_in_range_for_numeric_type::<
                    usize,
                    { IS_SUPPORTED },
                    IsValueInRangeFastOp<usize, usize>,
                    0,
                    DstRangeRelationToSrcRangeImpl_2<usize, { IntegerRepresentation::Unsigned as i32 }>,
                >(value),
            value: 0,
        };
        this.value = Self::well_defined_conversion_or_zero(value, this.is_valid);
        this
    }
}

impl<T: Copy> CheckedNumericState<T> {
    #[inline]
    pub unsafe fn is_valid(self) -> bool { self.is_valid }

    #[inline]
    pub unsafe fn value(self) -> T { self.value }

    /// Ensures that a type conversion does not trigger undefined behavior.
    #[inline]
    pub unsafe fn well_defined_conversion_or_zero(value: T, is_valid: bool) -> T { value }
}

pub trait New<T>: Sized {
    unsafe fn new(value: T, is_valid: bool) -> Self;
}

impl New<i32> for CheckedNumericState<i32> {
    #[inline(always)]
    unsafe fn new(value: i32, is_valid: bool) -> Self { CheckedNumericState::<i32>::new(value, is_valid) }
}

impl New<u32> for CheckedNumericState<u32> {
    #[inline(always)]
    unsafe fn new(value: u32, is_valid: bool) -> Self { CheckedNumericState::<u32>::new(value, is_valid) }
}

impl New<usize> for CheckedNumericState<usize> {
    #[inline(always)]
    unsafe fn new(value: usize, is_valid: bool) -> Self { CheckedNumericState::<usize>::new(value, is_valid) }
}
