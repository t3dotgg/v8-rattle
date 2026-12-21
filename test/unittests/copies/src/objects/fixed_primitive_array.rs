// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/fixed-primitive-array-inl.h

use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase, TrustedByteArray};
use rt::{Place as _, Ptr, Text as _};

impl PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase> {
    #[inline]
    // DCHECK(is_in_bounds(index));
    pub unsafe fn get(&self, index: i32) -> u8 { *self.derived().values().cast::<u8>().offset(index as isize) }
}
