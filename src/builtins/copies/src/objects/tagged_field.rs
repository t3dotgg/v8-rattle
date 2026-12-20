// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged-field-inl.h, src/objects/tagged-field.h

use crate::src::objects::tagged::{Tagged_ClearedWeakValue, Tagged_MaybeObject};
use crate::src::objects::tagged_field::{TaggedMember_MaybeObject, TaggedMember_Number, TaggedMember_String_};
use crate::src::objects::tagged_impl::TaggedImpl_0_u32;

impl TaggedMember_MaybeObject {
    #[inline]
    pub unsafe fn ctor_Tagged_ClearedWeakValue(this: *mut Self, value: Tagged_ClearedWeakValue) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_MaybeObject::new_ClearedWeakValue(value));
    }
}

impl TaggedMember_String_ {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TaggedImpl_0_u32::new() } }
}

impl TaggedMember_Number {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TaggedImpl_0_u32::new() } }
}
