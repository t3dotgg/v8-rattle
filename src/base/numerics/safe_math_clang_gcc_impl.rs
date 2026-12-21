// Copyright 2017 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/numerics/safe_math_clang_gcc_impl.h

use std::marker::PhantomData;
use crate::src::base::numerics::checked_math_impl::{Do, Do_2};
use crate::src::base::numerics::safe_conversions_impl::CheckOnFailure;
use rt::{Place as _, Ptr, Text as _};

// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.

// IWYU pragma: private

// These are the non-functioning boilerplate implementations of the optimized
// safe math routines.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedMulFastAsmOp<T, U> {
    pub _empty: u8,
    pub _of: PhantomData<(T, U)>,
}

pub const IS_SUPPORTED: bool = false;

impl<T: Copy, U: Copy> CheckedMulFastAsmOp<T, U> {
    #[inline]
    pub unsafe fn do_<V: Copy>(p1: T, p2: U, p3: Ptr<V>) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::handle_failure::<bool>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClampedMulFastAsmOp {
    pub _empty: u8,
}

impl ClampedMulFastAsmOp {
    pub const IS_SUPPORTED: bool = false;

    #[inline]
    pub unsafe fn do_(p1: i32, p2: u32) -> u32 {
        // Force a compile failure if instantiated.
        CheckOnFailure::handle_failure::<u32>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedAddFastOp<U> {
    pub _empty: u8,
    pub _of: PhantomData<U>,
}

impl CheckedAddFastOp<i32> {
    #[inline(always)]
    pub unsafe fn do_(x: i32, y: i32, result: Ptr<i32>) -> bool { !rt::add_overflow(x, y, result) }
}

impl CheckedAddFastOp<u32> {
    #[inline(always)]
    pub unsafe fn do_(x: i32, y: u32, result: Ptr<i32>) -> bool {
        let wide = (x as i128).wrapping_add(y as i128);
        *result.m() = wide as i32;
        !(*result as i128 != wide)
    }
}

rt::forward!(CheckedAddFastOp<i32> as Do<i32>: do_(x: i32, y: i32, result: Ptr<i32>) -> bool = Self::do_);
rt::forward!(CheckedAddFastOp<u32> as Do<u32>: do_(x: i32, y: u32, result: Ptr<i32>) -> bool = Self::do_);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedMulFastOp<T, U> {
    pub _empty: u8,
    pub _of: PhantomData<(T, U)>,
}

impl CheckedMulFastOp<i32, i32> {
    #[inline(always)]
    pub unsafe fn do_(x: i32, y: i32, result: Ptr<i32>) -> bool {
        if IS_SUPPORTED { CheckedMulFastAsmOp::do_(x, y, result) } else { !rt::mul_overflow(x, y, result) }
    }
}

impl CheckedMulFastOp<i32, u32> {
    #[inline(always)]
    pub unsafe fn do_(x: i32, y: u32, result: Ptr<u32>) -> bool {
        if IS_SUPPORTED {
            CheckedMulFastAsmOp::do_(x, y, result)
        } else {
            let wide = (x as i128).wrapping_mul(y as i128);
            *result.m() = wide as u32;
            !(*result as i128 != wide)
        }
    }
}

impl CheckedMulFastOp<u32, usize> {
    #[inline(always)]
    pub unsafe fn do_(x: u32, y: usize, result: Ptr<u32>) -> bool {
        if IS_SUPPORTED {
            CheckedMulFastAsmOp::do_(x, y, result)
        } else {
            let wide = (x as i128).wrapping_mul(y as i128);
            *result.m() = wide as u32;
            !(*result as i128 != wide)
        }
    }
}

impl CheckedMulFastOp<usize, usize> {
    #[inline(always)]
    pub unsafe fn do_(x: usize, y: usize, result: Ptr<usize>) -> bool {
        if IS_SUPPORTED { CheckedMulFastAsmOp::do_(x, y, result) } else { !rt::mul_overflow(x, y, result) }
    }
}

rt::forward!(CheckedMulFastOp<i32, i32> as Do_2<i32, i32, i32>: do_(x: i32, y: i32, result: Ptr<i32>) -> bool = Self::do_);
rt::forward!(CheckedMulFastOp<i32, u32> as Do_2<i32, u32, u32>: do_(x: i32, y: u32, result: Ptr<u32>) -> bool = Self::do_);
rt::forward!(CheckedMulFastOp<u32, usize> as Do_2<u32, usize, u32>: do_(x: u32, y: usize, result: Ptr<u32>) -> bool = Self::do_);
rt::forward!(CheckedMulFastOp<usize, usize> as Do_2<usize, usize, usize>: do_(x: usize, y: usize, result: Ptr<usize>) -> bool = Self::do_);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClampedMulFastOp {
    pub _empty: u8,
}

impl ClampedMulFastOp {
    pub const IS_SUPPORTED: bool = ClampedMulFastAsmOp::IS_SUPPORTED;

    #[inline(always)]
    pub unsafe fn do_(x: i32, y: u32) -> u32 { ClampedMulFastAsmOp::do_(x, y) }
}
