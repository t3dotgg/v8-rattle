// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/basic-slot-set.h

use crate::src::base::atomic_utils::{AsAtomic32, AsAtomicImplCastHelper, AsAtomicImplCastHelperPtr, AsAtomicWord};
use crate::src::base::logging::{check, check_2, check_le};
use crate::src::base::platform::memory::{aligned_alloc, aligned_free};
use crate::src::copies::base::bits::count_trailing_zeros_u32;
use rt::{Place as _, Ptr, Text as _};

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SlotCallbackResult {
    KEEP_SLOT,
    REMOVE_SLOT,
}

/// Data structure for maintaining a set of slots.
///
/// On a high-level the set implements a 2-level bitmap. The set assumes that the
/// slots are `SlotGranularity`-aligned and splits the valid slot offset range
/// into buckets. Each bucket is a bitmap with a bit corresponding to a single
/// slot offset.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSet<const SLOT_GRANULARITY: usize> {
    pub _empty: u8,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BasicSlotSetAccessMode {
    ATOMIC,
    NON_ATOMIC,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EmptyBucketMode {
    /// An empty bucket will be deallocated immediately.
    FREE_EMPTY_BUCKETS,
    /// An empty bucket will be kept.
    KEEP_EMPTY_BUCKETS,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSetBucket<const SLOT_GRANULARITY: usize> {
    pub cells: [u32; CELLS_PER_BUCKET as usize],
}

impl<const SLOT_GRANULARITY: usize> BasicSlotSetBucket<SLOT_GRANULARITY> {
    #[inline]
    pub unsafe fn new() -> Self { Self { cells: [0; CELLS_PER_BUCKET as usize] } }

    #[inline]
    pub unsafe fn cell(&self, cell_index: i32) -> Ptr<u32> { self.cells.p().cast::<u32>().offset(cell_index as isize) }

    #[inline]
    // DCHECK_LT(cell_index, CELLS_PER_BUCKET);
    pub unsafe fn load_cell(&self, cell_index: i32) -> u32 {
        AsAtomic32::acquire_load::<_, AsAtomicImplCastHelper<i32, u32>>(self.cell(cell_index))
    }

    #[inline]
    pub unsafe fn set_cell_bits(&self, cell_index: i32, mask: u32) {
        AsAtomic32::release_set_bits(self.cell(cell_index), mask, mask);
    }

    #[inline]
    pub unsafe fn clear_cell_bits(&self, cell_index: i32, mask: u32) {
        AsAtomic32::release_set_bits(self.cell(cell_index), 0, mask);
    }

    #[inline]
    pub unsafe fn store_cell(&self, cell_index: i32, value: u32) {
        AsAtomic32::release_store::<_, AsAtomicImplCastHelper<i32, u32>>(self.cell(cell_index), value);
    }
}

impl BasicSlotSetBucket<4> {
    #[inline]
    // DCHECK_LT(cell_index, CELLS_PER_BUCKET);
    pub unsafe fn load_cell_non_atomic(&self, cell_index: i32) -> u32 { *self.cell(cell_index) }

    #[inline]
    pub unsafe fn set_cell_bits_non_atomic(&self, cell_index: i32, mask: u32) { *self.cell(cell_index).m() |= mask; }

    #[inline]
    pub unsafe fn clear_cell_bits_non_atomic(&self, cell_index: i32, mask: u32) { *self.cell(cell_index).m() &= !mask; }

    #[inline]
    pub unsafe fn is_empty(&self) -> bool {
        for i in 0..CELLS_PER_BUCKET {
            if *self.cells.p().cast::<u32>().offset(i as isize) != 0 {
                return false;
            }
        }
        true
    }
}

pub const SYSTEM_POINTER_SIZE: usize = size_of::<Ptr<rt::c_void>>();

impl BasicSlotSetAccessMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::NON_ATOMIC as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl<const SLOT_GRANULARITY: usize> BasicSlotSet<SLOT_GRANULARITY> {
    #[inline]
    pub unsafe fn allocate(buckets: usize) -> Ptr<Self> {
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
        let buckets_size = buckets.wrapping_mul(size_of::<Ptr<BasicSlotSetBucket<SLOT_GRANULARITY>>>());
        let size = (NUM_BUCKETS_SIZE as usize).wrapping_add(buckets_size);
        let allocation = aligned_alloc(size, SYSTEM_POINTER_SIZE);
        check_2!(allocation, c"allocation");
        let slot_set = allocation.cast::<u8>().offset(NUM_BUCKETS_SIZE as isize).cast::<Self>();
        // DCHECK(is_aligned(reinterpret_cast<uintptr_t>(slot_set), SYSTEM_POINTER_SIZE));
        slot_set.set_num_buckets(buckets);
        for i in 0..buckets {
            *slot_set.bucket(i).m() = Ptr::null();
        }
        slot_set
    }

    #[inline]
    pub unsafe fn delete(slot_set: Ptr<Self>) {
        if slot_set.is_null() {
            return;
        }
        let mut i: usize = 0;
        while i < slot_set.num_buckets() {
            slot_set.release_bucket(i);
            i += 1;
        }
        aligned_free(slot_set.cast::<u8>().offset((NUM_BUCKETS_SIZE as isize).wrapping_neg()).cast());
    }

    /// The slot offset specifies a slot at address page_start + slot_offset.
    /// AccessMode defines whether there can be concurrent access on the buckets
    /// or not.
    #[inline]
    pub unsafe fn insert<const ACCESS_MODE: u8, const N: i32>(&self, slot_offset: usize)
    where
        Self: InsertAll<ACCESS_MODE, N>,
    {
        <Self as InsertAll<ACCESS_MODE, N>>::insert_all(self, slot_offset, 1);
    }

    /// Inserts all slots whose bits are set in {slots}. Its lowest bit stands for
    /// the slot at {slot_offset}, the next one for the slot after it. All of them
    /// have to lie in the same cell.
    #[inline]
    pub unsafe fn insert_all<const N: i32>(&self, slot_offset: usize, slots: u32) {
        let mut bucket_index: usize = 0;
        let mut cell_index: i32 = 0;
        let mut bit_index: i32 = 0;
        self.slot_to_indices::<N>(slot_offset, bucket_index.p(), cell_index.p(), bit_index.p());
        // DCHECK_EQ(slots, (slots << bit_index) >> bit_index);
        let mut bucket = self.load_bucket_usize(bucket_index);
        if bucket.is_null() {
            bucket = rt::new_at(
                rt::operator_new(size_of::<BasicSlotSetBucket<SLOT_GRANULARITY>>())
                    .cast::<BasicSlotSetBucket<SLOT_GRANULARITY>>(),
                BasicSlotSetBucket::<SLOT_GRANULARITY>::new(),
            );
            if !self.swap_in_new_bucket::<{ BasicSlotSetAccessMode::ATOMIC as u8 }>(bucket_index, bucket) {
                if !bucket.is_null() {
                    rt::operator_delete(bucket.cast::<rt::c_void>());
                }
                bucket = self.load_bucket_usize(bucket_index);
            }
        }
        // Check that monotonicity is preserved, i.e., once a bucket is set we do
        // not free it concurrently.
        // DCHECK(bucket != nullptr);
        // DCHECK_EQ(bucket->cells(), load_bucket<access_mode>(bucket_index)->cells());
        let mask = slots.wrapping_shl(bit_index as u32);
        if (bucket.load_cell(cell_index) & mask) != mask {
            bucket.set_cell_bits(cell_index, mask);
        }
    }

    /// The slot offsets specify a range of slots at addresses:
    /// [page_start + start_offset ... page_start + end_offset).
    #[inline]
    pub unsafe fn remove_range<const N: i32, const M: i32>(
        &self,
        start_offset: usize,
        end_offset: usize,
        buckets: usize,
        mode: EmptyBucketMode,
    ) {
        check_le!(
            end_offset,
            buckets.wrapping_mul(N as usize).wrapping_mul(SLOT_GRANULARITY),
            c"end_offset <= buckets * kBitsPerBucket * SlotGranularity"
        );
        // DCHECK_LE(start_offset, end_offset);
        let mut start_bucket: usize = 0;
        let mut start_cell: i32 = 0;
        let mut start_bit: i32 = 0;
        self.slot_to_indices::<M>(start_offset, start_bucket.p(), start_cell.p(), start_bit.p());
        let mut end_bucket: usize = 0;
        let mut end_cell: i32 = 0;
        let mut end_bit: i32 = 0;
        // slot_to_indices() checks that bucket index is within `size`. Since the API
        // allow for an exclusive end interval, we compute  the inclusive index and
        // then increment the bit again (with overflows).
        self.slot_to_indices::<M>(end_offset.wrapping_sub(SLOT_GRANULARITY), end_bucket.p(), end_cell.p(), end_bit.p());
        end_bit = end_bit.wrapping_add(1);
        if end_bit >= BITS_PER_CELL {
            end_bit = 0;
            end_cell = end_cell.wrapping_add(1);
            if end_cell >= CELLS_PER_BUCKET {
                end_cell = 0;
                end_bucket = end_bucket.wrapping_add(1);
            }
        }
        let start_mask: u32 = 1u32.wrapping_shl(start_bit as u32).wrapping_sub(1);
        let end_mask: u32 = !1u32.wrapping_shl(end_bit as u32).wrapping_sub(1);
        let mut bucket = Ptr::<BasicSlotSetBucket<SLOT_GRANULARITY>>::null();
        if start_bucket == end_bucket && start_cell == end_cell {
            bucket = self.load_bucket_usize(start_bucket);
            if !bucket.is_null() {
                bucket.clear_cell_bits(start_cell, !(start_mask | end_mask));
            }
            return;
        }
        let mut current_bucket = start_bucket;
        let mut current_cell = start_cell;
        bucket = self.load_bucket_usize(current_bucket);
        if !bucket.is_null() {
            bucket.clear_cell_bits(current_cell, !start_mask);
        }
        current_cell = current_cell.wrapping_add(1);
        if current_bucket < end_bucket {
            if !bucket.is_null() {
                self.clear_bucket(bucket, current_cell, CELLS_PER_BUCKET);
            }
            // The rest of the current bucket is cleared.
            // Move on to the next bucket.
            current_bucket += 1;
            current_cell = 0;
        }
        // DCHECK(current_bucket == end_bucket || (current_bucket < end_bucket && current_cell == 0));
        while current_bucket < end_bucket {
            if matches!(mode, EmptyBucketMode::FREE_EMPTY_BUCKETS) {
                self.release_bucket(current_bucket);
            } else {
                // DCHECK(mode == KEEP_EMPTY_BUCKETS);
                bucket = self.load_bucket_usize(current_bucket);
                if !bucket.is_null() {
                    self.clear_bucket(bucket, 0, CELLS_PER_BUCKET);
                }
            }
            current_bucket += 1;
        }
        // All buckets between start_bucket and end_bucket are cleared.
        // DCHECK(current_bucket == end_bucket);
        if current_bucket == buckets {
            return;
        }
        bucket = self.load_bucket_usize(current_bucket);
        // DCHECK(current_cell <= end_cell);
        if bucket.is_null() {
            return;
        }
        while current_cell < end_cell {
            bucket.store_cell(current_cell, 0);
            current_cell += 1;
        }
        // All cells between start_cell and end_cell are cleared.
        // DCHECK(current_bucket == end_bucket && current_cell == end_cell);
        bucket.clear_cell_bits(end_cell, !end_mask);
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
    /// iterate([](Address slot) {
    ///    if (good(slot)) return KEEP_SLOT;
    ///    else return REMOVE_SLOT;
    /// });
    ///
    /// Releases memory for empty buckets with FREE_EMPTY_BUCKETS.
    #[inline]
    pub unsafe fn iterate<const ACCESS_MODE: u8, const N: i32>(
        &self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: impl Fn(usize) -> SlotCallbackResult + Copy,
        mode: EmptyBucketMode,
    ) -> usize
    where
        BasicSlotSetBucket<SLOT_GRANULARITY>: LoadCell<ACCESS_MODE> + ClearCellBits<ACCESS_MODE>,
    {
        self.iterate_closure::<ACCESS_MODE, N>(
            chunk_start,
            start_bucket,
            end_bucket,
            callback,
            move |bucket_index: usize| {
                if matches!(mode, EmptyBucketMode::FREE_EMPTY_BUCKETS) {
                    self.release_bucket(bucket_index);
                }
            },
        )
    }

    #[inline]
    pub unsafe fn num_buckets(&self) -> usize { *self.p().cast::<usize>().sub(1) }

    #[inline]
    pub unsafe fn iterate_closure<const ACCESS_MODE: u8, const N: i32>(
        &self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: impl Fn(usize) -> SlotCallbackResult + Copy,
        empty_bucket_callback: impl Fn(usize) + Copy,
    ) -> usize
    where
        BasicSlotSetBucket<SLOT_GRANULARITY>: LoadCell<ACCESS_MODE> + ClearCellBits<ACCESS_MODE>,
    {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = self.load_bucket_usize(bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset = bucket_index << N;
                let mut i: i32 = 0;
                while i < CELLS_PER_BUCKET {
                    let mut cell =
                        <BasicSlotSetBucket<SLOT_GRANULARITY> as LoadCell<ACCESS_MODE>>::load_cell(&bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = count_trailing_zeros_u32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(SLOT_GRANULARITY);
                            if matches!(callback(chunk_start.wrapping_add(slot)), SlotCallbackResult::KEEP_SLOT) {
                                in_bucket_count = in_bucket_count.wrapping_add(1);
                            } else {
                                mask |= bit_mask;
                            }
                            cell ^= bit_mask;
                        }
                        let new_cell = old_cell & !mask;
                        if old_cell != new_cell {
                            <BasicSlotSetBucket<SLOT_GRANULARITY> as ClearCellBits<ACCESS_MODE>>::clear_cell_bits(
                                &bucket, i, mask,
                            );
                        }
                    }
                    i += 1;
                    cell_offset = cell_offset.wrapping_add(BITS_PER_CELL as usize);
                }
                if in_bucket_count == 0 {
                    empty_bucket_callback(bucket_index);
                }
                new_count = new_count.wrapping_add(in_bucket_count);
            }
        }
        new_count
    }

    #[inline]
    pub unsafe fn clear_bucket(
        &self,
        bucket: Ptr<BasicSlotSetBucket<SLOT_GRANULARITY>>,
        start_cell: i32,
        end_cell: i32,
    ) {
        // DCHECK_GE(start_cell, 0);
        // DCHECK_LE(end_cell, CELLS_PER_BUCKET);
        let mut current_cell = start_cell;
        while current_cell < CELLS_PER_BUCKET {
            bucket.store_cell(current_cell, 0);
            current_cell += 1;
        }
    }

    #[inline]
    pub unsafe fn release_bucket(&self, bucket_index: usize) {
        let bucket = self.load_bucket_usize(bucket_index);
        self.store_bucket_usize(bucket_index, Ptr::null());
        if !bucket.is_null() {
            rt::operator_delete(bucket.cast::<rt::c_void>());
        }
    }

    #[inline]
    pub unsafe fn load_bucket(
        &self,
        bucket: Ptr<Ptr<BasicSlotSetBucket<SLOT_GRANULARITY>>>,
    ) -> Ptr<BasicSlotSetBucket<SLOT_GRANULARITY>> {
        if BasicSlotSetAccessMode::ATOMIC == BasicSlotSetAccessMode::ATOMIC {
            return AsAtomicWord::acquire_load::<_, AsAtomicImplCastHelperPtr<Ptr<BasicSlotSetBucket<SLOT_GRANULARITY>>>>(
                bucket,
            );
        }
        *bucket
    }

    #[inline]
    pub unsafe fn load_bucket_usize(&self, bucket_index: usize) -> Ptr<BasicSlotSetBucket<SLOT_GRANULARITY>> {
        self.load_bucket(self.bucket(bucket_index))
    }

    #[inline]
    pub unsafe fn store_bucket(
        &self,
        bucket: Ptr<Ptr<BasicSlotSetBucket<SLOT_GRANULARITY>>>,
        value: Ptr<BasicSlotSetBucket<SLOT_GRANULARITY>>,
    ) {
        if BasicSlotSetAccessMode::ATOMIC == BasicSlotSetAccessMode::ATOMIC {
            AsAtomicWord::release_store::<_, AsAtomicImplCastHelperPtr<Ptr<BasicSlotSetBucket<SLOT_GRANULARITY>>>>(
                bucket, value,
            );
        } else {
            *bucket.m() = value;
        }
    }

    #[inline]
    pub unsafe fn store_bucket_usize(&self, bucket_index: usize, value: Ptr<BasicSlotSetBucket<SLOT_GRANULARITY>>) {
        self.store_bucket(self.bucket(bucket_index), value);
    }

    #[inline]
    pub unsafe fn swap_in_new_bucket<const ACCESS_MODE: u8>(
        &self,
        bucket_index: usize,
        value: Ptr<BasicSlotSetBucket<SLOT_GRANULARITY>>,
    ) -> bool {
        let b = self.bucket(bucket_index);
        if ACCESS_MODE == BasicSlotSetAccessMode::ATOMIC as u8 {
            AsAtomicWord::release_compare_and_swap::<
                Ptr<BasicSlotSetBucket<SLOT_GRANULARITY>>,
                AsAtomicImplCastHelperPtr<Ptr<BasicSlotSetBucket<SLOT_GRANULARITY>>>,
            >(b, Ptr::null(), value)
            .is_null()
        } else {
            // DCHECK_NULL(*b);
            *b.m() = value;
            true
        }
    }

    /// Converts the slot offset into bucket/cell/bit index.
    #[inline]
    pub unsafe fn slot_to_indices<const N: i32>(
        &self,
        slot_offset: usize,
        bucket_index: Ptr<usize>,
        cell_index: Ptr<i32>,
        bit_index: Ptr<i32>,
    ) {
        // DCHECK(is_aligned(slot_offset, SlotGranularity));
        let slot = slot_offset / SLOT_GRANULARITY;
        *bucket_index.m() = slot >> N;
        // No SBXCHECK() in base.
        check!(*bucket_index < self.num_buckets(), c"*bucket_index < (num_buckets())");
        *cell_index.m() = (slot >> BITS_PER_CELL_LOG2) as i32 & (CELLS_PER_BUCKET - 1);
        *bit_index.m() = slot as i32 & (BITS_PER_CELL - 1);
    }

    #[inline]
    pub unsafe fn buckets(&self) -> Ptr<Ptr<BasicSlotSetBucket<SLOT_GRANULARITY>>> { self.p().cast() }

    #[inline]
    pub unsafe fn bucket(&self, bucket_index: usize) -> Ptr<Ptr<BasicSlotSetBucket<SLOT_GRANULARITY>>> {
        self.buckets().add(bucket_index)
    }

    #[inline]
    pub unsafe fn set_num_buckets(&self, num_buckets: usize) { *self.p().cast::<usize>().sub(1).m() = num_buckets; }
}

impl BasicSlotSet<4> {
    #[inline]
    pub unsafe fn buckets_for_size(size: usize) -> usize {
        size.wrapping_add(4 * Self::BITS_PER_BUCKET as usize).wrapping_sub(1) / (4 * Self::BITS_PER_BUCKET as usize)
    }

    /// Converts bucket index into slot offset.
    #[inline]
    pub unsafe fn offset_for_bucket(bucket_index: usize) -> usize {
        bucket_index.wrapping_mul(4).wrapping_mul(Self::BITS_PER_BUCKET as usize)
    }

    #[inline]
    pub unsafe fn insert_all_non_atomic(&self, slot_offset: usize, slots: u32) {
        let mut bucket_index: usize = 0;
        let mut cell_index: i32 = 0;
        let mut bit_index: i32 = 0;
        self.slot_to_indices::<{ Self::BITS_PER_BUCKET_LOG2 }>(
            slot_offset,
            bucket_index.p(),
            cell_index.p(),
            bit_index.p(),
        );
        // DCHECK_EQ(slots, (slots << bit_index) >> bit_index);
        let mut bucket = self.load_bucket_usize(bucket_index);
        if bucket.is_null() {
            bucket = rt::new_at(
                rt::operator_new(size_of::<BasicSlotSetBucket<4>>()).cast::<BasicSlotSetBucket<4>>(),
                BasicSlotSetBucket::<4>::new(),
            );
            if !self.swap_in_new_bucket::<{ BasicSlotSetAccessMode::NON_ATOMIC as u8 }>(bucket_index, bucket) {
                if !bucket.is_null() {
                    rt::operator_delete(bucket.cast::<rt::c_void>());
                }
                bucket = self.load_bucket_usize(bucket_index);
            }
        }
        // Check that monotonicity is preserved, i.e., once a bucket is set we do
        // not free it concurrently.
        // DCHECK(bucket != nullptr);
        // DCHECK_EQ(bucket->cells(), load_bucket<access_mode>(bucket_index)->cells());
        let mask = slots.wrapping_shl(bit_index as u32);
        bucket.set_cell_bits_non_atomic(cell_index, mask);
    }

    pub const CELL_SIZE_BYTES_LOG2: i32 = 2;

    pub const BITS_PER_BUCKET: i32 = CELLS_PER_BUCKET * BITS_PER_CELL;

    pub const BITS_PER_BUCKET_LOG2: i32 = CELLS_PER_BUCKET_LOG2 + BITS_PER_CELL_LOG2;
}

pub const CELLS_PER_BUCKET: i32 = 32;

pub const CELLS_PER_BUCKET_LOG2: i32 = 5;

pub const BITS_PER_CELL: i32 = 32;

pub const BITS_PER_CELL_LOG2: i32 = 5;

pub const NUM_BUCKETS_SIZE: i32 = size_of::<usize>() as i32;

pub trait InsertAll<const ACCESS_MODE: u8, const N: i32>: Sized {
    unsafe fn insert_all(&self, slot_offset: usize, slots: u32);
}

impl<const SLOT_GRANULARITY: usize, const N: i32> InsertAll<{ BasicSlotSetAccessMode::ATOMIC as u8 }, N>
    for BasicSlotSet<SLOT_GRANULARITY>
{
    #[inline(always)]
    unsafe fn insert_all(&self, slot_offset: usize, slots: u32) {
        BasicSlotSet::<SLOT_GRANULARITY>::insert_all::<N>(self, slot_offset, slots)
    }
}

rt::forward!(BasicSlotSet<4> as InsertAll<{ BasicSlotSetAccessMode::NON_ATOMIC as u8 }, 0>: insert_all(&self, slot_offset: usize, slots: u32) = Self::insert_all_non_atomic);

impl<const SLOT_GRANULARITY: usize> LoadCell<{ BasicSlotSetAccessMode::ATOMIC as u8 }>
    for BasicSlotSetBucket<SLOT_GRANULARITY>
{
    #[inline(always)]
    unsafe fn load_cell(&self, cell_index: i32) -> u32 {
        BasicSlotSetBucket::<SLOT_GRANULARITY>::load_cell(self, cell_index)
    }
}

rt::forward!(BasicSlotSetBucket<4> as LoadCell<{ BasicSlotSetAccessMode::NON_ATOMIC as u8 }>: load_cell(&self, cell_index: i32) -> u32 = Self::load_cell_non_atomic);

impl<const SLOT_GRANULARITY: usize> ClearCellBits<{ BasicSlotSetAccessMode::ATOMIC as u8 }>
    for BasicSlotSetBucket<SLOT_GRANULARITY>
{
    #[inline(always)]
    unsafe fn clear_cell_bits(&self, cell_index: i32, mask: u32) {
        BasicSlotSetBucket::<SLOT_GRANULARITY>::clear_cell_bits(self, cell_index, mask)
    }
}

rt::forward!(BasicSlotSetBucket<4> as ClearCellBits<{ BasicSlotSetAccessMode::NON_ATOMIC as u8 }>: clear_cell_bits(&self, cell_index: i32, mask: u32) = Self::clear_cell_bits_non_atomic);

pub trait LoadCell<const ACCESS_MODE: u8>: Sized {
    unsafe fn load_cell(&self, cell_index: i32) -> u32;
}

pub trait ClearCellBits<const ACCESS_MODE: u8>: Sized {
    unsafe fn clear_cell_bits(&self, cell_index: i32, mask: u32);
}
