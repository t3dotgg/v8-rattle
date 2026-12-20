// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bits.cc, src/base/bits.h

use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
#[cfg(feature = "v8")]
use crate::src::copies::base::bits::{CountLeadingZeros_u32_32, CountLeadingZeros_usize_64, CountTrailingZeros_u32_32};

pub unsafe fn SignedMulHigh32(lhs: i32, rhs: i32) -> i32 {
    let value = (lhs as isize).wrapping_mul(rhs as isize);
    base_bit_cast_T_144_2b5b3::<u32, i32>(&((base_bit_cast_T_144_2b5b3::<isize, usize>(&raw const value) >> 32) as u32))
}

/// The algorithm used is described in section 8.2 of
///   Hacker's Delight, by Henry S. Warren, Jr.
/// It assumes that a right shift on a signed integer is an arithmetic shift.
pub unsafe fn SignedMulHigh64(u: isize, v: isize) -> isize {
    let u0 = (u & 0xFFFFFFFF) as usize;
    let u1 = u >> 32;
    let v0 = (v & 0xFFFFFFFF) as usize;
    let v1 = v >> 32;
    let w0 = u0.wrapping_mul(v0);
    let t = (u1 as usize).wrapping_mul(v0).wrapping_add(w0 >> 32) as isize;
    let mut w1 = t & 0xFFFFFFFF;
    let w2 = t >> 32;
    w1 = (u0 as isize).wrapping_mul(v1).wrapping_add(w1);
    u1.wrapping_mul(v1).wrapping_add(w2).wrapping_add(w1 >> 32)
}

/// The algorithm used is described in section 8.2 of
///   Hacker's Delight, by Henry S. Warren, Jr.
pub unsafe fn UnsignedMulHigh64(u: usize, v: usize) -> usize {
    let u0 = u & 0xFFFFFFFF;
    let u1 = u >> 32;
    let v0 = v & 0xFFFFFFFF;
    let v1 = v >> 32;
    let w0 = u0.wrapping_mul(v0);
    let t = u1.wrapping_mul(v0).wrapping_add(w0 >> 32);
    let mut w1 = t & 0xFFFFFFFF;
    let w2 = t >> 32;
    w1 = u0.wrapping_mul(v1).wrapping_add(w1);
    u1.wrapping_mul(v1).wrapping_add(w2).wrapping_add(w1 >> 32)
}

pub unsafe fn UnsignedMulHigh32(lhs: u32, rhs: u32) -> u32 {
    let value = (lhs as usize).wrapping_mul(rhs as usize);
    (value >> 32) as u32
}

pub unsafe fn SignedMulHighAndAdd32(lhs: i32, rhs: i32, acc: i32) -> i32 {
    base_bit_cast_T_144_2b5b3::<u32, i32>(
        &base_bit_cast_T_144_2b5b3::<i32, u32>(&raw const acc)
            .wrapping_add(base_bit_cast_T_144_2b5b3::<i32, u32>(&SignedMulHigh32(lhs, rhs))),
    )
}

pub unsafe fn SignedDiv32(lhs: i32, rhs: i32) -> i32 {
    if rhs == 0 {
        return 0;
    }
    if rhs == -1 {
        return if lhs == i32::MIN { lhs } else { lhs.wrapping_neg() };
    }
    rt::div(lhs, rhs)
}

pub unsafe fn SignedDiv64(lhs: isize, rhs: isize) -> isize {
    if rhs == 0 {
        return 0;
    }
    if rhs == -1 {
        return if lhs == isize::MIN { lhs } else { lhs.wrapping_neg() };
    }
    rt::div(lhs, rhs)
}

pub unsafe fn SignedMod32(lhs: i32, rhs: i32) -> i32 {
    if rhs == 0 || rhs == -1 {
        return 0;
    }
    rt::rem(lhs, rhs)
}

pub unsafe fn SignedMod64(lhs: isize, rhs: isize) -> isize {
    if rhs == 0 || rhs == -1 {
        return 0;
    }
    rt::rem(lhs, rhs)
}

pub unsafe fn SignedSaturatedAdd64(lhs: isize, rhs: isize) -> isize {
    // Underflow if {lhs + rhs < min}. In that case, return {min}.
    if rhs < 0 && lhs < isize::MIN.wrapping_sub(rhs) {
        return isize::MIN;
    }
    // Overflow if {lhs + rhs > max}. In that case, return {max}.
    if rhs >= 0 && lhs > isize::MAX.wrapping_sub(rhs) {
        return isize::MAX;
    }
    lhs.wrapping_add(rhs)
}

pub unsafe fn SignedSaturatedSub64(lhs: isize, rhs: isize) -> isize {
    // Underflow if {lhs - rhs < min}. In that case, return {min}.
    if rhs > 0 && lhs < isize::MIN.wrapping_add(rhs) {
        return isize::MIN;
    }
    // Overflow if {lhs - rhs > max}. In that case, return {max}.
    if rhs <= 0 && lhs > isize::MAX.wrapping_add(rhs) {
        return isize::MAX;
    }
    lhs.wrapping_sub(rhs)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn CountLeadingZeros32(value: u32) -> u32 { CountLeadingZeros_u32_32(value) }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn CountLeadingZeros64(value: usize) -> u32 { CountLeadingZeros_usize_64(value) }

/// CountTrailingZeros(value) returns the number of zero bits preceding the
/// least significant 1 bit in |value| if |value| is non-zero, otherwise it
/// returns {sizeof(T) * 8}.
/// See CountTrailingZerosNonZero for an optimized version for the case that
/// |value| is guaranteed to be non-zero.
#[inline]
pub unsafe fn CountTrailingZeros_usize_64(value: usize) -> u32 { value.trailing_zeros() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn CountTrailingZeros32(value: u32) -> u32 { CountTrailingZeros_u32_32(value) }

#[inline]
pub unsafe fn CountTrailingZeros64(value: usize) -> u32 { CountTrailingZeros_usize_64(value) }

/// Returns true iff |value| is a power of 2.
#[inline]
pub unsafe fn IsPowerOfTwo_i32(value: i32) -> bool { value > 0 && (value & value.wrapping_sub(1)) == 0 }

#[inline]
pub unsafe fn IsPowerOfTwo_usize(value: usize) -> bool { value > 0 && (value & value.wrapping_sub(1)) == 0 }

/// Identical to {CountTrailingZeros}, but only works for powers of 2.
#[inline]
pub unsafe fn WhichPowerOfTwo_usize(value: usize) -> i32 {
    if size_of::<usize>() == 8 { rt::ctzll(value as u64) } else { rt::ctz(value as u32) }
}

/// Precondition: 0 <= shift < 32
#[inline]
pub unsafe fn RotateRight32(value: u32, shift: u32) -> u32 {
    value.wrapping_shr(shift) | value.wrapping_shl(32u32.wrapping_sub(shift) & 31)
}

/// Precondition: 0 <= shift < 32
#[inline]
pub unsafe fn RotateLeft32(value: u32, shift: u32) -> u32 {
    value.wrapping_shl(shift) | value.wrapping_shr(32u32.wrapping_sub(shift) & 31)
}

/// Precondition: 0 <= shift < 64
#[inline]
pub unsafe fn RotateRight64(value: usize, shift: usize) -> usize {
    value.wrapping_shr(shift as u32) | value.wrapping_shl((64usize.wrapping_sub(shift) & 63) as u32)
}

/// Precondition: 0 <= shift < 64
#[inline]
pub unsafe fn RotateLeft64(value: usize, shift: usize) -> usize {
    value.wrapping_shl(shift as u32) | value.wrapping_shr((64usize.wrapping_sub(shift) & 63) as u32)
}

/// SignedAddOverflow32(lhs,rhs,val) performs a signed summation of |lhs| and
/// |rhs| and stores the result into the variable pointed to by |val| and
/// returns true if the signed summation resulted in an overflow.
#[inline]
pub unsafe fn SignedAddOverflow32(lhs: i32, rhs: i32, val: *mut i32) -> bool { rt::add_overflow(lhs, rhs, val) }

/// SignedSubOverflow32(lhs,rhs,val) performs a signed subtraction of |lhs| and
/// |rhs| and stores the result into the variable pointed to by |val| and
/// returns true if the signed subtraction resulted in an overflow.
#[inline]
pub unsafe fn SignedSubOverflow32(lhs: i32, rhs: i32, val: *mut i32) -> bool { rt::sub_overflow(lhs, rhs, val) }

/// SignedMulOverflow32(lhs,rhs,val) performs a signed multiplication of |lhs|
/// and |rhs| and stores the result into the variable pointed to by |val| and
/// returns true if the signed multiplication resulted in an overflow.
#[inline]
pub unsafe fn SignedMulOverflow32(lhs: i32, rhs: i32, val: *mut i32) -> bool { rt::mul_overflow(lhs, rhs, val) }

/// SignedAddOverflow64(lhs,rhs,val) performs a signed summation of |lhs| and
/// |rhs| and stores the result into the variable pointed to by |val| and
/// returns true if the signed summation resulted in an overflow.
#[inline]
pub unsafe fn SignedAddOverflow64(lhs: isize, rhs: isize, val: *mut isize) -> bool { rt::add_overflow(lhs, rhs, val) }

/// SignedSubOverflow64(lhs,rhs,val) performs a signed subtraction of |lhs| and
/// |rhs| and stores the result into the variable pointed to by |val| and
/// returns true if the signed subtraction resulted in an overflow.
#[inline]
pub unsafe fn SignedSubOverflow64(lhs: isize, rhs: isize, val: *mut isize) -> bool { rt::sub_overflow(lhs, rhs, val) }

/// SignedMulOverflow64(lhs,rhs,val) performs a signed multiplication of |lhs|
/// and |rhs| and stores the result into the variable pointed to by |val| and
/// returns true if the signed multiplication resulted in an overflow.
#[inline]
pub unsafe fn SignedMulOverflow64(lhs: isize, rhs: isize, val: *mut isize) -> bool { rt::mul_overflow(lhs, rhs, val) }

/// UnsignedAddOverflow32(lhs,rhs,val) performs an unsigned summation of |lhs|
/// and |rhs| and stores the result into the variable pointed to by |val| and
/// returns true if the unsigned summation resulted in an overflow.
#[inline]
pub unsafe fn UnsignedAddOverflow32(lhs: u32, rhs: u32, val: *mut u32) -> bool { rt::add_overflow(lhs, rhs, val) }

/// UnsignedDiv32(lhs, rhs) divides |lhs| by |rhs| and returns the quotient
/// truncated to uint32. If |rhs| is zero, then zero is returned.
#[inline]
pub unsafe fn UnsignedDiv32(lhs: u32, rhs: u32) -> u32 { if rhs != 0 { rt::div(lhs, rhs) } else { 0 } }

/// UnsignedDiv64(lhs, rhs) divides |lhs| by |rhs| and returns the quotient
/// truncated to uint64. If |rhs| is zero, then zero is returned.
#[inline]
pub unsafe fn UnsignedDiv64(lhs: usize, rhs: usize) -> usize { if rhs != 0 { rt::div(lhs, rhs) } else { 0 } }

/// UnsignedMod32(lhs, rhs) divides |lhs| by |rhs| and returns the remainder
/// truncated to uint32. If |rhs| is zero, then zero is returned.
#[inline]
pub unsafe fn UnsignedMod32(lhs: u32, rhs: u32) -> u32 { if rhs != 0 { rt::rem(lhs, rhs) } else { 0 } }

/// UnsignedMod64(lhs, rhs) divides |lhs| by |rhs| and returns the remainder
/// truncated to uint64. If |rhs| is zero, then zero is returned.
#[inline]
pub unsafe fn UnsignedMod64(lhs: usize, rhs: usize) -> usize { if rhs != 0 { rt::rem(lhs, rhs) } else { 0 } }
