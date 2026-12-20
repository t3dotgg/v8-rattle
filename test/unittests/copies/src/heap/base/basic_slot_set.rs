// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/basic-slot-set.h

use crate::src::copies::base::bits::CountTrailingZeros_u32_32;
use crate::src::heap::base::basic_slot_set::{
    BasicSlotSet_4, BasicSlotSet_4_Bucket, BasicSlotSet_4_EmptyBucketMode, KEEP_SLOT,
};
use crate::test_::unittests::copies::src::heap::slot_set::{
    internal_SlotSet_Iterate_0_Lambda_Lambda_158_62e78, internal_SlotSet_Iterate_0_Lambda_Lambda_158_896b8,
    internal_SlotSet_Iterate_0_Lambda_Lambda_158_9158c, internal_SlotSet_Iterate_0_Lambda_Lambda_158_94f3a,
    internal_SlotSet_Iterate_0_Lambda_Lambda_158_9cf0c, internal_SlotSet_Iterate_0_Lambda_Lambda_158_ca07d,
    internal_SlotSet_Iterate_0_Lambda_Lambda_158_e4a76, internal_SlotSet_Iterate_0_Lambda_Lambda_159_72b81,
    internal_SlotSet_Iterate_0_Lambda_Lambda_159_7be3e, internal_SlotSet_Iterate_0_Lambda_Lambda_159_9acab,
    internal_SlotSet_Iterate_0_Lambda_Lambda_159_ab997, internal_SlotSet_Iterate_0_Lambda_Lambda_159_c90e2,
    internal_SlotSet_Iterate_0_Lambda_Lambda_159_c9da3, internal_SlotSet_Iterate_0_Lambda_Lambda_159_f3e11,
};
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::RememberedSetExtractor_VisitPage_Lambda;

impl BasicSlotSet_4 {
    // The slot offset specifies a slot at address page_start_ + slot_offset.
    // Returns true if the set contains the slot.
    #[inline]
    pub unsafe fn Contains(this: *mut Self, slot_offset: usize) -> bool {
        let mut bucket_index: usize = 0;
        let mut cell_index: i32 = 0;
        let mut bit_index: i32 = 0;
        Self::SlotToIndices(this, slot_offset, &raw mut bucket_index, &raw mut cell_index, &raw mut bit_index);
        let bucket = Self::LoadBucket_0(this, bucket_index);
        if bucket.is_null() {
            return false;
        }
        (BasicSlotSet_4_Bucket::LoadCell_0(bucket, cell_index) & 1u32.wrapping_shl(bit_index as u32)) != 0
    }

    // Iterate over all slots in the set and for each slot invoke the callback.
    // If the callback returns REMOVE_SLOT then the slot is removed from the set.
    // Returns the new number of slots.
    //
    // Iteration can be performed concurrently with other operations that use
    // atomic access mode such as insertion and removal. However there is no
    // guarantee about ordering and linearizability.
    //
    // Sample usage:
    // Iterate([](Address slot) {
    //    if (good(slot)) return KEEP_SLOT;
    //    else return REMOVE_SLOT;
    // });
    //
    // Releases memory for empty buckets with FREE_EMPTY_BUCKETS.
    #[inline]
    pub unsafe fn base_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_266_f6022(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: RememberedSetExtractor_VisitPage_Lambda,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> usize {
        Self::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_855c8(
            this,
            chunk_start,
            start_bucket,
            end_bucket,
            callback,
            BasicSlotSet_4_Iterate_0_Lambda_Lambda { this_: this, mode },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSet_4_Iterate_0_Lambda_Lambda {
    pub this_: *mut BasicSlotSet_4,
    pub mode: BasicSlotSet_4_EmptyBucketMode,
}

impl BasicSlotSet_4_Iterate_0_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, bucket_index: usize) {
        if (*this).mode as i32 == BasicSlotSet_4::FREE_EMPTY_BUCKETS as i32 {
            BasicSlotSet_4::ReleaseBucket_0((*this).this_, bucket_index);
        }
    }
}

impl BasicSlotSet_4 {
    #[inline]
    pub unsafe fn base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_b21e0(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: internal_SlotSet_Iterate_0_Lambda_Lambda_158_e4a76,
        empty_bucket_callback: internal_SlotSet_Iterate_0_Lambda_Lambda_159_c9da3,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket_0(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset: usize = bucket_index.wrapping_shl(Self::kBitsPerBucketLog2 as u32);
                let mut i: i32 = 0;
                while i < Self::kCellsPerBucket {
                    let mut cell = BasicSlotSet_4_Bucket::LoadCell_0(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot: usize = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if internal_SlotSet_Iterate_0_Lambda_Lambda_158_e4a76::call(
                                &raw const callback,
                                chunk_start.wrapping_add(slot),
                            ) as i32
                                == KEEP_SLOT as i32
                            {
                                in_bucket_count = in_bucket_count.wrapping_add(1);
                            } else {
                                mask |= bit_mask;
                            }
                            cell ^= bit_mask;
                        }
                        let new_cell: u32 = old_cell & !mask;
                        if old_cell != new_cell {
                            BasicSlotSet_4_Bucket::ClearCellBits_0(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(Self::kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    internal_SlotSet_Iterate_0_Lambda_Lambda_159_c9da3::call(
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
    pub unsafe fn base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_0def6(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: internal_SlotSet_Iterate_0_Lambda_Lambda_158_ca07d,
        empty_bucket_callback: internal_SlotSet_Iterate_0_Lambda_Lambda_159_7be3e,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket_0(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset: usize = bucket_index.wrapping_shl(Self::kBitsPerBucketLog2 as u32);
                let mut i: i32 = 0;
                while i < Self::kCellsPerBucket {
                    let mut cell = BasicSlotSet_4_Bucket::LoadCell_0(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot: usize = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if internal_SlotSet_Iterate_0_Lambda_Lambda_158_ca07d::call(
                                &raw const callback,
                                chunk_start.wrapping_add(slot),
                            ) as i32
                                == KEEP_SLOT as i32
                            {
                                in_bucket_count = in_bucket_count.wrapping_add(1);
                            } else {
                                mask |= bit_mask;
                            }
                            cell ^= bit_mask;
                        }
                        let new_cell: u32 = old_cell & !mask;
                        if old_cell != new_cell {
                            BasicSlotSet_4_Bucket::ClearCellBits_0(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(Self::kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    internal_SlotSet_Iterate_0_Lambda_Lambda_159_7be3e::call(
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
    pub unsafe fn base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_33b19(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: internal_SlotSet_Iterate_0_Lambda_Lambda_158_62e78,
        empty_bucket_callback: internal_SlotSet_Iterate_0_Lambda_Lambda_159_ab997,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket_0(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset: usize = bucket_index.wrapping_shl(Self::kBitsPerBucketLog2 as u32);
                let mut i: i32 = 0;
                while i < Self::kCellsPerBucket {
                    let mut cell = BasicSlotSet_4_Bucket::LoadCell_0(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot: usize = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if internal_SlotSet_Iterate_0_Lambda_Lambda_158_62e78::call(
                                &raw const callback,
                                chunk_start.wrapping_add(slot),
                            ) as i32
                                == KEEP_SLOT as i32
                            {
                                in_bucket_count = in_bucket_count.wrapping_add(1);
                            } else {
                                mask |= bit_mask;
                            }
                            cell ^= bit_mask;
                        }
                        let new_cell: u32 = old_cell & !mask;
                        if old_cell != new_cell {
                            BasicSlotSet_4_Bucket::ClearCellBits_0(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(Self::kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    internal_SlotSet_Iterate_0_Lambda_Lambda_159_ab997::call(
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
    pub unsafe fn base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_654d7(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: internal_SlotSet_Iterate_0_Lambda_Lambda_158_94f3a,
        empty_bucket_callback: internal_SlotSet_Iterate_0_Lambda_Lambda_159_9acab,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket_0(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset: usize = bucket_index.wrapping_shl(Self::kBitsPerBucketLog2 as u32);
                let mut i: i32 = 0;
                while i < Self::kCellsPerBucket {
                    let mut cell = BasicSlotSet_4_Bucket::LoadCell_0(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot: usize = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if internal_SlotSet_Iterate_0_Lambda_Lambda_158_94f3a::call(
                                &raw const callback,
                                chunk_start.wrapping_add(slot),
                            ) as i32
                                == KEEP_SLOT as i32
                            {
                                in_bucket_count = in_bucket_count.wrapping_add(1);
                            } else {
                                mask |= bit_mask;
                            }
                            cell ^= bit_mask;
                        }
                        let new_cell: u32 = old_cell & !mask;
                        if old_cell != new_cell {
                            BasicSlotSet_4_Bucket::ClearCellBits_0(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(Self::kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    internal_SlotSet_Iterate_0_Lambda_Lambda_159_9acab::call(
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
    pub unsafe fn base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_64406(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: internal_SlotSet_Iterate_0_Lambda_Lambda_158_9158c,
        empty_bucket_callback: internal_SlotSet_Iterate_0_Lambda_Lambda_159_72b81,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket_0(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset: usize = bucket_index.wrapping_shl(Self::kBitsPerBucketLog2 as u32);
                let mut i: i32 = 0;
                while i < Self::kCellsPerBucket {
                    let mut cell = BasicSlotSet_4_Bucket::LoadCell_0(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot: usize = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if internal_SlotSet_Iterate_0_Lambda_Lambda_158_9158c::call(
                                &raw const callback,
                                chunk_start.wrapping_add(slot),
                            ) as i32
                                == KEEP_SLOT as i32
                            {
                                in_bucket_count = in_bucket_count.wrapping_add(1);
                            } else {
                                mask |= bit_mask;
                            }
                            cell ^= bit_mask;
                        }
                        let new_cell: u32 = old_cell & !mask;
                        if old_cell != new_cell {
                            BasicSlotSet_4_Bucket::ClearCellBits_0(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(Self::kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    internal_SlotSet_Iterate_0_Lambda_Lambda_159_72b81::call(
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
    pub unsafe fn base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_b115b(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: internal_SlotSet_Iterate_0_Lambda_Lambda_158_896b8,
        empty_bucket_callback: internal_SlotSet_Iterate_0_Lambda_Lambda_159_f3e11,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket_0(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset: usize = bucket_index.wrapping_shl(Self::kBitsPerBucketLog2 as u32);
                let mut i: i32 = 0;
                while i < Self::kCellsPerBucket {
                    let mut cell = BasicSlotSet_4_Bucket::LoadCell_0(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot: usize = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if internal_SlotSet_Iterate_0_Lambda_Lambda_158_896b8::call(
                                &raw const callback,
                                chunk_start.wrapping_add(slot),
                            ) as i32
                                == KEEP_SLOT as i32
                            {
                                in_bucket_count = in_bucket_count.wrapping_add(1);
                            } else {
                                mask |= bit_mask;
                            }
                            cell ^= bit_mask;
                        }
                        let new_cell: u32 = old_cell & !mask;
                        if old_cell != new_cell {
                            BasicSlotSet_4_Bucket::ClearCellBits_0(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(Self::kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    internal_SlotSet_Iterate_0_Lambda_Lambda_159_f3e11::call(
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
    pub unsafe fn base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_1931a(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: internal_SlotSet_Iterate_0_Lambda_Lambda_158_9cf0c,
        empty_bucket_callback: internal_SlotSet_Iterate_0_Lambda_Lambda_159_c90e2,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket_0(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset: usize = bucket_index.wrapping_shl(Self::kBitsPerBucketLog2 as u32);
                let mut i: i32 = 0;
                while i < Self::kCellsPerBucket {
                    let mut cell = BasicSlotSet_4_Bucket::LoadCell_0(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot: usize = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if internal_SlotSet_Iterate_0_Lambda_Lambda_158_9cf0c::call(
                                &raw const callback,
                                chunk_start.wrapping_add(slot),
                            ) as i32
                                == KEEP_SLOT as i32
                            {
                                in_bucket_count = in_bucket_count.wrapping_add(1);
                            } else {
                                mask |= bit_mask;
                            }
                            cell ^= bit_mask;
                        }
                        let new_cell: u32 = old_cell & !mask;
                        if old_cell != new_cell {
                            BasicSlotSet_4_Bucket::ClearCellBits_0(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(Self::kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    internal_SlotSet_Iterate_0_Lambda_Lambda_159_c90e2::call(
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
    pub unsafe fn base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_855c8(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: RememberedSetExtractor_VisitPage_Lambda,
        empty_bucket_callback: BasicSlotSet_4_Iterate_0_Lambda_Lambda,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket_0(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset: usize = bucket_index.wrapping_shl(Self::kBitsPerBucketLog2 as u32);
                let mut i: i32 = 0;
                while i < Self::kCellsPerBucket {
                    let mut cell = BasicSlotSet_4_Bucket::LoadCell_0(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot: usize = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if RememberedSetExtractor_VisitPage_Lambda::call(
                                &raw const callback,
                                chunk_start.wrapping_add(slot),
                            ) as i32
                                == KEEP_SLOT as i32
                            {
                                in_bucket_count = in_bucket_count.wrapping_add(1);
                            } else {
                                mask |= bit_mask;
                            }
                            cell ^= bit_mask;
                        }
                        let new_cell: u32 = old_cell & !mask;
                        if old_cell != new_cell {
                            BasicSlotSet_4_Bucket::ClearCellBits_0(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(Self::kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    BasicSlotSet_4_Iterate_0_Lambda_Lambda::call(&raw const empty_bucket_callback, bucket_index);
                }
                new_count = new_count.wrapping_add(in_bucket_count);
            }
        }
        new_count
    }
}
