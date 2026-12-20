// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged-impl.h

use crate::include::v8_internal::{kHeapObjectTagMask, kWeakHeapObjectTag};
use crate::src::objects::tagged_impl::TaggedImpl_0_usize;

impl TaggedImpl_0_usize {
    // Returns true if this tagged value is a strong pointer to a HeapObject, or a
    // Smi.
    #[inline]
    pub unsafe fn IsStrongOrSmi(self) -> bool {
        !Self::kCanBeWeak || (self.ptr_ as u32 as isize & kHeapObjectTagMask) != kWeakHeapObjectTag as isize
    }
}
