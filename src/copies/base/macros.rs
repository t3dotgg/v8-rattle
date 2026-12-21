// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/macros.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// Return the largest multiple of m which is <= x.
#[inline]
pub unsafe fn round_down_with_isize_i32(x: i32, m: isize) -> i32 {
    // m must be a power of two.
    // DCHECK(m != 0 && ((m & (m - 1)) == 0));
    x & m.wrapping_neg() as i32
}

#[inline]
pub unsafe fn round_down_with_isize_isize(x: isize, m: isize) -> isize {
    // m must be a power of two.
    // DCHECK(m != 0 && ((m & (m - 1)) == 0));
    x & m.wrapping_neg()
}

#[inline]
pub unsafe fn round_down_with_isize_u32(x: u32, m: isize) -> u32 {
    // m must be a power of two.
    // DCHECK(m != 0 && ((m & (m - 1)) == 0));
    x & m.wrapping_neg() as u32
}

#[inline]
pub unsafe fn round_down_1048576(x: usize) -> usize {
    // m must be a power of two.
    x & 0xfffffffffff00000
}

#[inline]
pub unsafe fn round_down_16(x: usize) -> usize {
    // m must be a power of two.
    x & 0xfffffffffffffff0
}

#[inline]
pub unsafe fn round_down_262144(x: usize) -> usize {
    // m must be a power of two.
    x & 0xfffffffffffc0000
}

#[inline]
pub unsafe fn round_down_2(x: usize) -> usize {
    // m must be a power of two.
    x & 0xfffffffffffffffe
}

#[inline]
pub unsafe fn round_down_4096(x: usize) -> usize {
    // m must be a power of two.
    x & 0xfffffffffffff000
}

#[inline]
pub unsafe fn round_down_4294967296(x: usize) -> usize {
    // m must be a power of two.
    x & 0xffffffff00000000
}

#[inline]
pub unsafe fn round_down_64_u32(x: u32) -> u32 {
    // m must be a power of two.
    x & 0xffffffc0
}

#[inline]
pub unsafe fn round_down_64_usize(x: usize) -> usize {
    // m must be a power of two.
    x & 0xffffffffffffffc0
}

#[inline]
pub unsafe fn round_down_8(x: usize) -> usize {
    // m must be a power of two.
    x & 0xfffffffffffffff8
}

/// Return the smallest multiple of m which is >= x.
#[inline]
// DCHECK_GE(x, 0);
// DCHECK_GE(std::numeric_limits<T>::max() - x, m - 1);  // Overflow check.
pub unsafe fn round_up_value_i32(x: i32, m: isize) -> i32 {
    round_down_with_isize_i32(x.wrapping_add((m as i32).wrapping_sub(1)), m)
}

#[inline]
// DCHECK_GE(x, 0);
// DCHECK_GE(std::numeric_limits<T>::max() - x, m - 1);  // Overflow check.
pub unsafe fn round_up_value_isize(x: isize, m: isize) -> isize {
    round_down_with_isize_isize(x.wrapping_add(m.wrapping_sub(1)), m)
}

#[inline]
// DCHECK_GE(x, 0);
// DCHECK_GE(std::numeric_limits<T>::max() - x, m - 1);  // Overflow check.
pub unsafe fn round_up_value_u32(x: u32, m: isize) -> u32 {
    round_down_with_isize_u32(x.wrapping_add((m as u32).wrapping_sub(1)), m)
}

#[inline]
// DCHECK_GE(x, 0);
// DCHECK_GE(std::numeric_limits<T>::max() - x, m - 1);  // Overflow check.
pub unsafe fn round_up(x: u32) -> u32 { round_down_64_u32((x as isize).wrapping_add(64 - 1) as u32) }

#[inline]
pub unsafe fn is_aligned_i32_i32(value: i32, alignment: i32) -> bool { (value & alignment.wrapping_sub(1)) == 0 }

#[inline]
pub unsafe fn is_aligned_i32_isize(value: i32, alignment: isize) -> bool {
    (value as isize & alignment.wrapping_sub(1)) == 0
}

#[inline]
pub unsafe fn is_aligned_isize_i32(value: isize, alignment: i32) -> bool {
    (value & alignment.wrapping_sub(1) as isize) == 0
}

#[inline]
pub unsafe fn is_aligned_isize_isize(value: isize, alignment: isize) -> bool {
    (value & alignment.wrapping_sub(1)) == 0
}

#[inline]
pub unsafe fn is_aligned_usize_i32(value: usize, alignment: i32) -> bool {
    (value & alignment.wrapping_sub(1) as usize) == 0
}

#[inline]
pub unsafe fn is_aligned_usize_isize(value: usize, alignment: isize) -> bool {
    (value & alignment.wrapping_sub(1) as usize) == 0
}
