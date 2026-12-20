// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bit-field.h

use crate::src::base::bit_field::{
    BitField_PropertyConstness_1_1, BitField_u32_0_8, to_value_bool, to_value_i32, to_value_u32, to_value_u8,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::objects::property_details::PropertyConstness;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_31_2_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_61_3_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_0_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_13_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_7_1 {
    pub _empty: u8,
}

impl BitField_i32_31_2_usize {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_61_3_usize {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_u32_0_1 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_13_8 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_7_1 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_i32_31_2_usize {
    // A type U mask of bit field.  To use all bits of a type U of x bits
    // in a bitfield without compiler warnings we have to compute 2^x
    // without using a shift count of x in the computation.
    pub const kShift: i32 = 31;
}

impl BitField_i32_61_3_usize {
    pub const kShift: i32 = 61;
}

impl BitField_u32_0_1 {
    pub const kShift: i32 = 0;
}

impl BitField_u32_13_8 {
    pub const kShift: i32 = 13;
}

impl BitField_u32_7_1 {
    pub const kShift: i32 = 7;
}

impl BitField_i32_31_2_usize {
    pub const kSize: i32 = 2;
}

impl BitField_i32_61_3_usize {
    pub const kSize: i32 = 3;
}

impl BitField_u32_0_1 {
    pub const kSize: i32 = 1;
}

impl BitField_u32_13_8 {
    pub const kSize: i32 = 8;
}

impl BitField_u32_7_1 {
    pub const kSize: i32 = 1;
}

impl BitField_i32_31_2_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_61_3_usize {
    pub const kMask: usize = 16140901064495857664;
}

impl BitField_u32_0_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_13_8 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_7_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_31_2_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_i32_61_3_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_u32_0_1 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_13_8 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_7_1 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_31_2_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_i32_61_3_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_u32_0_1 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_13_8 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_7_1 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_31_2_usize {
    // Tells whether the provided value fits into the bit field.
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as usize & !Self::kMax) == 0 }
}

impl BitField_i32_61_3_usize {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as usize & !Self::kMax) == 0 }
}

impl BitField_u32_0_1 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_13_8 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_7_1 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_i32_31_2_usize {
    // Returns a type U with the bit field value encoded.
    #[inline]
    pub unsafe fn encode(value: i32) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_61_3_usize {
    #[inline]
    pub unsafe fn encode(value: i32) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_0_1 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_13_8 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_7_1 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_PropertyConstness_1_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: PropertyConstness) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_i32_31_2_usize {
    // Extracts the bit field from the value.
    #[inline]
    pub unsafe fn decode(value: usize) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_61_3_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_u32_0_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_0_8 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_13_8 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_7_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

// ----------------------------------------------------------------------------
// BitSetComputer is a help template for encoding and decoding information for
// a variable number of items in an array.
//
// To encode boolean data in a smi array you would use:
//  using BoolComputer = BitSetComputer<bool, 1, kSmiValueSize, uint32_t>;
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitSetComputer_bool_1_31_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitSetComputer_u8_2_8_u8 {
    pub _empty: u8,
}

impl BitSetComputer_bool_1_31_u32 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitSetComputer_u8_2_8_u8 {
    #[inline]
    pub unsafe fn to_value(value: u8) -> u8 { to_value_u8(value) }
}

impl BitSetComputer_bool_1_31_u32 {
    pub const kItemsPerWord: i32 = 31 / 1;
}

impl BitSetComputer_u8_2_8_u8 {
    pub const kItemsPerWord: i32 = 8 / 2;
}

impl BitSetComputer_bool_1_31_u32 {
    pub const kMask: i32 = (1 << 1) - 1;
}

impl BitSetComputer_u8_2_8_u8 {
    pub const kMask: i32 = (1 << 2) - 1;
}

impl BitSetComputer_bool_1_31_u32 {
    // The number of array elements required to embed T information for each item.
    #[inline]
    pub unsafe fn word_count(items: i32) -> i32 {
        if items == 0 {
            return 0;
        }
        (items.wrapping_sub(1) / Self::kItemsPerWord).wrapping_add(1)
    }
}

impl BitSetComputer_u8_2_8_u8 {
    #[inline]
    pub unsafe fn word_count(items: i32) -> i32 {
        if items == 0 {
            return 0;
        }
        (items.wrapping_sub(1) / Self::kItemsPerWord).wrapping_add(1)
    }
}

impl BitSetComputer_bool_1_31_u32 {
    // The array index to look at for item.
    #[inline]
    pub unsafe fn index(base_index: i32, item: i32) -> i32 { base_index.wrapping_add(item / Self::kItemsPerWord) }
}

impl BitSetComputer_u8_2_8_u8 {
    #[inline]
    pub unsafe fn index(base_index: i32, item: i32) -> i32 { base_index.wrapping_add(item / Self::kItemsPerWord) }
}

impl BitSetComputer_bool_1_31_u32 {
    // Extract T data for a given item from data.
    #[inline]
    pub unsafe fn decode(data: u32, item: i32) -> bool {
        (data.wrapping_shr(Self::shift(item) as u32) & Self::kMask as u32) != 0
    }
}

impl BitSetComputer_u8_2_8_u8 {
    #[inline]
    pub unsafe fn decode(data: u8, item: i32) -> u8 {
        ((data as i32).wrapping_shr(Self::shift(item) as u32) & Self::kMask) as u8
    }
}

impl BitSetComputer_bool_1_31_u32 {
    // Return the encoding for a store of value for item in previous.
    #[inline]
    pub unsafe fn encode(previous: u32, item: i32, value: bool) -> u32 {
        let shift_value = Self::shift(item);
        let value_val = Self::to_value(value);
        let set_bits: i32 = (value_val as i32).wrapping_shl(shift_value as u32);
        (previous & !Self::kMask.wrapping_shl(shift_value as u32) as u32) | set_bits as u32
    }
}

impl BitSetComputer_u8_2_8_u8 {
    #[inline]
    pub unsafe fn encode(previous: u8, item: i32, value: u8) -> u8 {
        let shift_value = Self::shift(item);
        let value_val = Self::to_value(value);
        let set_bits: i32 = (value_val as i32).wrapping_shl(shift_value as u32);
        ((previous as i32 & !Self::kMask.wrapping_shl(shift_value as u32)) | set_bits) as u8
    }
}

impl BitSetComputer_bool_1_31_u32 {
    #[inline]
    pub unsafe fn shift(item: i32) -> i32 { item % Self::kItemsPerWord }
}

impl BitSetComputer_u8_2_8_u8 {
    #[inline]
    pub unsafe fn shift(item: i32) -> i32 { (item % Self::kItemsPerWord).wrapping_mul(2) }
}
