// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/zapping.cc, src/heap/zapping.h

use crate::src::common::globals::{CLEARED_FREE_MEMORY_VALUE, TAGGED_SIZE_LOG2, ZAP_VALUE};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::tagged::{TaggedObject, TaggedUnion};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::TAGGED_SIZE, src::copies::base::macros::is_aligned_usize_i32};

/// Zapping is needed for verify heap, and always done in debug builds.
#[inline]
pub unsafe fn should_zap_garbage() -> bool { false }

#[inline]
pub unsafe fn zap_value() -> usize {
    if V8_FLAGS.clear_free_memory.to_value() { CLEARED_FREE_MEMORY_VALUE } else { ZAP_VALUE }
}

pub unsafe fn zap_code_block(start: usize, size_in_bytes: i32) {}

/// Zaps a contiguous block of regular memory [start..(start+size_in_bytes)[ with
/// a given zap value.
pub unsafe fn zap_block(start: usize, size: usize, zap_value: usize) {
    // DCHECK(should_zap_garbage());
    rt::dcheck!(is_aligned_usize_i32(start, TAGGED_SIZE));
    rt::dcheck!(is_aligned_usize_i32(size, TAGGED_SIZE));
    memset_tagged_slot_base(
        CompressedObjectSlot::new(start).base,
        TaggedUnion::from_tagged_object(TaggedObject::with_usize(zap_value)),
        size >> TAGGED_SIZE_LOG2,
    );
}
