// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/utils.h

use crate::test_::unittests::copies::src::base::numerics::safe_conversions::saturated_cast_i16_5783;

pub unsafe fn SaturateAdd_i32(a: i32, b: i32) -> i32 {
    if a > 0 && b > 0 {
        if a > i32::MAX.wrapping_sub(b) {
            return i32::MAX;
        }
    } else if a < 0 && b < 0 {
        if a < i32::MIN.wrapping_sub(b) {
            return i32::MIN;
        }
    }
    a.wrapping_add(b)
}

pub unsafe fn SaturateAdd_i64(a: i64, b: i64) -> i64 {
    if a > 0 && b > 0 {
        if a > i64::MAX.wrapping_sub(b) {
            return i64::MAX;
        }
    } else if a < 0 && b < 0 {
        if a < i64::MIN.wrapping_sub(b) {
            return i64::MIN;
        }
    }
    a.wrapping_add(b)
}

pub unsafe fn SaturateAdd_isize(a: isize, b: isize) -> isize {
    if a > 0 && b > 0 {
        if a > isize::MAX.wrapping_sub(b) {
            return isize::MAX;
        }
    } else if a < 0 && b < 0 {
        if a < isize::MIN.wrapping_sub(b) {
            return isize::MIN;
        }
    }
    a.wrapping_add(b)
}

pub unsafe fn SaturateAdd_i16(a: i16, b: i16) -> i16 {
    if a > 0 && b > 0 {
        if a as i32 > (i16::MAX as i32).wrapping_sub(b as i32) {
            return i16::MAX;
        }
    } else if a < 0 && b < 0 {
        if (a as i32) < (i16::MIN as i32).wrapping_sub(b as i32) {
            return i16::MIN;
        }
    }
    a.wrapping_add(b)
}

pub unsafe fn SaturateAdd_i8(a: i8, b: i8) -> i8 {
    if a > 0 && b > 0 {
        if a as i32 > (i8::MAX as i32).wrapping_sub(b as i32) {
            return i8::MAX;
        }
    } else if a < 0 && b < 0 {
        if (a as i32) < (i8::MIN as i32).wrapping_sub(b as i32) {
            return i8::MIN;
        }
    }
    a.wrapping_add(b)
}

pub unsafe fn SaturateAdd_u8(a: u8, b: u8) -> u8 {
    if a as i32 > (u8::MAX as i32).wrapping_sub(b as i32) {
        return u8::MAX;
    }
    a.wrapping_add(b)
}

pub unsafe fn SaturateAdd_u32(a: u32, b: u32) -> u32 {
    if a > u32::MAX.wrapping_sub(b) {
        return u32::MAX;
    }
    a.wrapping_add(b)
}

pub unsafe fn SaturateAdd_u64(a: u64, b: u64) -> u64 {
    if a > u64::MAX.wrapping_sub(b) {
        return u64::MAX;
    }
    a.wrapping_add(b)
}

pub unsafe fn SaturateAdd_usize(a: usize, b: usize) -> usize {
    if a > usize::MAX.wrapping_sub(b) {
        return usize::MAX;
    }
    a.wrapping_add(b)
}

pub unsafe fn SaturateSub_i32(a: i32, b: i32) -> i32 {
    if a >= 0 && b < 0 {
        if a > i32::MAX.wrapping_add(b) {
            return i32::MAX;
        }
    } else if a < 0 && b > 0 {
        if a < i32::MIN.wrapping_add(b) {
            return i32::MIN;
        }
    }
    a.wrapping_sub(b)
}

pub unsafe fn SaturateSub_i64(a: i64, b: i64) -> i64 {
    if a >= 0 && b < 0 {
        if a > i64::MAX.wrapping_add(b) {
            return i64::MAX;
        }
    } else if a < 0 && b > 0 {
        if a < i64::MIN.wrapping_add(b) {
            return i64::MIN;
        }
    }
    a.wrapping_sub(b)
}

pub unsafe fn SaturateSub_isize(a: isize, b: isize) -> isize {
    if a >= 0 && b < 0 {
        if a > isize::MAX.wrapping_add(b) {
            return isize::MAX;
        }
    } else if a < 0 && b > 0 {
        if a < isize::MIN.wrapping_add(b) {
            return isize::MIN;
        }
    }
    a.wrapping_sub(b)
}

pub unsafe fn SaturateSub_i16(a: i16, b: i16) -> i16 {
    if a >= 0 && b < 0 {
        if a as i32 > (i16::MAX as i32).wrapping_add(b as i32) {
            return i16::MAX;
        }
    } else if a < 0 && b > 0 {
        if (a as i32) < (i16::MIN as i32).wrapping_add(b as i32) {
            return i16::MIN;
        }
    }
    a.wrapping_sub(b)
}

pub unsafe fn SaturateSub_i8(a: i8, b: i8) -> i8 {
    if a >= 0 && b < 0 {
        if a as i32 > (i8::MAX as i32).wrapping_add(b as i32) {
            return i8::MAX;
        }
    } else if a < 0 && b > 0 {
        if (a as i32) < (i8::MIN as i32).wrapping_add(b as i32) {
            return i8::MIN;
        }
    }
    a.wrapping_sub(b)
}

pub unsafe fn SaturateSub_u8(a: u8, b: u8) -> u8 {
    if a < b {
        return 0;
    }
    a.wrapping_sub(b)
}

pub unsafe fn SaturateSub_u32(a: u32, b: u32) -> u32 {
    if a < b {
        return 0;
    }
    a.wrapping_sub(b)
}

pub unsafe fn SaturateSub_u64(a: u64, b: u64) -> u64 {
    if a < b {
        return 0;
    }
    a.wrapping_sub(b)
}

pub unsafe fn SaturateSub_usize(a: usize, b: usize) -> usize {
    if a < b {
        return 0;
    }
    a.wrapping_sub(b)
}

pub unsafe fn SaturateSub_u16(a: u16, b: u16) -> u16 {
    if a < b {
        return 0;
    }
    a.wrapping_sub(b)
}

pub unsafe fn SaturateRoundingQMul_i16(a: i16, b: i16) -> i16 {
    // Saturating rounding multiplication for Q-format numbers. See
    // https://en.wikipedia.org/wiki/Q_(number_format) for a description.
    // Specifically this supports Q7, Q15, and Q31. This follows the
    // implementation in simulator-logic-arm64.cc (sqrdmulh) to avoid overflow
    // when a == b == int32 min.
    let size_in_bits = (size_of::<i16>() * 8) as i32;
    let round_const: i32 = 1i32.wrapping_shl(size_in_bits.wrapping_sub(2) as u32);
    let mut product = (a as i32).wrapping_mul(b as i32) as isize;
    product = product.wrapping_add(round_const as isize);
    product = product.wrapping_shr(size_in_bits.wrapping_sub(1) as u32);
    saturated_cast_i16_5783(product)
}

// Multiply two numbers, returning a result that is twice as wide, no overflow.
// Put Wide first so we can use function template argument deduction for Narrow,
// and callers can provide only Wide.
pub unsafe fn MultiplyLong_i32_i16(a: i16, b: i16) -> i32 { (a as i32).wrapping_mul(b as i32) }

pub unsafe fn MultiplyLong_isize_i32(a: i32, b: i32) -> isize { (a as isize).wrapping_mul(b as isize) }

pub unsafe fn MultiplyLong_i16_i8(a: i8, b: i8) -> i16 { (a as i16).wrapping_mul(b as i16) }

pub unsafe fn MultiplyLong_u32_u16(a: u16, b: u16) -> u32 { (a as u32).wrapping_mul(b as u32) }

pub unsafe fn MultiplyLong_usize_u32(a: u32, b: u32) -> usize { (a as usize).wrapping_mul(b as usize) }

pub unsafe fn MultiplyLong_u16_u8(a: u8, b: u8) -> u16 { (a as u16).wrapping_mul(b as u16) }

// Add two numbers, returning a result that is twice as wide, no overflow.
// Put Wide first so we can use function template argument deduction for Narrow,
// and callers can provide only Wide.
pub unsafe fn AddLong_i32_i16(a: i16, b: i16) -> i32 { (a as i32).wrapping_add(b as i32) }

pub unsafe fn AddLong_i16_i8(a: i8, b: i8) -> i16 { (a as i16).wrapping_add(b as i16) }

pub unsafe fn AddLong_u32_u16(a: u16, b: u16) -> u32 { (a as u32).wrapping_add(b as u32) }

pub unsafe fn AddLong_u16_u8(a: u8, b: u8) -> u16 { (a as u16).wrapping_add(b as u16) }

#[inline]
pub unsafe fn RoundingAverageUnsigned_u8(a: u8, b: u8) -> u8 {
    ((a as usize).wrapping_add(b as usize).wrapping_add(1) >> 1) as u8
}

#[inline]
pub unsafe fn RoundingAverageUnsigned_u16(a: u16, b: u16) -> u16 {
    ((a as usize).wrapping_add(b as usize).wrapping_add(1) >> 1) as u16
}

#[inline]
pub unsafe fn truncate_to_intn_i32(x: i32, n: u32) -> i32 { x & 1i32.wrapping_shl(n).wrapping_sub(1) }

#[inline]
pub unsafe fn truncate_to_intn_i16(x: i16, n: u32) -> i16 { x & (1i32.wrapping_shl(n) as i16).wrapping_sub(1) }

#[inline]
pub unsafe fn truncate_to_int16_i32(x: i32) -> i32 { truncate_to_intn_i32(x, 16) }

#[inline]
pub unsafe fn truncate_to_int8_i16(x: i16) -> i16 { truncate_to_intn_i16(x, 8) }
