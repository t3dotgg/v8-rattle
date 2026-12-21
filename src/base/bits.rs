// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bits.cc, src/base/bits.h

use crate::src::base::macros::bit_cast;
#[cfg(feature = "v8")]
use crate::src::copies::base::bits::{count_leading_zeros_u32, count_leading_zeros_usize, count_trailing_zeros_u32};
use rt::{Place as _, Ptr, Text as _};

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn count_leading_zeros32(value: u32) -> u32 { count_leading_zeros_u32(value) }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn count_leading_zeros64(value: usize) -> u32 { count_leading_zeros_usize(value) }

/// count_trailing_zeros(value) returns the number of zero bits preceding the
/// least significant 1 bit in |value| if |value| is non-zero, otherwise it
/// returns {sizeof(T) * 8}.
/// See count_trailing_zeros_non_zero for an optimized version for the case that
/// |value| is guaranteed to be non-zero.
#[inline]
pub unsafe fn count_trailing_zeros(value: usize) -> u32 { value.trailing_zeros() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn count_trailing_zeros32(value: u32) -> u32 { count_trailing_zeros_u32(value) }

#[inline]
pub unsafe fn count_trailing_zeros64(value: usize) -> u32 { count_trailing_zeros(value) }

/// Returns true iff |value| is a power of 2.
#[inline]
pub unsafe fn is_power_of_two_i32(value: i32) -> bool { value > 0 && (value & (value - 1)) == 0 }

#[inline]
pub unsafe fn is_power_of_two_usize(value: usize) -> bool { value > 0 && (value & (value - 1)) == 0 }

/// Identical to {count_trailing_zeros}, but only works for powers of 2.
#[inline]
pub unsafe fn which_power_of_two(value: usize) -> i32 {
    // DCHECK(is_power_of_two(value));
    if size_of::<usize>() == 8 { rt::ctzll(value as u64) } else { rt::ctz(value as u32) }
}

/// Precondition: 0 <= shift < 32
#[inline]
pub unsafe fn rotate_right32(value: u32, shift: u32) -> u32 {
    value.wrapping_shr(shift) | value.wrapping_shl(32u32.wrapping_sub(shift) & 31)
}

/// Precondition: 0 <= shift < 32
#[inline]
pub unsafe fn rotate_left32(value: u32, shift: u32) -> u32 {
    value.wrapping_shl(shift) | value.wrapping_shr(32u32.wrapping_sub(shift) & 31)
}

/// Precondition: 0 <= shift < 64
#[inline]
pub unsafe fn rotate_right64(value: usize, shift: usize) -> usize {
    value.wrapping_shr(shift as u32) | value.wrapping_shl((64usize.wrapping_sub(shift) & 63) as u32)
}

/// Precondition: 0 <= shift < 64
#[inline]
pub unsafe fn rotate_left64(value: usize, shift: usize) -> usize {
    value.wrapping_shl(shift as u32) | value.wrapping_shr((64usize.wrapping_sub(shift) & 63) as u32)
}

/// signed_add_overflow32(lhs,rhs,val) performs a signed summation of |lhs| and
/// |rhs| and stores the result into the variable pointed to by |val| and
/// returns true if the signed summation resulted in an overflow.
#[inline]
pub unsafe fn signed_add_overflow32(lhs: i32, rhs: i32, val: Ptr<i32>) -> bool { rt::add_overflow(lhs, rhs, val) }

/// signed_sub_overflow32(lhs,rhs,val) performs a signed subtraction of |lhs| and
/// |rhs| and stores the result into the variable pointed to by |val| and
/// returns true if the signed subtraction resulted in an overflow.
#[inline]
pub unsafe fn signed_sub_overflow32(lhs: i32, rhs: i32, val: Ptr<i32>) -> bool { rt::sub_overflow(lhs, rhs, val) }

/// signed_mul_overflow32(lhs,rhs,val) performs a signed multiplication of |lhs|
/// and |rhs| and stores the result into the variable pointed to by |val| and
/// returns true if the signed multiplication resulted in an overflow.
#[inline]
pub unsafe fn signed_mul_overflow32(lhs: i32, rhs: i32, val: Ptr<i32>) -> bool { rt::mul_overflow(lhs, rhs, val) }

/// signed_add_overflow64(lhs,rhs,val) performs a signed summation of |lhs| and
/// |rhs| and stores the result into the variable pointed to by |val| and
/// returns true if the signed summation resulted in an overflow.
#[inline]
pub unsafe fn signed_add_overflow64(lhs: isize, rhs: isize, val: Ptr<isize>) -> bool { rt::add_overflow(lhs, rhs, val) }

/// signed_sub_overflow64(lhs,rhs,val) performs a signed subtraction of |lhs| and
/// |rhs| and stores the result into the variable pointed to by |val| and
/// returns true if the signed subtraction resulted in an overflow.
#[inline]
pub unsafe fn signed_sub_overflow64(lhs: isize, rhs: isize, val: Ptr<isize>) -> bool { rt::sub_overflow(lhs, rhs, val) }

/// signed_mul_overflow64(lhs,rhs,val) performs a signed multiplication of |lhs|
/// and |rhs| and stores the result into the variable pointed to by |val| and
/// returns true if the signed multiplication resulted in an overflow.
#[inline]
pub unsafe fn signed_mul_overflow64(lhs: isize, rhs: isize, val: Ptr<isize>) -> bool { rt::mul_overflow(lhs, rhs, val) }

/// unsigned_add_overflow32(lhs,rhs,val) performs an unsigned summation of |lhs|
/// and |rhs| and stores the result into the variable pointed to by |val| and
/// returns true if the unsigned summation resulted in an overflow.
#[inline]
pub unsafe fn unsigned_add_overflow32(lhs: u32, rhs: u32, val: Ptr<u32>) -> bool { rt::add_overflow(lhs, rhs, val) }

/// unsigned_div32(lhs, rhs) divides |lhs| by |rhs| and returns the quotient
/// truncated to uint32. If |rhs| is zero, then zero is returned.
#[inline]
pub unsafe fn unsigned_div32(lhs: u32, rhs: u32) -> u32 { if rhs != 0 { lhs / rhs } else { 0 } }

/// unsigned_div64(lhs, rhs) divides |lhs| by |rhs| and returns the quotient
/// truncated to uint64. If |rhs| is zero, then zero is returned.
#[inline]
pub unsafe fn unsigned_div64(lhs: usize, rhs: usize) -> usize { if rhs != 0 { lhs / rhs } else { 0 } }

/// unsigned_mod32(lhs, rhs) divides |lhs| by |rhs| and returns the remainder
/// truncated to uint32. If |rhs| is zero, then zero is returned.
#[inline]
pub unsafe fn unsigned_mod32(lhs: u32, rhs: u32) -> u32 { if rhs != 0 { lhs % rhs } else { 0 } }

/// unsigned_mod64(lhs, rhs) divides |lhs| by |rhs| and returns the remainder
/// truncated to uint64. If |rhs| is zero, then zero is returned.
#[inline]
pub unsafe fn unsigned_mod64(lhs: usize, rhs: usize) -> usize { if rhs != 0 { lhs % rhs } else { 0 } }

pub unsafe fn signed_mul_high32(lhs: i32, rhs: i32) -> i32 {
    let value = lhs as isize * rhs as isize;
    bit_cast(Ptr::to(&mut ((bit_cast::<usize, _>(value.p()) >> 32) as u32)))
}

/// The algorithm used is described in section 8.2 of
///   Hacker's Delight, by Henry S. Warren, Jr.
/// It assumes that a right shift on a signed integer is an arithmetic shift.
pub unsafe fn signed_mul_high64(u: isize, v: isize) -> isize {
    let u0 = (u & 0xFFFFFFFF) as usize;
    let u1 = u >> 32;
    let v0 = (v & 0xFFFFFFFF) as usize;
    let v1 = v >> 32;
    let w0 = u0 * v0;
    let t = (u1 as usize).wrapping_mul(v0).wrapping_add(w0 >> 32) as isize;
    let mut w1 = t & 0xFFFFFFFF;
    let w2 = t >> 32;
    w1 = (u0 as isize).wrapping_mul(v1).wrapping_add(w1);
    u1 * v1 + w2 + (w1 >> 32)
}

/// The algorithm used is described in section 8.2 of
///   Hacker's Delight, by Henry S. Warren, Jr.
pub unsafe fn unsigned_mul_high64(u: usize, v: usize) -> usize {
    let u0 = u & 0xFFFFFFFF;
    let u1 = u >> 32;
    let v0 = v & 0xFFFFFFFF;
    let v1 = v >> 32;
    let w0 = u0 * v0;
    let t = u1 * v0 + (w0 >> 32);
    let mut w1 = t & 0xFFFFFFFF;
    let w2 = t >> 32;
    w1 = (u0 * v1).wrapping_add(w1);
    u1 * v1 + w2 + (w1 >> 32)
}

pub unsafe fn unsigned_mul_high32(lhs: u32, rhs: u32) -> u32 {
    let value = lhs as usize * rhs as usize;
    (value >> 32) as u32
}

pub unsafe fn signed_mul_high_and_add32(lhs: i32, rhs: i32, acc: i32) -> i32 {
    bit_cast(Ptr::to(
        &mut bit_cast::<u32, _>(acc.p()).wrapping_add(bit_cast::<u32, _>(Ptr::to(&mut signed_mul_high32(lhs, rhs)))),
    ))
}

pub unsafe fn signed_div32(lhs: i32, rhs: i32) -> i32 {
    if rhs == 0 {
        return 0;
    }
    if rhs == -1 {
        return if lhs == i32::MIN { lhs } else { lhs.wrapping_neg() };
    }
    rt::div(lhs, rhs)
}

pub unsafe fn signed_div64(lhs: isize, rhs: isize) -> isize {
    if rhs == 0 {
        return 0;
    }
    if rhs == -1 {
        return if lhs == isize::MIN { lhs } else { lhs.wrapping_neg() };
    }
    rt::div(lhs, rhs)
}

pub unsafe fn signed_mod32(lhs: i32, rhs: i32) -> i32 {
    if rhs == 0 || rhs == -1 {
        return 0;
    }
    rt::rem(lhs, rhs)
}

pub unsafe fn signed_mod64(lhs: isize, rhs: isize) -> isize {
    if rhs == 0 || rhs == -1 {
        return 0;
    }
    rt::rem(lhs, rhs)
}

pub unsafe fn signed_saturated_add64(lhs: isize, rhs: isize) -> isize {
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

pub unsafe fn signed_saturated_sub64(lhs: isize, rhs: isize) -> isize {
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
