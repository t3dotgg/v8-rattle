// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged-field-inl.h

use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::objects::tagged::{TaggedClearedWeakValue, TaggedMaybeObject};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::UnionHeapObject;

impl TaggedMember<UnionHeapObject> {
    #[inline]
    pub unsafe fn construct_from_cleared_weak_value(this: *mut Self, value: TaggedClearedWeakValue) {
        *(this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>) =
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::new();
        Self::store_no_write_barrier::<TaggedMaybeObject>(
            this,
            TaggedMaybeObject::from_tagged_cleared_weak_value(value),
        );
    }
}
