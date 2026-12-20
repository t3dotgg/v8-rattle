// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged.h

use crate::include::v8_internal::{HEAP_OBJECT_TAG, WEAK_HEAP_OBJECT_TAG};
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedClearedWeakValue, TaggedHeapObject, TaggedHeapObjectWeak, TaggedReadOnly,
};
use crate::src::objects::tagged_impl::TaggedImpl;

impl TaggedHeapObjectWeak {
    /// Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn from_cleared_weak_value(other: TaggedClearedWeakValue) -> Self {
        Self { base: TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::with_ptr(other.base.ptr()) }
    }
}

impl Tagged<String> {
    /// Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn assign_internalized_string(
        this: *mut Self,
        other: TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>,
    ) -> *mut Self {
        *this = Self::from_tagged_internalized_string(other);
        this
    }
}

/// Convert a (maybe) weak reference to T into a strong reference to T.
#[inline]
pub unsafe fn make_strong(value: TaggedHeapObjectWeak) -> TaggedHeapObject {
    // Clearing the weak tag bit would clobber Smi payload bit 1 under 31-bit Smi
    // tagging.
    TaggedHeapObject::with_ptr(value.base.ptr() & (!WEAK_HEAP_OBJECT_TAG | HEAP_OBJECT_TAG) as usize)
}
