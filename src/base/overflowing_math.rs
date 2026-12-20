// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/overflowing-math.h

use crate::src::copies::lib::math::{signbit, signbit_f64};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::overflowing_math::{add_with_wraparound_i16, add_with_wraparound_i8};

pub trait AddWithWraparound: Sized {
    unsafe fn add_with_wraparound(a: Self, b: Self) -> Self;
}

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

impl AddWithWraparound for i32 {
    #[inline(always)]
    unsafe fn add_with_wraparound(a: Self, b: Self) -> Self { add_with_wraparound(a, b) }
}

impl AddWithWraparound for isize {
    #[inline(always)]
    unsafe fn add_with_wraparound(a: Self, b: Self) -> Self { add_with_wraparound_isize(a, b) }
}

#[cfg(feature = "unittests")]
impl AddWithWraparound for i16 {
    #[inline(always)]
    unsafe fn add_with_wraparound(a: Self, b: Self) -> Self { add_with_wraparound_i16(a, b) }
}

#[cfg(feature = "unittests")]
impl AddWithWraparound for i8 {
    #[inline(always)]
    unsafe fn add_with_wraparound(a: Self, b: Self) -> Self { add_with_wraparound_i8(a, b) }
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

/// 16-bit integers are special due to C++'s implicit conversion rules.
/// See https://bugs.llvm.org/show_bug.cgi?id=25580.
#[inline]
pub unsafe fn mul_with_wraparound_i16(a: i16, b: i16) -> i16 {
    let a_unsigned = a as u32;
    let b_unsigned = b as u32;
    let result = a_unsigned.wrapping_mul(b_unsigned);
    result as i16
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
    ((a as u32) << (b as u32 & mask)) as i32
}

#[inline]
pub unsafe fn shl_with_wraparound_isize(a: isize, b: isize) -> isize {
    let mask: usize = size_of::<isize>() * 8 - 1;
    ((a as usize) << (b as usize & mask)) as isize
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
