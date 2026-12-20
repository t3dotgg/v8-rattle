// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged-field-inl.h

use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::objects::tagged::{TaggedClearedWeakValue, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::MaybeObject;

impl TaggedMember<MaybeObject> {
    #[inline]
    pub unsafe fn construct_from_cleared_weak_value(this: *mut Self, value: TaggedClearedWeakValue) {
        *(this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>) =
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::new();
        Self::store_no_write_barrier::<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>(this, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_cleared_weak_value(value));
    }
}
