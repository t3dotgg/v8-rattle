// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/maybe-object-inl.h, src/objects/maybe-object.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::common::globals::{kClearedWeakHeapObjectLower32, kWeakHeapObjectMask};
use crate::src::common::ptr_compr::{TrustedSpaceCompressionScheme, V8HeapCompressionScheme};
use crate::src::objects::casting::Cast_925b;
use crate::src::objects::compressed_slots::CompressedHeapObjectSlot;
use crate::src::objects::slots::FullHeapObjectSlot;
use crate::src::objects::tagged::{Tagged_ClearedWeakValue, Tagged_HeapObject, Tagged_MaybeObject};
use crate::src::objects::tagged_impl::TaggedImpl_0_usize;

#[inline]
pub unsafe fn ClearedValue() -> Tagged_ClearedWeakValue {
    Tagged_ClearedWeakValue::new(V8HeapCompressionScheme::DecompressTagged(kClearedWeakHeapObjectLower32))
}

#[inline]
pub unsafe fn ClearedTrustedValue() -> Tagged_ClearedWeakValue {
    Tagged_ClearedWeakValue::new(TrustedSpaceCompressionScheme::DecompressTagged(kClearedWeakHeapObjectLower32))
}

#[inline]
pub unsafe fn UpdateHeapObjectReferenceSlot_CompressedHeapObjectSlot(
    slot: CompressedHeapObjectSlot,
    value: Tagged_HeapObject,
) {
    let old_value: usize = slot.op_deref().base.ptr();
    let new_value: usize = value.base.ptr();
    slot.store(Cast_925b(
        Tagged_MaybeObject::new_usize(new_value | (old_value & kWeakHeapObjectMask)),
        SourceLocation::CurrentIfDebug(),
    ));
}

#[inline]
pub unsafe fn UpdateHeapObjectReferenceSlot_FullHeapObjectSlot(slot: FullHeapObjectSlot, value: Tagged_HeapObject) {
    let old_value: usize = slot.op_deref().base.ptr();
    let new_value: usize = value.base.ptr();
    slot.store(Cast_925b(
        Tagged_MaybeObject::new_usize(new_value | (old_value & kWeakHeapObjectMask)),
        SourceLocation::CurrentIfDebug(),
    ));
}

// Cleared weak value with unset upper part, i.e. which does not belong to
// any particular pointer compression cage.
pub const kClearedWeakValue: Tagged_ClearedWeakValue = Tagged_ClearedWeakValue { base: TaggedImpl_0_usize { ptr_: 3 } };
