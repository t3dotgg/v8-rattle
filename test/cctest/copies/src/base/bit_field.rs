// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bit-field.h

use crate::src::base::bit_field::{BIT_FIELD_SHIFT_3, BIT_FIELD_SIZE_3, BitField};
use rt::{Place as _, Ptr, Text as _};

impl BitField<u32, 3, 3, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_3);
}
