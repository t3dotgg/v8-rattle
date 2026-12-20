// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/basic-slot-set.h

use crate::src::base::atomic_utils::{AsAtomicImpl, AsAtomicImplCastHelper, AsAtomicImplCastHelperPtr};
use crate::src::base::logging::{check, check_2, check_le};
use crate::src::base::platform::memory::{aligned_alloc, aligned_free};
use crate::src::copies::base::bits::count_trailing_zeros_u32;
use crate::src::heap::cppgc_internal::remembered_set;
use crate::src::heap::cppgc_internal::remembered_set::VisitSlotSetClosure;
use crate::src::heap::minor_mark_sweep::EvacuateExternalPointerReferencesDuringSweepingClosure;
#[cfg(feature = "testing")]
use crate::test_::unittests::heap::base::basic_slot_set_unittest::{
    BasicSlotSetIterateFromHalfwayTestTestBodyClosure, BasicSlotSetIterateTestTestBodyClosure,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::VisitPageClosure;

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
    pub unsafe fn cell(this: *mut Self, cell_index: i32) -> *mut u32 {
        (&raw mut (*this).cells as *mut u32).offset(cell_index as isize)
    }

    #[inline]
    pub unsafe fn load_cell(this: *mut Self, cell_index: i32) -> u32 {
        AsAtomicImpl::<i32>::acquire_load::<u32, AsAtomicImplCastHelper<i32, u32>>(Self::cell(this, cell_index))
    }

    #[inline]
    pub unsafe fn set_cell_bits(this: *mut Self, cell_index: i32, mask: u32) {
        AsAtomicImpl::<i32>::release_set_bits(Self::cell(this, cell_index), mask, mask);
    }

    #[inline]
    pub unsafe fn clear_cell_bits(this: *mut Self, cell_index: i32, mask: u32) {
        AsAtomicImpl::<i32>::release_set_bits(Self::cell(this, cell_index), 0, mask);
    }

    #[inline]
    pub unsafe fn store_cell(this: *mut Self, cell_index: i32, value: u32) {
        AsAtomicImpl::<i32>::release_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            Self::cell(this, cell_index),
            value,
        );
    }
}

impl BasicSlotSetBucket<4> {
    #[inline]
    pub unsafe fn load_cell_non_atomic(this: *mut Self, cell_index: i32) -> u32 { *Self::cell(this, cell_index) }

    #[inline]
    pub unsafe fn set_cell_bits_non_atomic(this: *mut Self, cell_index: i32, mask: u32) {
        *Self::cell(this, cell_index) |= mask;
    }

    #[inline]
    pub unsafe fn clear_cell_bits_non_atomic(this: *mut Self, cell_index: i32, mask: u32) {
        *Self::cell(this, cell_index) &= !mask;
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool {
        for i in 0..CELLS_PER_BUCKET {
            if *(&raw const (*this).cells as *const u32).offset(i as isize) != 0 {
                return false;
            }
        }
        true
    }
}

pub const SYSTEM_POINTER_SIZE: usize = size_of::<*mut rt::c_void>();

impl BasicSlotSetAccessMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn access_mode(number: u8) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl<const SLOT_GRANULARITY: usize> BasicSlotSet<SLOT_GRANULARITY> {
    #[inline]
    pub unsafe fn allocate(buckets: usize) -> *mut Self {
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
        let buckets_size = buckets.wrapping_mul(size_of::<*mut BasicSlotSetBucket<SLOT_GRANULARITY>>());
        let size = (NUM_BUCKETS_SIZE as usize).wrapping_add(buckets_size);
        let allocation = aligned_alloc(size, SYSTEM_POINTER_SIZE);
        check_2!(allocation, c"allocation");
        let slot_set = (allocation as *mut u8).offset(NUM_BUCKETS_SIZE as isize) as *mut Self;
        Self::set_num_buckets(slot_set, buckets);
        for i in 0..buckets {
            *Self::bucket(slot_set, i) = std::ptr::null_mut::<BasicSlotSetBucket<SLOT_GRANULARITY>>();
        }
        slot_set
    }

    #[inline]
    pub unsafe fn delete(slot_set: *mut Self) {
        if slot_set.is_null() {
            return;
        }
        let mut i: usize = 0;
        while i < Self::num_buckets(slot_set) {
            Self::release_bucket(slot_set, i);
            i += 1;
        }
        aligned_free((slot_set as *mut u8).offset((NUM_BUCKETS_SIZE as isize).wrapping_neg()) as *mut rt::c_void);
    }

    /// The slot offset specifies a slot at address page_start + slot_offset.
    /// AccessMode defines whether there can be concurrent access on the buckets
    /// or not.
    #[inline]
    pub unsafe fn insert<const N: i32>(this: *mut Self, slot_offset: usize) {
        let mut bucket_index: usize = 0;
        let mut cell_index: i32 = 0;
        let mut bit_index: i32 = 0;
        Self::slot_to_indices::<N>(this, slot_offset, &raw mut bucket_index, &raw mut cell_index, &raw mut bit_index);
        let mut bucket = Self::load_bucket_usize(this, bucket_index);
        if bucket.is_null() {
            bucket = rt::new_at(
                rt::operator_new(size_of::<BasicSlotSetBucket<SLOT_GRANULARITY>>())
                    as *mut BasicSlotSetBucket<SLOT_GRANULARITY>,
                BasicSlotSetBucket::<SLOT_GRANULARITY>::new(),
            );
            if !Self::swap_in_new_bucket::<{ BasicSlotSetAccessMode::ATOMIC as u8 }>(this, bucket_index, bucket) {
                if !bucket.is_null() {
                    rt::operator_delete(bucket as *mut rt::c_void);
                }
                bucket = Self::load_bucket_usize(this, bucket_index);
            }
        }
        // Check that monotonicity is preserved, i.e., once a bucket is set we do
        // not free it concurrently.
        let mask: u32 = 1u32.wrapping_shl(bit_index as u32);
        if (BasicSlotSetBucket::<SLOT_GRANULARITY>::load_cell(bucket, cell_index) & mask) == 0 {
            BasicSlotSetBucket::<SLOT_GRANULARITY>::set_cell_bits(bucket, cell_index, mask);
        }
    }

    /// The slot offsets specify a range of slots at addresses:
    /// [page_start + start_offset ... page_start + end_offset).
    #[inline]
    pub unsafe fn remove_range<const N: i32, const M: i32>(
        this: *mut Self,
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
        let mut start_bucket: usize = 0;
        let mut start_cell: i32 = 0;
        let mut start_bit: i32 = 0;
        Self::slot_to_indices::<M>(this, start_offset, &raw mut start_bucket, &raw mut start_cell, &raw mut start_bit);
        let mut end_bucket: usize = 0;
        let mut end_cell: i32 = 0;
        let mut end_bit: i32 = 0;
        // slot_to_indices() checks that bucket index is within `size`. Since the API
        // allow for an exclusive end interval, we compute  the inclusive index and
        // then increment the bit again (with overflows).
        Self::slot_to_indices::<M>(
            this,
            end_offset.wrapping_sub(SLOT_GRANULARITY),
            &raw mut end_bucket,
            &raw mut end_cell,
            &raw mut end_bit,
        );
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
        let mut bucket = std::ptr::null_mut::<BasicSlotSetBucket<SLOT_GRANULARITY>>();
        if start_bucket == end_bucket && start_cell == end_cell {
            bucket = Self::load_bucket_usize(this, start_bucket);
            if !bucket.is_null() {
                BasicSlotSetBucket::<SLOT_GRANULARITY>::clear_cell_bits(bucket, start_cell, !(start_mask | end_mask));
            }
            return;
        }
        let mut current_bucket = start_bucket;
        let mut current_cell = start_cell;
        bucket = Self::load_bucket_usize(this, current_bucket);
        if !bucket.is_null() {
            BasicSlotSetBucket::<SLOT_GRANULARITY>::clear_cell_bits(bucket, current_cell, !start_mask);
        }
        current_cell = current_cell.wrapping_add(1);
        if current_bucket < end_bucket {
            if !bucket.is_null() {
                Self::clear_bucket(this, bucket, current_cell, CELLS_PER_BUCKET);
            }
            // The rest of the current bucket is cleared.
            // Move on to the next bucket.
            current_bucket += 1;
            current_cell = 0;
        }
        while current_bucket < end_bucket {
            if matches!(mode, EmptyBucketMode::FREE_EMPTY_BUCKETS) {
                Self::release_bucket(this, current_bucket);
            } else {
                bucket = Self::load_bucket_usize(this, current_bucket);
                if !bucket.is_null() {
                    Self::clear_bucket(this, bucket, 0, CELLS_PER_BUCKET);
                }
            }
            current_bucket += 1;
        }
        // All buckets between start_bucket and end_bucket are cleared.
        if current_bucket == buckets {
            return;
        }
        bucket = Self::load_bucket_usize(this, current_bucket);
        if bucket.is_null() {
            return;
        }
        while current_cell < end_cell {
            BasicSlotSetBucket::<SLOT_GRANULARITY>::store_cell(bucket, current_cell, 0);
            current_cell += 1;
        }
        // All cells between start_cell and end_cell are cleared.
        BasicSlotSetBucket::<SLOT_GRANULARITY>::clear_cell_bits(bucket, end_cell, !end_mask);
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
    pub unsafe fn iterate<Callback: Copy, const ACCESS_MODE: u8, const N: i32>(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: Callback,
        mode: EmptyBucketMode,
    ) -> usize
    where
        BasicSlotSetBucket<SLOT_GRANULARITY>: LoadCell<ACCESS_MODE> + ClearCellBits<ACCESS_MODE>,
        Callback: remembered_set::Call,
    {
        Self::iterate_empty_bucket_callback::<
            Callback,
            BasicSlotSetIterateClosure<SLOT_GRANULARITY, ACCESS_MODE, Callback>,
            N,
            ACCESS_MODE,
        >(
            this,
            chunk_start,
            start_bucket,
            end_bucket,
            callback,
            BasicSlotSetIterateClosure::<SLOT_GRANULARITY, ACCESS_MODE, Callback> {
                this_: this,
                mode,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn num_buckets(this: *const Self) -> usize { *(this as *const usize).sub(1) }

    #[inline]
    pub unsafe fn iterate_empty_bucket_callback<
        Callback: Copy,
        EmptyBucketCallback: Copy,
        const N: i32,
        const ACCESS_MODE: u8,
    >(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: Callback,
        empty_bucket_callback: EmptyBucketCallback,
    ) -> usize
    where
        BasicSlotSetBucket<SLOT_GRANULARITY>: LoadCell<ACCESS_MODE> + ClearCellBits<ACCESS_MODE>,
        Callback: remembered_set::Call,
        EmptyBucketCallback: Call,
    {
        let mut new_count: usize = 0;
        for bucket_index in start_bucket..end_bucket {
            let bucket = Self::load_bucket_usize(this, bucket_index);
            if !bucket.is_null() {
                let mut in_bucket_count: usize = 0;
                let mut cell_offset = bucket_index << N;
                let mut i: i32 = 0;
                while i < CELLS_PER_BUCKET {
                    let mut cell =
                        <BasicSlotSetBucket<SLOT_GRANULARITY> as LoadCell<ACCESS_MODE>>::load_cell(bucket, i);
                    if cell != 0 {
                        let old_cell = cell;
                        let mut mask: u32 = 0;
                        while cell != 0 {
                            let bit_offset = count_trailing_zeros_u32(cell) as i32;
                            let bit_mask: u32 = 1u32.wrapping_shl(bit_offset as u32);
                            let slot = cell_offset.wrapping_add(bit_offset as usize).wrapping_mul(SLOT_GRANULARITY);
                            if matches!(
                                <Callback as remembered_set::Call>::call(
                                    &raw const callback,
                                    chunk_start.wrapping_add(slot)
                                ),
                                SlotCallbackResult::KEEP_SLOT
                            ) {
                                in_bucket_count = in_bucket_count.wrapping_add(1);
                            } else {
                                mask |= bit_mask;
                            }
                            cell ^= bit_mask;
                        }
                        let new_cell = old_cell & !mask;
                        if old_cell != new_cell {
                            <BasicSlotSetBucket<SLOT_GRANULARITY> as ClearCellBits<ACCESS_MODE>>::clear_cell_bits(
                                bucket, i, mask,
                            );
                        }
                    }
                    i += 1;
                    cell_offset = cell_offset.wrapping_add(BITS_PER_CELL as usize);
                }
                if in_bucket_count == 0 {
                    <EmptyBucketCallback as Call>::call(&raw const empty_bucket_callback, bucket_index);
                }
                new_count = new_count.wrapping_add(in_bucket_count);
            }
        }
        new_count
    }

    #[inline]
    pub unsafe fn clear_bucket(
        this: *mut Self,
        bucket: *mut BasicSlotSetBucket<SLOT_GRANULARITY>,
        start_cell: i32,
        end_cell: i32,
    ) {
        let mut current_cell = start_cell;
        while current_cell < CELLS_PER_BUCKET {
            BasicSlotSetBucket::<SLOT_GRANULARITY>::store_cell(bucket, current_cell, 0);
            current_cell += 1;
        }
    }

    #[inline]
    pub unsafe fn release_bucket(this: *mut Self, bucket_index: usize) {
        let bucket = Self::load_bucket_usize(this, bucket_index);
        Self::store_bucket_usize(this, bucket_index, std::ptr::null_mut::<BasicSlotSetBucket<SLOT_GRANULARITY>>());
        if !bucket.is_null() {
            rt::operator_delete(bucket as *mut rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn load_bucket(
        this: *mut Self,
        bucket: *mut *mut BasicSlotSetBucket<SLOT_GRANULARITY>,
    ) -> *mut BasicSlotSetBucket<SLOT_GRANULARITY> {
        if BasicSlotSetAccessMode::ATOMIC == BasicSlotSetAccessMode::ATOMIC {
            return AsAtomicImpl::<isize>::acquire_load::<
                *mut BasicSlotSetBucket<SLOT_GRANULARITY>,
                AsAtomicImplCastHelperPtr<*mut BasicSlotSetBucket<SLOT_GRANULARITY>>,
            >(bucket);
        }
        *bucket
    }

    #[inline]
    pub unsafe fn load_bucket_usize(this: *mut Self, bucket_index: usize) -> *mut BasicSlotSetBucket<SLOT_GRANULARITY> {
        Self::load_bucket(this, Self::bucket(this, bucket_index))
    }

    #[inline]
    pub unsafe fn store_bucket(
        this: *mut Self,
        bucket: *mut *mut BasicSlotSetBucket<SLOT_GRANULARITY>,
        value: *mut BasicSlotSetBucket<SLOT_GRANULARITY>,
    ) {
        if BasicSlotSetAccessMode::ATOMIC == BasicSlotSetAccessMode::ATOMIC {
            AsAtomicImpl::<isize>::release_store::<
                *mut BasicSlotSetBucket<SLOT_GRANULARITY>,
                AsAtomicImplCastHelperPtr<*mut BasicSlotSetBucket<SLOT_GRANULARITY>>,
            >(bucket, value);
        } else {
            *bucket = value;
        }
    }

    #[inline]
    pub unsafe fn store_bucket_usize(
        this: *mut Self,
        bucket_index: usize,
        value: *mut BasicSlotSetBucket<SLOT_GRANULARITY>,
    ) {
        Self::store_bucket(this, Self::bucket(this, bucket_index), value);
    }

    #[inline]
    pub unsafe fn swap_in_new_bucket<const ACCESS_MODE: u8>(
        this: *mut Self,
        bucket_index: usize,
        value: *mut BasicSlotSetBucket<SLOT_GRANULARITY>,
    ) -> bool {
        let b = Self::bucket(this, bucket_index);
        if ACCESS_MODE == BasicSlotSetAccessMode::ATOMIC as u8 {
            AsAtomicImpl::<isize>::release_compare_and_swap::<
                *mut BasicSlotSetBucket<SLOT_GRANULARITY>,
                AsAtomicImplCastHelperPtr<*mut BasicSlotSetBucket<SLOT_GRANULARITY>>,
            >(b, std::ptr::null_mut::<BasicSlotSetBucket<SLOT_GRANULARITY>>(), value)
            .is_null()
        } else {
            *b = value;
            true
        }
    }

    /// Converts the slot offset into bucket/cell/bit index.
    #[inline]
    pub unsafe fn slot_to_indices<const N: i32>(
        this: *mut Self,
        slot_offset: usize,
        bucket_index: *mut usize,
        cell_index: *mut i32,
        bit_index: *mut i32,
    ) {
        let slot = slot_offset / SLOT_GRANULARITY;
        *bucket_index = slot >> N;
        // No SBXCHECK() in base.
        check!(*bucket_index < Self::num_buckets(this), c"*bucket_index < (num_buckets())");
        *cell_index = (slot >> BITS_PER_CELL_LOG2) as i32 & (CELLS_PER_BUCKET - 1);
        *bit_index = slot as i32 & (BITS_PER_CELL - 1);
    }

    #[inline]
    pub unsafe fn buckets(this: *mut Self) -> *mut *mut BasicSlotSetBucket<SLOT_GRANULARITY> {
        this as *mut *mut BasicSlotSetBucket<SLOT_GRANULARITY>
    }

    #[inline]
    pub unsafe fn bucket(this: *mut Self, bucket_index: usize) -> *mut *mut BasicSlotSetBucket<SLOT_GRANULARITY> {
        Self::buckets(this).add(bucket_index)
    }

    #[inline]
    pub unsafe fn set_num_buckets(this: *mut Self, num_buckets: usize) { *(this as *mut usize).sub(1) = num_buckets; }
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
    pub unsafe fn insert_non_atomic(this: *mut Self, slot_offset: usize) {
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
        let mut bucket = Self::load_bucket_usize(this, bucket_index);
        if bucket.is_null() {
            bucket = rt::new_at(
                rt::operator_new(size_of::<BasicSlotSetBucket<4>>()) as *mut BasicSlotSetBucket<4>,
                BasicSlotSetBucket::<4>::new(),
            );
            if !Self::swap_in_new_bucket::<{ BasicSlotSetAccessMode::NON_ATOMIC as u8 }>(this, bucket_index, bucket) {
                if !bucket.is_null() {
                    rt::operator_delete(bucket as *mut rt::c_void);
                }
                bucket = Self::load_bucket_usize(this, bucket_index);
            }
        }
        // Check that monotonicity is preserved, i.e., once a bucket is set we do
        // not free it concurrently.
        let mask: u32 = 1u32.wrapping_shl(bit_index as u32);
        BasicSlotSetBucket::<4>::set_cell_bits_non_atomic(bucket, cell_index, mask);
    }

    pub const BITS_PER_BUCKET: i32 = CELLS_PER_BUCKET * BITS_PER_CELL;

    pub const BITS_PER_BUCKET_LOG2: i32 = CELLS_PER_BUCKET_LOG2 + BITS_PER_CELL_LOG2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSetIterateClosure<const SLOT_GRANULARITY: usize, const ACCESS_MODE: u8, Callback> {
    pub this_: *mut BasicSlotSet<SLOT_GRANULARITY>,
    pub mode: EmptyBucketMode,
    pub _of: std::marker::PhantomData<Callback>,
}

impl<const SLOT_GRANULARITY: usize, const ACCESS_MODE: u8, Callback: Copy>
    BasicSlotSetIterateClosure<SLOT_GRANULARITY, ACCESS_MODE, Callback>
{
    #[inline]
    pub unsafe fn call(this: *const Self, bucket_index: usize) {
        if matches!((*this).mode, EmptyBucketMode::FREE_EMPTY_BUCKETS) {
            BasicSlotSet::<SLOT_GRANULARITY>::release_bucket((*this).this_, bucket_index);
        }
    }
}

pub const CELLS_PER_BUCKET: i32 = 32;

pub const CELLS_PER_BUCKET_LOG2: i32 = 5;

pub const BITS_PER_CELL: i32 = 32;

pub const BITS_PER_CELL_LOG2: i32 = 5;

pub const NUM_BUCKETS_SIZE: i32 = size_of::<usize>() as i32;

pub trait Insert<const ACCESS_MODE: u8, const N: i32>: Sized {
    unsafe fn insert(this: *mut Self, slot_offset: usize);
}

impl<const SLOT_GRANULARITY: usize, const N: i32> Insert<{ BasicSlotSetAccessMode::ATOMIC as u8 }, N>
    for BasicSlotSet<SLOT_GRANULARITY>
{
    #[inline(always)]
    unsafe fn insert(this: *mut Self, slot_offset: usize) {
        BasicSlotSet::<SLOT_GRANULARITY>::insert::<N>(this, slot_offset)
    }
}

impl Insert<{ BasicSlotSetAccessMode::NON_ATOMIC as u8 }, 0> for BasicSlotSet<4> {
    #[inline(always)]
    unsafe fn insert(this: *mut Self, slot_offset: usize) { BasicSlotSet::<4>::insert_non_atomic(this, slot_offset) }
}

#[cfg(feature = "testing")]
pub type BasicSlotSetIterateClosureTestBodyClosure = BasicSlotSetIterateClosure<
    8,
    { BasicSlotSetAccessMode::ATOMIC as u8 },
    BasicSlotSetIterateFromHalfwayTestTestBodyClosure,
>;

#[cfg(feature = "testing")]
pub type BasicSlotSetIterateClosureTestBodyClosure_2 =
    BasicSlotSetIterateClosure<8, { BasicSlotSetAccessMode::ATOMIC as u8 }, BasicSlotSetIterateTestTestBodyClosure>;

#[cfg(feature = "unittests")]
pub type BasicSlotSetIterateClosureVisitPageClosure =
    BasicSlotSetIterateClosure<4, { BasicSlotSetAccessMode::ATOMIC as u8 }, VisitPageClosure>;

pub type BasicSlotSetIterateClosureVisitSlotSetClosure =
    BasicSlotSetIterateClosure<4, { BasicSlotSetAccessMode::ATOMIC as u8 }, VisitSlotSetClosure>;

pub type BasicSlotSetIterateClosureEvacuateExternalPointerReferencesDuringSweepingClosure = BasicSlotSetIterateClosure<
    4,
    { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
    EvacuateExternalPointerReferencesDuringSweepingClosure,
>;

pub trait Call: Sized {
    unsafe fn call(this: *const Self, bucket_index: usize);
}

impl<const SLOT_GRANULARITY: usize, const ACCESS_MODE: u8, Callback: Copy> Call
    for BasicSlotSetIterateClosure<SLOT_GRANULARITY, ACCESS_MODE, Callback>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, bucket_index: usize) {
        BasicSlotSetIterateClosure::<SLOT_GRANULARITY, ACCESS_MODE, Callback>::call(this, bucket_index)
    }
}

pub trait LoadCell<const ACCESS_MODE: u8>: Sized {
    unsafe fn load_cell(this: *mut Self, cell_index: i32) -> u32;
}

impl<const SLOT_GRANULARITY: usize> LoadCell<{ BasicSlotSetAccessMode::ATOMIC as u8 }>
    for BasicSlotSetBucket<SLOT_GRANULARITY>
{
    #[inline(always)]
    unsafe fn load_cell(this: *mut Self, cell_index: i32) -> u32 {
        BasicSlotSetBucket::<SLOT_GRANULARITY>::load_cell(this, cell_index)
    }
}

impl LoadCell<{ BasicSlotSetAccessMode::NON_ATOMIC as u8 }> for BasicSlotSetBucket<4> {
    #[inline(always)]
    unsafe fn load_cell(this: *mut Self, cell_index: i32) -> u32 {
        BasicSlotSetBucket::<4>::load_cell_non_atomic(this, cell_index)
    }
}

pub trait ClearCellBits<const ACCESS_MODE: u8>: Sized {
    unsafe fn clear_cell_bits(this: *mut Self, cell_index: i32, mask: u32);
}

impl<const SLOT_GRANULARITY: usize> ClearCellBits<{ BasicSlotSetAccessMode::ATOMIC as u8 }>
    for BasicSlotSetBucket<SLOT_GRANULARITY>
{
    #[inline(always)]
    unsafe fn clear_cell_bits(this: *mut Self, cell_index: i32, mask: u32) {
        BasicSlotSetBucket::<SLOT_GRANULARITY>::clear_cell_bits(this, cell_index, mask)
    }
}

impl ClearCellBits<{ BasicSlotSetAccessMode::NON_ATOMIC as u8 }> for BasicSlotSetBucket<4> {
    #[inline(always)]
    unsafe fn clear_cell_bits(this: *mut Self, cell_index: i32, mask: u32) {
        BasicSlotSetBucket::<4>::clear_cell_bits_non_atomic(this, cell_index, mask)
    }
}
