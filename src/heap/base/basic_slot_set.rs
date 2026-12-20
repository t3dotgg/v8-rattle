// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/basic-slot-set.h

use crate::src::base::atomic_utils::AsAtomicImpl;
use crate::src::base::logging::{CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::memory::{AlignedAlloc, AlignedFree};
use crate::src::copies::base::bits::CountTrailingZeros_u32_32;
use crate::src::heap::cppgc_internal::remembered_set::CompressedSlotVisitor_VisitSlotSet_Lambda;
use crate::src::heap::mark_compact::{
    MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2018,
    MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2069,
    MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5617,
    MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5632,
    RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_Lambda,
    RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5287,
    RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5300,
    RememberedSetUpdatingItem_UpdateUntypedTrustedToCodePointers_Lambda,
    RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5377,
    RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5391,
};
use crate::src::heap::minor_mark_sweep::MinorMarkSweepCollector_EvacuateExternalPointerReferencesDuringSweeping_Lambda;
use crate::src::heap::scavenger::{Scavenger_ScavengePage_Lambda_2481, Scavenger_ScavengePage_Lambda_2550};
use crate::src::heap::slot_set::{
    SlotSet_IterateAndTrackEmptyBuckets_Lambda_176, SlotSet_IterateAndTrackEmptyBuckets_Lambda_177,
    SlotSet_Iterate_Lambda_158, SlotSet_Iterate_Lambda_159, internal_SlotSet_Iterate_1_Lambda_Lambda_158_3185c,
    internal_SlotSet_Iterate_1_Lambda_Lambda_158_d4170, internal_SlotSet_Iterate_1_Lambda_Lambda_159_a2c89,
    internal_SlotSet_Iterate_1_Lambda_Lambda_159_c0771,
};
#[cfg(feature = "testing")]
use crate::test_::unittests::heap::base::basic_slot_set_unittest::{
    BasicSlotSet_IterateFromHalfway_Test_TestBody_Lambda, BasicSlotSet_Iterate_Test_TestBody_Lambda,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::RememberedSetExtractor_VisitPage_Lambda;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::heap_unittest::GetRememberedSetSize_Lambda;

pub type SlotCallbackResult = u32;
pub const KEEP_SLOT: SlotCallbackResult = 0;
pub const REMOVE_SLOT: SlotCallbackResult = 1;

/// Data structure for maintaining a set of slots.
///
/// On a high-level the set implements a 2-level bitmap. The set assumes that the
/// slots are `SlotGranularity`-aligned and splits the valid slot offset range
/// into buckets. Each bucket is a bitmap with a bit corresponding to a single
/// slot offset.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSet<const SlotGranularity: usize> {
    pub _empty: u8,
}

pub const kSystemPointerSize: usize = size_of::<*mut rt::c_void>();

pub type BasicSlotSet_AccessMode = u8;
pub const ATOMIC: BasicSlotSet_AccessMode = 0;
pub const NON_ATOMIC: BasicSlotSet_AccessMode = 1;

pub type BasicSlotSet_EmptyBucketMode = u32;
/// An empty bucket will be deallocated immediately.
pub const FREE_EMPTY_BUCKETS: BasicSlotSet_EmptyBucketMode = 0;
/// An empty bucket will be kept.
pub const KEEP_EMPTY_BUCKETS: BasicSlotSet_EmptyBucketMode = 1;

impl<const SlotGranularity: usize> BasicSlotSet<SlotGranularity> {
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
        let buckets_size = buckets.wrapping_mul(size_of::<*mut BasicSlotSet_Bucket<SlotGranularity>>());
        let size = (kNumBucketsSize as usize).wrapping_add(buckets_size);
        let allocation = AlignedAlloc(size, kSystemPointerSize);
        rt::check!(!allocation.is_null(), V8_Fatal, c"allocation");
        let slot_set = (allocation as *mut u8).offset(kNumBucketsSize as isize) as *mut Self;
        Self::set_num_buckets(slot_set, buckets);
        for i in 0..buckets {
            *Self::bucket(slot_set, i) = std::ptr::null_mut::<BasicSlotSet_Bucket<SlotGranularity>>();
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
            Self::ReleaseBucket(slot_set, i);
            i = i.wrapping_add(1);
        }
        AlignedFree((slot_set as *mut u8).offset((kNumBucketsSize as isize).wrapping_neg()) as *mut rt::c_void);
    }

    /// The slot offset specifies a slot at address page_start_ + slot_offset.
    /// AccessMode defines whether there can be concurrent access on the buckets
    /// or not.
    #[inline]
    pub unsafe fn Insert<const N: i32>(this: *mut Self, slot_offset: usize) {
        let mut bucket_index: usize = 0;
        let mut cell_index: i32 = 0;
        let mut bit_index: i32 = 0;
        Self::SlotToIndices::<N>(this, slot_offset, &raw mut bucket_index, &raw mut cell_index, &raw mut bit_index);
        let mut bucket = Self::LoadBucket(this, bucket_index);
        if bucket.is_null() {
            bucket = rt::new_at(
                rt::operator_new(size_of::<BasicSlotSet_Bucket<SlotGranularity>>())
                    as *mut BasicSlotSet_Bucket<SlotGranularity>,
                BasicSlotSet_Bucket::<SlotGranularity>::new(),
            );
            if !Self::SwapInNewBucket::<0>(this, bucket_index, bucket) {
                if !bucket.is_null() {
                    rt::operator_delete(bucket as *mut rt::c_void);
                }
                bucket = Self::LoadBucket(this, bucket_index);
            }
        }
        // Check that monotonicity is preserved, i.e., once a bucket is set we do
        // not free it concurrently.
        let mask: u32 = 1u32.wrapping_shl(bit_index as u32);
        if (BasicSlotSet_Bucket::<SlotGranularity>::LoadCell(bucket, cell_index) & mask) == 0 {
            BasicSlotSet_Bucket::<SlotGranularity>::SetCellBits(bucket, cell_index, mask);
        }
    }

    /// The slot offsets specify a range of slots at addresses:
    /// [page_start_ + start_offset ... page_start_ + end_offset).
    #[inline]
    pub unsafe fn RemoveRange<const N: i32, const M: i32>(
        this: *mut Self,
        start_offset: usize,
        end_offset: usize,
        buckets: usize,
        mode: BasicSlotSet_EmptyBucketMode,
    ) {
        let _cmp = CmpLEImpl_usize_usize(end_offset, buckets.wrapping_mul(N as usize).wrapping_mul(SlotGranularity));
        rt::check!(_cmp, V8_Fatal, c"end_offset <= buckets * kBitsPerBucket * SlotGranularity");
        let mut start_bucket: usize = 0;
        let mut start_cell: i32 = 0;
        let mut start_bit: i32 = 0;
        Self::SlotToIndices::<M>(this, start_offset, &raw mut start_bucket, &raw mut start_cell, &raw mut start_bit);
        let mut end_bucket: usize = 0;
        let mut end_cell: i32 = 0;
        let mut end_bit: i32 = 0;
        // SlotToIndices() checks that bucket index is within `size`. Since the API
        // allow for an exclusive end interval, we compute  the inclusive index and
        // then increment the bit again (with overflows).
        Self::SlotToIndices::<M>(
            this,
            end_offset.wrapping_sub(SlotGranularity),
            &raw mut end_bucket,
            &raw mut end_cell,
            &raw mut end_bit,
        );
        end_bit = end_bit.wrapping_add(1);
        if end_bit >= kBitsPerCell {
            end_bit = 0;
            end_cell = end_cell.wrapping_add(1);
            if end_cell >= kCellsPerBucket {
                end_cell = 0;
                end_bucket = end_bucket.wrapping_add(1);
            }
        }
        let start_mask: u32 = 1u32.wrapping_shl(start_bit as u32).wrapping_sub(1);
        let end_mask: u32 = !1u32.wrapping_shl(end_bit as u32).wrapping_sub(1);
        let mut bucket = std::ptr::null_mut::<BasicSlotSet_Bucket<SlotGranularity>>();
        if start_bucket == end_bucket && start_cell == end_cell {
            bucket = Self::LoadBucket(this, start_bucket);
            if !bucket.is_null() {
                BasicSlotSet_Bucket::<SlotGranularity>::ClearCellBits(bucket, start_cell, !(start_mask | end_mask));
            }
            return;
        }
        let mut current_bucket = start_bucket;
        let mut current_cell = start_cell;
        bucket = Self::LoadBucket(this, current_bucket);
        if !bucket.is_null() {
            BasicSlotSet_Bucket::<SlotGranularity>::ClearCellBits(bucket, current_cell, !start_mask);
        }
        current_cell = current_cell.wrapping_add(1);
        if current_bucket < end_bucket {
            if !bucket.is_null() {
                Self::ClearBucket(this, bucket, current_cell, kCellsPerBucket);
            }
            // The rest of the current bucket is cleared.
            // Move on to the next bucket.
            current_bucket = current_bucket.wrapping_add(1);
            current_cell = 0;
        }
        while current_bucket < end_bucket {
            if mode == FREE_EMPTY_BUCKETS {
                Self::ReleaseBucket(this, current_bucket);
            } else {
                bucket = Self::LoadBucket(this, current_bucket);
                if !bucket.is_null() {
                    Self::ClearBucket(this, bucket, 0, kCellsPerBucket);
                }
            }
            current_bucket = current_bucket.wrapping_add(1);
        }
        // All buckets between start_bucket and end_bucket are cleared.
        if current_bucket == buckets {
            return;
        }
        bucket = Self::LoadBucket(this, current_bucket);
        if bucket.is_null() {
            return;
        }
        while current_cell < end_cell {
            BasicSlotSet_Bucket::<SlotGranularity>::StoreCell(bucket, current_cell, 0);
            current_cell = current_cell.wrapping_add(1);
        }
        // All cells between start_cell and end_cell are cleared.
        BasicSlotSet_Bucket::<SlotGranularity>::ClearCellBits(bucket, end_cell, !end_mask);
    }

    #[inline]
    pub unsafe fn num_buckets(this: *const Self) -> usize { *(this as *const usize).sub(1) }

    #[inline]
    pub unsafe fn ClearBucket(
        this: *mut Self,
        bucket: *mut BasicSlotSet_Bucket<SlotGranularity>,
        start_cell: i32,
        end_cell: i32,
    ) {
        let mut current_cell = start_cell;
        while current_cell < kCellsPerBucket {
            BasicSlotSet_Bucket::<SlotGranularity>::StoreCell(bucket, current_cell, 0);
            current_cell = current_cell.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ReleaseBucket(this: *mut Self, bucket_index: usize) {
        let bucket = Self::LoadBucket(this, bucket_index);
        Self::StoreBucket(this, bucket_index, std::ptr::null_mut::<BasicSlotSet_Bucket<SlotGranularity>>());
        if !bucket.is_null() {
            rt::operator_delete(bucket as *mut rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn LoadBucket_Bucket_ptr_ptr(
        this: *mut Self,
        bucket: *mut *mut BasicSlotSet_Bucket<SlotGranularity>,
    ) -> *mut BasicSlotSet_Bucket<SlotGranularity> {
        if 0 == ATOMIC {
            return AsAtomicImpl::<isize>::Acquire_Load::<BasicSlotSet_Bucket<SlotGranularity>>(bucket);
        }
        *bucket
    }

    #[inline]
    pub unsafe fn LoadBucket(this: *mut Self, bucket_index: usize) -> *mut BasicSlotSet_Bucket<SlotGranularity> {
        Self::LoadBucket_Bucket_ptr_ptr(this, Self::bucket(this, bucket_index))
    }

    #[inline]
    pub unsafe fn StoreBucket_Bucket_ptr_ptr(
        this: *mut Self,
        bucket: *mut *mut BasicSlotSet_Bucket<SlotGranularity>,
        value: *mut BasicSlotSet_Bucket<SlotGranularity>,
    ) {
        if 0 == ATOMIC {
            AsAtomicImpl::<isize>::Release_Store::<BasicSlotSet_Bucket<SlotGranularity>>(bucket, value);
        } else {
            *bucket = value;
        }
    }

    #[inline]
    pub unsafe fn StoreBucket(this: *mut Self, bucket_index: usize, value: *mut BasicSlotSet_Bucket<SlotGranularity>) {
        Self::StoreBucket_Bucket_ptr_ptr(this, Self::bucket(this, bucket_index), value);
    }

    #[inline]
    pub unsafe fn SwapInNewBucket<const ACCESS_MODE: u8>(
        this: *mut Self,
        bucket_index: usize,
        value: *mut BasicSlotSet_Bucket<SlotGranularity>,
    ) -> bool {
        let b = Self::bucket(this, bucket_index);
        if ACCESS_MODE == ATOMIC {
            AsAtomicImpl::<isize>::Release_CompareAndSwap::<BasicSlotSet_Bucket<SlotGranularity>>(
                b,
                std::ptr::null_mut::<BasicSlotSet_Bucket<SlotGranularity>>(),
                value,
            )
            .is_null()
        } else {
            *b = value;
            true
        }
    }

    /// Converts the slot offset into bucket/cell/bit index.
    #[inline]
    pub unsafe fn SlotToIndices<const N: i32>(
        this: *mut Self,
        slot_offset: usize,
        bucket_index: *mut usize,
        cell_index: *mut i32,
        bit_index: *mut i32,
    ) {
        let slot = slot_offset / SlotGranularity;
        *bucket_index = slot.wrapping_shr(N as u32);
        // No SBXCHECK() in base.
        rt::check!(*bucket_index < Self::num_buckets(this), V8_Fatal, c"*bucket_index < (num_buckets())");
        *cell_index = slot.wrapping_shr(kBitsPerCellLog2 as u32) as i32 & (kCellsPerBucket - 1);
        *bit_index = slot as i32 & (kBitsPerCell - 1);
    }

    #[inline]
    pub unsafe fn buckets(this: *mut Self) -> *mut *mut BasicSlotSet_Bucket<SlotGranularity> {
        this as *mut *mut BasicSlotSet_Bucket<SlotGranularity>
    }

    #[inline]
    pub unsafe fn bucket(this: *mut Self, bucket_index: usize) -> *mut *mut BasicSlotSet_Bucket<SlotGranularity> {
        Self::buckets(this).add(bucket_index)
    }

    #[inline]
    pub unsafe fn set_num_buckets(this: *mut Self, num_buckets: usize) { *(this as *mut usize).sub(1) = num_buckets; }
}

impl BasicSlotSet<4> {
    #[inline]
    pub unsafe fn BucketsForSize(size: usize) -> usize {
        size.wrapping_add(4 * Self::base_kBitsPerBucket_b945e as usize).wrapping_sub(1)
            / (4 * Self::base_kBitsPerBucket_b945e as usize)
    }

    /// Converts bucket index into slot offset.
    #[inline]
    pub unsafe fn OffsetForBucket(bucket_index: usize) -> usize {
        bucket_index.wrapping_mul(4).wrapping_mul(Self::base_kBitsPerBucket_b945e as usize)
    }

    #[inline]
    pub unsafe fn Insert_1(this: *mut Self, slot_offset: usize) {
        let mut bucket_index: usize = 0;
        let mut cell_index: i32 = 0;
        let mut bit_index: i32 = 0;
        Self::SlotToIndices::<{ Self::base_kBitsPerBucketLog2_ab72a }>(
            this,
            slot_offset,
            &raw mut bucket_index,
            &raw mut cell_index,
            &raw mut bit_index,
        );
        let mut bucket = Self::LoadBucket(this, bucket_index);
        if bucket.is_null() {
            bucket = rt::new_at(
                rt::operator_new(size_of::<BasicSlotSet_Bucket<4>>()) as *mut BasicSlotSet_Bucket<4>,
                BasicSlotSet_Bucket::<4>::new(),
            );
            if !Self::SwapInNewBucket::<1>(this, bucket_index, bucket) {
                if !bucket.is_null() {
                    rt::operator_delete(bucket as *mut rt::c_void);
                }
                bucket = Self::LoadBucket(this, bucket_index);
            }
        }
        // Check that monotonicity is preserved, i.e., once a bucket is set we do
        // not free it concurrently.
        let mask: u32 = 1u32.wrapping_shl(bit_index as u32);
        BasicSlotSet_Bucket::<4>::SetCellBits_1(bucket, cell_index, mask);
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
    pub unsafe fn base_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_266_15735(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: CompressedSlotVisitor_VisitSlotSet_Lambda,
        mode: BasicSlotSet_EmptyBucketMode,
    ) -> usize {
        Self::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_15725(
            this,
            chunk_start,
            start_bucket,
            end_bucket,
            callback,
            base_BasicSlotSet_4_Iterate_0_Lambda_Lambda_270_1a01d { this_: this, mode, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn Iterate_1_Lambda(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: MinorMarkSweepCollector_EvacuateExternalPointerReferencesDuringSweeping_Lambda,
        mode: BasicSlotSet_EmptyBucketMode,
    ) -> usize {
        Self::base_Iterate_1_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_f977b(
            this,
            chunk_start,
            start_bucket,
            end_bucket,
            callback,
            BasicSlotSet_4_Iterate_1_Lambda_Lambda { this_: this, mode, _of: std::marker::PhantomData },
        )
    }

    pub const base_kBitsPerBucket_b945e: i32 = kCellsPerBucket * kBitsPerCell;

    pub const base_kBitsPerBucketLog2_ab72a: i32 = kCellsPerBucketLog2 + kBitsPerCellLog2;

    #[inline]
    pub unsafe fn base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_15725(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: CompressedSlotVisitor_VisitSlotSet_Lambda,
        empty_bucket_callback: base_BasicSlotSet_4_Iterate_0_Lambda_Lambda_270_1a01d,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset = bucket_index.wrapping_shl(Self::base_kBitsPerBucketLog2_ab72a as u32);
                let mut i: i32 = 0;
                while i < kCellsPerBucket {
                    let mut cell = BasicSlotSet_Bucket::<4>::LoadCell(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if CompressedSlotVisitor_VisitSlotSet_Lambda::call(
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
                            BasicSlotSet_Bucket::<4>::ClearCellBits(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    base_BasicSlotSet_4_Iterate_0_Lambda_Lambda_270_1a01d::call(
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
    pub unsafe fn base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_ff4f9(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: SlotSet_Iterate_Lambda_158<0, MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5617>,
        empty_bucket_callback: SlotSet_Iterate_Lambda_159<
            0,
            MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5617,
        >,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset = bucket_index.wrapping_shl(Self::base_kBitsPerBucketLog2_ab72a as u32);
                let mut i: i32 = 0;
                while i < kCellsPerBucket {
                    let mut cell = BasicSlotSet_Bucket::<4>::LoadCell(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if SlotSet_Iterate_Lambda_158::<
                                0,
                                MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5617,
                            >::internal_call_usize_const_87cea(
                                &raw const callback, chunk_start.wrapping_add(slot)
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
                            BasicSlotSet_Bucket::<4>::ClearCellBits(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    SlotSet_Iterate_Lambda_159::<0, MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5617>::call(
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
    pub unsafe fn base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_07bb2(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: SlotSet_Iterate_Lambda_158<0, RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5287>,
        empty_bucket_callback: SlotSet_Iterate_Lambda_159<
            0,
            RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5287,
        >,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset = bucket_index.wrapping_shl(Self::base_kBitsPerBucketLog2_ab72a as u32);
                let mut i: i32 = 0;
                while i < kCellsPerBucket {
                    let mut cell = BasicSlotSet_Bucket::<4>::LoadCell(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if SlotSet_Iterate_Lambda_158::<
                                0,
                                RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5287,
                            >::internal_call_usize_const_ce153(
                                &raw const callback, chunk_start.wrapping_add(slot)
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
                            BasicSlotSet_Bucket::<4>::ClearCellBits(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    SlotSet_Iterate_Lambda_159::<0, RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5287>::call(&raw const empty_bucket_callback, bucket_index);
                }
                new_count = new_count.wrapping_add(in_bucket_count);
            }
        }
        new_count
    }

    #[inline]
    pub unsafe fn base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_b6c35(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: SlotSet_Iterate_Lambda_158<0, RememberedSetUpdatingItem_UpdateUntypedTrustedToCodePointers_Lambda>,
        empty_bucket_callback: SlotSet_Iterate_Lambda_159<
            0,
            RememberedSetUpdatingItem_UpdateUntypedTrustedToCodePointers_Lambda,
        >,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset = bucket_index.wrapping_shl(Self::base_kBitsPerBucketLog2_ab72a as u32);
                let mut i: i32 = 0;
                while i < kCellsPerBucket {
                    let mut cell = BasicSlotSet_Bucket::<4>::LoadCell(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if SlotSet_Iterate_Lambda_158::<
                                0,
                                RememberedSetUpdatingItem_UpdateUntypedTrustedToCodePointers_Lambda,
                            >::internal_call_usize_const_149ea(
                                &raw const callback, chunk_start.wrapping_add(slot)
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
                            BasicSlotSet_Bucket::<4>::ClearCellBits(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    SlotSet_Iterate_Lambda_159::<0, RememberedSetUpdatingItem_UpdateUntypedTrustedToCodePointers_Lambda>::call(&raw const empty_bucket_callback, bucket_index);
                }
                new_count = new_count.wrapping_add(in_bucket_count);
            }
        }
        new_count
    }

    #[inline]
    pub unsafe fn base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_e670c(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: SlotSet_Iterate_Lambda_158<0, RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5300>,
        empty_bucket_callback: SlotSet_Iterate_Lambda_159<
            0,
            RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5300,
        >,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset = bucket_index.wrapping_shl(Self::base_kBitsPerBucketLog2_ab72a as u32);
                let mut i: i32 = 0;
                while i < kCellsPerBucket {
                    let mut cell = BasicSlotSet_Bucket::<4>::LoadCell(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if SlotSet_Iterate_Lambda_158::<
                                0,
                                RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5300,
                            >::internal_call_usize_const_4d7c6(
                                &raw const callback, chunk_start.wrapping_add(slot)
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
                            BasicSlotSet_Bucket::<4>::ClearCellBits(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    SlotSet_Iterate_Lambda_159::<0, RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5300>::call(&raw const empty_bucket_callback, bucket_index);
                }
                new_count = new_count.wrapping_add(in_bucket_count);
            }
        }
        new_count
    }

    #[inline]
    pub unsafe fn base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_85225(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: SlotSet_Iterate_Lambda_158<0, MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5632>,
        empty_bucket_callback: SlotSet_Iterate_Lambda_159<
            0,
            MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5632,
        >,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset = bucket_index.wrapping_shl(Self::base_kBitsPerBucketLog2_ab72a as u32);
                let mut i: i32 = 0;
                while i < kCellsPerBucket {
                    let mut cell = BasicSlotSet_Bucket::<4>::LoadCell(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if SlotSet_Iterate_Lambda_158::<
                                0,
                                MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5632,
                            >::internal_call_usize_const_574d4(
                                &raw const callback, chunk_start.wrapping_add(slot)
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
                            BasicSlotSet_Bucket::<4>::ClearCellBits(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    SlotSet_Iterate_Lambda_159::<0, MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5632>::call(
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
    pub unsafe fn base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_c9b76(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: SlotSet_Iterate_Lambda_158<
            0,
            RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5377,
        >,
        empty_bucket_callback: SlotSet_Iterate_Lambda_159<
            0,
            RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5377,
        >,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset = bucket_index.wrapping_shl(Self::base_kBitsPerBucketLog2_ab72a as u32);
                let mut i: i32 = 0;
                while i < kCellsPerBucket {
                    let mut cell = BasicSlotSet_Bucket::<4>::LoadCell(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if SlotSet_Iterate_Lambda_158::<
                                0,
                                RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5377,
                            >::internal_call_usize_const_6b088(
                                &raw const callback, chunk_start.wrapping_add(slot)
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
                            BasicSlotSet_Bucket::<4>::ClearCellBits(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    SlotSet_Iterate_Lambda_159::<
                        0,
                        RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5377,
                    >::call(&raw const empty_bucket_callback, bucket_index);
                }
                new_count = new_count.wrapping_add(in_bucket_count);
            }
        }
        new_count
    }

    #[inline]
    pub unsafe fn base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_bf523(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: SlotSet_Iterate_Lambda_158<0, MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2018>,
        empty_bucket_callback: SlotSet_Iterate_Lambda_159<
            0,
            MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2018,
        >,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset = bucket_index.wrapping_shl(Self::base_kBitsPerBucketLog2_ab72a as u32);
                let mut i: i32 = 0;
                while i < kCellsPerBucket {
                    let mut cell = BasicSlotSet_Bucket::<4>::LoadCell(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if SlotSet_Iterate_Lambda_158::<0, MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2018>::internal_call_usize_const_fdaf0(&raw const callback, chunk_start.wrapping_add(slot)) == KEEP_SLOT {
                                in_bucket_count = in_bucket_count.wrapping_add(1);
                            } else {
                                mask |= bit_mask;
                            }
                            cell ^= bit_mask;
                        }
                        let new_cell = old_cell & !mask;
                        if old_cell != new_cell {
                            BasicSlotSet_Bucket::<4>::ClearCellBits(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    SlotSet_Iterate_Lambda_159::<0, MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2018>::call(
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
    pub unsafe fn base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_b11e6(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: SlotSet_Iterate_Lambda_158<0, MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2069>,
        empty_bucket_callback: SlotSet_Iterate_Lambda_159<
            0,
            MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2069,
        >,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset = bucket_index.wrapping_shl(Self::base_kBitsPerBucketLog2_ab72a as u32);
                let mut i: i32 = 0;
                while i < kCellsPerBucket {
                    let mut cell = BasicSlotSet_Bucket::<4>::LoadCell(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if SlotSet_Iterate_Lambda_158::<0, MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2069>::internal_call_usize_const_f812d(&raw const callback, chunk_start.wrapping_add(slot)) == KEEP_SLOT {
                                in_bucket_count = in_bucket_count.wrapping_add(1);
                            } else {
                                mask |= bit_mask;
                            }
                            cell ^= bit_mask;
                        }
                        let new_cell = old_cell & !mask;
                        if old_cell != new_cell {
                            BasicSlotSet_Bucket::<4>::ClearCellBits(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    SlotSet_Iterate_Lambda_159::<0, MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2069>::call(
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
    pub unsafe fn base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_445e3(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: SlotSet_Iterate_Lambda_158<
            0,
            RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5391,
        >,
        empty_bucket_callback: SlotSet_Iterate_Lambda_159<
            0,
            RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5391,
        >,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset = bucket_index.wrapping_shl(Self::base_kBitsPerBucketLog2_ab72a as u32);
                let mut i: i32 = 0;
                while i < kCellsPerBucket {
                    let mut cell = BasicSlotSet_Bucket::<4>::LoadCell(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if SlotSet_Iterate_Lambda_158::<
                                0,
                                RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5391,
                            >::internal_call_usize_const_388f7(
                                &raw const callback, chunk_start.wrapping_add(slot)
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
                            BasicSlotSet_Bucket::<4>::ClearCellBits(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    SlotSet_Iterate_Lambda_159::<
                        0,
                        RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5391,
                    >::call(&raw const empty_bucket_callback, bucket_index);
                }
                new_count = new_count.wrapping_add(in_bucket_count);
            }
        }
        new_count
    }

    #[inline]
    pub unsafe fn base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_c432f(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: SlotSet_IterateAndTrackEmptyBuckets_Lambda_176<Scavenger_ScavengePage_Lambda_2550>,
        empty_bucket_callback: SlotSet_IterateAndTrackEmptyBuckets_Lambda_177<Scavenger_ScavengePage_Lambda_2550>,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset = bucket_index.wrapping_shl(Self::base_kBitsPerBucketLog2_ab72a as u32);
                let mut i: i32 = 0;
                while i < kCellsPerBucket {
                    let mut cell = BasicSlotSet_Bucket::<4>::LoadCell(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if SlotSet_IterateAndTrackEmptyBuckets_Lambda_176::<Scavenger_ScavengePage_Lambda_2550>::internal_call_usize_const_c400a(&raw const callback, chunk_start.wrapping_add(slot)) == KEEP_SLOT {
                                in_bucket_count = in_bucket_count.wrapping_add(1);
                            } else {
                                mask |= bit_mask;
                            }
                            cell ^= bit_mask;
                        }
                        let new_cell = old_cell & !mask;
                        if old_cell != new_cell {
                            BasicSlotSet_Bucket::<4>::ClearCellBits(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    SlotSet_IterateAndTrackEmptyBuckets_Lambda_177::<Scavenger_ScavengePage_Lambda_2550>::call(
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
    pub unsafe fn base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_f1b07(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: SlotSet_IterateAndTrackEmptyBuckets_Lambda_176<Scavenger_ScavengePage_Lambda_2481>,
        empty_bucket_callback: SlotSet_IterateAndTrackEmptyBuckets_Lambda_177<Scavenger_ScavengePage_Lambda_2481>,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset = bucket_index.wrapping_shl(Self::base_kBitsPerBucketLog2_ab72a as u32);
                let mut i: i32 = 0;
                while i < kCellsPerBucket {
                    let mut cell = BasicSlotSet_Bucket::<4>::LoadCell(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if SlotSet_IterateAndTrackEmptyBuckets_Lambda_176::<Scavenger_ScavengePage_Lambda_2481>::internal_call_usize_const_43dc6(&raw const callback, chunk_start.wrapping_add(slot)) == KEEP_SLOT {
                                in_bucket_count = in_bucket_count.wrapping_add(1);
                            } else {
                                mask |= bit_mask;
                            }
                            cell ^= bit_mask;
                        }
                        let new_cell = old_cell & !mask;
                        if old_cell != new_cell {
                            BasicSlotSet_Bucket::<4>::ClearCellBits(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    SlotSet_IterateAndTrackEmptyBuckets_Lambda_177::<Scavenger_ScavengePage_Lambda_2481>::call(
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
    pub unsafe fn base_Iterate_1_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_f977b(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: MinorMarkSweepCollector_EvacuateExternalPointerReferencesDuringSweeping_Lambda,
        empty_bucket_callback: BasicSlotSet_4_Iterate_1_Lambda_Lambda,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset = bucket_index.wrapping_shl(Self::base_kBitsPerBucketLog2_ab72a as u32);
                let mut i: i32 = 0;
                while i < kCellsPerBucket {
                    let mut cell = BasicSlotSet_Bucket::<4>::LoadCell_1(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if MinorMarkSweepCollector_EvacuateExternalPointerReferencesDuringSweeping_Lambda::call(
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
                            BasicSlotSet_Bucket::<4>::ClearCellBits_1(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    BasicSlotSet_4_Iterate_1_Lambda_Lambda::call(&raw const empty_bucket_callback, bucket_index);
                }
                new_count = new_count.wrapping_add(in_bucket_count);
            }
        }
        new_count
    }

    #[inline]
    pub unsafe fn base_Iterate_1_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_2ab37(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: internal_SlotSet_Iterate_1_Lambda_Lambda_158_3185c,
        empty_bucket_callback: internal_SlotSet_Iterate_1_Lambda_Lambda_159_a2c89,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset = bucket_index.wrapping_shl(Self::base_kBitsPerBucketLog2_ab72a as u32);
                let mut i: i32 = 0;
                while i < kCellsPerBucket {
                    let mut cell = BasicSlotSet_Bucket::<4>::LoadCell_1(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if internal_SlotSet_Iterate_1_Lambda_Lambda_158_3185c::internal_call_usize_const_be59c(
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
                            BasicSlotSet_Bucket::<4>::ClearCellBits_1(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    internal_SlotSet_Iterate_1_Lambda_Lambda_159_a2c89::call(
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
    pub unsafe fn base_Iterate_1_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_5a0da(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: internal_SlotSet_Iterate_1_Lambda_Lambda_158_d4170,
        empty_bucket_callback: internal_SlotSet_Iterate_1_Lambda_Lambda_159_c0771,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset = bucket_index.wrapping_shl(Self::base_kBitsPerBucketLog2_ab72a as u32);
                let mut i: i32 = 0;
                while i < kCellsPerBucket {
                    let mut cell = BasicSlotSet_Bucket::<4>::LoadCell_1(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if internal_SlotSet_Iterate_1_Lambda_Lambda_158_d4170::internal_call_usize_const_3bfa2(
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
                            BasicSlotSet_Bucket::<4>::ClearCellBits_1(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    internal_SlotSet_Iterate_1_Lambda_Lambda_159_c0771::call(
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSet_Iterate_Lambda<const SlotGranularity: usize, const ACCESS_MODE: u8, Callback> {
    pub this_: *mut BasicSlotSet<SlotGranularity>,
    pub mode: BasicSlotSet_EmptyBucketMode,
    pub _of: std::marker::PhantomData<Callback>,
}

#[cfg(feature = "testing")]
pub type base_BasicSlotSet_8_Iterate_0_Lambda_Lambda_270_47c57 =
    BasicSlotSet_Iterate_Lambda<8, 0, BasicSlotSet_IterateFromHalfway_Test_TestBody_Lambda>;

#[cfg(feature = "testing")]
pub type base_BasicSlotSet_8_Iterate_0_Lambda_Lambda_270_1fbcf =
    BasicSlotSet_Iterate_Lambda<8, 0, BasicSlotSet_Iterate_Test_TestBody_Lambda>;

#[cfg(feature = "unittests")]
pub type base_BasicSlotSet_4_Iterate_0_Lambda_Lambda_270_4141c =
    BasicSlotSet_Iterate_Lambda<4, 0, RememberedSetExtractor_VisitPage_Lambda>;

pub type base_BasicSlotSet_4_Iterate_0_Lambda_Lambda_270_1a01d =
    BasicSlotSet_Iterate_Lambda<4, 0, CompressedSlotVisitor_VisitSlotSet_Lambda>;

pub type BasicSlotSet_4_Iterate_1_Lambda_Lambda =
    BasicSlotSet_Iterate_Lambda<4, 1, MinorMarkSweepCollector_EvacuateExternalPointerReferencesDuringSweeping_Lambda>;

impl<const SlotGranularity: usize, const ACCESS_MODE: u8, Callback: Copy>
    BasicSlotSet_Iterate_Lambda<SlotGranularity, ACCESS_MODE, Callback>
{
    #[inline]
    pub unsafe fn call(this: *const Self, bucket_index: usize) {
        if (*this).mode == FREE_EMPTY_BUCKETS {
            BasicSlotSet::<SlotGranularity>::ReleaseBucket((*this).this_, bucket_index);
        }
    }
}

pub const kCellsPerBucket: i32 = 32;

pub const kCellsPerBucketLog2: i32 = 5;

pub const kBitsPerCell: i32 = 32;

pub const kBitsPerCellLog2: i32 = 5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSet_Bucket<const SlotGranularity: usize> {
    pub cells_: [u32; kCellsPerBucket as usize],
}

impl<const SlotGranularity: usize> BasicSlotSet_Bucket<SlotGranularity> {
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
    pub unsafe fn LoadCell(this: *mut Self, cell_index: i32) -> u32 {
        AsAtomicImpl::<i32>::Acquire_Load_u32(Self::cell(this, cell_index))
    }

    #[inline]
    pub unsafe fn SetCellBits(this: *mut Self, cell_index: i32, mask: u32) {
        AsAtomicImpl::<i32>::Release_SetBits_u32(Self::cell(this, cell_index), mask, mask);
    }

    #[inline]
    pub unsafe fn ClearCellBits(this: *mut Self, cell_index: i32, mask: u32) {
        AsAtomicImpl::<i32>::Release_SetBits_u32(Self::cell(this, cell_index), 0, mask);
    }

    #[inline]
    pub unsafe fn StoreCell(this: *mut Self, cell_index: i32, value: u32) {
        AsAtomicImpl::<i32>::Release_Store_u32(Self::cell(this, cell_index), value);
    }
}

impl BasicSlotSet_Bucket<4> {
    #[inline]
    pub unsafe fn LoadCell_1(this: *mut Self, cell_index: i32) -> u32 { *Self::cell(this, cell_index) }

    #[inline]
    pub unsafe fn SetCellBits_1(this: *mut Self, cell_index: i32, mask: u32) { *Self::cell(this, cell_index) |= mask; }

    #[inline]
    pub unsafe fn ClearCellBits_1(this: *mut Self, cell_index: i32, mask: u32) {
        *Self::cell(this, cell_index) &= !mask;
    }

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        for i in 0..kCellsPerBucket {
            if *(&raw const (*this).cells_ as *const u32).offset(i as isize) != 0 {
                return false;
            }
        }
        true
    }
}

impl BasicSlotSet<4> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn base_Iterate_usize_usize_usize_Lambda_Lambda_347_29651<const N: u32>(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: SlotSet_Iterate_Lambda_158<0, GetRememberedSetSize_Lambda<N>>,
        empty_bucket_callback: SlotSet_Iterate_Lambda_159<0, GetRememberedSetSize_Lambda<N>>,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset =
                    bucket_index.wrapping_shl(BasicSlotSet::<4>::base_kBitsPerBucketLog2_ab72a as u32);
                let mut i: i32 = 0;
                while i < kCellsPerBucket {
                    let mut cell = BasicSlotSet_Bucket::<4>::LoadCell(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if SlotSet_Iterate_Lambda_158::<0, GetRememberedSetSize_Lambda<N>>::internal_call_usize_const_05b51(&raw const callback, chunk_start.wrapping_add(slot)) == KEEP_SLOT {
                                in_bucket_count = in_bucket_count.wrapping_add(1);
                            } else {
                                mask |= bit_mask;
                            }
                            cell ^= bit_mask;
                        }
                        let new_cell = old_cell & !mask;
                        if old_cell != new_cell {
                            BasicSlotSet_Bucket::<4>::ClearCellBits(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    SlotSet_Iterate_Lambda_159::<0, GetRememberedSetSize_Lambda<N>>::call(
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
    pub unsafe fn base_Iterate_usize_usize_usize_Lambda_Lambda_347_b55c3<const N: u32>(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: SlotSet_Iterate_Lambda_158<0, RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_Lambda<N>>,
        empty_bucket_callback: SlotSet_Iterate_Lambda_159<
            0,
            RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_Lambda<N>,
        >,
    ) -> usize {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::LoadBucket(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset =
                    bucket_index.wrapping_shl(BasicSlotSet::<4>::base_kBitsPerBucketLog2_ab72a as u32);
                let mut i: i32 = 0;
                while i < kCellsPerBucket {
                    let mut cell = BasicSlotSet_Bucket::<4>::LoadCell(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = CountTrailingZeros_u32_32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(4);
                            if SlotSet_Iterate_Lambda_158::<
                                0,
                                RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_Lambda<N>,
                            >::internal_call_usize_const_596a3(
                                &raw const callback, chunk_start.wrapping_add(slot)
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
                            BasicSlotSet_Bucket::<4>::ClearCellBits(bucket, i, mask);
                        }
                    }
                    i = i.wrapping_add(1);
                    cell_offset = cell_offset.wrapping_add(kBitsPerCell as usize);
                }
                if in_bucket_count == 0 {
                    SlotSet_Iterate_Lambda_159::<0, RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_Lambda<N>>::call(&raw const empty_bucket_callback, bucket_index);
                }
                new_count = new_count.wrapping_add(in_bucket_count);
            }
        }
        new_count
    }
}

pub const kNumBucketsSize: i32 = size_of::<usize>() as i32;
