// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/basic-slot-set.h

use crate::src::base::atomic_utils::{AsAtomic32, AsAtomicWord};
use crate::src::base::logging::{CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::memory::{AlignedAlloc, AlignedFree};
use crate::src::copies::base::bits::CountTrailingZeros_u32_32;
use crate::src::heap::base::basic_slot_set::KEEP_SLOT;
use crate::test_::unittests::heap::base::basic_slot_set_unittest::{
    BasicSlotSet_IterateFromHalfway_Test_TestBody_Lambda, BasicSlotSet_Iterate_Test_TestBody_Lambda,
};

// Data structure for maintaining a set of slots.
//
// On a high-level the set implements a 2-level bitmap. The set assumes that the
// slots are `SlotGranularity`-aligned and splits the valid slot offset range
// into buckets. Each bucket is a bitmap with a bit corresponding to a single
// slot offset.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSet_8 {
    pub _empty: u8,
}

impl BasicSlotSet_8 {
    pub const kSystemPointerSize: usize = size_of::<*mut rt::c_void>();
}

pub type BasicSlotSet_8_AccessMode = u8;
impl BasicSlotSet_8 {
    pub const ATOMIC: BasicSlotSet_8_AccessMode = 0;
    pub const NON_ATOMIC: BasicSlotSet_8_AccessMode = 1;
}

pub type BasicSlotSet_8_EmptyBucketMode = u32;
impl BasicSlotSet_8 {
    pub const FREE_EMPTY_BUCKETS: BasicSlotSet_8_EmptyBucketMode = 0;
    pub const KEEP_EMPTY_BUCKETS: BasicSlotSet_8_EmptyBucketMode = 1;

    #[inline]
    pub unsafe fn Allocate(buckets: usize) -> *mut Self {
        //  BasicSlotSet* slot_set --+
        //                           |
        //                           v
        //         +-----------------+-------------------------+
        //         |    num buckets  |     buckets array       |
        //         +-----------------+-------------------------+
        //                size_t          Bucket* buckets
        //
        //
        // The BasicSlotSet pointer points to the beginning of the buckets array for
        // faster access in the write barrier. The number of buckets is maintained
        // for checking bounds for the heap sandbox.
        let buckets_size: usize = buckets.wrapping_mul(size_of::<*mut BasicSlotSet_8_Bucket>());
        let size: usize = (Self::kNumBucketsSize as usize).wrapping_add(buckets_size);
        let allocation = AlignedAlloc(size, Self::kSystemPointerSize);
        rt::check!(!allocation.is_null(), V8_Fatal, c"allocation");
        let slot_set = (allocation as *mut u8).offset(Self::kNumBucketsSize as isize) as *mut Self;
        Self::set_num_buckets(slot_set, buckets);
        for i in 0..buckets {
            *Self::bucket(slot_set, i) = std::ptr::null_mut::<BasicSlotSet_8_Bucket>();
        }
        slot_set
    }

    #[inline]
    pub unsafe fn Delete(slot_set: *mut Self) {
        if slot_set.is_null() {
            return;
        }
        let mut i: usize = 0;
        while i < Self::num_buckets(slot_set) {
            Self::ReleaseBucket_0(slot_set, i);
            i = i.wrapping_add(1);
        }
        AlignedFree((slot_set as *mut u8).offset((Self::kNumBucketsSize as isize).wrapping_neg()) as *mut rt::c_void);
    }

    // The slot offset specifies a slot at address page_start_ + slot_offset.
    // AccessMode defines whether there can be concurrent access on the buckets
    // or not.
    #[inline]
    pub unsafe fn Insert_0(this: *mut Self, slot_offset: usize) {
        let mut bucket_index: usize = 0;
        let mut cell_index: i32 = 0;
        let mut bit_index: i32 = 0;
        Self::SlotToIndices(this, slot_offset, &raw mut bucket_index, &raw mut cell_index, &raw mut bit_index);
        let mut bucket = Self::LoadBucket_0(this, bucket_index);
        if bucket.is_null() {
            bucket = rt::new_at(
                rt::operator_new(size_of::<BasicSlotSet_8_Bucket>()) as *mut BasicSlotSet_8_Bucket,
                BasicSlotSet_8_Bucket::new(),
            );
            if !Self::SwapInNewBucket_0(this, bucket_index, bucket) {
                if !bucket.is_null() {
                    rt::operator_delete(bucket as *mut rt::c_void);
                }
                bucket = Self::LoadBucket_0(this, bucket_index);
            }
        }
        let mask: u32 = 1u32.wrapping_shl(bit_index as u32);
        if (BasicSlotSet_8_Bucket::LoadCell_0(bucket, cell_index) & mask) == 0 {
            BasicSlotSet_8_Bucket::SetCellBits_0(bucket, cell_index, mask);
        }
    }

    // The slot offset specifies a slot at address page_start_ + slot_offset.
    #[inline]
    pub unsafe fn Remove(this: *mut Self, slot_offset: usize) {
        let mut bucket_index: usize = 0;
        let mut cell_index: i32 = 0;
        let mut bit_index: i32 = 0;
        Self::SlotToIndices(this, slot_offset, &raw mut bucket_index, &raw mut cell_index, &raw mut bit_index);
        let bucket = Self::LoadBucket_0(this, bucket_index);
        if !bucket.is_null() {
            let cell = BasicSlotSet_8_Bucket::LoadCell_0(bucket, cell_index);
            let bit_mask: u32 = 1u32.wrapping_shl(bit_index as u32);
            if (cell & bit_mask) != 0 {
                BasicSlotSet_8_Bucket::ClearCellBits_0(bucket, cell_index, bit_mask);
            }
        }
    }

    // The slot offsets specify a range of slots at addresses:
    // [page_start_ + start_offset ... page_start_ + end_offset).
    #[inline]
    pub unsafe fn RemoveRange(
        this: *mut Self,
        start_offset: usize,
        end_offset: usize,
        buckets: usize,
        mode: BasicSlotSet_8_EmptyBucketMode,
    ) {
        let _cmp =
            CmpLEImpl_usize_usize(end_offset, buckets.wrapping_mul(Self::kBitsPerBucket as usize).wrapping_mul(8));
        rt::check!(_cmp, V8_Fatal, c"end_offset <= buckets * kBitsPerBucket * SlotGranularity");
        let mut start_bucket: usize = 0;
        let mut start_cell: i32 = 0;
        let mut start_bit: i32 = 0;
        Self::SlotToIndices(this, start_offset, &raw mut start_bucket, &raw mut start_cell, &raw mut start_bit);
        let mut end_bucket: usize = 0;
        let mut end_cell: i32 = 0;
        let mut end_bit: i32 = 0;
        // SlotToIndices() checks that bucket index is within `size`. Since the API
        // allow for an exclusive end interval, we compute  the inclusive index and
        // then increment the bit again (with overflows).
        Self::SlotToIndices(this, end_offset.wrapping_sub(8), &raw mut end_bucket, &raw mut end_cell, &raw mut end_bit);
        end_bit = end_bit.wrapping_add(1);
        if end_bit >= Self::kBitsPerCell {
            end_bit = 0;
            end_cell = end_cell.wrapping_add(1);
            if end_cell >= Self::kCellsPerBucket {
                end_cell = 0;
                end_bucket = end_bucket.wrapping_add(1);
            }
        }
        let start_mask: u32 = 1u32.wrapping_shl(start_bit as u32).wrapping_sub(1);
        let end_mask: u32 = !1u32.wrapping_shl(end_bit as u32).wrapping_sub(1);
        let mut bucket = std::ptr::null_mut::<BasicSlotSet_8_Bucket>();
        if start_bucket == end_bucket && start_cell == end_cell {
            bucket = Self::LoadBucket_0(this, start_bucket);
            if !bucket.is_null() {
                BasicSlotSet_8_Bucket::ClearCellBits_0(bucket, start_cell, !(start_mask | end_mask));
            }
            return;
        }
        let mut current_bucket = start_bucket;
        let mut current_cell = start_cell;
        bucket = Self::LoadBucket_0(this, current_bucket);
        if !bucket.is_null() {
            BasicSlotSet_8_Bucket::ClearCellBits_0(bucket, current_cell, !start_mask);
        }
        current_cell = current_cell.wrapping_add(1);
        if current_bucket < end_bucket {
            if !bucket.is_null() {
                Self::ClearBucket(this, bucket, current_cell, Self::kCellsPerBucket);
            }
            // The rest of the current bucket is cleared.
            // Move on to the next bucket.
            current_bucket = current_bucket.wrapping_add(1);
            current_cell = 0;
        }
        while current_bucket < end_bucket {
            if mode as i32 == Self::FREE_EMPTY_BUCKETS as i32 {
                Self::ReleaseBucket_0(this, current_bucket);
            } else {
                bucket = Self::LoadBucket_0(this, current_bucket);
                if !bucket.is_null() {
                    Self::ClearBucket(this, bucket, 0, Self::kCellsPerBucket);
                }
            }
            current_bucket = current_bucket.wrapping_add(1);
        }
        if current_bucket == buckets {
            return;
        }
        bucket = Self::LoadBucket_0(this, current_bucket);
        if bucket.is_null() {
            return;
        }
        while current_cell < end_cell {
            BasicSlotSet_8_Bucket::StoreCell(bucket, current_cell, 0);
            current_cell = current_cell.wrapping_add(1);
        }
        BasicSlotSet_8_Bucket::ClearCellBits_0(bucket, end_cell, !end_mask);
    }

    // The slot offset specifies a slot at address page_start_ + slot_offset.
    #[inline]
    pub unsafe fn Lookup(this: *mut Self, slot_offset: usize) -> bool {
        let mut bucket_index: usize = 0;
        let mut cell_index: i32 = 0;
        let mut bit_index: i32 = 0;
        Self::SlotToIndices(this, slot_offset, &raw mut bucket_index, &raw mut cell_index, &raw mut bit_index);
        let bucket = Self::LoadBucket_0(this, bucket_index);
        if bucket.is_null() {
            return false;
        }
        (BasicSlotSet_8_Bucket::LoadCell_0(bucket, cell_index) & 1u32.wrapping_shl(bit_index as u32)) != 0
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
    pub unsafe fn base_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_266_1927e(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: BasicSlotSet_Iterate_Test_TestBody_Lambda,
        mode: BasicSlotSet_8_EmptyBucketMode,
    ) -> usize {
        Self::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_c1432(
            this,
            chunk_start,
            start_bucket,
            end_bucket,
            callback,
            base_BasicSlotSet_8_Iterate_0_Lambda_Lambda_270_1fbcf { this_: this, mode },
        )
    }

    #[inline]
    pub unsafe fn base_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_266_d5067(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: BasicSlotSet_IterateFromHalfway_Test_TestBody_Lambda,
        mode: BasicSlotSet_8_EmptyBucketMode,
    ) -> usize {
        Self::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_e7135(
            this,
            chunk_start,
            start_bucket,
            end_bucket,
            callback,
            base_BasicSlotSet_8_Iterate_0_Lambda_Lambda_270_47c57 { this_: this, mode },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_BasicSlotSet_8_Iterate_0_Lambda_Lambda_270_47c57 {
    pub this_: *mut BasicSlotSet_8,
    pub mode: BasicSlotSet_8_EmptyBucketMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_BasicSlotSet_8_Iterate_0_Lambda_Lambda_270_1fbcf {
    pub this_: *mut BasicSlotSet_8,
    pub mode: BasicSlotSet_8_EmptyBucketMode,
}

impl base_BasicSlotSet_8_Iterate_0_Lambda_Lambda_270_1fbcf {
    #[inline]
    pub unsafe fn call(this: *const Self, bucket_index: usize) {
        if (*this).mode as i32 == BasicSlotSet_8::FREE_EMPTY_BUCKETS as i32 {
            BasicSlotSet_8::ReleaseBucket_0((*this).this_, bucket_index);
        }
    }
}

impl base_BasicSlotSet_8_Iterate_0_Lambda_Lambda_270_47c57 {
    #[inline]
    pub unsafe fn call(this: *const Self, bucket_index: usize) {
        if (*this).mode as i32 == BasicSlotSet_8::FREE_EMPTY_BUCKETS as i32 {
            BasicSlotSet_8::ReleaseBucket_0((*this).this_, bucket_index);
        }
    }
}

impl BasicSlotSet_8 {
    pub const kCellsPerBucket: i32 = 32;

    pub const kCellsPerBucketLog2: i32 = 5;

    pub const kBitsPerCell: i32 = 32;

    pub const kBitsPerCellLog2: i32 = 5;

    pub const kBitsPerBucket: i32 = Self::kCellsPerBucket * Self::kBitsPerCell;

    pub const kBitsPerBucketLog2: i32 = Self::kCellsPerBucketLog2 + Self::kBitsPerCellLog2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSet_8_Bucket {
    pub cells_: [u32; 32],
}

impl BasicSlotSet_8_Bucket {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            cells_: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        }
    }

    #[inline]
    pub unsafe fn cell(this: *mut Self, cell_index: i32) -> *mut u32 {
        (&raw mut (*this).cells_ as *mut u32).offset(cell_index as isize)
    }

    #[inline]
    pub unsafe fn LoadCell_0(this: *mut Self, cell_index: i32) -> u32 {
        AsAtomic32::Acquire_Load_u32(Self::cell(this, cell_index))
    }

    #[inline]
    pub unsafe fn SetCellBits_0(this: *mut Self, cell_index: i32, mask: u32) {
        AsAtomic32::Release_SetBits_u32(Self::cell(this, cell_index), mask, mask);
    }

    #[inline]
    pub unsafe fn ClearCellBits_0(this: *mut Self, cell_index: i32, mask: u32) {
        AsAtomic32::Release_SetBits_u32(Self::cell(this, cell_index), 0, mask);
    }

    #[inline]
    pub unsafe fn StoreCell(this: *mut Self, cell_index: i32, value: u32) {
        AsAtomic32::Release_Store_u32(Self::cell(this, cell_index), value);
    }
}

impl BasicSlotSet_8 {
    #[inline]
    pub unsafe fn num_buckets(this: *const Self) -> usize { *(this as *const usize).sub(1) }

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
            let bucket = Self::LoadBucket_0(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset: usize = bucket_index.wrapping_shl(Self::kBitsPerBucketLog2 as u32);
                let mut i: i32 = 0;
                while i < Self::kCellsPerBucket {
                    let mut cell = BasicSlotSet_8_Bucket::LoadCell_0(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot: usize = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(8);
                            if BasicSlotSet_Iterate_Test_TestBody_Lambda::call(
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
                            BasicSlotSet_8_Bucket::ClearCellBits_0(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(Self::kBitsPerCell as usize);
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
            let bucket = Self::LoadBucket_0(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset: usize = bucket_index.wrapping_shl(Self::kBitsPerBucketLog2 as u32);
                let mut i: i32 = 0;
                while i < Self::kCellsPerBucket {
                    let mut cell = BasicSlotSet_8_Bucket::LoadCell_0(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot: usize = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(8);
                            if BasicSlotSet_IterateFromHalfway_Test_TestBody_Lambda::call(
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
                            BasicSlotSet_8_Bucket::ClearCellBits_0(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(Self::kBitsPerCell as usize);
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

    #[inline]
    pub unsafe fn ClearBucket(this: *mut Self, bucket: *mut BasicSlotSet_8_Bucket, start_cell: i32, end_cell: i32) {
        let mut current_cell = start_cell;
        while current_cell < Self::kCellsPerBucket {
            BasicSlotSet_8_Bucket::StoreCell(bucket, current_cell, 0);
            current_cell = current_cell.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ReleaseBucket_0(this: *mut Self, bucket_index: usize) {
        let bucket = Self::LoadBucket_0(this, bucket_index);
        Self::StoreBucket_0(this, bucket_index, std::ptr::null_mut::<BasicSlotSet_8_Bucket>());
        if !bucket.is_null() {
            rt::operator_delete(bucket as *mut rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn LoadBucket_0_Bucket_ptr_ptr(
        this: *mut Self,
        bucket: *mut *mut BasicSlotSet_8_Bucket,
    ) -> *mut BasicSlotSet_8_Bucket {
        if 0 == Self::ATOMIC {
            return AsAtomicWord::base_Acquire_Load_Bucket_ptr_Bucket_ptr_ptr_78_df776(bucket);
        }
        *bucket
    }

    #[inline]
    pub unsafe fn LoadBucket_0(this: *mut Self, bucket_index: usize) -> *mut BasicSlotSet_8_Bucket {
        Self::LoadBucket_0_Bucket_ptr_ptr(this, Self::bucket(this, bucket_index))
    }

    #[inline]
    pub unsafe fn StoreBucket_0_Bucket_ptr_ptr(
        this: *mut Self,
        bucket: *mut *mut BasicSlotSet_8_Bucket,
        value: *mut BasicSlotSet_8_Bucket,
    ) {
        if 0 == Self::ATOMIC {
            AsAtomicWord::base_Release_Store_Bucket_ptr_Bucket_ptr_ptr_Bucket_ptr_99_fb77f(bucket, value);
        } else {
            *bucket = value;
        }
    }

    #[inline]
    pub unsafe fn StoreBucket_0(this: *mut Self, bucket_index: usize, value: *mut BasicSlotSet_8_Bucket) {
        Self::StoreBucket_0_Bucket_ptr_ptr(this, Self::bucket(this, bucket_index), value);
    }

    #[inline]
    pub unsafe fn SwapInNewBucket_0(this: *mut Self, bucket_index: usize, value: *mut BasicSlotSet_8_Bucket) -> bool {
        let b = Self::bucket(this, bucket_index);
        if 0 == Self::ATOMIC {
            AsAtomicWord::base_Release_CompareAndSwap_Bucket_ptr_Bucket_ptr_ptr_Bucket_ptr_Bucket_ptr_127_e6e05(
                b,
                std::ptr::null_mut::<BasicSlotSet_8_Bucket>(),
                value,
            )
            .is_null()
        } else {
            *b = value;
            true
        }
    }

    // Converts the slot offset into bucket/cell/bit index.
    #[inline]
    pub unsafe fn SlotToIndices(
        this: *mut Self,
        slot_offset: usize,
        bucket_index: *mut usize,
        cell_index: *mut i32,
        bit_index: *mut i32,
    ) {
        let slot: usize = slot_offset / 8;
        *bucket_index = slot.wrapping_shr(Self::kBitsPerBucketLog2 as u32);
        rt::check!(*bucket_index < Self::num_buckets(this), V8_Fatal, c"*bucket_index < (num_buckets())");
        *cell_index = slot.wrapping_shr(Self::kBitsPerCellLog2 as u32) as i32 & (Self::kCellsPerBucket - 1);
        *bit_index = slot as i32 & (Self::kBitsPerCell - 1);
    }

    #[inline]
    pub unsafe fn buckets(this: *mut Self) -> *mut *mut BasicSlotSet_8_Bucket {
        this as *mut *mut BasicSlotSet_8_Bucket
    }

    #[inline]
    pub unsafe fn bucket(this: *mut Self, bucket_index: usize) -> *mut *mut BasicSlotSet_8_Bucket {
        Self::buckets(this).add(bucket_index)
    }

    #[inline]
    pub unsafe fn set_num_buckets(this: *mut Self, num_buckets: usize) { *(this as *mut usize).sub(1) = num_buckets; }

    pub const kNumBucketsSize: i32 = size_of::<usize>() as i32;
}
