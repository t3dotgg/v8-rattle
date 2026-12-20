// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bits.h

use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;

/// CountPopulation(value) returns the number of bits set in |value|.
#[inline]
pub unsafe fn CountPopulation_u8(value: u8) -> u32 {
    (if size_of::<u8>() == 8 { rt::popcountll(value as u64) } else { rt::popcount(value as u32) }) as u32
}

#[inline]
pub unsafe fn CountPopulation_u32(value: u32) -> u32 {
    (if size_of::<u32>() == 8 { rt::popcountll(value as u64) } else { rt::popcount(value) }) as u32
}

#[inline]
pub unsafe fn CountPopulation_usize(value: usize) -> u32 {
    (if size_of::<usize>() == 8 { rt::popcountll(value as u64) } else { rt::popcount(value as u32) }) as u32
}

#[inline]
pub unsafe fn CountPopulation_u16(value: u16) -> u32 {
    (if size_of::<u16>() == 8 { rt::popcountll(value as u64) } else { rt::popcount(value as u32) }) as u32
}

/// ReverseBytes(value) returns |value| in reverse byte order.
pub unsafe fn ReverseBytes_u32(mut value: u32) -> u32 {
    let mut result: u32 = 0;
    for _ in 0..size_of::<u32>() as u32 {
        result = (result << 8) | (value & 0xff);
        value >>= 8;
    }
    result
}

pub unsafe fn ReverseBytes_usize(mut value: usize) -> usize {
    let mut result: usize = 0;
    for _ in 0..size_of::<usize>() as u32 {
        result = (result << 8) | (value & 0xff);
        value >>= 8;
    }
    result
}

#[inline]
pub unsafe fn Unsigned_isize(value: isize) -> usize { value as usize }

/// CountLeadingZeros(value) returns the number of zero bits following the most
/// significant 1 bit in |value| if |value| is non-zero, otherwise it returns
/// {sizeof(T) * 8}.
#[inline]
pub unsafe fn CountLeadingZeros_u8_8(value: u8) -> u32 { value.leading_zeros() }

#[inline]
pub unsafe fn CountLeadingZeros_u32_32(value: u32) -> u32 { value.leading_zeros() }

#[inline]
pub unsafe fn CountLeadingZeros_usize_64(value: usize) -> u32 { value.leading_zeros() }

#[inline]
pub unsafe fn CountLeadingZeros_u16_16(value: u16) -> u32 { value.leading_zeros() }

/// The number of leading zeros for a positive number,
/// the number of leading ones for a negative number.
#[inline]
pub unsafe fn CountLeadingSignBits_isize(value: isize) -> u32 {
    if value < 0 {
        CountLeadingZeros_usize_64(!Unsigned_isize(value))
    } else {
        CountLeadingZeros_usize_64(Unsigned_isize(value))
    }
}

/// CountTrailingZeros(value) returns the number of zero bits preceding the
/// least significant 1 bit in |value| if |value| is non-zero, otherwise it
/// returns {sizeof(T) * 8}.
/// See CountTrailingZerosNonZero for an optimized version for the case that
/// |value| is guaranteed to be non-zero.
#[inline]
pub unsafe fn CountTrailingZeros_i32_32(value: i32) -> u32 { value.trailing_zeros() }

#[inline]
pub unsafe fn CountTrailingZeros_isize_64(value: isize) -> u32 { value.trailing_zeros() }

#[inline]
pub unsafe fn CountTrailingZeros_u8_8(value: u8) -> u32 { value.trailing_zeros() }

#[inline]
pub unsafe fn CountTrailingZeros_u32_32(value: u32) -> u32 { value.trailing_zeros() }

/// CountTrailingZerosNonZero(value) returns the number of zero bits preceding
/// the least significant 1 bit in |value| if |value| is non-zero, otherwise the
/// behavior is undefined.
/// See CountTrailingZeros for an alternative version that allows |value| == 0.
#[inline]
pub unsafe fn CountTrailingZerosNonZero_i8_8(value: i8) -> u32 { rt::ctz(value as u32) as u32 }

#[inline]
pub unsafe fn CountTrailingZerosNonZero_u32_32(value: u32) -> u32 { rt::ctz(value) as u32 }

#[inline]
pub unsafe fn CountTrailingZerosNonZero_usize_64(value: usize) -> u32 { rt::ctzll(value as u64) as u32 }

#[inline]
pub unsafe fn CountTrailingZerosNonZero_u16_16(value: u16) -> u32 { rt::ctz(value as u32) as u32 }

/// Returns true iff |value| is a power of 2.
#[inline]
pub unsafe fn IsPowerOfTwo_isize(value: isize) -> bool { value > 0 && (value & value.wrapping_sub(1)) == 0 }

#[inline]
pub unsafe fn IsPowerOfTwo_u32(value: u32) -> bool { value > 0 && (value & value.wrapping_sub(1)) == 0 }

#[inline]
pub unsafe fn IsPowerOfTwo_TrustedPointerTag(value: TrustedPointerTag) -> bool {
    value > 0 && (value as i32 & (value as i32).wrapping_sub(1)) == 0
}

/// Identical to {CountTrailingZeros}, but only works for powers of 2.
#[inline]
pub unsafe fn WhichPowerOfTwo_i32(value: i32) -> i32 {
    if size_of::<i32>() == 8 { rt::ctzll(value as u64) } else { rt::ctz(value as u32) }
}

#[inline]
pub unsafe fn WhichPowerOfTwo_isize(value: isize) -> i32 {
    if size_of::<isize>() == 8 { rt::ctzll(value as u64) } else { rt::ctz(value as u32) }
}

#[inline]
pub unsafe fn WhichPowerOfTwo_u32(value: u32) -> i32 {
    if size_of::<u32>() == 8 { rt::ctzll(value as u64) } else { rt::ctz(value) }
}

/// Clear the LSB of a value using Brian Kernighan's method.
#[inline]
pub unsafe fn ClearLsb_u32(value: u32) -> i32 { (value & value.wrapping_sub(1)) as i32 }
