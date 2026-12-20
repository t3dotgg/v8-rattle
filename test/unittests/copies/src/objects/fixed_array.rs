// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/fixed-array-inl.h

use crate::src::objects::fixed_array::TaggedArrayBase_ArrayList_Object_HeapObject;
use crate::src::objects::objects::SKIP_WRITE_BARRIER;
use crate::src::objects::tagged::{Tagged_Object, Tagged_Smi};

impl TaggedArrayBase_ArrayList_Object_HeapObject {
    #[inline]
    pub unsafe fn set_Object_enable_if_0(this: *mut Self, index: u32, value: Tagged_Smi) {
        Self::set(this, index, Tagged_Object::new_TaggedImpl_1_usize(value.base), SKIP_WRITE_BARRIER);
    }
}
