// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vlq.h

use crate::src::codegen::reloc_info::{
    RelocInfoWriter_WriteLongPCJump_Lambda, RelocIteratorBase_RelocInfo_AdvanceReadLongPCJump_Lambda,
    RelocIteratorBase_WritableRelocInfo_AdvanceReadLongPCJump_Lambda,
};
use crate::src::copies::lib::__vector::vector::vector_u8;
use crate::src::deoptimizer::frame_translation_builder::{SignedOperand_WriteVLQ_Lambda, UnsignedOperand_WriteVLQ_Lambda};

pub const kContinueShift: u32 = 7;

pub const kContinueBit: u32 = (1i32 << kContinueShift) as u32;

pub const kDataMask: u32 = kContinueBit - 1;

// Encodes an unsigned value using variable-length encoding and stores it using
// the passed process_byte function.
#[inline]
pub unsafe fn base_VLQEncodeUnsigned_Lambda_Lambda_ref_u32_23_afc6c(
    process_byte: *mut VLQEncodeUnsigned_allocator_u8_Lambda,
    mut value: u32,
) {
    // Write as many bytes as necessary to encode the value, with 7 bits of data
    // per byte (leaving space for one continuation bit).
    'write_one_byte: {
        if value < (1i32 << base_VLQEncodeUnsigned_Lambda_kDataBitsPerByte_26_dc6c6) as u32 {
            break 'write_one_byte;
        }
        'write_two_bytes: {
            if value < (1i32 << (2 * base_VLQEncodeUnsigned_Lambda_kDataBitsPerByte_26_dc6c6)) as u32 {
                break 'write_two_bytes;
            }
            'write_three_bytes: {
                if value < (1i32 << (3 * base_VLQEncodeUnsigned_Lambda_kDataBitsPerByte_26_dc6c6)) as u32 {
                    break 'write_three_bytes;
                }
                'write_four_bytes: {
                    if value < (1i32 << (4 * base_VLQEncodeUnsigned_Lambda_kDataBitsPerByte_26_dc6c6)) as u32 {
                        break 'write_four_bytes;
                    }
                    VLQEncodeUnsigned_allocator_u8_Lambda::call(process_byte, (value | kContinueBit) as u8);
                    value = value.wrapping_shr(kContinueShift);
                }
                VLQEncodeUnsigned_allocator_u8_Lambda::call(process_byte, (value | kContinueBit) as u8);
                value = value.wrapping_shr(kContinueShift);
            }
            VLQEncodeUnsigned_allocator_u8_Lambda::call(process_byte, (value | kContinueBit) as u8);
            value = value.wrapping_shr(kContinueShift);
        }
        VLQEncodeUnsigned_allocator_u8_Lambda::call(process_byte, (value | kContinueBit) as u8);
        value = value.wrapping_shr(kContinueShift);
    }
    VLQEncodeUnsigned_allocator_u8_Lambda::call(process_byte, value as u8);
}

#[inline]
pub unsafe fn base_VLQEncodeUnsigned_Lambda_Lambda_ref_u32_23_86be7(
    process_byte: *mut RelocInfoWriter_WriteLongPCJump_Lambda,
    mut value: u32,
) {
    // Write as many bytes as necessary to encode the value, with 7 bits of data
    // per byte (leaving space for one continuation bit).
    'write_one_byte: {
        if value < (1i32 << base_VLQEncodeUnsigned_Lambda_kDataBitsPerByte_26_f2c23) as u32 {
            break 'write_one_byte;
        }
        'write_two_bytes: {
            if value < (1i32 << (2 * base_VLQEncodeUnsigned_Lambda_kDataBitsPerByte_26_f2c23)) as u32 {
                break 'write_two_bytes;
            }
            'write_three_bytes: {
                if value < (1i32 << (3 * base_VLQEncodeUnsigned_Lambda_kDataBitsPerByte_26_f2c23)) as u32 {
                    break 'write_three_bytes;
                }
                'write_four_bytes: {
                    if value < (1i32 << (4 * base_VLQEncodeUnsigned_Lambda_kDataBitsPerByte_26_f2c23)) as u32 {
                        break 'write_four_bytes;
                    }
                    RelocInfoWriter_WriteLongPCJump_Lambda::call(process_byte, (value | kContinueBit) as u8);
                    value = value.wrapping_shr(kContinueShift);
                }
                RelocInfoWriter_WriteLongPCJump_Lambda::call(process_byte, (value | kContinueBit) as u8);
                value = value.wrapping_shr(kContinueShift);
            }
            RelocInfoWriter_WriteLongPCJump_Lambda::call(process_byte, (value | kContinueBit) as u8);
            value = value.wrapping_shr(kContinueShift);
        }
        RelocInfoWriter_WriteLongPCJump_Lambda::call(process_byte, (value | kContinueBit) as u8);
        value = value.wrapping_shr(kContinueShift);
    }
    RelocInfoWriter_WriteLongPCJump_Lambda::call(process_byte, value as u8);
}

#[inline]
pub unsafe fn base_VLQEncodeUnsigned_Lambda_Lambda_ref_u32_23_22ef4(
    process_byte: *mut UnsignedOperand_WriteVLQ_Lambda,
    mut value: u32,
) {
    // Write as many bytes as necessary to encode the value, with 7 bits of data
    // per byte (leaving space for one continuation bit).
    'write_one_byte: {
        if value < (1i32 << base_VLQEncodeUnsigned_Lambda_kDataBitsPerByte_26_ee622) as u32 {
            break 'write_one_byte;
        }
        'write_two_bytes: {
            if value < (1i32 << (2 * base_VLQEncodeUnsigned_Lambda_kDataBitsPerByte_26_ee622)) as u32 {
                break 'write_two_bytes;
            }
            'write_three_bytes: {
                if value < (1i32 << (3 * base_VLQEncodeUnsigned_Lambda_kDataBitsPerByte_26_ee622)) as u32 {
                    break 'write_three_bytes;
                }
                'write_four_bytes: {
                    if value < (1i32 << (4 * base_VLQEncodeUnsigned_Lambda_kDataBitsPerByte_26_ee622)) as u32 {
                        break 'write_four_bytes;
                    }
                    UnsignedOperand_WriteVLQ_Lambda::call(process_byte, (value | kContinueBit) as u8);
                    value = value.wrapping_shr(kContinueShift);
                }
                UnsignedOperand_WriteVLQ_Lambda::call(process_byte, (value | kContinueBit) as u8);
                value = value.wrapping_shr(kContinueShift);
            }
            UnsignedOperand_WriteVLQ_Lambda::call(process_byte, (value | kContinueBit) as u8);
            value = value.wrapping_shr(kContinueShift);
        }
        UnsignedOperand_WriteVLQ_Lambda::call(process_byte, (value | kContinueBit) as u8);
        value = value.wrapping_shr(kContinueShift);
    }
    UnsignedOperand_WriteVLQ_Lambda::call(process_byte, value as u8);
}

#[inline]
pub unsafe fn base_VLQEncodeUnsigned_Lambda_Lambda_ref_u32_23_f1b46(
    process_byte: *mut SignedOperand_WriteVLQ_Lambda,
    mut value: u32,
) {
    // Write as many bytes as necessary to encode the value, with 7 bits of data
    // per byte (leaving space for one continuation bit).
    'write_one_byte: {
        if value < (1i32 << base_VLQEncodeUnsigned_Lambda_kDataBitsPerByte_26_bd9ae) as u32 {
            break 'write_one_byte;
        }
        'write_two_bytes: {
            if value < (1i32 << (2 * base_VLQEncodeUnsigned_Lambda_kDataBitsPerByte_26_bd9ae)) as u32 {
                break 'write_two_bytes;
            }
            'write_three_bytes: {
                if value < (1i32 << (3 * base_VLQEncodeUnsigned_Lambda_kDataBitsPerByte_26_bd9ae)) as u32 {
                    break 'write_three_bytes;
                }
                'write_four_bytes: {
                    if value < (1i32 << (4 * base_VLQEncodeUnsigned_Lambda_kDataBitsPerByte_26_bd9ae)) as u32 {
                        break 'write_four_bytes;
                    }
                    SignedOperand_WriteVLQ_Lambda::call(process_byte, (value | kContinueBit) as u8);
                    value = value.wrapping_shr(kContinueShift);
                }
                SignedOperand_WriteVLQ_Lambda::call(process_byte, (value | kContinueBit) as u8);
                value = value.wrapping_shr(kContinueShift);
            }
            SignedOperand_WriteVLQ_Lambda::call(process_byte, (value | kContinueBit) as u8);
            value = value.wrapping_shr(kContinueShift);
        }
        SignedOperand_WriteVLQ_Lambda::call(process_byte, (value | kContinueBit) as u8);
        value = value.wrapping_shr(kContinueShift);
    }
    SignedOperand_WriteVLQ_Lambda::call(process_byte, value as u8);
}

// Write as many bytes as necessary to encode the value, with 7 bits of data
// per byte (leaving space for one continuation bit).
pub const base_VLQEncodeUnsigned_Lambda_kDataBitsPerByte_26_ee622: u32 = kContinueShift;

pub const base_VLQEncodeUnsigned_Lambda_kDataBitsPerByte_26_dc6c6: u32 = kContinueShift;

pub const base_VLQEncodeUnsigned_Lambda_kDataBitsPerByte_26_f2c23: u32 = kContinueShift;

pub const base_VLQEncodeUnsigned_Lambda_kDataBitsPerByte_26_bd9ae: u32 = kContinueShift;

#[inline]
pub unsafe fn VLQConvertToUnsigned(value: i32) -> u32 {
    let is_negative: bool = value < 0;
    // Encode sign in least significant bit.
    let bits: u32 = (if is_negative { value.wrapping_neg() } else { value } << 1) as u32 | is_negative as u32;
    bits
}

// Encodes value using variable-length encoding and stores it using the passed
// process_byte function.
#[inline]
pub unsafe fn VLQEncode_Lambda(process_byte: *mut SignedOperand_WriteVLQ_Lambda, value: i32) {
    let bits = VLQConvertToUnsigned(value);
    base_VLQEncodeUnsigned_Lambda_Lambda_ref_u32_23_f1b46(process_byte, bits);
}

// Wrapper of VLQEncodeUnsigned for std::vector backed storage containers.
#[inline]
pub unsafe fn VLQEncodeUnsigned_allocator_u8(data: *mut vector_u8, value: u32) {
    base_VLQEncodeUnsigned_Lambda_Lambda_ref_u32_23_afc6c(&mut VLQEncodeUnsigned_allocator_u8_Lambda { data }, value);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQEncodeUnsigned_allocator_u8_Lambda {
    pub data: *mut vector_u8,
}

impl VLQEncodeUnsigned_allocator_u8_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, value: u8) {
        vector_u8::__Cr_push_back_u8_ref_b487e((*this).data, &raw const value);
    }
}

// Decodes a variable-length encoded unsigned value from bytes returned by
// successive calls to the given function.
#[inline]
pub unsafe fn base_VLQDecodeUnsigned_Lambda_Lambda_ref_80_e70c9(get_next: *mut VLQDecodeUnsigned_Lambda_101) -> u32 {
    let mut cur_byte = VLQDecodeUnsigned_Lambda_101::call(get_next);
    // Single byte fast path; no need to mask.
    if cur_byte as u32 <= kDataMask {
        return cur_byte as u32;
    }
    let mut bits: u32 = cur_byte as u32 & kDataMask;
    let mut shift = kContinueShift as i32;
    while shift <= 32 {
        cur_byte = VLQDecodeUnsigned_Lambda_101::call(get_next);
        bits |= (cur_byte as u32 & kDataMask).wrapping_shl(shift as u32);
        if cur_byte as u32 <= kDataMask {
            break;
        }
        shift = (shift as u32).wrapping_add(kContinueShift) as i32;
    }
    bits
}

#[inline]
pub unsafe fn base_VLQDecodeUnsigned_Lambda_Lambda_ref_80_602f9(
    get_next: *mut RelocIteratorBase_RelocInfo_AdvanceReadLongPCJump_Lambda,
) -> u32 {
    let mut cur_byte = RelocIteratorBase_RelocInfo_AdvanceReadLongPCJump_Lambda::call(get_next);
    // Single byte fast path; no need to mask.
    if cur_byte as u32 <= kDataMask {
        return cur_byte as u32;
    }
    let mut bits: u32 = cur_byte as u32 & kDataMask;
    let mut shift = kContinueShift as i32;
    while shift <= 32 {
        cur_byte = RelocIteratorBase_RelocInfo_AdvanceReadLongPCJump_Lambda::call(get_next);
        bits |= (cur_byte as u32 & kDataMask).wrapping_shl(shift as u32);
        if cur_byte as u32 <= kDataMask {
            break;
        }
        shift = (shift as u32).wrapping_add(kContinueShift) as i32;
    }
    bits
}

#[inline]
pub unsafe fn base_VLQDecodeUnsigned_Lambda_Lambda_ref_80_e915e(
    get_next: *mut RelocIteratorBase_WritableRelocInfo_AdvanceReadLongPCJump_Lambda,
) -> u32 {
    let mut cur_byte = RelocIteratorBase_WritableRelocInfo_AdvanceReadLongPCJump_Lambda::call(get_next);
    // Single byte fast path; no need to mask.
    if cur_byte as u32 <= kDataMask {
        return cur_byte as u32;
    }
    let mut bits: u32 = cur_byte as u32 & kDataMask;
    let mut shift = kContinueShift as i32;
    while shift <= 32 {
        cur_byte = RelocIteratorBase_WritableRelocInfo_AdvanceReadLongPCJump_Lambda::call(get_next);
        bits |= (cur_byte as u32 & kDataMask).wrapping_shl(shift as u32);
        if cur_byte as u32 <= kDataMask {
            break;
        }
        shift = (shift as u32).wrapping_add(kContinueShift) as i32;
    }
    bits
}

// Decodes a variable-length encoded unsigned value stored in contiguous memory
// starting at data_start + index, updating index to where the next encoded
// value starts.
#[inline]
pub unsafe fn VLQDecodeUnsigned(mut data_start: *const u8, mut index: *mut i32) -> u32 {
    base_VLQDecodeUnsigned_Lambda_Lambda_ref_80_e70c9(&mut VLQDecodeUnsigned_Lambda_101 {
        data_start: &raw mut data_start,
        index: &raw mut index,
    })
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQDecodeUnsigned_Lambda_101 {
    pub data_start: *mut *const u8,
    pub index: *mut *mut i32,
}

impl VLQDecodeUnsigned_Lambda_101 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> u8 {
        *(*(*this).data_start).offset({
            let v_1 = **(*this).index;
            **(*this).index = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

// Decodes a variable-length encoded value stored in contiguous memory starting
// at data_start + index, updating index to where the next encoded value starts.
#[inline]
pub unsafe fn VLQDecode(data_start: *const u8, index: *mut i32) -> i32 {
    let bits = VLQDecodeUnsigned(data_start, index);
    let is_negative: bool = (bits & 1) == 1;
    let result = (bits >> 1) as i32;
    if is_negative { result.wrapping_neg() } else { result }
}
