// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/bit-field-group.h

use crate::src::base::bit_field::{BitField_bool_2_1, BitField_bool_4_1};
use crate::src::objects::bit_field_group::internal_BitFieldGroup_Flags_u32_f38a5;
use crate::src::objects::name::Symbol_Flags;

impl internal_BitFieldGroup_Flags_u32_f38a5 {
    #[inline]
    pub unsafe fn with_BitField_bool_2_1(self, value: bool) -> Symbol_Flags {
        Symbol_Flags::new(BitField_bool_2_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_4_1(self, value: bool) -> Symbol_Flags {
        Symbol_Flags::new(BitField_bool_4_1::update(self.value_, value))
    }
}
