// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/maybe-object-inl.h, src/objects/maybe-object.h

use crate::src::common::globals::{CLEARED_WEAK_HEAP_OBJECT_LOWER32, HeapObjectReferenceType, WEAK_HEAP_OBJECT_MASK};
use crate::src::common::ptr_compr::{TrustedSpaceCompressionScheme, V8HeapCompressionScheme};
use crate::src::heap::scavenger::UpdateHeapObjectReferenceSlot;
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::CompressedHeapObjectSlot;
use crate::src::objects::slots::FullHeapObjectSlot;
use crate::src::objects::tagged::{TaggedClearedWeakValue, TaggedHeapObject, TaggedUnion};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{HeapObjectReference, MaybeObject};

/// Cleared weak value with unset upper part, i.e. which does not belong to
/// any particular pointer compression cage.
pub const CLEARED_WEAK_VALUE: TaggedClearedWeakValue =
    TaggedClearedWeakValue { base: TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize> { ptr: 3 } };

// Include the non-inl header before the rest of the headers.

/// Returns cleared weak value belonging to main or trusted pointer compression
/// cage. This is useful for ensuring that a cleared value does not accidentally
/// leak into another pointer compression cage.
#[inline]
pub unsafe fn cleared_value() -> TaggedClearedWeakValue {
    TaggedClearedWeakValue::new(V8HeapCompressionScheme::decompress_tagged(CLEARED_WEAK_HEAP_OBJECT_LOWER32))
}

#[inline]
pub unsafe fn cleared_trusted_value() -> TaggedClearedWeakValue {
    TaggedClearedWeakValue::new(TrustedSpaceCompressionScheme::decompress_tagged(CLEARED_WEAK_HEAP_OBJECT_LOWER32))
}

#[inline]
pub unsafe fn update_heap_object_reference_slot_compressed_heap_object_slot(
    slot: CompressedHeapObjectSlot,
    value: TaggedHeapObject,
) {
    let old_value = slot.deref().base.ptr();
    let new_value = value.base.ptr();
    slot.store(cast::<
        TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        HeapObjectReference,
        MaybeObject,
    >(
        TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::with_ptr(
            new_value | (old_value & WEAK_HEAP_OBJECT_MASK),
        ),
    ));
}

#[inline]
pub unsafe fn update_heap_object_reference_slot_full_heap_object_slot(
    slot: FullHeapObjectSlot,
    value: TaggedHeapObject,
) {
    let old_value = slot.deref().base.ptr();
    let new_value = value.base.ptr();
    slot.store(cast::<
        TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        HeapObjectReference,
        MaybeObject,
    >(
        TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::with_ptr(
            new_value | (old_value & WEAK_HEAP_OBJECT_MASK),
        ),
    ));
}

rt::forward!(CompressedHeapObjectSlot as UpdateHeapObjectReferenceSlot: update_heap_object_reference_slot(slot: Self, value: TaggedHeapObject) = update_heap_object_reference_slot_compressed_heap_object_slot);
rt::forward!(FullHeapObjectSlot as UpdateHeapObjectReferenceSlot: update_heap_object_reference_slot(slot: Self, value: TaggedHeapObject) = update_heap_object_reference_slot_full_heap_object_slot);
