// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bit-field.h

use crate::src::base::bit_field::{
    BitField_i32_31_2_usize, BitField_i32_61_3_usize, BitField_u32_0_1, BitField_u32_13_8, BitField_u32_7_1,
    BitSetComputer_bool_1_31_u32, BitSetComputer_u8_2_8_u8, base_kShift_0b8df, base_kShift_185f4, base_kShift_6949d,
    base_kShift_b0fcb, base_kSize_617bb, base_kSize_94ecc, base_kSize_a890c, base_kSize_b896d,
};

impl BitField_i32_61_3_usize {
    /// A type U mask of bit field.  To use all bits of a type U of x bits
    /// in a bitfield without compiler warnings we have to compute 2^x
    /// without using a shift count of x in the computation.
    pub const base_kShift_e74dd: i32 = 61;

    pub const base_kMask_495e4: usize = 16140901064495857664;

    pub const base_kNumValues_f943f: usize = 1 << base_kSize_b896d;

    pub const base_kMax_c4aec: usize = Self::base_kNumValues_f943f - 1;
}

impl BitField_i32_31_2_usize {
    pub const base_kMask_948dd: usize = (1 << base_kShift_b0fcb << base_kSize_94ecc) - (1 << base_kShift_b0fcb);

    pub const base_kNumValues_818b7: usize = 1 << base_kSize_94ecc;

    pub const base_kMax_90b3b: usize = Self::base_kNumValues_818b7 - 1;
}

impl BitField_u32_0_1 {
    pub const base_kMask_c9bac: u32 = (1 << base_kShift_185f4 << base_kSize_617bb) - (1 << base_kShift_185f4);

    pub const base_kNumValues_fb180: u32 = 1 << base_kSize_617bb;

    pub const base_kMax_675ed: u32 = Self::base_kNumValues_fb180 - 1;
}

impl BitField_u32_13_8 {
    pub const base_kMask_4a1db: u32 = (1 << base_kShift_6949d << base_kSize_a890c) - (1 << base_kShift_6949d);

    pub const base_kNumValues_ae29c: u32 = 1 << base_kSize_a890c;

    pub const base_kMax_45905: u32 = Self::base_kNumValues_ae29c - 1;
}

impl BitField_u32_7_1 {
    pub const base_kMask_f0891: u32 = (1 << base_kShift_0b8df << base_kSize_617bb) - (1 << base_kShift_0b8df);

    pub const base_kNumValues_efb1e: u32 = 1 << base_kSize_617bb;

    pub const base_kMax_614c4: u32 = Self::base_kNumValues_efb1e - 1;
}

impl BitSetComputer_bool_1_31_u32 {
    pub const base_kItemsPerWord_77970: i32 = 31 / 1;

    pub const base_kMask_781d0: i32 = (1 << 1) - 1;

    /// Extract T data for a given item from data.
    #[inline]
    pub unsafe fn base_decode_u32_i32_dd6d0(data: u32, item: i32) -> bool {
        (data.wrapping_shr(Self::base_shift_i32_330ae(item) as u32) & Self::base_kMask_781d0 as u32) != 0
    }

    /// Return the encoding for a store of value for item in previous.
    #[inline]
    pub unsafe fn encode_u32_i32_bool(previous: u32, item: i32, value: bool) -> u32 {
        let shift_value = Self::base_shift_i32_330ae(item);
        let value_val = Self::to_value(value);
        let set_bits = (value_val as i32).wrapping_shl(shift_value as u32);
        ((previous as i32 & !Self::base_kMask_781d0.wrapping_shl(shift_value as u32)) | set_bits) as u32
    }

    #[inline]
    pub unsafe fn base_shift_i32_330ae(item: i32) -> i32 { item % Self::base_kItemsPerWord_77970 }
}

impl BitSetComputer_u8_2_8_u8 {
    pub const base_kItemsPerWord_4df94: i32 = 8 / 2;

    pub const base_kMask_fef12: i32 = (1 << 2) - 1;

    #[inline]
    pub unsafe fn decode(data: u8, item: i32) -> u8 {
        ((data as i32).wrapping_shr(Self::base_shift_i32_13325::<{ Self::base_kItemsPerWord_4df94 }>(item) as u32)
            & Self::base_kMask_fef12) as u8
    }

    #[inline]
    pub unsafe fn encode(previous: u8, item: i32, value: u8) -> u8 {
        let shift_value = Self::base_shift_i32_13325::<{ Self::base_kItemsPerWord_4df94 }>(item);
        let value_val = Self::to_value(value);
        let set_bits = (value_val as i32).wrapping_shl(shift_value as u32);
        ((previous as i32 & !Self::base_kMask_fef12.wrapping_shl(shift_value as u32)) | set_bits) as u8
    }
}
