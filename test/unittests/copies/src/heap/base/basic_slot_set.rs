// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/basic-slot-set.h

use crate::src::heap::base::basic_slot_set::BasicSlotSet;
use rt::{Place as _, Ptr, Text as _};

impl BasicSlotSet<4> {
    /// Converts the slot offset into bucket index.
    #[inline]
    // DCHECK(is_aligned(slot_offset, SlotGranularity));
    pub unsafe fn bucket_for_slot(slot_offset: usize) -> usize { slot_offset / (4 * Self::BITS_PER_BUCKET as usize) }

    /// The slot offset specifies a slot at address page_start + slot_offset.
    /// Returns true if the set contains the slot.
    #[inline]
    pub unsafe fn contains(&self, slot_offset: usize) -> bool {
        let mut bucket_index: usize = 0;
        let mut cell_index: i32 = 0;
        let mut bit_index: i32 = 0;
        self.slot_to_indices::<{ Self::BITS_PER_BUCKET_LOG2 }>(
            slot_offset,
            bucket_index.p(),
            cell_index.p(),
            bit_index.p(),
        );
        let bucket = self.load_bucket_usize(bucket_index);
        if bucket.is_null() {
            return false;
        }
        (bucket.load_cell(cell_index) & 1u32.wrapping_shl(bit_index as u32)) != 0
    }
}
