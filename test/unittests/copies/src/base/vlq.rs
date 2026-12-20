// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vlq.h

use crate::src::base::vlq::{VLQConvertToUnsigned, kContinueBit, kContinueShift};
use crate::src::copies::lib::__vector::vector::vector_u8;

// Encodes an unsigned value using variable-length encoding and stores it using
// the passed process_byte function.
#[inline]
pub unsafe fn VLQEncodeUnsigned_Lambda(process_byte: *mut VLQEncode_allocator_u8_Lambda, mut value: u32) {
    // Write as many bytes as necessary to encode the value, with 7 bits of data
    // per byte (leaving space for one continuation bit).
    'write_one_byte: {
        if value < (1i32 << VLQEncodeUnsigned_Lambda_kDataBitsPerByte) as u32 {
            break 'write_one_byte;
        }
        'write_two_bytes: {
            if value < (1i32 << (2 * VLQEncodeUnsigned_Lambda_kDataBitsPerByte)) as u32 {
                break 'write_two_bytes;
            }
            'write_three_bytes: {
                if value < (1i32 << (3 * VLQEncodeUnsigned_Lambda_kDataBitsPerByte)) as u32 {
                    break 'write_three_bytes;
                }
                'write_four_bytes: {
                    if value < (1i32 << (4 * VLQEncodeUnsigned_Lambda_kDataBitsPerByte)) as u32 {
                        break 'write_four_bytes;
                    }
                    VLQEncode_allocator_u8_Lambda::call(process_byte, (value | kContinueBit) as u8);
                    value = value.wrapping_shr(kContinueShift);
                }
                VLQEncode_allocator_u8_Lambda::call(process_byte, (value | kContinueBit) as u8);
                value = value.wrapping_shr(kContinueShift);
            }
            VLQEncode_allocator_u8_Lambda::call(process_byte, (value | kContinueBit) as u8);
            value = value.wrapping_shr(kContinueShift);
        }
        VLQEncode_allocator_u8_Lambda::call(process_byte, (value | kContinueBit) as u8);
        value = value.wrapping_shr(kContinueShift);
    }
    VLQEncode_allocator_u8_Lambda::call(process_byte, value as u8);
}

// Write as many bytes as necessary to encode the value, with 7 bits of data
// per byte (leaving space for one continuation bit).
pub const VLQEncodeUnsigned_Lambda_kDataBitsPerByte: u32 = kContinueShift;

// Encodes value using variable-length encoding and stores it using the passed
// process_byte function.
#[inline]
pub unsafe fn VLQEncode_Lambda(process_byte: *mut VLQEncode_allocator_u8_Lambda, value: i32) {
    let bits = VLQConvertToUnsigned(value);
    VLQEncodeUnsigned_Lambda(process_byte, bits);
}

// Wrapper of VLQEncode for std::vector backed storage containers.
#[inline]
pub unsafe fn VLQEncode_allocator_u8(data: *mut vector_u8, value: i32) {
    VLQEncode_Lambda(&mut VLQEncode_allocator_u8_Lambda { data }, value);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQEncode_allocator_u8_Lambda {
    pub data: *mut vector_u8,
}

impl VLQEncode_allocator_u8_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, value: u8) {
        vector_u8::__Cr_push_back_u8_ref_b487e((*this).data, &raw const value);
    }
}
