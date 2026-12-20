// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/macros.h

/// Return the largest multiple of m which is <= x.
#[inline]
pub unsafe fn RoundDown_i32(x: i32, m: isize) -> i32 {
    // m must be a power of two.
    x & m.wrapping_neg() as i32
}

#[inline]
pub unsafe fn RoundDown_isize(x: isize, m: isize) -> isize {
    // m must be a power of two.
    x & m.wrapping_neg()
}

#[inline]
pub unsafe fn RoundDown_u32(x: u32, m: isize) -> u32 {
    // m must be a power of two.
    x & m.wrapping_neg() as u32
}

#[inline]
pub unsafe fn RoundDown_1048576_usize(x: usize) -> usize {
    // m must be a power of two.
    x & 0xfffffffffff00000
}

#[inline]
pub unsafe fn RoundDown_16_usize(x: usize) -> usize {
    // m must be a power of two.
    x & 0xfffffffffffffff0
}

#[inline]
pub unsafe fn RoundDown_262144_usize(x: usize) -> usize {
    // m must be a power of two.
    x & 0xfffffffffffc0000
}

#[inline]
pub unsafe fn RoundDown_2_usize(x: usize) -> usize {
    // m must be a power of two.
    x & 0xfffffffffffffffe
}

#[inline]
pub unsafe fn RoundDown_4096_usize(x: usize) -> usize {
    // m must be a power of two.
    x & 0xfffffffffffff000
}

#[inline]
pub unsafe fn RoundDown_4294967296_usize(x: usize) -> usize {
    // m must be a power of two.
    x & 0xffffffff00000000
}

#[inline]
pub unsafe fn RoundDown_64_u32(x: u32) -> u32 {
    // m must be a power of two.
    x & 0xffffffc0
}

#[inline]
pub unsafe fn RoundDown_64_usize(x: usize) -> usize {
    // m must be a power of two.
    x & 0xffffffffffffffc0
}

#[inline]
pub unsafe fn RoundDown_8_usize(x: usize) -> usize {
    // m must be a power of two.
    x & 0xfffffffffffffff8
}

/// Return the smallest multiple of m which is >= x.
#[inline]
pub unsafe fn RoundUp_i32(x: i32, m: isize) -> i32 { RoundDown_i32(x.wrapping_add((m as i32).wrapping_sub(1)), m) }

#[inline]
pub unsafe fn RoundUp_isize(x: isize, m: isize) -> isize { RoundDown_isize(x.wrapping_add(m.wrapping_sub(1)), m) }

#[inline]
pub unsafe fn RoundUp_u32(x: u32, m: isize) -> u32 { RoundDown_u32(x.wrapping_add((m as u32).wrapping_sub(1)), m) }

#[inline]
pub unsafe fn RoundUp_1048576_usize(x: usize) -> usize {
    RoundDown_1048576_usize(x.wrapping_add((1048576isize - 1) as usize))
}

#[inline]
pub unsafe fn RoundUp_16_usize(x: usize) -> usize { RoundDown_16_usize(x.wrapping_add((16isize - 1) as usize)) }

#[inline]
pub unsafe fn RoundUp_2_usize(x: usize) -> usize { RoundDown_2_usize(x.wrapping_add((2isize - 1) as usize)) }

#[inline]
pub unsafe fn RoundUp_4294967296_usize(x: usize) -> usize {
    RoundDown_4294967296_usize(x.wrapping_add((4294967296isize - 1) as usize))
}

#[inline]
pub unsafe fn RoundUp_64_u32(x: u32) -> u32 { RoundDown_64_u32(x.wrapping_add((64isize - 1) as u32)) }

#[inline]
pub unsafe fn RoundUp_64_usize(x: usize) -> usize { RoundDown_64_usize(x.wrapping_add((64isize - 1) as usize)) }

#[inline]
pub unsafe fn RoundUp_8_usize(x: usize) -> usize { RoundDown_8_usize(x.wrapping_add((8isize - 1) as usize)) }

#[inline]
pub unsafe fn IsAligned_i32_i32(value: i32, alignment: i32) -> bool { (value & alignment.wrapping_sub(1)) == 0 }

#[inline]
pub unsafe fn IsAligned_i32_isize(value: i32, alignment: isize) -> bool {
    (value as isize & alignment.wrapping_sub(1)) == 0
}

#[inline]
pub unsafe fn IsAligned_isize_i32(value: isize, alignment: i32) -> bool {
    (value & alignment.wrapping_sub(1) as isize) == 0
}

#[inline]
pub unsafe fn IsAligned_isize_isize(value: isize, alignment: isize) -> bool { (value & alignment.wrapping_sub(1)) == 0 }

#[inline]
pub unsafe fn IsAligned_usize_i32(value: usize, alignment: i32) -> bool {
    (value & alignment.wrapping_sub(1) as usize) == 0
}

#[inline]
pub unsafe fn IsAligned_usize_isize(value: usize, alignment: isize) -> bool {
    (value & alignment.wrapping_sub(1) as usize) == 0
}
