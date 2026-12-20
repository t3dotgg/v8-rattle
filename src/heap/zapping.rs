// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/zapping.cc, src/heap/zapping.h

use crate::src::common::globals::{kClearedFreeMemoryValue, kTaggedSizeLog2, kZapValue};
use crate::src::flags::flags::v8_flags;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::slots::MemsetTagged_T;
use crate::src::objects::tagged::{Tagged_MaybeObject, Tagged_Object};

pub unsafe fn ZapCodeBlock(start: usize, size_in_bytes: i32) {}

/// Zaps a contiguous block of regular memory [start..(start+size_in_bytes)[ with
/// a given zap value.
pub unsafe fn ZapBlock(start: usize, size: usize, zap_value: usize) {
    MemsetTagged_T::<CompressedObjectSlot>(
        CompressedObjectSlot::new(start).base,
        Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(Tagged_Object::new_usize(zap_value)),
        size.wrapping_shr(kTaggedSizeLog2 as u32),
    );
}

/// Zapping is needed for verify heap, and always done in debug builds.
#[inline]
pub unsafe fn ShouldZapGarbage() -> bool { false }

#[inline]
pub unsafe fn ZapValue() -> usize {
    if (*v8_flags.p()).clear_free_memory.to_bool() { kClearedFreeMemoryValue } else { kZapValue }
}
