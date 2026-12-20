// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/basic-slot-set.h

use crate::src::heap::base::basic_slot_set::{
    BITS_PER_CELL, BITS_PER_CELL_LOG2, BasicSlotSet, BasicSlotSetBucket, CELLS_PER_BUCKET, CELLS_PER_BUCKET_LOG2,
};

impl BasicSlotSet<8> {
    /// The slot offset specifies a slot at address page_start + slot_offset.
    #[inline]
    pub unsafe fn remove(this: *mut Self, slot_offset: usize) {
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
        if !bucket.is_null() {
            let cell = BasicSlotSetBucket::<8>::load_cell(bucket, cell_index);
            let bit_mask: u32 = 1u32.wrapping_shl(bit_index as u32);
            if (cell & bit_mask) != 0 {
                BasicSlotSetBucket::<8>::clear_cell_bits(bucket, cell_index, bit_mask);
            }
        }
    }

    /// The slot offset specifies a slot at address page_start + slot_offset.
    #[inline]
    pub unsafe fn lookup(this: *mut Self, slot_offset: usize) -> bool {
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
        (BasicSlotSetBucket::<8>::load_cell(bucket, cell_index) & 1u32.wrapping_shl(bit_index as u32)) != 0
    }

    pub const BITS_PER_BUCKET: i32 = CELLS_PER_BUCKET * BITS_PER_CELL;

    pub const BITS_PER_BUCKET_LOG2: i32 = CELLS_PER_BUCKET_LOG2 + BITS_PER_CELL_LOG2;
}
