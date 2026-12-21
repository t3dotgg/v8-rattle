// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vlq.h

use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

pub const CONTINUE_SHIFT: u32 = 7;

pub const CONTINUE_BIT: u32 = (1i32 << CONTINUE_SHIFT) as u32;

pub const DATA_MASK: u32 = CONTINUE_BIT - 1;

/// Encodes an unsigned value using variable-length encoding and stores it using
/// the passed process_byte function.
#[inline]
pub unsafe fn vlq_encode_unsigned(process_byte: impl Fn(u8) + Copy, mut value: u32) {
    // Write as many bytes as necessary to encode the value, with 7 bits of data
    // per byte (leaving space for one continuation bit).
    'write_one_byte: {
        if value < (1i32 << CONTINUE_SHIFT) as u32 {
            break 'write_one_byte;
        }
        'write_two_bytes: {
            if value < (1i32 << (2 * CONTINUE_SHIFT)) as u32 {
                break 'write_two_bytes;
            }
            'write_three_bytes: {
                if value < (1i32 << (3 * CONTINUE_SHIFT)) as u32 {
                    break 'write_three_bytes;
                }
                'write_four_bytes: {
                    if value < (1i32 << (4 * CONTINUE_SHIFT)) as u32 {
                        break 'write_four_bytes;
                    }
                    process_byte((value | CONTINUE_BIT) as u8);
                    value >>= CONTINUE_SHIFT;
                }
                process_byte((value | CONTINUE_BIT) as u8);
                value >>= CONTINUE_SHIFT;
            }
            process_byte((value | CONTINUE_BIT) as u8);
            value >>= CONTINUE_SHIFT;
        }
        process_byte((value | CONTINUE_BIT) as u8);
        value >>= CONTINUE_SHIFT;
    }
    // The last value written doesn't need a continuation bit.
    process_byte(value as u8);
}

#[inline]
pub unsafe fn vlq_encode_unsigned_2(process_byte: impl Fn(u8) -> Ptr<u8> + Copy, mut value: u32) {
    // Write as many bytes as necessary to encode the value, with 7 bits of data
    // per byte (leaving space for one continuation bit).
    'write_one_byte: {
        if value < (1i32 << CONTINUE_SHIFT) as u32 {
            break 'write_one_byte;
        }
        'write_two_bytes: {
            if value < (1i32 << (2 * CONTINUE_SHIFT)) as u32 {
                break 'write_two_bytes;
            }
            'write_three_bytes: {
                if value < (1i32 << (3 * CONTINUE_SHIFT)) as u32 {
                    break 'write_three_bytes;
                }
                'write_four_bytes: {
                    if value < (1i32 << (4 * CONTINUE_SHIFT)) as u32 {
                        break 'write_four_bytes;
                    }
                    process_byte((value | CONTINUE_BIT) as u8);
                    value >>= CONTINUE_SHIFT;
                }
                process_byte((value | CONTINUE_BIT) as u8);
                value >>= CONTINUE_SHIFT;
            }
            process_byte((value | CONTINUE_BIT) as u8);
            value >>= CONTINUE_SHIFT;
        }
        process_byte((value | CONTINUE_BIT) as u8);
        value >>= CONTINUE_SHIFT;
    }
    // The last value written doesn't need a continuation bit.
    process_byte(value as u8);
}

#[inline]
pub unsafe fn vlq_convert_to_unsigned(value: i32) -> u32 {
    // This wouldn't handle MIN_INT correctly if it ever encountered it.
    rt::dcheck!(value != i32::MIN);
    let is_negative = value < 0;
    // Encode sign in least significant bit.
    let bits = ((if is_negative { value.wrapping_neg() } else { value } << 1) | is_negative as i32) as u32;
    bits
}

/// Encodes value using variable-length encoding and stores it using the passed
/// process_byte function.
#[inline]
pub unsafe fn vlq_encode(process_byte: impl Fn(u8) -> Ptr<u8> + Copy, value: i32) {
    let bits = vlq_convert_to_unsigned(value);
    vlq_encode_unsigned_2(process_byte, bits);
}

/// Wrapper of vlq_encode_unsigned for std::vector backed storage containers.
#[inline]
pub unsafe fn vlq_encode_unsigned_u8(data: Ptr<vector<u8, allocator<u8>>>, value: u32) {
    vlq_encode_unsigned(
        move |value: u8| {
            data.push_back_copy(value);
        },
        value,
    );
}

/// Decodes a variable-length encoded unsigned value from bytes returned by
/// successive calls to the given function.
#[inline]
pub unsafe fn vlq_decode_unsigned(get_next: impl Fn() -> u8 + Copy) -> u32 {
    let mut cur_byte: u8 = get_next();
    // Single byte fast path; no need to mask.
    if cur_byte as u32 <= DATA_MASK {
        return cur_byte as u32;
    }
    let mut bits = cur_byte as u32 & DATA_MASK;
    let mut shift = CONTINUE_SHIFT as i32;
    while shift <= 32 {
        cur_byte = get_next();
        bits |= (cur_byte as u32 & DATA_MASK).wrapping_shl(shift as u32);
        if cur_byte as u32 <= DATA_MASK {
            break;
        }
        shift = shift.wrapping_add(CONTINUE_SHIFT as i32);
    }
    bits
}

/// Decodes a variable-length encoded unsigned value stored in contiguous memory
/// starting at data_start + index, updating index to where the next encoded
/// value starts.
#[inline]
pub unsafe fn vlq_decode_unsigned_str(data_start: Ptr<u8>, index: Ptr<i32>) -> u32 {
    vlq_decode_unsigned(move || -> u8 {
        let v = *index;
        *index.m() = v.wrapping_add(1);
        *data_start.offset(v as isize)
    })
}

/// Decodes a variable-length encoded value stored in contiguous memory starting
/// at data_start + index, updating index to where the next encoded value starts.
#[inline]
pub unsafe fn vlq_decode(data_start: Ptr<u8>, index: Ptr<i32>) -> i32 {
    let bits = vlq_decode_unsigned_str(data_start, index);
    let is_negative = (bits & 1) == 1;
    let result = (bits >> 1) as i32;
    if is_negative { -result } else { result }
}
