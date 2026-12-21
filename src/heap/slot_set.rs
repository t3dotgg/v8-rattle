// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/slot-set.cc, src/heap/slot-set.h

use crate::include::v8_internal::{KB, NULL_ADDRESS};
use crate::lib::map::{MapU32U32, eq_tree_const_iterator};
use crate::lib::memory::allocator;
use crate::lib::tree::TreeNodeU32U32;
use crate::lib::vector::vector;
use crate::src::base::atomic_utils::{AsAtomicImplCastHelperPtr, AsAtomicWord};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BitField};
use crate::src::base::build_config::PAGE_SIZE_BITS;
use crate::src::base::logging::check_with_msg;
use crate::src::base::small_vector::SmallVector;
use crate::src::common::globals::{BITS_PER_BYTE, SYSTEM_POINTER_SIZE, TAGGED_SIZE};
use crate::src::heap::base::basic_slot_set::{
    BITS_PER_CELL, BasicSlotSet, BasicSlotSetBucket, CELLS_PER_BUCKET, ClearCellBits, EmptyBucketMode, LoadCell,
    SlotCallbackResult,
};
use crate::src::objects::compressed_slots::CompressedMaybeObjectSlot;
use crate::src::utils::allocation::{aligned_alloc_with_retry, aligned_free};
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::base::basic_slot_set::BasicSlotSetAccessMode;

/// Possibly empty buckets (buckets that do not contain any slots) are discovered
/// by the scavenger. Buckets might become non-empty when promoting objects later
/// or in another thread, so all those buckets need to be revisited.
/// Track possibly empty buckets within a SlotSet in this data structure. The
/// class contains a word-sized bitmap, in case more bits are needed the bitmap
/// is replaced with a pointer to a malloc-allocated bitmap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PossiblyEmptyBuckets {
    pub bitmap: usize,
}

impl PossiblyEmptyBuckets {
    #[inline]
    pub unsafe fn new() -> Self { Self { bitmap: NULL_ADDRESS } }

    #[inline]
    pub unsafe fn destroy(&self) { self.release(); }

    #[inline]
    pub unsafe fn release(&self) {
        if self.is_allocated() {
            aligned_free(self.bitmap_array().cast());
        }
        self.m().bitmap = NULL_ADDRESS;
        rt::dcheck!(!self.is_allocated());
    }

    #[inline]
    pub unsafe fn insert(&self, bucket_index: usize, buckets: usize) {
        if self.is_allocated() {
            self.insert_allocated(bucket_index);
        } else if bucket_index.wrapping_add(1) < Self::BITS_PER_WORD as usize {
            self.m().bitmap |= 1usize.wrapping_shl(bucket_index.wrapping_add(1) as u32);
        } else {
            self.allocate(buckets);
            self.insert_allocated(bucket_index);
        }
    }

    pub unsafe fn insert_raw(p0: *mut Self, p1: usize, p2: usize) { (*p0).insert(p1, p2) }

    #[inline]
    pub unsafe fn contains(&self, bucket_index: usize) -> bool {
        if self.is_allocated() {
            let word_idx = bucket_index / Self::BITS_PER_WORD as usize;
            let word = self.bitmap_array().add(word_idx);
            (*word & (1 << (bucket_index % Self::BITS_PER_WORD as usize))) != 0
        } else if bucket_index.wrapping_add(1) < Self::BITS_PER_WORD as usize {
            (self.bitmap & 1usize.wrapping_shl(bucket_index.wrapping_add(1) as u32)) != 0
        } else {
            false
        }
    }

    #[inline]
    pub unsafe fn is_empty(&self) -> bool { self.bitmap == NULL_ADDRESS }

    pub unsafe fn is_empty_raw(p0: *const Self) -> bool { (*p0).is_empty() }

    pub const POINTER_TAG: usize = 1;

    pub const WORD_SIZE: i32 = size_of::<usize>() as i32;

    pub const BITS_PER_WORD: i32 = Self::WORD_SIZE * BITS_PER_BYTE;

    #[inline]
    pub unsafe fn is_allocated(&self) -> bool { (self.bitmap & Self::POINTER_TAG) != 0 }

    #[inline]
    pub unsafe fn allocate(&self, buckets: usize) {
        rt::dcheck!(!self.is_allocated());
        let words = Self::words_for_buckets(buckets);
        let ptr = aligned_alloc_with_retry(words.wrapping_mul(Self::WORD_SIZE as usize), SYSTEM_POINTER_SIZE as usize)
            .cast::<usize>();
        *ptr.add(0).m() = self.bitmap >> 1;
        for word_idx in 1..words {
            *ptr.add(word_idx).m() = 0;
        }
        self.m().bitmap = (ptr.raw() as usize).wrapping_add(Self::POINTER_TAG);
        rt::dcheck!(self.is_allocated());
    }

    #[inline]
    pub unsafe fn insert_allocated(&self, bucket_index: usize) {
        rt::dcheck!(self.is_allocated());
        let word_idx = bucket_index / Self::BITS_PER_WORD as usize;
        let word = self.bitmap_array().add(word_idx);
        *word.m() |= 1 << (bucket_index % Self::BITS_PER_WORD as usize);
    }

    #[inline]
    pub unsafe fn words_for_buckets(buckets: usize) -> usize {
        buckets.wrapping_add(Self::BITS_PER_WORD as usize).wrapping_sub(1) / Self::BITS_PER_WORD as usize
    }

    #[inline]
    // DCHECK(is_allocated());
    pub unsafe fn bitmap_array(&self) -> Ptr<usize> { Ptr::new((self.bitmap & !Self::POINTER_TAG) as *mut usize) }
}

impl rt::Destroy for PossiblyEmptyBuckets {
    #[inline(always)]
    unsafe fn destroy(this: *mut PossiblyEmptyBuckets) { PossiblyEmptyBuckets::destroy(&*this) }
}

const _: () = assert!(size_of::<PossiblyEmptyBuckets>() == SYSTEM_POINTER_SIZE as usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotSet {
    pub _empty: u8,
}

/// Buckets that don't belong to a set any more. They are freed together with
/// this object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemovedBuckets {
    pub buckets: SmallVector<Ptr<BasicSlotSetBucket<4>>, 16>,
}

impl RemovedBuckets {
    #[inline]
    pub unsafe fn construct(&self) { self.buckets.construct(); }

    #[inline]
    pub unsafe fn destroy(&self) {
        for bucket in rt::values(self.buckets.begin_mut(), self.buckets.end_mut()) {
            if !bucket.is_null() {
                rt::operator_delete(bucket.cast::<rt::c_void>());
            }
        }
        self.buckets.destroy();
    }
}

impl rt::Destroy for RemovedBuckets {
    #[inline(always)]
    unsafe fn destroy(this: *mut RemovedBuckets) { RemovedBuckets::destroy(&*this) }
}

impl SlotSet {
    pub const BUCKETS_REGULAR_PAGE: i32 = (1 << PAGE_SIZE_BITS) / TAGGED_SIZE / CELLS_PER_BUCKET / BITS_PER_CELL;

    #[inline]
    pub unsafe fn allocate(buckets: usize) -> Ptr<Self> { BasicSlotSet::<4>::allocate(buckets).cast() }

    /// Similar to BasicSlotSet::iterate() but Callback takes the parameter of type
    /// MaybeObjectSlot.
    #[inline]
    pub unsafe fn iterate<const N: u8>(
        &self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: impl Fn(CompressedMaybeObjectSlot) -> SlotCallbackResult + Copy,
        mode: EmptyBucketMode,
    ) -> usize
    where
        BasicSlotSetBucket<4>: LoadCell<N> + ClearCellBits<N>,
    {
        BasicSlotSet::<4>::iterate_closure::<N, { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 }>(
            self,
            chunk_start,
            start_bucket,
            end_bucket,
            move |slot: usize| callback(CompressedMaybeObjectSlot::new(slot)),
            move |bucket_index: usize| {
                if matches!(mode, EmptyBucketMode::FREE_EMPTY_BUCKETS) {
                    self.release_bucket(bucket_index);
                }
            },
        )
    }

    /// Similar to SlotSet::iterate() but marks potentially empty buckets
    /// internally. Assumes that the possibly empty-array was already cleared by
    /// check_possibly_empty_buckets.
    ///
    /// A bucket that had slots before stays, even if none of them is left: The
    /// mutator is likely to write to the same objects again, and would have to
    /// allocate the bucket anew. If it doesn't, the next iteration finds a bucket
    /// without slots and marks it.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn iterate_and_track_empty_buckets(
        &self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        callback: impl Fn(CompressedMaybeObjectSlot) -> SlotCallbackResult + Copy,
        possibly_empty_buckets: Ptr<PossiblyEmptyBuckets>,
    ) -> usize {
        let mut last_bucket_with_slots = end_bucket;
        BasicSlotSet::<4>::iterate_closure::<
            { BasicSlotSetAccessMode::ATOMIC as u8 },
            { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
        >(
            self,
            chunk_start,
            start_bucket,
            end_bucket,
            {
                let last_bucket_with_slots = last_bucket_with_slots.p();
                move |slot: usize| -> SlotCallbackResult {
                    *last_bucket_with_slots.m() = BasicSlotSet::<4>::bucket_for_slot(slot.wrapping_sub(chunk_start));
                    callback(CompressedMaybeObjectSlot::new(slot))
                }
            },
            {
                let last_bucket_with_slots = last_bucket_with_slots.p();
                move |bucket_index: usize| {
                    if bucket_index == *last_bucket_with_slots {
                        return;
                    }
                    possibly_empty_buckets.insert(bucket_index, end_bucket);
                }
            },
        )
    }

    /// Check whether possibly empty buckets are really empty. Empty buckets are
    /// removed and the possibly empty state is cleared for all buckets.
    #[inline]
    pub unsafe fn remove_possibly_empty_buckets(
        &self,
        buckets: usize,
        possibly_empty_buckets: Ptr<PossiblyEmptyBuckets>,
        removed_buckets: Ptr<RemovedBuckets>,
    ) -> bool {
        let mut empty = true;
        for bucket_index in 0..buckets {
            let bucket = self.load_bucket_usize(bucket_index);
            if !bucket.is_null() {
                if possibly_empty_buckets.contains(bucket_index) {
                    if bucket.is_empty() {
                        self.store_bucket_usize(bucket_index, Ptr::null());
                        removed_buckets.buckets.push_back(bucket);
                    } else {
                        empty = false;
                    }
                } else {
                    empty = false;
                }
            } else {
                // Unfortunately we cannot DCHECK here that the corresponding bit in
                // possibly_empty_buckets is not set. After scavenge, the
                // MergeOldToNewRememberedSets operation might remove a recorded bucket.
            }
        }
        possibly_empty_buckets.release();
        empty
    }

    /// Like remove_possibly_empty_buckets(), but frees the empty buckets.
    #[inline]
    pub unsafe fn check_possibly_empty_buckets(
        &self,
        buckets: usize,
        possibly_empty_buckets: Ptr<PossiblyEmptyBuckets>,
    ) -> bool {
        rt::object!(removed_buckets = RemovedBuckets::construct());
        self.remove_possibly_empty_buckets(buckets, possibly_empty_buckets, removed_buckets)
    }

    #[inline]
    pub unsafe fn merge(&self, other: Ptr<Self>, buckets: usize) {
        for bucket_index in 0..buckets {
            let other_bucket = other.load_bucket_usize(bucket_index);
            if other_bucket.is_null() {
                continue;
            }
            let bucket = self.load_bucket_usize(bucket_index);
            if bucket.is_null() {
                other.store_bucket_usize(bucket_index, Ptr::null());
                self.store_bucket_usize(bucket_index, other_bucket);
            } else {
                for cell_index in 0..CELLS_PER_BUCKET {
                    bucket.set_cell_bits_non_atomic(cell_index, other_bucket.load_cell_non_atomic(cell_index));
                }
            }
        }
    }
}

rt::derives!(SlotSet as BasicSlotSet<4>);

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SlotType {
    /// Full pointer sized slot storing an object start address.
    /// RelocInfo::target_object/RelocInfo::set_target_object methods are used for
    /// accessing. Used when pointer is stored in the instruction stream.
    EmbeddedObjectFull,
    /// Tagged sized slot storing an object start address.
    /// RelocInfo::target_object/RelocInfo::set_target_object methods are used for
    /// accessing. Used when pointer is stored in the instruction stream.
    EmbeddedObjectCompressed,
    /// Full pointer sized slot storing instruction start of Code object.
    /// RelocInfo::target_address/RelocInfo::set_target_address methods are used
    /// for accessing. Used when pointer is stored in the instruction stream.
    CodeEntry,
    /// Raw full pointer sized slot. Slot is accessed directly. Used when pointer
    /// is stored in constant pool.
    ConstPoolEmbeddedObjectFull,
    /// Raw tagged sized slot. Slot is accessed directly. Used when pointer is
    /// stored in constant pool.
    ConstPoolEmbeddedObjectCompressed,
    /// Raw full pointer sized slot storing instruction start of Code object. Slot
    /// is accessed directly. Used when pointer is stored in constant pool.
    ConstPoolCodeEntry,
    /// Slot got cleared but has not been removed from the slot set.
    Cleared,
}

impl SlotType {
    pub const LAST: Self = Self::Cleared;
}

impl SlotType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::LAST as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// Data structure for maintaining a list of typed slots in a page.
/// Typed slots can only appear in Code objects, so
/// the maximum possible offset is limited by the
/// LargePage::MAX_CODE_PAGE_SIZE. The implementation is a chain of chunks,
/// where each chunk is an array of encoded (slot type, slot offset) pairs. There
/// is no duplicate detection and we do not expect many duplicates because typed
/// slots contain V8 internal pointers that are not directly exposed to JS.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlots {
    pub vptr: Ptr<rt::Table>,
    pub head: Ptr<TypedSlotsChunk>,
    pub tail: Ptr<TypedSlotsChunk>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlot {
    pub type_and_offset: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotsChunk {
    pub next: Ptr<TypedSlotsChunk>,
    pub buffer: vector<TypedSlot, allocator<TypedSlot>>,
}

impl TypedSlots {
    pub const MAX_OFFSET: i32 = 1 << 29;

    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TYPED_SLOTS_VTABLE)), head: Ptr::null(), tail: Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TypedSlotsVtable>>()).delete)(self.p().raw()) }
}

impl TypedSlotsChunk {
    #[inline]
    pub unsafe fn new() -> Self { Self { next: Ptr::null(), buffer: vector::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.buffer.destroy(); }
}

impl TypedSlots {
    pub const INITIAL_BUFFER_SIZE: usize = 100;

    pub const MAX_BUFFER_SIZE: usize = (16 * KB) as usize;

    #[inline]
    pub unsafe fn next_capacity(capacity: usize) -> usize { Self::MAX_BUFFER_SIZE.min(capacity.wrapping_mul(2)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotsVtable {
    pub destroy: unsafe fn(*mut TypedSlots),
    pub delete: unsafe fn(*mut TypedSlots),
}

pub static TYPED_SLOTS_VTABLE: rt::Const<(rt::VTable<TypedSlotsVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedSlotsVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

/// A multiset of per-page typed slots that allows concurrent iteration
/// clearing of invalid slots.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSet {
    pub base: TypedSlots,
    pub page_start: usize,
}

rt::derives!(TypedSlotSet, base: TypedSlots);

impl TypedSlotSet {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TypedSlotSetVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { TypedSlots::destroy(self); }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IterationMode {
    FREE_EMPTY_CHUNKS,
    KEEP_EMPTY_CHUNKS,
}

impl TypedSlotSet {
    #[inline]
    pub unsafe fn new(page_start: usize) -> Self {
        let mut this = Self { base: TypedSlots::new(), page_start };
        this.vptr = Ptr::new(rt::table!(TYPED_SLOT_SET_VTABLE));
        this
    }

    /// Iterate over all slots in the set and for each slot invoke the callback.
    /// If the callback returns REMOVE_SLOT then the slot is removed from the set.
    /// Returns the new number of slots.
    ///
    /// Sample usage:
    /// iterate([](SlotType slot_type, Address slot_address) {
    ///    if (good(slot_type, slot_address)) return KEEP_SLOT;
    ///    else return REMOVE_SLOT;
    /// });
    /// This can run concurrently to clear_invalid_slots().
    #[inline]
    pub unsafe fn iterate(
        &self,
        callback: impl Fn(SlotType, usize) -> SlotCallbackResult + Copy,
        mode: IterationMode,
    ) -> i32 {
        let mut chunk = self.head;
        let mut previous: Ptr<TypedSlotsChunk> = Ptr::null();
        let mut new_count: i32 = 0;
        while !chunk.is_null() {
            let mut empty = true;
            for slot in rt::each(chunk.buffer.begin_mut().__i, chunk.buffer.end_mut().__i) {
                let type_ = <BitField<SlotType, 29, 3>>::decode(slot.type_and_offset);
                if !matches!(type_, SlotType::Cleared) {
                    let offset = <BitField<i32, 0, 29>>::decode::<
                        { <BitField<i32, 0, 29>>::MASK_I32 },
                        { BIT_FIELD_SHIFT_0 },
                    >(slot.type_and_offset) as u32;
                    let addr = self.page_start.wrapping_add(offset as usize);
                    if matches!(callback(type_, addr), SlotCallbackResult::KEEP_SLOT) {
                        new_count = new_count.wrapping_add(1);
                        empty = false;
                    } else {
                        *slot.m() = Self::cleared_typed_slot();
                    }
                }
            }
            let next = chunk.next;
            if matches!(mode, IterationMode::FREE_EMPTY_CHUNKS) && empty {
                // We remove the chunk from the list but let it still point its next
                // chunk to allow concurrent iteration.
                if !previous.is_null() {
                    self.store_next(previous, next);
                } else {
                    self.store_head(next);
                }
                if !chunk.is_null() {
                    chunk.destroy();
                    rt::operator_delete(chunk.cast::<rt::c_void>());
                }
            } else {
                previous = chunk;
            }
            chunk = next;
        }
        new_count
    }

    pub unsafe fn iterate_slots_in_ranges(&self, callback: impl Fn(Ptr<TypedSlot>) + Copy, ranges: Ptr<MapU32U32>) {
        if ranges.empty() {
            return;
        }
        let mut chunk = self.load_head();
        while !chunk.is_null() {
            for slot in rt::each(chunk.buffer.begin_mut().__i, chunk.buffer.end_mut().__i) {
                let type_ = <BitField<SlotType, 29, 3>>::decode(slot.type_and_offset);
                if matches!(type_, SlotType::Cleared) {
                    continue;
                }
                let offset = <BitField<i32, 0, 29>>::decode::<{ <BitField<i32, 0, 29>>::MASK_I32 }, { BIT_FIELD_SHIFT_0 }>(
                    slot.type_and_offset,
                ) as u32;
                let upper_bound = ranges.upper_bound::<TreeNodeU32U32>(offset.p());
                if eq_tree_const_iterator(upper_bound, ranges.begin_3()) {
                    continue;
                }
                // upper_bounds points to the invalid range after the given slot. Hence,
                // we have to go to the previous element.
                upper_bound.post_dec(0);
                // DCHECK_LE(upper_bound->first, offset);
                if upper_bound.second > offset {
                    callback(slot);
                }
            }
            chunk = self.load_next(chunk);
        }
    }

    /// Atomic operations used by Iterate and clear_invalid_slots;
    #[inline]
    pub unsafe fn load_next(&self, chunk: Ptr<TypedSlotsChunk>) -> Ptr<TypedSlotsChunk> {
        AsAtomicWord::relaxed_load_typed_slots_chunk(chunk.next.p())
    }

    #[inline]
    pub unsafe fn store_next(&self, chunk: Ptr<TypedSlotsChunk>, next: Ptr<TypedSlotsChunk>) {
        AsAtomicWord::relaxed_store::<_, AsAtomicImplCastHelperPtr<Ptr<TypedSlotsChunk>>>(chunk.next.p(), next);
    }

    #[inline]
    pub unsafe fn load_head(&self) -> Ptr<TypedSlotsChunk> {
        AsAtomicWord::relaxed_load_typed_slots_chunk(self.head.p())
    }

    #[inline]
    pub unsafe fn store_head(&self, chunk: Ptr<TypedSlotsChunk>) {
        AsAtomicWord::relaxed_store::<_, AsAtomicImplCastHelperPtr<Ptr<TypedSlotsChunk>>>(self.head.p(), chunk);
    }

    #[inline]
    pub unsafe fn cleared_typed_slot() -> TypedSlot {
        TypedSlot {
            type_and_offset: <BitField<SlotType, 29, 3>>::encode(SlotType::Cleared)
                | <BitField<i32, 0, 29>>::encode::<{ <BitField<i32, 0, 29>>::MAX }, { BIT_FIELD_SHIFT_0 }>(0),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSetVtable {
    pub destroy: unsafe fn(*mut TypedSlotSet),
    pub delete: unsafe fn(*mut TypedSlotSet),
}

impl rt::Destroy for TypedSlotSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedSlotSet) { TypedSlotSet::destroy(&*this) }
}

pub static TYPED_SLOT_SET_VTABLE: rt::Const<(rt::VTable<TypedSlotSetVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedSlotSetVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

impl TypedSlots {
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_SLOTS_VTABLE));
        let mut chunk = self.head;
        while !chunk.is_null() {
            let next = chunk.next;
            if !chunk.is_null() {
                chunk.destroy();
                rt::operator_delete(chunk.cast::<rt::c_void>());
            }
            chunk = next;
        }
        self.m().head = Ptr::null();
        self.m().tail = Ptr::null();
    }

    pub unsafe fn insert(&self, type_: SlotType, offset: u32) {
        let slot = TypedSlot {
            type_and_offset: <BitField<SlotType, 29, 3>>::encode(type_)
                | <BitField<i32, 0, 29>>::encode::<{ <BitField<i32, 0, 29>>::MAX }, { BIT_FIELD_SHIFT_0 }>(
                    offset as i32,
                ),
        };
        let chunk = self.ensure_chunk();
        // DCHECK_LT(chunk->buffer.size(), chunk->buffer.capacity());
        chunk.buffer.push_back_copy(slot);
    }

    pub unsafe fn merge(&self, other: Ptr<Self>) {
        if other.head.is_null() {
            return;
        }
        if self.head.is_null() {
            self.m().head = other.head;
            self.m().tail = other.tail;
        } else {
            self.tail.m().next = other.head;
            self.m().tail = other.tail;
        }
        other.m().head = Ptr::null();
        other.m().tail = Ptr::null();
    }

    pub unsafe fn ensure_chunk(&self) -> Ptr<TypedSlotsChunk> {
        if self.head.is_null() {
            self.m().tail = self.new_chunk(Ptr::null(), Self::INITIAL_BUFFER_SIZE);
            self.m().head = self.tail;
        }
        if self.head.buffer.size() == self.head.buffer.capacity() {
            self.m().head = self.new_chunk(self.head, Self::next_capacity(self.head.buffer.capacity()));
        }
        self.head
    }

    pub unsafe fn new_chunk(&self, next: Ptr<TypedSlotsChunk>, capacity: usize) -> Ptr<TypedSlotsChunk> {
        let chunk = rt::new_at(
            rt::operator_new(size_of::<TypedSlotsChunk>()).cast::<TypedSlotsChunk>(),
            TypedSlotsChunk::new(),
        );
        chunk.m().next = next;
        chunk.buffer.reserve(capacity);
        // DCHECK_EQ(chunk->buffer.capacity(), capacity);
        chunk
    }
}

impl TypedSlotSet {
    /// Clears all slots that have the offset in the specified ranges.
    /// This can run concurrently to iterate().
    pub unsafe fn clear_invalid_slots(&self, invalid_ranges: Ptr<MapU32U32>) {
        self.iterate_slots_in_ranges(
            |slot: Ptr<TypedSlot>| {
                *slot.m() = Self::cleared_typed_slot();
            },
            invalid_ranges,
        );
    }

    /// Asserts that there are no recorded slots in the specified ranges.
    pub unsafe fn assert_no_invalid_slots(&self, invalid_ranges: Ptr<MapU32U32>) {
        self.iterate_slots_in_ranges(
            |slot: Ptr<TypedSlot>| {
                check_with_msg!(false, c"No slot in ranges expected.");
            },
            invalid_ranges,
        );
    }
}
