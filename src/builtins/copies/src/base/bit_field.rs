// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bit-field.h

use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_17, BIT_FIELD_SHIFT_20, BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_9, BIT_FIELD_SIZE_10,
    BIT_FIELD_SIZE_11, BIT_FIELD_SIZE_3, BIT_FIELD_SIZE_8, BitFieldElementsKind9, BitFieldRepresentationKind,
    BitFieldU32_0_8, BitFieldU32_20, BitFieldU32_6_10, BitFieldU32_6_25,
};

impl BitFieldU32_0_8 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_8) - (1 << BIT_FIELD_SHIFT_0);
}

impl BitFieldU32_20 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_20 << BIT_FIELD_SIZE_11) - (1 << BIT_FIELD_SHIFT_20);
}

impl BitFieldU32_6_10 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_10) - (1 << BIT_FIELD_SHIFT_6);
}

impl BitFieldU32_6_25 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_6 << Self::SIZE) - (1 << BIT_FIELD_SHIFT_6);
}

impl BitFieldElementsKind9 {
    pub const MASK_ELEMENTS_KIND: u32 = (1 << BIT_FIELD_SHIFT_9 << BIT_FIELD_SIZE_8) - (1 << BIT_FIELD_SHIFT_9);
}

impl BitFieldRepresentationKind {
    pub const MASK_REPRESENTATION_KIND: u32 = (1 << BIT_FIELD_SHIFT_17 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_17);
}
