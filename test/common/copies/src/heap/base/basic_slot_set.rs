// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/basic-slot-set.h

use crate::src::heap::base::basic_slot_set::{
    BITS_PER_CELL, BITS_PER_CELL_LOG2, BasicSlotSet, CELLS_PER_BUCKET, CELLS_PER_BUCKET_LOG2,
};
use rt::{Place as _, Ptr, Text as _};

impl BasicSlotSet<8> {
    /// The slot offset specifies a slot at address page_start + slot_offset.
    #[inline]
    pub unsafe fn remove(&self, slot_offset: usize) {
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
        if !bucket.is_null() {
            let cell = bucket.load_cell(cell_index);
            let bit_mask: u32 = 1u32.wrapping_shl(bit_index as u32);
            if (cell & bit_mask) != 0 {
                bucket.clear_cell_bits(cell_index, bit_mask);
            }
        }
    }

    /// The slot offset specifies a slot at address page_start + slot_offset.
    #[inline]
    pub unsafe fn lookup(&self, slot_offset: usize) -> bool {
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

    pub const BITS_PER_BUCKET: i32 = CELLS_PER_BUCKET * BITS_PER_CELL;

    pub const BITS_PER_BUCKET_LOG2: i32 = CELLS_PER_BUCKET_LOG2 + BITS_PER_CELL_LOG2;
}
