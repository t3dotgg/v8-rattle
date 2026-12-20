// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/slot-set.cc, src/heap/slot-set.h

use crate::include::v8_internal::{KB, NULL_ADDRESS};
use crate::lib::map::{MapU32U32, __map_const_iterator, eq_tree_const_iterator};
use crate::lib::tree::{TreeConstIteratorU32ValueTypeU32, TreeNodeU32U32};
use crate::lib::vector::VectorTypedSlot;
use crate::src::base::atomic_utils::{AsAtomicImpl, AsAtomicImplCastHelperPtr};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BitFieldI32_0_29, BitFieldSlotType};
use crate::src::base::build_config::PAGE_SIZE_BITS;
use crate::src::base::logging::check_with_msg;
use crate::src::common::globals::{AccessMode, BITS_PER_BYTE, SYSTEM_POINTER_SIZE, TAGGED_SIZE};
use crate::src::heap::mark_compact;
use crate::src::heap::base::basic_slot_set;
use crate::src::heap::base::basic_slot_set::{
    BITS_PER_CELL, BasicSlotSet, BasicSlotSetAccessMode, BasicSlotSetBucket, CELLS_PER_BUCKET, ClearCellBits,
    EmptyBucketMode, LoadCell, SlotCallbackResult,
};
use crate::src::heap::cppgc_internal::remembered_set;
use crate::src::heap::mark_compact::UpdateUntypedOldToNewPointersClosure;
use crate::src::heap::minor_mark_sweep::MarkUntypedPointersClosure;
use crate::src::heap::mutable_page::RememberedSetType;
use crate::src::heap::scavenger::Call_2;
use crate::src::heap::young_generation_marking_visitor::{
    YoungGenerationMarkingVisitationMode, YoungGenerationMarkingVisitorVtable,
};
use crate::src::objects::compressed_slots::CompressedMaybeObjectSlot;
use crate::src::utils::allocation::{aligned_alloc_with_retry, aligned_free};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::heap_unittest::GetRememberedSetSizeClosure;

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
    pub unsafe fn destroy(this: *mut Self) { Self::release(this); }

    #[inline]
    pub unsafe fn release(this: *mut Self) {
        if Self::is_allocated(this) {
            aligned_free(Self::bitmap_array(this) as *mut rt::c_void);
        }
        (*this).bitmap = NULL_ADDRESS;
    }

    #[inline]
    pub unsafe fn insert(this: *mut Self, bucket_index: usize, buckets: usize) {
        if Self::is_allocated(this) {
            Self::insert_allocated(this, bucket_index);
        } else if bucket_index.wrapping_add(1) < Self::BITS_PER_WORD as usize {
            (*this).bitmap |= 1usize.wrapping_shl(bucket_index.wrapping_add(1) as u32);
        } else {
            Self::allocate(this, buckets);
            Self::insert_allocated(this, bucket_index);
        }
    }

    #[inline]
    pub unsafe fn contains(this: *mut Self, bucket_index: usize) -> bool {
        if Self::is_allocated(this) {
            let word_idx = bucket_index / Self::BITS_PER_WORD as usize;
            let word = Self::bitmap_array(this).add(word_idx);
            (*word & (1 << (bucket_index % Self::BITS_PER_WORD as usize))) != 0
        } else if bucket_index.wrapping_add(1) < Self::BITS_PER_WORD as usize {
            ((*this).bitmap & 1usize.wrapping_shl(bucket_index.wrapping_add(1) as u32)) != 0
        } else {
            false
        }
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).bitmap == NULL_ADDRESS }

    pub const POINTER_TAG: usize = 1;

    pub const WORD_SIZE: i32 = size_of::<usize>() as i32;

    pub const BITS_PER_WORD: i32 = Self::WORD_SIZE * BITS_PER_BYTE;

    #[inline]
    pub unsafe fn is_allocated(this: *mut Self) -> bool { ((*this).bitmap & Self::POINTER_TAG) != 0 }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, buckets: usize) {
        let words = Self::words_for_buckets(buckets);
        let ptr = aligned_alloc_with_retry(words.wrapping_mul(Self::WORD_SIZE as usize), SYSTEM_POINTER_SIZE as usize)
            as *mut usize;
        *ptr.add(0) = (*this).bitmap >> 1;
        for word_idx in 1..words {
            *ptr.add(word_idx) = 0;
        }
        (*this).bitmap = (ptr as usize).wrapping_add(Self::POINTER_TAG);
    }

    #[inline]
    pub unsafe fn insert_allocated(this: *mut Self, bucket_index: usize) {
        let word_idx = bucket_index / Self::BITS_PER_WORD as usize;
        let word = Self::bitmap_array(this).add(word_idx);
        *word |= 1 << (bucket_index % Self::BITS_PER_WORD as usize);
    }

    #[inline]
    pub unsafe fn words_for_buckets(buckets: usize) -> usize {
        buckets.wrapping_add(Self::BITS_PER_WORD as usize).wrapping_sub(1) / Self::BITS_PER_WORD as usize
    }

    #[inline]
    pub unsafe fn bitmap_array(this: *mut Self) -> *mut usize { ((*this).bitmap & !Self::POINTER_TAG) as *mut usize }
}

impl rt::Destroy for PossiblyEmptyBuckets {
    #[inline(always)]
    unsafe fn destroy(this: *mut PossiblyEmptyBuckets) { PossiblyEmptyBuckets::destroy(this) }
}

const _: () = assert!(size_of::<PossiblyEmptyBuckets>() == SYSTEM_POINTER_SIZE as usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotSet {
    pub _empty: u8,
}

impl SlotSet {
    pub const BUCKETS_REGULAR_PAGE: i32 = (1 << PAGE_SIZE_BITS) / TAGGED_SIZE / CELLS_PER_BUCKET / BITS_PER_CELL;

    #[inline]
    pub unsafe fn allocate(buckets: usize) -> *mut Self { BasicSlotSet::<4>::allocate(buckets) as *mut Self }

    /// Similar to BasicSlotSet::iterate() but Callback takes the parameter of type
    /// MaybeObjectSlot.
    #[inline]
    pub unsafe fn iterate<Callback: Copy, const ACCESS_MODE: i32, const N: u8>(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: Callback,
        mode: EmptyBucketMode,
    ) -> usize
    where
        BasicSlotSetBucket<4>: LoadCell<N> + ClearCellBits<N>,
        Callback: mark_compact::Call,
    {
        BasicSlotSet::<4>::iterate_empty_bucket_callback::<
            SlotSetIterateClosure<ACCESS_MODE, Callback>,
            SlotSetIterateClosure_2<ACCESS_MODE, Callback>,
            { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            N,
        >(
            this as *mut BasicSlotSet<4>,
            chunk_start,
            start_bucket,
            end_bucket,
            SlotSetIterateClosure::<ACCESS_MODE, Callback> { callback: &raw mut callback },
            SlotSetIterateClosure_2::<ACCESS_MODE, Callback> { this_: this, mode, _of: std::marker::PhantomData },
        )
    }

    /// Similar to SlotSet::iterate() but marks potentially empty buckets
    /// internally. Stores true in empty_bucket_found in case a potentially empty
    /// bucket was found. Assumes that the possibly empty-array was already cleared
    /// by check_possibly_empty_buckets.
    #[inline]
    pub unsafe fn iterate_and_track_empty_buckets<Callback: Copy>(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: Callback,
        possibly_empty_buckets: *mut PossiblyEmptyBuckets,
    ) -> usize
    where
        Callback: Call_2,
    {
        BasicSlotSet::<4>::iterate_empty_bucket_callback::<
            SlotSetIterateAndTrackEmptyBucketsClosure<Callback>,
            SlotSetIterateAndTrackEmptyBucketsClosure_2<Callback>,
            { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            { BasicSlotSetAccessMode::ATOMIC as u8 },
        >(
            this as *mut BasicSlotSet<4>,
            chunk_start,
            start_bucket,
            end_bucket,
            SlotSetIterateAndTrackEmptyBucketsClosure::<Callback> { callback: &raw mut callback },
            SlotSetIterateAndTrackEmptyBucketsClosure_2::<Callback> {
                possibly_empty_buckets,
                end_bucket,
                _of: std::marker::PhantomData,
            },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotSetIterateClosure<const ACCESS_MODE: i32, Callback> {
    pub callback: *mut Callback,
}

impl<const ACCESS_MODE: i32, Callback: Copy> SlotSetIterateClosure<ACCESS_MODE, Callback> {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: usize) -> SlotCallbackResult
    where
        Callback: mark_compact::Call,
    {
        <Callback as mark_compact::Call>::call((*this).callback, CompressedMaybeObjectSlot::new(slot))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotSetIterateClosure_2<const ACCESS_MODE: i32, Callback> {
    pub this_: *mut SlotSet,
    pub mode: EmptyBucketMode,
    pub _of: std::marker::PhantomData<Callback>,
}

impl<const ACCESS_MODE: i32, Callback: Copy> SlotSetIterateClosure_2<ACCESS_MODE, Callback> {
    #[inline]
    pub unsafe fn call(this: *const Self, bucket_index: usize) {
        if matches!((*this).mode, EmptyBucketMode::FREE_EMPTY_BUCKETS) {
            BasicSlotSet::<4>::release_bucket((*this).this_ as *mut BasicSlotSet<4>, bucket_index);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotSetIterateAndTrackEmptyBucketsClosure<Callback> {
    pub callback: *mut Callback,
}

impl<Callback: Copy> SlotSetIterateAndTrackEmptyBucketsClosure<Callback> {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: usize) -> SlotCallbackResult
    where
        Callback: Call_2,
    {
        <Callback as Call_2>::call((*this).callback, CompressedMaybeObjectSlot::new(slot))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotSetIterateAndTrackEmptyBucketsClosure_2<Callback> {
    pub possibly_empty_buckets: *mut PossiblyEmptyBuckets,
    pub end_bucket: usize,
    pub _of: std::marker::PhantomData<Callback>,
}

impl<Callback: Copy> SlotSetIterateAndTrackEmptyBucketsClosure_2<Callback> {
    #[inline]
    pub unsafe fn call(this: *const Self, bucket_index: usize) {
        PossiblyEmptyBuckets::insert((*this).possibly_empty_buckets, bucket_index, (*this).end_bucket);
    }
}

impl SlotSet {
    /// Check whether possibly empty buckets are really empty. Empty buckets are
    /// freed and the possibly empty state is cleared for all buckets.
    #[inline]
    pub unsafe fn check_possibly_empty_buckets(
        this: *mut Self,
        buckets: usize,
        possibly_empty_buckets: *mut PossiblyEmptyBuckets,
    ) -> bool {
        let mut empty = true;
        for bucket_index in 0..buckets {
            let bucket = BasicSlotSet::<4>::load_bucket_usize(this as *mut BasicSlotSet<4>, bucket_index);
            if !bucket.is_null() {
                if PossiblyEmptyBuckets::contains(possibly_empty_buckets, bucket_index) {
                    if BasicSlotSetBucket::<4>::is_empty(bucket) {
                        BasicSlotSet::<4>::release_bucket(this as *mut BasicSlotSet<4>, bucket_index);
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
        PossiblyEmptyBuckets::release(possibly_empty_buckets);
        empty
    }

    #[inline]
    pub unsafe fn merge(this: *mut Self, other: *mut Self, buckets: usize) {
        for bucket_index in 0..buckets {
            let other_bucket = BasicSlotSet::<4>::load_bucket_usize(other as *mut BasicSlotSet<4>, bucket_index);
            if other_bucket.is_null() {
                continue;
            }
            let bucket = BasicSlotSet::<4>::load_bucket_usize(this as *mut BasicSlotSet<4>, bucket_index);
            if bucket.is_null() {
                BasicSlotSet::<4>::store_bucket_usize(
                    other as *mut BasicSlotSet<4>,
                    bucket_index,
                    std::ptr::null_mut::<BasicSlotSetBucket<4>>(),
                );
                BasicSlotSet::<4>::store_bucket_usize(this as *mut BasicSlotSet<4>, bucket_index, other_bucket);
            } else {
                for cell_index in 0..CELLS_PER_BUCKET {
                    BasicSlotSetBucket::<4>::set_cell_bits_non_atomic(
                        bucket,
                        cell_index,
                        BasicSlotSetBucket::<4>::load_cell_non_atomic(other_bucket, cell_index),
                    );
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub type SlotSetIterateClosureGetRememberedSetSizeClosure = SlotSetIterateClosure<
    { AccessMode::ATOMIC as i32 },
    GetRememberedSetSizeClosure<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>,
>;

pub type SlotSetIterateClosureUpdateUntypedOldToNewPointersClosure_2 = SlotSetIterateClosure<
    { AccessMode::ATOMIC as i32 },
    UpdateUntypedOldToNewPointersClosure<{ RememberedSetType::OLD_TO_NEW as u32 }>,
>;

#[cfg(feature = "unittests")]
pub type SlotSetIterateClosureGetRememberedSetSizeClosure_2 = SlotSetIterateClosure<
    { AccessMode::ATOMIC as i32 },
    GetRememberedSetSizeClosure<{ RememberedSetType::OLD_TO_NEW as u32 }>,
>;

pub type SlotSetIterateClosureMarkUntypedPointersClosure_2 = SlotSetIterateClosure<
    { AccessMode::NON_ATOMIC as i32 },
    MarkUntypedPointersClosure<
        YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
    >,
>;

pub type SlotSetIterateClosureUpdateUntypedOldToNewPointersClosure = SlotSetIterateClosure<
    { AccessMode::ATOMIC as i32 },
    UpdateUntypedOldToNewPointersClosure<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>,
>;

pub type SlotSetIterateClosureMarkUntypedPointersClosure = SlotSetIterateClosure<
    { AccessMode::NON_ATOMIC as i32 },
    MarkUntypedPointersClosure<
        YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>,
    >,
>;

impl<const ACCESS_MODE: i32, Callback: Copy> remembered_set::Call for SlotSetIterateClosure<ACCESS_MODE, Callback>
where
    Callback: mark_compact::Call,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, slot: usize) -> SlotCallbackResult {
        SlotSetIterateClosure::<ACCESS_MODE, Callback>::call(this, slot)
    }
}

pub type SlotSetIterateClosureUpdateUntypedOldToNewPointersClosure_3 = SlotSetIterateClosure_2<
    { AccessMode::ATOMIC as i32 },
    UpdateUntypedOldToNewPointersClosure<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>,
>;

#[cfg(feature = "unittests")]
pub type SlotSetIterateClosureGetRememberedSetSizeClosure_3 = SlotSetIterateClosure_2<
    { AccessMode::ATOMIC as i32 },
    GetRememberedSetSizeClosure<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>,
>;

#[cfg(feature = "unittests")]
pub type SlotSetIterateClosureGetRememberedSetSizeClosure_4 = SlotSetIterateClosure_2<
    { AccessMode::ATOMIC as i32 },
    GetRememberedSetSizeClosure<{ RememberedSetType::OLD_TO_NEW as u32 }>,
>;

pub type SlotSetIterateClosureUpdateUntypedOldToNewPointersClosure_4 = SlotSetIterateClosure_2<
    { AccessMode::ATOMIC as i32 },
    UpdateUntypedOldToNewPointersClosure<{ RememberedSetType::OLD_TO_NEW as u32 }>,
>;

pub type SlotSetIterateClosureMarkUntypedPointersClosure_3 = SlotSetIterateClosure_2<
    { AccessMode::NON_ATOMIC as i32 },
    MarkUntypedPointersClosure<
        YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
    >,
>;

pub type SlotSetIterateClosureMarkUntypedPointersClosure_4 = SlotSetIterateClosure_2<
    { AccessMode::NON_ATOMIC as i32 },
    MarkUntypedPointersClosure<
        YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>,
    >,
>;

impl<const ACCESS_MODE: i32, Callback: Copy> basic_slot_set::Call for SlotSetIterateClosure_2<ACCESS_MODE, Callback> {
    #[inline(always)]
    unsafe fn call(this: *const Self, bucket_index: usize) {
        SlotSetIterateClosure_2::<ACCESS_MODE, Callback>::call(this, bucket_index)
    }
}

impl<Callback: Copy> remembered_set::Call for SlotSetIterateAndTrackEmptyBucketsClosure<Callback>
where
    Callback: Call_2,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, slot: usize) -> SlotCallbackResult {
        SlotSetIterateAndTrackEmptyBucketsClosure::<Callback>::call(this, slot)
    }
}

impl<Callback: Copy> basic_slot_set::Call for SlotSetIterateAndTrackEmptyBucketsClosure_2<Callback> {
    #[inline(always)]
    unsafe fn call(this: *const Self, bucket_index: usize) {
        SlotSetIterateAndTrackEmptyBucketsClosure_2::<Callback>::call(this, bucket_index)
    }
}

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
    pub const Last: Self = Self::Cleared;
}

impl SlotType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn slot_type(number: u8) -> Self {
        if !matches!(number, 0..=6) {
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
    pub vptr: *const rt::Table,
    pub head: *mut TypedSlotsChunk,
    pub tail: *mut TypedSlotsChunk,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlot {
    pub type_and_offset: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotsChunk {
    pub next: *mut TypedSlotsChunk,
    pub buffer: VectorTypedSlot,
}

impl TypedSlots {
    pub const MAX_OFFSET: i32 = 1 << 29;

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const TYPED_SLOTS_VTABLE.0.0.slots as *const rt::Table,
            head: std::ptr::null_mut::<TypedSlotsChunk>(),
            tail: std::ptr::null_mut::<TypedSlotsChunk>(),
        }
    }
}

impl TypedSlotsChunk {
    #[inline]
    pub unsafe fn new() -> Self { Self { next: std::ptr::null_mut::<Self>(), buffer: VectorTypedSlot::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorTypedSlot::destroy(&raw mut (*this).buffer); }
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
    type_info: std::ptr::null(),
    slots: TypedSlotsVtable {
        destroy: TypedSlots::destroy,
        delete: |p0| unsafe {
            TypedSlots::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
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

impl TypedSlotSet {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypedSlots::destroy(this as *mut TypedSlots); }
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
        this.base.vptr = &raw const TYPED_SLOT_SET_VTABLE.0.0.slots as *const rt::Table;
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
    pub unsafe fn iterate<Callback: Copy>(this: *mut Self, callback: Callback, mode: IterationMode) -> i32
    where
        Callback: mark_compact::Call_2,
    {
        let mut chunk = (*this).base.head;
        let mut previous: *mut TypedSlotsChunk = std::ptr::null_mut::<TypedSlotsChunk>();
        let mut new_count: i32 = 0;
        while !chunk.is_null() {
            let mut empty = true;
            for slot in rt::each(
                VectorTypedSlot::begin(&raw mut (*chunk).buffer).__i,
                VectorTypedSlot::end(&raw mut (*chunk).buffer).__i,
            ) {
                let type_ = BitFieldSlotType::decode_slot_type((*slot).type_and_offset);
                if !matches!(type_, SlotType::Cleared) {
                    let offset = BitFieldI32_0_29::decode_u32::<{ BitFieldI32_0_29::MASK_I32 }, { BIT_FIELD_SHIFT_0 }>(
                        (*slot).type_and_offset,
                    ) as u32;
                    let addr = (*this).page_start.wrapping_add(offset as usize);
                    if matches!(
                        <Callback as mark_compact::Call_2>::call(&raw const callback, type_, addr),
                        SlotCallbackResult::KEEP_SLOT
                    ) {
                        new_count = new_count.wrapping_add(1);
                        empty = false;
                    } else {
                        *slot = Self::cleared_typed_slot();
                    }
                }
            }
            let next = (*chunk).next;
            if matches!(mode, IterationMode::FREE_EMPTY_CHUNKS) && empty {
                // We remove the chunk from the list but let it still point its next
                // chunk to allow concurrent iteration.
                if !previous.is_null() {
                    Self::store_next(this, previous, next);
                } else {
                    Self::store_head(this, next);
                }
                if !chunk.is_null() {
                    TypedSlotsChunk::destroy(chunk);
                    rt::operator_delete(chunk as *mut rt::c_void);
                }
            } else {
                previous = chunk;
            }
            chunk = next;
        }
        new_count
    }

    pub unsafe fn iterate_slots_in_ranges<Callback: Copy>(this: *mut Self, callback: Callback, ranges: *const MapU32U32)
    where
        Callback: Call,
    {
        if MapU32U32::empty(ranges) {
            return;
        }
        let mut chunk = Self::load_head(this);
        while !chunk.is_null() {
            for slot in rt::each(
                VectorTypedSlot::begin(&raw mut (*chunk).buffer).__i,
                VectorTypedSlot::end(&raw mut (*chunk).buffer).__i,
            ) {
                let type_ = BitFieldSlotType::decode_slot_type((*slot).type_and_offset);
                if matches!(type_, SlotType::Cleared) {
                    continue;
                }
                let offset = BitFieldI32_0_29::decode_u32::<{ BitFieldI32_0_29::MASK_I32 }, { BIT_FIELD_SHIFT_0 }>(
                    (*slot).type_and_offset,
                ) as u32;
                let mut upper_bound = MapU32U32::upper_bound_const::<TreeNodeU32U32, ()>(ranges, &raw const offset);
                if eq_tree_const_iterator::<u32, u32, TreeNodeU32U32>(upper_bound, MapU32U32::begin_const_2(ranges)) {
                    continue;
                }
                // upper_bounds points to the invalid range after the given slot. Hence,
                // we have to go to the previous element.
                __map_const_iterator::<TreeConstIteratorU32ValueTypeU32>::post_dec(&raw mut upper_bound, 0);
                if (*__map_const_iterator::<TreeConstIteratorU32ValueTypeU32>::arrow(&raw const upper_bound)).second
                    > offset
                {
                    <Callback as Call>::call(&raw const callback, slot);
                }
            }
            chunk = Self::load_next(this, chunk);
        }
    }

    /// Atomic operations used by Iterate and clear_invalid_slots;
    #[inline]
    pub unsafe fn load_next(this: *mut Self, chunk: *mut TypedSlotsChunk) -> *mut TypedSlotsChunk {
        AsAtomicImpl::<isize>::relaxed_load_typed_slots_chunk(&raw mut (*chunk).next)
    }

    #[inline]
    pub unsafe fn store_next(this: *mut Self, chunk: *mut TypedSlotsChunk, next: *mut TypedSlotsChunk) {
        AsAtomicImpl::<isize>::relaxed_store::<*mut TypedSlotsChunk, AsAtomicImplCastHelperPtr<*mut TypedSlotsChunk>>(
            &raw mut (*chunk).next,
            next,
        );
    }

    #[inline]
    pub unsafe fn load_head(this: *mut Self) -> *mut TypedSlotsChunk {
        AsAtomicImpl::<isize>::relaxed_load_typed_slots_chunk(&raw mut (*this).base.head)
    }

    #[inline]
    pub unsafe fn store_head(this: *mut Self, chunk: *mut TypedSlotsChunk) {
        AsAtomicImpl::<isize>::relaxed_store::<*mut TypedSlotsChunk, AsAtomicImplCastHelperPtr<*mut TypedSlotsChunk>>(
            &raw mut (*this).base.head,
            chunk,
        );
    }

    #[inline]
    pub unsafe fn cleared_typed_slot() -> TypedSlot {
        TypedSlot {
            type_and_offset: BitFieldSlotType::encode_slot_type(SlotType::Cleared)
                | BitFieldI32_0_29::encode_i32::<{ BitFieldI32_0_29::MAX }, { BIT_FIELD_SHIFT_0 }>(0),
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
    unsafe fn destroy(this: *mut TypedSlotSet) { TypedSlotSet::destroy(this) }
}

pub static TYPED_SLOT_SET_VTABLE: rt::Const<(rt::VTable<TypedSlotSetVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedSlotSetVtable {
        destroy: TypedSlotSet::destroy,
        delete: |p0| unsafe {
            TypedSlotSet::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl TypedSlots {
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const TYPED_SLOTS_VTABLE.0.0.slots as *const rt::Table;
        let mut chunk = (*this).head;
        while !chunk.is_null() {
            let next = (*chunk).next;
            if !chunk.is_null() {
                TypedSlotsChunk::destroy(chunk);
                rt::operator_delete(chunk as *mut rt::c_void);
            }
            chunk = next;
        }
        (*this).head = std::ptr::null_mut::<TypedSlotsChunk>();
        (*this).tail = std::ptr::null_mut::<TypedSlotsChunk>();
    }

    pub unsafe fn insert(this: *mut Self, type_: SlotType, offset: u32) {
        let slot = TypedSlot {
            type_and_offset: BitFieldSlotType::encode_slot_type(type_)
                | BitFieldI32_0_29::encode_i32::<{ BitFieldI32_0_29::MAX }, { BIT_FIELD_SHIFT_0 }>(offset as i32),
        };
        let chunk = Self::ensure_chunk(this);
        VectorTypedSlot::push_back(&raw mut (*chunk).buffer, slot);
    }

    pub unsafe fn merge(this: *mut Self, other: *mut Self) {
        if (*other).head.is_null() {
            return;
        }
        if (*this).head.is_null() {
            (*this).head = (*other).head;
            (*this).tail = (*other).tail;
        } else {
            (*(*this).tail).next = (*other).head;
            (*this).tail = (*other).tail;
        }
        (*other).head = std::ptr::null_mut::<TypedSlotsChunk>();
        (*other).tail = std::ptr::null_mut::<TypedSlotsChunk>();
    }

    pub unsafe fn ensure_chunk(this: *mut Self) -> *mut TypedSlotsChunk {
        if (*this).head.is_null() {
            (*this).tail = Self::new_chunk(this, std::ptr::null_mut::<TypedSlotsChunk>(), Self::INITIAL_BUFFER_SIZE);
            (*this).head = (*this).tail;
        }
        if VectorTypedSlot::size(&raw const (*(*this).head).buffer)
            == VectorTypedSlot::capacity(&raw const (*(*this).head).buffer)
        {
            (*this).head = Self::new_chunk(
                this,
                (*this).head,
                Self::next_capacity(VectorTypedSlot::capacity(&raw const (*(*this).head).buffer)),
            );
        }
        (*this).head
    }

    pub unsafe fn new_chunk(this: *mut Self, next: *mut TypedSlotsChunk, capacity: usize) -> *mut TypedSlotsChunk {
        let chunk =
            rt::new_at(rt::operator_new(size_of::<TypedSlotsChunk>()) as *mut TypedSlotsChunk, TypedSlotsChunk::new());
        (*chunk).next = next;
        VectorTypedSlot::reserve(&raw mut (*chunk).buffer, capacity);
        chunk
    }
}

impl TypedSlotSet {
    /// Clears all slots that have the offset in the specified ranges.
    /// This can run concurrently to iterate().
    pub unsafe fn clear_invalid_slots(this: *mut Self, invalid_ranges: *const MapU32U32) {
        Self::iterate_slots_in_ranges::<ClearInvalidSlotsClosure>(
            this,
            ClearInvalidSlotsClosure { _empty: 0 },
            invalid_ranges,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearInvalidSlotsClosure {
    pub _empty: u8,
}

impl ClearInvalidSlotsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut TypedSlot) { *slot = TypedSlotSet::cleared_typed_slot(); }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, slot: *mut TypedSlot);
}

impl Call for ClearInvalidSlotsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, slot: *mut TypedSlot) { ClearInvalidSlotsClosure::call(this, slot) }
}

impl TypedSlotSet {
    /// Asserts that there are no recorded slots in the specified ranges.
    pub unsafe fn assert_no_invalid_slots(this: *mut Self, invalid_ranges: *const MapU32U32) {
        Self::iterate_slots_in_ranges::<AssertNoInvalidSlotsClosure>(
            this,
            AssertNoInvalidSlotsClosure { _empty: 0 },
            invalid_ranges,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertNoInvalidSlotsClosure {
    pub _empty: u8,
}

impl AssertNoInvalidSlotsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut TypedSlot) {
        check_with_msg!(false, c"No slot in ranges expected.");
    }
}

impl Call for AssertNoInvalidSlotsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, slot: *mut TypedSlot) { AssertNoInvalidSlotsClosure::call(this, slot) }
}
