// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/maybe-object-inl.h, src/objects/maybe-object.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::common::globals::{kClearedWeakHeapObjectLower32, kWeakHeapObjectMask};
use crate::src::common::ptr_compr::{MainCage, TrustedCage, V8HeapCompressionSchemeImpl};
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_e3679;
use crate::src::objects::compressed_slots::CompressedHeapObjectSlot;
use crate::src::objects::slots::FullHeapObjectSlot;
use crate::src::objects::tagged::{Tagged_ClearedWeakValue, Tagged_HeapObject, Tagged_MaybeObject};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{HeapObjectReference, MaybeObject};

// Include the non-inl header before the rest of the headers.

/// Returns cleared weak value belonging to main or trusted pointer compression
/// cage. This is useful for ensuring that a cleared value does not accidentally
/// leak into another pointer compression cage.
#[inline]
pub unsafe fn ClearedValue() -> Tagged_ClearedWeakValue {
    Tagged_ClearedWeakValue::new(V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(
        kClearedWeakHeapObjectLower32,
    ))
}

#[inline]
pub unsafe fn ClearedTrustedValue() -> Tagged_ClearedWeakValue {
    Tagged_ClearedWeakValue::new(V8HeapCompressionSchemeImpl::<TrustedCage>::internal_DecompressTagged_u32_72e3b(
        kClearedWeakHeapObjectLower32,
    ))
}

#[inline]
pub unsafe fn UpdateHeapObjectReferenceSlot_CompressedHeapObjectSlot(
    slot: CompressedHeapObjectSlot,
    value: Tagged_HeapObject,
) {
    let old_value = slot.op_deref().base.ptr();
    let new_value = value.base.ptr();
    slot.store(internal_Cast_T_SourceLocation_520_e3679::<MaybeObject, HeapObjectReference>(
        Tagged_MaybeObject::internal_new_usize_ac83d(new_value | (old_value & kWeakHeapObjectMask)),
        SourceLocation::CurrentIfDebug(),
    ));
}

#[inline]
pub unsafe fn UpdateHeapObjectReferenceSlot_FullHeapObjectSlot(slot: FullHeapObjectSlot, value: Tagged_HeapObject) {
    let old_value = slot.op_deref().base.ptr();
    let new_value = value.base.ptr();
    slot.store(internal_Cast_T_SourceLocation_520_e3679::<MaybeObject, HeapObjectReference>(
        Tagged_MaybeObject::internal_new_usize_ac83d(new_value | (old_value & kWeakHeapObjectMask)),
        SourceLocation::CurrentIfDebug(),
    ));
}

/// Cleared weak value with unset upper part, i.e. which does not belong to
/// any particular pointer compression cage.
pub const kClearedWeakValue: Tagged_ClearedWeakValue =
    Tagged_ClearedWeakValue { base: TaggedImpl::<0, usize> { ptr_: 3 } };
