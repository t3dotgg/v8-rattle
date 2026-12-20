// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/basic-slot-set.h

use crate::src::heap::base::basic_slot_set::{BasicSlotSet, BasicSlotSetBucket};

impl BasicSlotSet<4> {
    /// The slot offset specifies a slot at address page_start + slot_offset.
    /// Returns true if the set contains the slot.
    #[inline]
    pub unsafe fn contains(this: *mut Self, slot_offset: usize) -> bool {
        let mut bucket_index: usize = 0;
        let mut cell_index: i32 = 0;
        let mut bit_index: i32 = 0;
        Self::slot_to_indices::<{ Self::BITS_PER_BUCKET_LOG2 }>(
            this,
            slot_offset,
            &raw mut bucket_index,
            &raw mut cell_index,
            &raw mut bit_index,
        );
        let bucket = Self::load_bucket_usize(this, bucket_index);
        if bucket.is_null() {
            return false;
        }
        (BasicSlotSetBucket::<4>::load_cell(bucket, cell_index) & 1u32.wrapping_shl(bit_index as u32)) != 0
    }
}
