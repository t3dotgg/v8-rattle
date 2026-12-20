// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/fixed-primitive-array-inl.h

use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase_TrustedByteArray_4388, TrustedByteArray};

impl PrimitiveArrayBase_TrustedByteArray_4388 {
    #[inline]
    pub unsafe fn internal_get_i32_const_a63a4(this: *const Self, index: i32) -> u8 {
        *(TrustedByteArray::values_const(Self::derived_const(this)) as *const u8).offset(index as isize)
    }
}
