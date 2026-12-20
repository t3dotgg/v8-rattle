// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bit-field.h

use crate::src::base::bit_field::{BitField_u32_3_3, base_kShift_26d4c, base_kSize_b896d};

impl BitField_u32_3_3 {
    pub const base_kMask_ac898: u32 = (1 << base_kShift_26d4c << base_kSize_b896d) - (1 << base_kShift_26d4c);
}
