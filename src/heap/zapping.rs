// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/zapping.cc, src/heap/zapping.h

use crate::src::common::globals::{CLEARED_FREE_MEMORY_VALUE, HeapObjectReferenceType, TAGGED_SIZE_LOG2, ZAP_VALUE};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::tagged::{TaggedObject, TaggedUnion};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::MaybeObject;

/// Zapping is needed for verify heap, and always done in debug builds.
#[inline]
pub unsafe fn should_zap_garbage() -> bool { false }

#[inline]
pub unsafe fn zap_value() -> usize {
    if V8_FLAGS.clear_free_memory.to_bool() { CLEARED_FREE_MEMORY_VALUE } else { ZAP_VALUE }
}

pub unsafe fn zap_code_block(start: usize, size_in_bytes: i32) {}

/// Zaps a contiguous block of regular memory [start..(start+size_in_bytes)[ with
/// a given zap value.
pub unsafe fn zap_block(start: usize, size: usize, zap_value: usize) {
    memset_tagged_slot_base::<CompressedObjectSlot>(
        CompressedObjectSlot::new(start).base,
        TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_object(
            TaggedObject::with_o(zap_value),
        ),
        size >> TAGGED_SIZE_LOG2,
    );
}
