// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/bit-field-group.h

use crate::src::base::bit_field::BitField_bool_0_1;
use crate::src::objects::bit_field_group::internal_BitFieldGroup_Flags_u32_9da9f;

impl internal_BitFieldGroup_Flags_u32_9da9f {
    #[inline]
    pub unsafe fn get_BitField_bool_0_1(self) -> bool { BitField_bool_0_1::decode(self.value_) }
}
