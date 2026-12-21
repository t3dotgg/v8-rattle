// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged.h

use crate::include::v8_internal::{HEAP_OBJECT_TAG, WEAK_HEAP_OBJECT_TAG};
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedClearedWeakValue, TaggedHeapObject, TaggedHeapObjectWeak, TaggedReadOnly,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use rt::{Place as _, Ptr, Text as _};

impl TaggedHeapObjectWeak {
    /// Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn from_cleared_weak_value(other: TaggedClearedWeakValue) -> Self {
        Self { base: TaggedImpl::with_ptr(other.ptr()) }
    }
}

impl Tagged<String> {
    /// Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn assign_internalized_string(
        &self,
        other: TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>,
    ) -> Ptr<Self> {
        *self.m() = Self::from_tagged_internalized_string(other);
        self.p()
    }
}

/// Convert a (maybe) weak reference to T into a strong reference to T.
#[inline]
pub unsafe fn make_strong(value: TaggedHeapObjectWeak) -> TaggedHeapObject {
    // Clearing the weak tag bit would clobber Smi payload bit 1 under 31-bit Smi
    // tagging.
    TaggedHeapObject::with_ptr(value.ptr() & (!WEAK_HEAP_OBJECT_TAG | HEAP_OBJECT_TAG) as usize)
}
