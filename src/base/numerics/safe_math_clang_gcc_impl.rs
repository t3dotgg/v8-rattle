// Copyright 2017 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/numerics/safe_math_clang_gcc_impl.h

use crate::src::base::numerics::safe_conversions_impl::CheckOnFailure;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedMulFastAsmOp_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedMulFastAsmOp_i32_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedMulFastAsmOp_u32_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedMulFastAsmOp_usize_usize {
    pub _empty: u8,
}

impl CheckedMulFastAsmOp_i32_i32 {
    pub const is_supported: bool = false;
}

impl CheckedMulFastAsmOp_i32_u32 {
    pub const is_supported: bool = false;
}

impl CheckedMulFastAsmOp_u32_usize {
    pub const is_supported: bool = false;
}

impl CheckedMulFastAsmOp_usize_usize {
    pub const is_supported: bool = false;
}

impl CheckedMulFastAsmOp_i32_i32 {
    #[inline]
    pub unsafe fn Do_i32(p1: i32, p2: i32, p3: *mut i32) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

impl CheckedMulFastAsmOp_i32_u32 {
    #[inline]
    pub unsafe fn Do_u32(p1: i32, p2: u32, p3: *mut u32) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

impl CheckedMulFastAsmOp_u32_usize {
    #[inline]
    pub unsafe fn Do_u32(p1: u32, p2: usize, p3: *mut u32) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
    }
}

impl CheckedMulFastAsmOp_usize_usize {
    #[inline]
    pub unsafe fn Do_usize(p1: usize, p2: usize, p3: *mut usize) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::HandleFailure_bool()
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
        CheckOnFailure::HandleFailure_u32()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedAddFastOp_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedAddFastOp_i32_u32 {
    pub _empty: u8,
}

impl CheckedAddFastOp_i32_i32 {
    #[inline(always)]
    pub unsafe fn Do_i32(x: i32, y: i32, result: *mut i32) -> bool { !rt::add_overflow(x, y, result) }
}

impl CheckedAddFastOp_i32_u32 {
    #[inline(always)]
    pub unsafe fn Do_i32(x: i32, y: u32, result: *mut i32) -> bool {
        let wide_1 = (x as i128).wrapping_add(y as i128);
        *result = wide_1 as i32;
        !(*result as i128 != wide_1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedMulFastOp_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedMulFastOp_i32_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedMulFastOp_u32_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedMulFastOp_usize_usize {
    pub _empty: u8,
}

impl CheckedMulFastOp_i32_i32 {
    #[inline(always)]
    pub unsafe fn Do_i32(x: i32, y: i32, result: *mut i32) -> bool {
        if CheckedMulFastAsmOp_i32_i32::is_supported {
            CheckedMulFastAsmOp_i32_i32::Do_i32(x, y, result)
        } else {
            !rt::mul_overflow(x, y, result)
        }
    }
}

impl CheckedMulFastOp_i32_u32 {
    #[inline(always)]
    pub unsafe fn Do_u32(x: i32, y: u32, result: *mut u32) -> bool {
        if CheckedMulFastAsmOp_i32_u32::is_supported {
            CheckedMulFastAsmOp_i32_u32::Do_u32(x, y, result)
        } else {
            let wide_1 = (x as i128).wrapping_mul(y as i128);
            *result = wide_1 as u32;
            !(*result as i128 != wide_1)
        }
    }
}

impl CheckedMulFastOp_u32_usize {
    #[inline(always)]
    pub unsafe fn Do_u32(x: u32, y: usize, result: *mut u32) -> bool {
        if CheckedMulFastAsmOp_u32_usize::is_supported {
            CheckedMulFastAsmOp_u32_usize::Do_u32(x, y, result)
        } else {
            let wide_1 = (x as i128).wrapping_mul(y as i128);
            *result = wide_1 as u32;
            !(*result as i128 != wide_1)
        }
    }
}

impl CheckedMulFastOp_usize_usize {
    #[inline(always)]
    pub unsafe fn Do_usize(x: usize, y: usize, result: *mut usize) -> bool {
        if CheckedMulFastAsmOp_usize_usize::is_supported {
            CheckedMulFastAsmOp_usize_usize::Do_usize(x, y, result)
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
