// Copyright 2017 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/numerics/safe_math_clang_gcc_impl.h

use crate::src::base::numerics::safe_conversions_impl::CheckOnFailure;

// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.

// IWYU pragma: private

// These are the non-functioning boilerplate implementations of the optimized
// safe math routines.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedMulFastAsmOp<T, U> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, U)>,
}

pub const is_supported: bool = false;

impl<T: Copy, U: Copy> CheckedMulFastAsmOp<T, U> {
    #[inline]
    pub unsafe fn Do<V: Copy>(p1: T, p2: U, p3: *mut V) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure::<bool>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClampedMulFastAsmOp_i32_u32 {
    pub _empty: u8,
}

impl ClampedMulFastAsmOp_i32_u32 {
    pub const is_supported: bool = false;

    #[inline]
    pub unsafe fn Do_u32(p1: i32, p2: u32) -> u32 {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure::<u32>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedAddFastOp<U> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<U>,
}

impl CheckedAddFastOp<i32> {
    #[inline(always)]
    pub unsafe fn Do_i32(x: i32, y: i32, result: *mut i32) -> bool { !rt::add_overflow(x, y, result) }
}

impl CheckedAddFastOp<u32> {
    #[inline(always)]
    pub unsafe fn Do_i32_u32(x: i32, y: u32, result: *mut i32) -> bool {
        let wide_1 = (x as i128).wrapping_add(y as i128);
        *result = wide_1 as i32;
        !(*result as i128 != wide_1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedMulFastOp<T, U> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, U)>,
}

impl CheckedMulFastOp<i32, i32> {
    #[inline(always)]
    pub unsafe fn Do_i32(x: i32, y: i32, result: *mut i32) -> bool {
        if is_supported {
            CheckedMulFastAsmOp::<i32, i32>::Do::<i32>(x, y, result)
        } else {
            !rt::mul_overflow(x, y, result)
        }
    }
}

impl CheckedMulFastOp<i32, u32> {
    #[inline(always)]
    pub unsafe fn Do_u32(x: i32, y: u32, result: *mut u32) -> bool {
        if is_supported {
            CheckedMulFastAsmOp::<i32, u32>::Do::<u32>(x, y, result)
        } else {
            let wide_1 = (x as i128).wrapping_mul(y as i128);
            *result = wide_1 as u32;
            !(*result as i128 != wide_1)
        }
    }
}

impl CheckedMulFastOp<u32, usize> {
    #[inline(always)]
    pub unsafe fn Do_u32_u32(x: u32, y: usize, result: *mut u32) -> bool {
        if is_supported {
            CheckedMulFastAsmOp::<u32, usize>::Do::<u32>(x, y, result)
        } else {
            let wide_1 = (x as i128).wrapping_mul(y as i128);
            *result = wide_1 as u32;
            !(*result as i128 != wide_1)
        }
    }
}

impl CheckedMulFastOp<usize, usize> {
    #[inline(always)]
    pub unsafe fn Do_usize(x: usize, y: usize, result: *mut usize) -> bool {
        if is_supported {
            CheckedMulFastAsmOp::<usize, usize>::Do::<usize>(x, y, result)
        } else {
            !rt::mul_overflow(x, y, result)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClampedMulFastOp_i32_u32 {
    pub _empty: u8,
}

impl ClampedMulFastOp_i32_u32 {
    pub const is_supported: bool = ClampedMulFastAsmOp_i32_u32::is_supported;

    #[inline(always)]
    pub unsafe fn Do_u32(x: i32, y: u32) -> u32 { ClampedMulFastAsmOp_i32_u32::Do_u32(x, y) }
}
