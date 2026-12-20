// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/remembered-set-inl.h, src/heap/remembered-set.h

use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::base::logging::unreachable;
use crate::src::base::memory::memory;
use crate::src::codegen::reloc_info::{ICacheFlushMode, RelocInfo, RelocInfoMode, WritableRelocInfo};
use crate::src::common::code_memory_access::WritableJitAllocation;
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::heap::slot_set;
use crate::src::heap::base::basic_slot_set::{
    BasicSlotSet, BasicSlotSetAccessMode, BasicSlotSetBucket, ClearCellBits, EmptyBucketMode, LoadCell,
    SlotCallbackResult,
};
use crate::src::heap::base::worklist::WorklistLocal;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::{MutablePage, RememberedSetType};
use crate::src::heap::slot_set::{IterationMode, PossiblyEmptyBuckets, SlotType, TypedSlotSet, TypedSlots};
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::CompressedMaybeObjectSlot;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::objects::Object;
use crate::src::objects::slots::{FullHeapObjectSlot, FullMaybeObjectSlot};
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject};
use crate::src::objects::tagged_impl::TaggedImpl;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSetOperations {
    pub _empty: u8,
}

impl RememberedSetOperations {
    /// Given a page and a slot in that page, this function adds the slot to the
    /// remembered set.
    #[inline]
    pub unsafe fn insert<const N: u8, const M: i32>(slot_set: *mut slot_set::SlotSet, slot_offset: usize)
    where
        BasicSlotSet<4>: Insert<N, M>,
    {
        <BasicSlotSet<4> as Insert<N, M>>::insert(slot_set as *mut BasicSlotSet<4>, slot_offset);
    }

    #[inline]
    pub unsafe fn iterate<const N: u8>(
        slot_set: *mut slot_set::SlotSet,
        chunk: *const MutablePage,
        callback: impl Fn(CompressedMaybeObjectSlot) -> SlotCallbackResult + Copy,
        mode: EmptyBucketMode,
    ) -> i32
    where
        BasicSlotSetBucket<4>: LoadCell<N> + ClearCellBits<N>,
    {
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            slots = slots.wrapping_add(slot_set::SlotSet::iterate::<N>(
                slot_set,
                BasePage::chunk_address(chunk as *const BasePage),
                0,
                MutablePage::buckets_in_slot_set(chunk),
                callback,
                mode,
            ) as i32);
        }
        slots
    }

    #[inline]
    pub unsafe fn remove_range(
        slot_set: *mut slot_set::SlotSet,
        page: *mut MutablePage,
        start: usize,
        end: usize,
        mode: EmptyBucketMode,
    ) {
        if !slot_set.is_null() {
            let chunk = BasePage::chunk_mut(page as *mut BasePage);
            let start_offset = MemoryChunk::offset(chunk, start);
            let end_offset = MemoryChunk::offset_maybe_out_of_range(chunk, end);
            rt::dcheck!(start_offset <= end_offset);
            BasicSlotSet::remove_range::<
                { BasicSlotSet::<4>::BITS_PER_BUCKET },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(
                slot_set as *mut BasicSlotSet<4>, start_offset, end_offset, MutablePage::buckets_in_slot_set(page), mode
            );
        }
    }
}

pub trait Insert<const ACCESS_MODE: u8, const N: i32>: Sized {
    unsafe fn insert(this: *mut Self, slot_offset: usize);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSet<const TYPE: u32> {
    pub _empty: u8,
}

impl<const TYPE: u32> RememberedSet<TYPE> {
    /// Given a page and a slot in that page, this function adds the slot to the
    /// remembered set.
    #[inline]
    pub unsafe fn insert<const ACCESS_MODE: i32, const N: u8, const M: i32>(page: *mut MutablePage, slot_offset: usize)
    where
        MutablePage: SlotSet<TYPE, ACCESS_MODE>,
        BasicSlotSet<4>: Insert<N, M>,
    {
        let mut slot_set = <MutablePage as SlotSet<TYPE, ACCESS_MODE>>::slot_set(page);
        if slot_set.is_null() {
            slot_set = MutablePage::allocate_slot_set(page, RememberedSetType::from_raw(TYPE));
        }
        RememberedSetOperations::insert::<N, M>(slot_set, slot_offset);
    }

    /// Given a page and a slot set, this function merges the slot set to the set
    /// of the page. |other_slot_set| should not be used after calling this method.
    #[inline]
    pub unsafe fn merge_and_delete(chunk: *mut MutablePage, other_slot_set: *mut slot_set::SlotSet) {
        let slot_set = MutablePage::slot_set_non_atomic::<TYPE>(chunk);
        if slot_set.is_null() {
            MutablePage::set_slot_set::<TYPE>(chunk, other_slot_set);
            return;
        }
        slot_set::SlotSet::merge(slot_set, other_slot_set, MutablePage::buckets_in_slot_set(chunk));
        BasicSlotSet::delete(other_slot_set as *mut BasicSlotSet<4>);
    }

    /// Given a page and a range of slots in that page, this function removes the
    /// slots from the remembered set.
    #[inline]
    pub unsafe fn remove_range(chunk: *mut MutablePage, start: usize, end: usize, mode: EmptyBucketMode) {
        let slot_set = MutablePage::slot_set::<TYPE>(chunk);
        RememberedSetOperations::remove_range(slot_set, chunk, start, end, mode);
    }

    /// Iterates and filters the remembered set in the given memory chunk with
    /// the given callback. The callback should take (Address slot) and return
    /// SlotCallbackResult.
    ///
    /// Notice that |mode| can only be of FREE* or PREFREE* if there are no other
    /// threads concurrently inserting slots.
    #[inline]
    pub unsafe fn iterate(
        chunk: *mut MutablePage,
        callback: impl Fn(CompressedMaybeObjectSlot) -> SlotCallbackResult + Copy,
        mode: EmptyBucketMode,
    ) -> i32 {
        let slot_set = MutablePage::slot_set::<TYPE>(chunk);
        Self::iterate_slot_set::<{ BasicSlotSetAccessMode::ATOMIC as u8 }>(slot_set, chunk, callback, mode)
    }

    #[inline]
    pub unsafe fn iterate_slot_set<const N: u8>(
        slot_set: *mut slot_set::SlotSet,
        chunk: *const MutablePage,
        callback: impl Fn(CompressedMaybeObjectSlot) -> SlotCallbackResult + Copy,
        mode: EmptyBucketMode,
    ) -> i32
    where
        BasicSlotSetBucket<4>: LoadCell<N> + ClearCellBits<N>,
    {
        RememberedSetOperations::iterate::<N>(slot_set, chunk, callback, mode)
    }

    #[inline]
    pub unsafe fn iterate_and_track_empty_buckets(
        chunk: *mut MutablePage,
        callback: impl Fn(CompressedMaybeObjectSlot) -> SlotCallbackResult + Copy,
        empty_chunks: *mut WorklistLocal<*mut MutablePage, 64>,
    ) -> i32 {
        let slot_set = MutablePage::slot_set::<TYPE>(chunk);
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            let possibly_empty_buckets = MutablePage::possibly_empty_buckets(chunk);
            slots = slots.wrapping_add(slot_set::SlotSet::iterate_and_track_empty_buckets(
                slot_set,
                BasePage::chunk_address(chunk as *const BasePage),
                0,
                MutablePage::buckets_in_slot_set(chunk),
                callback,
                possibly_empty_buckets,
            ) as i32);
            if !PossiblyEmptyBuckets::is_empty(possibly_empty_buckets) {
                WorklistLocal::push(empty_chunks, chunk);
            }
        }
        slots
    }

    #[inline]
    pub unsafe fn check_possibly_empty_buckets(chunk: *mut MutablePage) -> bool {
        // DCHECK(type == OLD_TO_NEW || type == OLD_TO_NEW_BACKGROUND);
        let slot_set = MutablePage::slot_set_non_atomic::<TYPE>(chunk);
        if !slot_set.is_null()
            && slot_set::SlotSet::check_possibly_empty_buckets(
                slot_set,
                MutablePage::buckets_in_slot_set(chunk),
                MutablePage::possibly_empty_buckets(chunk),
            )
        {
            MutablePage::release_slot_set(chunk, RememberedSetType::from_raw(TYPE));
            return true;
        }
        false
    }

    /// Given a page and a typed slot in that page, this function adds the slot
    /// to the remembered set.
    #[inline]
    pub unsafe fn insert_typed(memory_chunk: *mut MutablePage, slot_type: SlotType, offset: u32) {
        let mut slot_set = MutablePage::typed_slot_set::<TYPE>(memory_chunk);
        if slot_set.is_null() {
            slot_set = MutablePage::allocate_typed_slot_set(memory_chunk, RememberedSetType::from_raw(TYPE));
        }
        TypedSlots::insert(slot_set as *mut TypedSlots, slot_type, offset);
    }

    /// Given a page and a range of typed slots in that page, this function removes
    /// the slots from the remembered set.
    #[inline]
    pub unsafe fn remove_range_typed(page: *mut MutablePage, start: usize, end: usize) {
        let slot_set = MutablePage::typed_slot_set::<TYPE>(page);
        if !slot_set.is_null() {
            TypedSlotSet::iterate(
                slot_set,
                move |slot_type: SlotType, slot_addr: usize| {
                    if start <= slot_addr && slot_addr < end {
                        SlotCallbackResult::REMOVE_SLOT
                    } else {
                        SlotCallbackResult::KEEP_SLOT
                    }
                },
                IterationMode::FREE_EMPTY_CHUNKS,
            );
        }
    }

    /// Iterates and filters typed pointers in the given memory chunk with the
    /// given callback. The callback should take (SlotType slot_type, Address addr)
    /// and return SlotCallbackResult.
    #[inline]
    pub unsafe fn iterate_typed(
        chunk: *mut MutablePage,
        callback: impl Fn(SlotType, usize) -> SlotCallbackResult + Copy,
    ) -> i32 {
        let slot_set = MutablePage::typed_slot_set::<TYPE>(chunk);
        if slot_set.is_null() {
            return 0;
        }
        Self::iterate_typed_typed_slot_set(slot_set, callback)
    }

    #[inline]
    // DCHECK_NOT_NULL(slot_set);
    pub unsafe fn iterate_typed_typed_slot_set(
        slot_set: *mut TypedSlotSet,
        callback: impl Fn(SlotType, usize) -> SlotCallbackResult + Copy,
    ) -> i32 {
        TypedSlotSet::iterate(slot_set, callback, IterationMode::KEEP_EMPTY_CHUNKS)
    }
}

impl RememberedSet<{ RememberedSetType::OLD_TO_NEW as u32 }> {
    /// Given a page and a slot set, this function merges the slot set to the set
    /// of the page. |other_slot_set| should not be used after calling this method.
    #[inline]
    pub unsafe fn merge_and_delete_typed(chunk: *mut MutablePage, other_typed_slot_set: *mut TypedSlotSet) {
        let typed_slot_set = MutablePage::typed_slot_set_non_atomic::<{ RememberedSetType::OLD_TO_NEW as u32 }>(chunk);
        if typed_slot_set.is_null() {
            MutablePage::set_typed_slot_set(chunk, other_typed_slot_set);
            return;
        }
        TypedSlots::merge(typed_slot_set as *mut TypedSlots, other_typed_slot_set as *mut TypedSlots);
        if !other_typed_slot_set.is_null() {
            TypedSlotSet::delete(other_typed_slot_set);
        }
    }

    #[inline]
    pub unsafe fn delete_typed(other_typed_slot_set: *mut TypedSlotSet) {
        if !other_typed_slot_set.is_null() {
            TypedSlotSet::delete(other_typed_slot_set);
        }
    }
}

impl RememberedSet<{ RememberedSetType::OLD_TO_OLD as u32 }> {
    #[inline]
    pub unsafe fn merge_typed(page: *mut MutablePage, mut other: unique_ptr<TypedSlots, default_delete<TypedSlots>>) {
        let _other = rt::guard(&raw mut other);
        let mut slot_set = MutablePage::typed_slot_set::<{ RememberedSetType::OLD_TO_OLD as u32 }>(page);
        if slot_set.is_null() {
            slot_set = MutablePage::allocate_typed_slot_set(page, RememberedSetType::OLD_TO_OLD);
        }
        TypedSlots::merge(slot_set as *mut TypedSlots, other.get());
    }
}

pub trait SlotSet<const TYPE: u32, const ACCESS_MODE: i32>: Sized {
    unsafe fn slot_set(this: *mut MutablePage) -> *mut slot_set::SlotSet;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdateTypedSlotHelper {
    pub _empty: u8,
}

impl UpdateTypedSlotHelper {
    /// Updates a code entry slot using an untyped slot callback.
    /// The callback accepts FullMaybeObjectSlot and returns SlotCallbackResult.
    #[inline]
    pub unsafe fn update_code_entry(
        entry_address: usize,
        callback: impl Fn(FullMaybeObjectSlot) -> SlotCallbackResult + Copy,
    ) -> SlotCallbackResult {
        let mut code = InstructionStream::from_entry_address(entry_address);
        let old_code = code;
        let result: SlotCallbackResult = callback(FullMaybeObjectSlot::from_tagged_impl(&raw mut code.base.base));
        // DCHECK(!HasWeakHeapObjectTag(code));
        if code.base.base.ne(old_code.base.base) {
            *memory::<usize>(entry_address) = InstructionStream::instruction_start(code.arrow());
        }
        result
    }

    /// Updates a code target slot using an untyped slot callback.
    /// The callback accepts FullMaybeObjectSlot and returns SlotCallbackResult.
    #[inline]
    pub unsafe fn update_code_target(
        rinfo: *mut WritableRelocInfo,
        callback: impl Fn(FullMaybeObjectSlot) -> SlotCallbackResult + Copy,
    ) -> SlotCallbackResult {
        // DCHECK(RelocInfo::is_code_target_mode(rinfo->rmode()));
        let old_target = InstructionStream::from_target_address(RelocInfo::target_address(rinfo as *mut RelocInfo));
        let mut new_target = old_target;
        let result: SlotCallbackResult = callback(FullMaybeObjectSlot::from_tagged_impl(&raw mut new_target.base.base));
        // DCHECK(!HasWeakHeapObjectTag(new_target));
        if new_target.base.base.ne(old_target.base.base) {
            WritableRelocInfo::set_target_address(
                rinfo,
                InstructionStream::instruction_start(new_target.arrow()),
                ICacheFlushMode::FLUSH_ICACHE_IF_NEEDED,
            );
        }
        result
    }

    /// Updates an embedded pointer slot using an untyped slot callback.
    /// The callback accepts FullMaybeObjectSlot and returns SlotCallbackResult.
    #[inline]
    pub unsafe fn update_embedded_pointer(
        heap: *mut Heap,
        rinfo: *mut WritableRelocInfo,
        callback: impl Fn(FullMaybeObjectSlot) -> SlotCallbackResult + Copy,
    ) -> SlotCallbackResult {
        // DCHECK(RelocInfo::is_embedded_object_mode(rinfo->rmode()));
        let old_target = RelocInfo::target_object(rinfo as *mut RelocInfo);
        let mut new_target = old_target;
        let result: SlotCallbackResult = callback(FullMaybeObjectSlot::from_tagged_impl(
            &raw mut new_target as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
        ));
        // DCHECK(!HasWeakHeapObjectTag(new_target));
        if new_target.base.ne(old_target.base) {
            WritableRelocInfo::set_target_object(
                rinfo,
                cast::<HeapObject, HeapObject, _, _>(new_target),
                ICacheFlushMode::FLUSH_ICACHE_IF_NEEDED,
            );
        }
        result
    }

    // Include the non-inl header before the rest of the headers.

    /// Updates a typed slot using an untyped slot callback where |addr| depending
    /// on slot type represents either address for respective RelocInfo or address
    /// of the uncompressed constant pool entry.
    /// The callback accepts FullMaybeObjectSlot and returns SlotCallbackResult.
    pub unsafe fn update_typed_slot(
        jit_allocation: *mut WritableJitAllocation,
        heap: *mut Heap,
        slot_type: SlotType,
        addr: usize,
        callback: impl Fn(FullMaybeObjectSlot) -> SlotCallbackResult + Copy,
    ) -> SlotCallbackResult {
        match slot_type {
            SlotType::CodeEntry => {
                let mut rinfo = WritableRelocInfo::new(jit_allocation, addr, RelocInfoMode::CODE_TARGET);
                return Self::update_code_target(&raw mut rinfo, callback);
            }
            SlotType::ConstPoolCodeEntry => return Self::update_code_entry(addr, callback),
            SlotType::EmbeddedObjectCompressed => {
                let mut rinfo = WritableRelocInfo::new(jit_allocation, addr, RelocInfoMode::COMPRESSED_EMBEDDED_OBJECT);
                return Self::update_embedded_pointer(heap, &raw mut rinfo, callback);
            }
            SlotType::EmbeddedObjectFull => {
                let mut rinfo = WritableRelocInfo::new(jit_allocation, addr, RelocInfoMode::FULL_EMBEDDED_OBJECT);
                return Self::update_embedded_pointer(heap, &raw mut rinfo, callback);
            }
            SlotType::ConstPoolEmbeddedObjectCompressed => {
                let old_target = cast::<HeapObject, Object, _, TaggedHeapObject>(TaggedObject::with_usize(
                    V8HeapCompressionScheme::decompress_tagged(*memory::<u32>(addr)),
                ));
                let mut new_target = old_target;
                let result: SlotCallbackResult = callback(FullMaybeObjectSlot::from_tagged_impl(
                    &raw mut new_target as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
                ));
                // DCHECK(!HasWeakHeapObjectTag(new_target));
                if new_target.base.ne(old_target.base) {
                    WritableJitAllocation::write_value(
                        jit_allocation,
                        addr,
                        V8HeapCompressionScheme::compress_object(new_target.base.ptr()),
                    );
                }
                return result;
            }
            SlotType::ConstPoolEmbeddedObjectFull => {
                let old_target =
                    cast::<HeapObject, Object, _, TaggedHeapObject>(TaggedObject::with_usize(*memory::<usize>(addr)));
                let mut new_target = old_target;
                let result: SlotCallbackResult = callback(FullMaybeObjectSlot::from_tagged_impl(
                    &raw mut new_target as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
                ));
                if new_target.base.ne(old_target.base) {
                    WritableJitAllocation::write_value(jit_allocation, addr, new_target.base.ptr());
                }
                return result;
            }
            SlotType::Cleared => {}
        }
        unreachable!()
    }

    /// Returns the HeapObject referenced by the given typed slot entry.
    #[inline]
    pub unsafe fn get_target_object(heap: *mut Heap, slot_type: SlotType, addr: usize) -> TaggedHeapObject {
        match slot_type {
            SlotType::CodeEntry => {
                let mut rinfo = RelocInfo::new(addr, RelocInfoMode::CODE_TARGET);
                return InstructionStream::from_target_address(RelocInfo::target_address(&raw mut rinfo)).base;
            }
            SlotType::ConstPoolCodeEntry => return InstructionStream::from_entry_address(addr).base,
            SlotType::EmbeddedObjectCompressed => {
                let mut rinfo = RelocInfo::new(addr, RelocInfoMode::COMPRESSED_EMBEDDED_OBJECT);
                return RelocInfo::target_object(&raw mut rinfo);
            }
            SlotType::EmbeddedObjectFull => {
                let mut rinfo = RelocInfo::new(addr, RelocInfoMode::FULL_EMBEDDED_OBJECT);
                return RelocInfo::target_object(&raw mut rinfo);
            }
            SlotType::ConstPoolEmbeddedObjectCompressed => {
                let full = V8HeapCompressionScheme::decompress_tagged(*memory::<u32>(addr));
                return cast::<HeapObject, Object, _, _>(TaggedObject::with_usize(full));
            }
            SlotType::ConstPoolEmbeddedObjectFull => {
                let slot = FullHeapObjectSlot::new(addr);
                return slot.deref().base.get_heap_object_assume_strong_with_isolate(Heap::isolate(heap));
            }
            SlotType::Cleared => {}
        }
        unreachable!()
    }
}
