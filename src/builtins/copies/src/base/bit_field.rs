// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bit-field.h

use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_17, BIT_FIELD_SHIFT_20, BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_9, BIT_FIELD_SIZE_10,
    BIT_FIELD_SIZE_11, BIT_FIELD_SIZE_3, BIT_FIELD_SIZE_8, BitField,
};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::property_details::RepresentationKind;
use rt::{Place as _, Ptr, Text as _};

impl BitField<u32, 0, 8, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_8) - (1 << BIT_FIELD_SHIFT_0);
}

impl BitField<u32, 20, 11, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_20 << BIT_FIELD_SIZE_11) - (1 << BIT_FIELD_SHIFT_20);
}

impl BitField<u32, 6, 10, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_10) - (1 << BIT_FIELD_SHIFT_6);
}

impl BitField<u32, 6, 25, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_6 << Self::SIZE) - (1 << BIT_FIELD_SHIFT_6);
}

impl BitField<ElementsKind, 9, 8> {
    pub const MASK_ELEMENTS_KIND: u32 = (1 << BIT_FIELD_SHIFT_9 << BIT_FIELD_SIZE_8) - (1 << BIT_FIELD_SHIFT_9);
}

impl BitField<RepresentationKind, 17, 3> {
    pub const MASK_REPRESENTATION_KIND: u32 = (1 << BIT_FIELD_SHIFT_17 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_17);
}
