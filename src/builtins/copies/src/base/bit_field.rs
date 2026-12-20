// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bit-field.h

use crate::src::base::bit_field::{
    BitField_ElementsKind_9_8, BitField_Kind_17_3, BitField_u32_0_8, BitField_u32_20_11, BitField_u32_6_10,
    BitField_u32_6_25, base_kShift_185f4, base_kShift_195f7, base_kShift_1b599, base_kShift_2d3a5, base_kShift_45334,
    base_kSize_a890c, base_kSize_b896d, base_kSize_d26d7, base_kSize_e7461,
};

impl BitField_u32_0_8 {
    pub const base_kMask_d61aa: u32 = (1 << base_kShift_185f4 << base_kSize_a890c) - (1 << base_kShift_185f4);
}

impl BitField_u32_20_11 {
    pub const base_kMask_7e9d4: u32 = (1 << base_kShift_195f7 << base_kSize_d26d7) - (1 << base_kShift_195f7);
}

impl BitField_u32_6_10 {
    pub const base_kMask_f88c1: u32 = (1 << base_kShift_1b599 << base_kSize_e7461) - (1 << base_kShift_1b599);
}

impl BitField_u32_6_25 {
    pub const base_kMask_f1623: u32 = (1 << base_kShift_1b599 << Self::base_kSize_66040) - (1 << base_kShift_1b599);
}

impl BitField_ElementsKind_9_8 {
    pub const base_kMask_084b7: u32 = (1 << base_kShift_2d3a5 << base_kSize_a890c) - (1 << base_kShift_2d3a5);
}

impl BitField_Kind_17_3 {
    pub const base_kMask_7c6a8: u32 = (1 << base_kShift_45334 << base_kSize_b896d) - (1 << base_kShift_45334);
}
