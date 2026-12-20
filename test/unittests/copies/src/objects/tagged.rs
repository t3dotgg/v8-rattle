// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged.h

use crate::include::v8_internal::{kHeapObjectTag, kWeakHeapObjectTag};
use crate::src::objects::tagged::{
    Tagged_6c12, Tagged_ClearedWeakValue, Tagged_HeapObject, Tagged_ReadOnly_HeapObject,
    Tagged_Union_FixedArray_ByteArray, Tagged_Weak_HeapObject,
};
use crate::src::objects::tagged_impl::TaggedImpl;

impl Tagged_Weak_HeapObject {
    /// Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn new_ClearedWeakValue(other: Tagged_ClearedWeakValue) -> Self {
        Self { base: TaggedImpl::<0, usize>::new_T(other.base.ptr()) }
    }
}

impl Tagged_ReadOnly_HeapObject {
    #[inline(always)]
    pub unsafe fn internal_new_usize_555a8(ptr: usize) -> Self {
        Self { base: Tagged_HeapObject::new_usize(ptr), _of: std::marker::PhantomData }
    }
}

/// Convert a (maybe) weak reference to T into a strong reference to T.
#[inline]
pub unsafe fn MakeStrong_b80c(value: Tagged_6c12) -> Tagged_Union_FixedArray_ByteArray {
    // Clearing the weak tag bit would clobber Smi payload bit 1 under 31-bit Smi
    // tagging.
    Tagged_Union_FixedArray_ByteArray::internal_new_usize_eb8cf(
        value.base.ptr() & (!kWeakHeapObjectTag | kHeapObjectTag) as usize,
    )
}

#[inline]
pub unsafe fn MakeStrong_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> Tagged_HeapObject {
    // Clearing the weak tag bit would clobber Smi payload bit 1 under 31-bit Smi
    // tagging.
    Tagged_HeapObject::new_usize(value.base.ptr() & (!kWeakHeapObjectTag | kHeapObjectTag) as usize)
}
