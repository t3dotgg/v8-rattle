// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/overflowing-math.h

use crate::src::copies::lib::math::{signbit, signbit_f64};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[inline]
pub unsafe fn add_with_wraparound(a: i32, b: i32) -> i32 {
    let a_unsigned = a as u32;
    let b_unsigned = b as u32;
    let result = a_unsigned.wrapping_add(b_unsigned);
    result as i32
}

#[inline]
pub unsafe fn add_with_wraparound_isize(a: isize, b: isize) -> isize {
    let a_unsigned = a as usize;
    let b_unsigned = b as usize;
    let result = a_unsigned.wrapping_add(b_unsigned);
    result as isize
}

#[inline]
pub unsafe fn sub_with_wraparound_i32(a: i32, b: i32) -> i32 {
    let a_unsigned = a as u32;
    let b_unsigned = b as u32;
    let result = a_unsigned.wrapping_sub(b_unsigned);
    result as i32
}

#[inline]
pub unsafe fn sub_with_wraparound_isize(a: isize, b: isize) -> isize {
    let a_unsigned = a as usize;
    let b_unsigned = b as usize;
    let result = a_unsigned.wrapping_sub(b_unsigned);
    result as isize
}

#[inline]
pub unsafe fn mul_with_wraparound_i32(a: i32, b: i32) -> i32 {
    let a_unsigned = a as u32;
    let b_unsigned = b as u32;
    let result = a_unsigned.wrapping_mul(b_unsigned);
    result as i32
}

#[inline]
pub unsafe fn mul_with_wraparound_isize(a: isize, b: isize) -> isize {
    let a_unsigned = a as usize;
    let b_unsigned = b as usize;
    let result = a_unsigned.wrapping_mul(b_unsigned);
    result as isize
}

#[inline]
pub unsafe fn negate_with_wraparound(a: isize) -> isize {
    if a == isize::MIN {
        return a;
    }
    a.wrapping_neg()
}

#[inline]
pub unsafe fn shl_with_wraparound_i32(a: i32, b: i32) -> i32 {
    let mask = (size_of::<i32>() * 8 - 1) as u32;
    (a as u32).wrapping_shl(b as u32 & mask) as i32
}

#[inline]
pub unsafe fn shl_with_wraparound_isize(a: isize, b: isize) -> isize {
    let mask: usize = size_of::<isize>() * 8 - 1;
    (a as usize).wrapping_shl((b as usize & mask) as u32) as isize
}

/// Returns the quotient x/y, avoiding C++ undefined behavior if y == 0.
#[inline]
pub unsafe fn divide_f64(x: f64, y: f64) -> f64 {
    if y != 0.0 {
        return x / y;
    }
    if x == 0.0 || x != x {
        return f64::NAN;
    }
    if (x >= 0.0) == (signbit_f64(y) as i32 == 0) {
        return f64::INFINITY;
    }
    -f64::INFINITY
}

#[inline]
pub unsafe fn divide_f32(x: f32, y: f32) -> f32 {
    if y != 0.0 {
        return x / y;
    }
    if x == 0.0 || x != x {
        return f32::NAN;
    }
    if (x >= 0.0) == (signbit(y) as i32 == 0) {
        return f32::INFINITY;
    }
    -f32::INFINITY
}
