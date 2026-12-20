// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/basic-slot-set.h

use crate::src::copies::base::bits::CountTrailingZeros_u32_32;
use crate::src::heap::base::basic_slot_set::{
    BasicSlotSet, BasicSlotSet_Bucket, BasicSlotSet_EmptyBucketMode, KEEP_SLOT,
    base_BasicSlotSet_8_Iterate_0_Lambda_Lambda_270_1fbcf, base_BasicSlotSet_8_Iterate_0_Lambda_Lambda_270_47c57,
    kBitsPerCell, kBitsPerCellLog2, kCellsPerBucket, kCellsPerBucketLog2,
};
use crate::test_::unittests::heap::base::basic_slot_set_unittest::{
    BasicSlotSet_IterateFromHalfway_Test_TestBody_Lambda, BasicSlotSet_Iterate_Test_TestBody_Lambda,
};

impl BasicSlotSet<8> {
    /// The slot offset specifies a slot at address page_start_ + slot_offset.
    #[inline]
    pub unsafe fn Remove(this: *mut Self, slot_offset: usize) {
        let mut bucket_index: usize = 0;
        let mut cell_index: i32 = 0;
        let mut bit_index: i32 = 0;
        Self::SlotToIndices::<{ Self::base_kBitsPerBucketLog2_1c6ca }>(
            this,
            slot_offset,
            &raw mut bucket_index,
            &raw mut cell_index,
            &raw mut bit_index,
        );
        let bucket = Self::LoadBucket(this, bucket_index);
        if !bucket.is_null() {
            let cell = BasicSlotSet_Bucket::<8>::LoadCell(bucket, cell_index);
            let bit_mask: u32 = 1u32.wrapping_shl(bit_index as u32);
            if (cell & bit_mask) != 0 {
                BasicSlotSet_Bucket::<8>::ClearCellBits(bucket, cell_index, bit_mask);
            }
        }
    }

    /// The slot offset specifies a slot at address page_start_ + slot_offset.
    #[inline]
    pub unsafe fn Lookup(this: *mut Self, slot_offset: usize) -> bool {
        let mut bucket_index: usize = 0;
        let mut cell_index: i32 = 0;
        let mut bit_index: i32 = 0;
        Self::SlotToIndices::<{ Self::base_kBitsPerBucketLog2_1c6ca }>(
            this,
            slot_offset,
            &raw mut bucket_index,
            &raw mut cell_index,
            &raw mut bit_index,
        );
        let bucket = Self::LoadBucket(this, bucket_index);
        if bucket.is_null() {
            return false;
        }
        (BasicSlotSet_Bucket::<8>::LoadCell(bucket, cell_index) & 1u32.wrapping_shl(bit_index as u32)) != 0
    }

    /// Iterate over all slots in the set and for each slot invoke the callback.
    /// If the callback returns REMOVE_SLOT then the slot is removed from the set.
    /// Returns the new number of slots.
    ///
    /// Iteration can be performed concurrently with other operations that use
    /// atomic access mode such as insertion and removal. However there is no
    /// guarantee about ordering and linearizability.
    ///
    /// Sample usage:
    /// Iterate([](Address slot) {
    ///    if (good(slot)) return KEEP_SLOT;
    ///    else return REMOVE_SLOT;
    /// });
    ///
    /// Releases memory for empty buckets with FREE_EMPTY_BUCKETS.
    #[inline]
    pub unsafe fn base_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_266_1927e(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: BasicSlotSet_Iterate_Test_TestBody_Lambda,
        mode: BasicSlotSet_EmptyBucketMode,
    ) -> usize {
        Self::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_c1432(
            this,
            chunk_start,
            start_bucket,
            end_bucket,
            callback,
            base_BasicSlotSet_8_Iterate_0_Lambda_Lambda_270_1fbcf { this_: this, mode, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn base_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_266_d5067(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: BasicSlotSet_IterateFromHalfway_Test_TestBody_Lambda,
        mode: BasicSlotSet_EmptyBucketMode,
    ) -> usize {
        Self::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_e7135(
            this,
            chunk_start,
            start_bucket,
            end_bucket,
            callback,
            base_BasicSlotSet_8_Iterate_0_Lambda_Lambda_270_47c57 { this_: this, mode, _of: std::marker::PhantomData },
        )
    }

    pub const base_kBitsPerBucket_bb7c5: i32 = kCellsPerBucket * kBitsPerCell;

    pub const base_kBitsPerBucketLog2_1c6ca: i32 = kCellsPerBucketLog2 + kBitsPerCellLog2;

    #[inline]
    pub unsafe fn base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_c1432(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: BasicSlotSet_Iterate_Test_TestBody_Lambda,
        empty_bucket_callback: base_BasicSlotSet_8_Iterate_0_Lambda_Lambda_270_1fbcf,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset = bucket_index.wrapping_shl(Self::base_kBitsPerBucketLog2_1c6ca as u32);
                let mut i: i32 = 0;
                while i < kCellsPerBucket {
                    let mut cell = BasicSlotSet_Bucket::<8>::LoadCell(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(8);
                            if BasicSlotSet_Iterate_Test_TestBody_Lambda::call(
                                &raw const callback,
                                chunk_start.wrapping_add(slot),
                            ) == KEEP_SLOT
                            {
                                in_bucket_count = in_bucket_count.wrapping_add(1);
                            } else {
                                mask |= bit_mask;
                            }
                            cell ^= bit_mask;
                        }
                        let new_cell = old_cell & !mask;
                        if old_cell != new_cell {
                            BasicSlotSet_Bucket::<8>::ClearCellBits(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    base_BasicSlotSet_8_Iterate_0_Lambda_Lambda_270_1fbcf::call(
                        &raw const empty_bucket_callback,
                        bucket_index,
                    );
                }
                new_count = new_count.wrapping_add(in_bucket_count);
            }
        }
        new_count
    }

    #[inline]
    pub unsafe fn base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_e7135(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: BasicSlotSet_IterateFromHalfway_Test_TestBody_Lambda,
        empty_bucket_callback: base_BasicSlotSet_8_Iterate_0_Lambda_Lambda_270_47c57,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset = bucket_index.wrapping_shl(Self::base_kBitsPerBucketLog2_1c6ca as u32);
                let mut i: i32 = 0;
                while i < kCellsPerBucket {
                    let mut cell = BasicSlotSet_Bucket::<8>::LoadCell(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(8);
                            if BasicSlotSet_IterateFromHalfway_Test_TestBody_Lambda::call(
                                &raw const callback,
                                chunk_start.wrapping_add(slot),
                            ) == KEEP_SLOT
                            {
                                in_bucket_count = in_bucket_count.wrapping_add(1);
                            } else {
                                mask |= bit_mask;
                            }
                            cell ^= bit_mask;
                        }
                        let new_cell = old_cell & !mask;
                        if old_cell != new_cell {
                            BasicSlotSet_Bucket::<8>::ClearCellBits(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    base_BasicSlotSet_8_Iterate_0_Lambda_Lambda_270_47c57::call(
                        &raw const empty_bucket_callback,
                        bucket_index,
                    );
                }
                new_count = new_count.wrapping_add(in_bucket_count);
            }
        }
        new_count
    }
}
