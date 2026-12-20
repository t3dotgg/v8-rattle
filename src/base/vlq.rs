// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vlq.h

use crate::lib::vector::VectorWasmType;
use crate::src::deoptimizer::frame_translation_builder::SignedOperandWriteVLQClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::vlq::VLQEncodeClosure;

pub const CONTINUE_SHIFT: u32 = 7;

pub const CONTINUE_BIT: u32 = (1i32 << CONTINUE_SHIFT) as u32;

pub const DATA_MASK: u32 = CONTINUE_BIT - 1;

/// Encodes an unsigned value using variable-length encoding and stores it using
/// the passed process_byte function.
#[inline]
pub unsafe fn vlq_encode_unsigned<Function: Copy>(process_byte: *mut Function, mut value: u32)
where
    Function: Call,
{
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
                    <Function as Call>::call(process_byte, (value | CONTINUE_BIT) as u8);
                    value >>= CONTINUE_SHIFT;
                }
                <Function as Call>::call(process_byte, (value | CONTINUE_BIT) as u8);
                value >>= CONTINUE_SHIFT;
            }
            <Function as Call>::call(process_byte, (value | CONTINUE_BIT) as u8);
            value >>= CONTINUE_SHIFT;
        }
        <Function as Call>::call(process_byte, (value | CONTINUE_BIT) as u8);
        value >>= CONTINUE_SHIFT;
    }
    // The last value written doesn't need a continuation bit.
    <Function as Call>::call(process_byte, value as u8);
}

#[inline]
pub unsafe fn vlq_encode_unsigned_write_vlq_closure(process_byte: *mut SignedOperandWriteVLQClosure, mut value: u32) {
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
                    SignedOperandWriteVLQClosure::call(process_byte, (value | CONTINUE_BIT) as u8);
                    value >>= CONTINUE_SHIFT;
                }
                SignedOperandWriteVLQClosure::call(process_byte, (value | CONTINUE_BIT) as u8);
                value >>= CONTINUE_SHIFT;
            }
            SignedOperandWriteVLQClosure::call(process_byte, (value | CONTINUE_BIT) as u8);
            value >>= CONTINUE_SHIFT;
        }
        SignedOperandWriteVLQClosure::call(process_byte, (value | CONTINUE_BIT) as u8);
        value >>= CONTINUE_SHIFT;
    }
    // The last value written doesn't need a continuation bit.
    SignedOperandWriteVLQClosure::call(process_byte, value as u8);
}

#[inline]
pub unsafe fn vlq_convert_to_unsigned(value: i32) -> u32 {
    // This wouldn't handle MIN_INT correctly if it ever encountered it.
    let is_negative = value < 0;
    // Encode sign in least significant bit.
    let bits = ((if is_negative { value.wrapping_neg() } else { value } << 1) | is_negative as i32) as u32;
    bits
}

/// Encodes value using variable-length encoding and stores it using the passed
/// process_byte function.
#[inline]
pub unsafe fn vlq_encode(process_byte: *mut SignedOperandWriteVLQClosure, value: i32) {
    let bits = vlq_convert_to_unsigned(value);
    vlq_encode_unsigned_write_vlq_closure(process_byte, bits);
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, value: u8);
}

#[cfg(feature = "unittests")]
impl Call for VLQEncodeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, value: u8) { VLQEncodeClosure::call(this, value) }
}

/// Wrapper of vlq_encode_unsigned for std::vector backed storage containers.
#[inline]
pub unsafe fn vlq_encode_unsigned_u8(data: *mut VectorWasmType, value: u32) {
    vlq_encode_unsigned::<VLQEncodeUnsignedClosure>(&mut VLQEncodeUnsignedClosure { data }, value);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQEncodeUnsignedClosure {
    pub data: *mut VectorWasmType,
}

impl VLQEncodeUnsignedClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, value: u8) { VectorWasmType::push_back_3((*this).data, value); }
}

impl Call for VLQEncodeUnsignedClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, value: u8) { VLQEncodeUnsignedClosure::call(this, value) }
}

/// Decodes a variable-length encoded unsigned value from bytes returned by
/// successive calls to the given function.
#[inline]
pub unsafe fn vlq_decode_unsigned<GetNextFunction: Copy>(get_next: *mut GetNextFunction) -> u32
where
    GetNextFunction: Call_2,
{
    let mut cur_byte = <GetNextFunction as Call_2>::call(get_next);
    // Single byte fast path; no need to mask.
    if cur_byte as u32 <= DATA_MASK {
        return cur_byte as u32;
    }
    let mut bits = cur_byte as u32 & DATA_MASK;
    let mut shift = CONTINUE_SHIFT as i32;
    while shift <= 32 {
        cur_byte = <GetNextFunction as Call_2>::call(get_next);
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
pub unsafe fn vlq_decode_unsigned_str(mut data_start: *const u8, mut index: *mut i32) -> u32 {
    vlq_decode_unsigned::<VLQDecodeUnsignedClosure>(&mut VLQDecodeUnsignedClosure {
        data_start: &raw mut data_start,
        index: &raw mut index,
    })
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQDecodeUnsignedClosure {
    pub data_start: *mut *const u8,
    pub index: *mut *mut i32,
}

impl VLQDecodeUnsignedClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> u8 {
        *(*(*this).data_start).offset({
            let v = **(*this).index;
            **(*this).index = v.wrapping_add(1);
            v
        } as isize)
    }
}

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self) -> u8;
}

impl Call_2 for VLQDecodeUnsignedClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> u8 { VLQDecodeUnsignedClosure::call(this) }
}

/// Decodes a variable-length encoded value stored in contiguous memory starting
/// at data_start + index, updating index to where the next encoded value starts.
#[inline]
pub unsafe fn vlq_decode(data_start: *const u8, index: *mut i32) -> i32 {
    let bits = vlq_decode_unsigned_str(data_start, index);
    let is_negative = (bits & 1) == 1;
    let result = (bits >> 1) as i32;
    if is_negative { -result } else { result }
}
