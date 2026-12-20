// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bit-field.h

use crate::src::base::bit_field::{
    BitField_ElementsKind_9_8, BitField_Kind_17_3, BitField_u32_0_8, BitField_u32_20_11, BitField_u32_6_10,
    BitField_u32_6_25, BitField_usize_8_24,
};

impl BitField_ElementsKind_9_8 {
    pub const kSize: i32 = 8;
}

impl BitField_Kind_17_3 {
    pub const kSize: i32 = 3;
}

impl BitField_u32_0_8 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_20_11 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_6_10 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_6_25 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_usize_8_24 {
    pub const kMask: u32 = 0xffffff00;
}

impl BitField_ElementsKind_9_8 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Kind_17_3 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}
