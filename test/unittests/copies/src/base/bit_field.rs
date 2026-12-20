// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bit-field.h

use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_13, BIT_FIELD_SHIFT_31, BIT_FIELD_SHIFT_7, BIT_FIELD_SIZE_1, BIT_FIELD_SIZE_2,
    BIT_FIELD_SIZE_3, BIT_FIELD_SIZE_8, BitFieldI32_31_2, BitFieldI32_61, BitFieldPropertyConstness1, BitFieldU32_0_1,
    BitFieldU32_13_8, BitFieldU32_7_1, BitSetComputerBool, BitSetComputerU8,
};
use crate::src::objects::property_details::PropertyConstness;

impl BitFieldI32_61 {
    /// A type U mask of bit field.  To use all bits of a type U of x bits
    /// in a bitfield without compiler warnings we have to compute 2^x
    /// without using a shift count of x in the computation.
    pub const SHIFT: i32 = 61;

    pub const MASK_I32: usize = 16140901064495857664;

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_3;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitFieldI32_31_2 {
    pub const MASK_I32: usize = (1 << BIT_FIELD_SHIFT_31 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_31);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_2;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitFieldU32_0_1 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_1;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_13_8 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_13 << BIT_FIELD_SIZE_8) - (1 << BIT_FIELD_SHIFT_13);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_8;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_7_1 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_7);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_1;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldPropertyConstness1 {
    /// Returns a type U with the bit field value updated.
    #[inline]
    pub unsafe fn update_property_constness(previous: u32, value: PropertyConstness) -> u32 {
        (previous & !Self::MASK_PROPERTY_CONSTNESS) | Self::encode_property_constness(value)
    }
}

impl BitSetComputerBool {
    pub const ITEMS_PER_WORD: i32 = 31 / 1;

    pub const MASK: i32 = (1 << 1) - 1;

    /// Extract T data for a given item from data.
    #[inline]
    pub unsafe fn decode(data: u32, item: i32) -> bool {
        (data.wrapping_shr(Self::shift_bool(item) as u32) & Self::MASK as u32) != 0
    }

    /// Return the encoding for a store of value for item in previous.
    #[inline]
    pub unsafe fn encode(previous: u32, item: i32, value: bool) -> u32 {
        let shift_value = Self::shift_bool(item);
        let value_val = Self::to_value(value);
        let set_bits = (value_val as i32).wrapping_shl(shift_value as u32);
        ((previous as i32 & !Self::MASK.wrapping_shl(shift_value as u32)) | set_bits) as u32
    }

    #[inline]
    pub unsafe fn shift_bool(item: i32) -> i32 { item % Self::ITEMS_PER_WORD }
}

impl BitSetComputerU8 {
    pub const ITEMS_PER_WORD: i32 = 8 / 2;

    pub const MASK: i32 = (1 << 2) - 1;

    #[inline]
    pub unsafe fn decode(data: u8, item: i32) -> u8 {
        ((data as i32).wrapping_shr(Self::shift::<{ Self::ITEMS_PER_WORD }>(item) as u32) & Self::MASK) as u8
    }

    #[inline]
    pub unsafe fn encode(previous: u8, item: i32, value: u8) -> u8 {
        let shift_value = Self::shift::<{ Self::ITEMS_PER_WORD }>(item);
        let value_val = Self::to_value(value);
        let set_bits = (value_val as i32).wrapping_shl(shift_value as u32);
        ((previous as i32 & !Self::MASK.wrapping_shl(shift_value as u32)) | set_bits) as u8
    }
}
