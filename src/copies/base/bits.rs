// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bits.h

use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// count_population(value) returns the number of bits set in |value|.
#[inline]
pub unsafe fn count_population_u8(value: u8) -> u32 {
    (if size_of::<u8>() == 8 { rt::popcountll(value as u64) } else { rt::popcount(value as u32) }) as u32
}

#[inline]
pub unsafe fn count_population_u32(value: u32) -> u32 {
    (if size_of::<u32>() == 8 { rt::popcountll(value as u64) } else { rt::popcount(value) }) as u32
}

#[inline]
pub unsafe fn count_population_usize(value: usize) -> u32 {
    (if size_of::<usize>() == 8 { rt::popcountll(value as u64) } else { rt::popcount(value as u32) }) as u32
}

#[inline]
pub unsafe fn count_population_u16(value: u16) -> u32 {
    (if size_of::<u16>() == 8 { rt::popcountll(value as u64) } else { rt::popcount(value as u32) }) as u32
}

/// reverse_bytes(value) returns |value| in reverse byte order.
pub unsafe fn reverse_bytes_u32(mut value: u32) -> u32 {
    let mut result: u32 = 0;
    for _ in 0..size_of::<u32>() as u32 {
        result = (result << 8) | (value & 0xff);
        value >>= 8;
    }
    result
}

pub unsafe fn reverse_bytes_usize(mut value: usize) -> usize {
    let mut result: usize = 0;
    for _ in 0..size_of::<usize>() as u32 {
        result = (result << 8) | (value & 0xff);
        value >>= 8;
    }
    result
}

#[inline]
pub unsafe fn unsigned(value: isize) -> usize { value as usize }

/// count_leading_zeros(value) returns the number of zero bits following the most
/// significant 1 bit in |value| if |value| is non-zero, otherwise it returns
/// {sizeof(T) * 8}.
#[inline]
pub unsafe fn count_leading_zeros_u8(value: u8) -> u32 { value.leading_zeros() }

#[inline]
pub unsafe fn count_leading_zeros_u32(value: u32) -> u32 { value.leading_zeros() }

#[inline]
pub unsafe fn count_leading_zeros_usize(value: usize) -> u32 { value.leading_zeros() }

#[inline]
pub unsafe fn count_leading_zeros_u16(value: u16) -> u32 { value.leading_zeros() }

/// The number of leading zeros for a positive number,
/// the number of leading ones for a negative number.
#[inline]
pub unsafe fn count_leading_sign_bits(value: isize) -> u32 {
    if value < 0 { count_leading_zeros_usize(!unsigned(value)) } else { count_leading_zeros_usize(unsigned(value)) }
}

/// count_trailing_zeros(value) returns the number of zero bits preceding the
/// least significant 1 bit in |value| if |value| is non-zero, otherwise it
/// returns {sizeof(T) * 8}.
/// See count_trailing_zeros_non_zero for an optimized version for the case that
/// |value| is guaranteed to be non-zero.
#[inline]
pub unsafe fn count_trailing_zeros_i32(value: i32) -> u32 { value.trailing_zeros() }

#[inline]
pub unsafe fn count_trailing_zeros_isize(value: isize) -> u32 { value.trailing_zeros() }

#[inline]
pub unsafe fn count_trailing_zeros_u8(value: u8) -> u32 { value.trailing_zeros() }

#[inline]
pub unsafe fn count_trailing_zeros_u32(value: u32) -> u32 { value.trailing_zeros() }

/// count_trailing_zeros_non_zero(value) returns the number of zero bits preceding
/// the least significant 1 bit in |value| if |value| is non-zero, otherwise the
/// behavior is undefined.
/// See count_trailing_zeros for an alternative version that allows |value| == 0.
#[inline]
// DCHECK_NE(0, value);
pub unsafe fn count_trailing_zeros_non_zero_i8(value: i8) -> u32 { rt::ctz(value as u32) as u32 }

#[inline]
// DCHECK_NE(0, value);
pub unsafe fn count_trailing_zeros_non_zero_u32(value: u32) -> u32 { rt::ctz(value) as u32 }

#[inline]
// DCHECK_NE(0, value);
pub unsafe fn count_trailing_zeros_non_zero_usize(value: usize) -> u32 { rt::ctzll(value as u64) as u32 }

#[inline]
// DCHECK_NE(0, value);
pub unsafe fn count_trailing_zeros_non_zero_u16(value: u16) -> u32 { rt::ctz(value as u32) as u32 }

/// Returns true iff |value| is a power of 2.
#[inline]
pub unsafe fn is_power_of_two_isize(value: isize) -> bool { value > 0 && (value & (value - 1)) == 0 }

#[inline]
pub unsafe fn is_power_of_two_u32(value: u32) -> bool { value > 0 && (value & (value - 1)) == 0 }

#[inline]
pub unsafe fn is_power_of_two_trusted_pointer_tag(value: TrustedPointerTag) -> bool {
    value > 0 && (value as i32 & (value as i32 - 1)) == 0
}

/// Identical to {count_trailing_zeros}, but only works for powers of 2.
#[inline]
pub unsafe fn which_power_of_two_i32(value: i32) -> i32 {
    // DCHECK(is_power_of_two(value));
    if size_of::<i32>() == 8 { rt::ctzll(value as u64) } else { rt::ctz(value as u32) }
}

#[inline]
pub unsafe fn which_power_of_two_isize(value: isize) -> i32 {
    // DCHECK(is_power_of_two(value));
    if size_of::<isize>() == 8 { rt::ctzll(value as u64) } else { rt::ctz(value as u32) }
}

#[inline]
pub unsafe fn which_power_of_two_u32(value: u32) -> i32 {
    // DCHECK(is_power_of_two(value));
    if size_of::<u32>() == 8 { rt::ctzll(value as u64) } else { rt::ctz(value) }
}

/// Clear the LSB of a value using Brian Kernighan's method.
#[inline]
pub unsafe fn clear_lsb(value: u32) -> i32 { (value & value.wrapping_sub(1)) as i32 }
