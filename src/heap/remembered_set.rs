// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/remembered-set-inl.h, src/heap/remembered-set.h

use crate::lib::memory::UniquePtrTypedSlots;
use crate::src::base::logging::unreachable;
use crate::src::base::memory::memory;
use crate::src::codegen::reloc_info::{ICacheFlushMode, RelocInfo, RelocInfoMode, WritableRelocInfo};
use crate::src::common::code_memory_access::WritableJitAllocation;
use crate::src::common::globals::{AccessMode, HeapObjectReferenceType};
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::heap::{mark_compact, mutable_page};
use crate::src::heap::base::basic_slot_set::{
    BasicSlotSet, BasicSlotSetAccessMode, BasicSlotSetBucket, ClearCellBits, EmptyBucketMode, Insert, LoadCell,
    SlotCallbackResult,
};
use crate::src::heap::base::worklist::WorklistLocal;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::mark_compact::{Call, Call_3};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::{MutablePage, RememberedSetType};
use crate::src::heap::scavenger::Call_2;
use crate::src::heap::slot_set::{
    IterationMode, PossiblyEmptyBuckets, SlotSet, SlotType, TypedSlotSet, TypedSlotSetVtable, TypedSlots,
};
use crate::src::objects::casting::cast;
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
    pub unsafe fn insert<const N: u8, const M: i32>(slot_set: *mut SlotSet, slot_offset: usize)
    where
        BasicSlotSet<4>: Insert<N, M>,
    {
        <BasicSlotSet<4> as Insert<N, M>>::insert(slot_set as *mut BasicSlotSet<4>, slot_offset);
    }

    #[inline]
    pub unsafe fn iterate<Callback: Copy, const ACCESS_MODE: i32, const N: u8>(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: Callback,
        mode: EmptyBucketMode,
    ) -> i32
    where
        BasicSlotSetBucket<4>: LoadCell<N> + ClearCellBits<N>,
        Callback: Call,
    {
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            slots = slots.wrapping_add(SlotSet::iterate::<Callback, ACCESS_MODE, N>(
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
        slot_set: *mut SlotSet,
        page: *mut MutablePage,
        start: usize,
        end: usize,
        mode: EmptyBucketMode,
    ) {
        if !slot_set.is_null() {
            let chunk = BasePage::chunk(page as *mut BasePage);
            let start_offset = MemoryChunk::offset(chunk, start);
            let end_offset = MemoryChunk::offset_maybe_out_of_range(chunk, end);
            BasicSlotSet::<4>::remove_range::<
                { BasicSlotSet::<4>::BITS_PER_BUCKET },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(
                slot_set as *mut BasicSlotSet<4>, start_offset, end_offset, MutablePage::buckets_in_slot_set(page), mode
            );
        }
    }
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
    pub unsafe fn insert<const ACCESS_MODE: i32, const N: usize, const M: u8, const K: i32>(
        page: *mut MutablePage,
        slot_offset: usize,
    ) where
        MutablePage: mutable_page::SlotSet<TYPE, ACCESS_MODE, N>,
        BasicSlotSet<4>: Insert<M, K>,
    {
        let mut slot_set = <MutablePage as mutable_page::SlotSet<TYPE, ACCESS_MODE, N>>::slot_set(page);
        if slot_set.is_null() {
            slot_set = MutablePage::allocate_slot_set(page, RememberedSetType::remembered_set_type(TYPE));
        }
        RememberedSetOperations::insert::<M, K>(slot_set, slot_offset);
    }

    /// Given a page and a slot set, this function merges the slot set to the set
    /// of the page. |other_slot_set| should not be used after calling this method.
    #[inline]
    pub unsafe fn merge_and_delete<const N: usize>(chunk: *mut MutablePage, other_slot_set: *mut SlotSet) {
        let slot_set = MutablePage::slot_set_non_atomic::<N>(chunk);
        if slot_set.is_null() {
            MutablePage::set_slot_set::<N>(chunk, other_slot_set);
            return;
        }
        SlotSet::merge(slot_set, other_slot_set, MutablePage::buckets_in_slot_set(chunk));
        BasicSlotSet::<4>::delete(other_slot_set as *mut BasicSlotSet<4>);
    }

    /// Given a page and a range of slots in that page, this function removes the
    /// slots from the remembered set.
    #[inline]
    pub unsafe fn remove_range<const N: usize>(
        chunk: *mut MutablePage,
        start: usize,
        end: usize,
        mode: EmptyBucketMode,
    ) {
        let slot_set = MutablePage::slot_set::<N>(chunk);
        RememberedSetOperations::remove_range(slot_set, chunk, start, end, mode);
    }

    /// Iterates and filters the remembered set in the given memory chunk with
    /// the given callback. The callback should take (Address slot) and return
    /// SlotCallbackResult.
    ///
    /// Notice that |mode| can only be of FREE* or PREFREE* if there are no other
    /// threads concurrently inserting slots.
    #[inline]
    pub unsafe fn iterate<Callback: Copy, const N: usize>(
        chunk: *mut MutablePage,
        callback: Callback,
        mode: EmptyBucketMode,
    ) -> i32
    where
        Callback: Call,
    {
        let slot_set = MutablePage::slot_set::<N>(chunk);
        Self::iterate_slot_set::<Callback, { AccessMode::ATOMIC as i32 }, { BasicSlotSetAccessMode::ATOMIC as u8 }>(
            slot_set, chunk, callback, mode,
        )
    }

    #[inline]
    pub unsafe fn iterate_slot_set<Callback: Copy, const ACCESS_MODE: i32, const N: u8>(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: Callback,
        mode: EmptyBucketMode,
    ) -> i32
    where
        BasicSlotSetBucket<4>: LoadCell<N> + ClearCellBits<N>,
        Callback: Call,
    {
        RememberedSetOperations::iterate::<Callback, ACCESS_MODE, N>(slot_set, chunk, callback, mode)
    }

    #[inline]
    pub unsafe fn iterate_and_track_empty_buckets<Callback: Copy, const N: usize>(
        chunk: *mut MutablePage,
        callback: Callback,
        empty_chunks: *mut WorklistLocal<*mut MutablePage, 64>,
    ) -> i32
    where
        Callback: Call_2,
    {
        let slot_set = MutablePage::slot_set::<N>(chunk);
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            let possibly_empty_buckets = MutablePage::possibly_empty_buckets(chunk);
            slots = slots.wrapping_add(SlotSet::iterate_and_track_empty_buckets::<Callback>(
                slot_set,
                BasePage::chunk_address(chunk as *const BasePage),
                0,
                MutablePage::buckets_in_slot_set(chunk),
                callback,
                possibly_empty_buckets,
            ) as i32);
            if !PossiblyEmptyBuckets::is_empty(possibly_empty_buckets) {
                WorklistLocal::<*mut MutablePage, 64>::push(empty_chunks, chunk);
            }
        }
        slots
    }

    #[inline]
    pub unsafe fn check_possibly_empty_buckets<const N: usize>(chunk: *mut MutablePage) -> bool {
        let slot_set = MutablePage::slot_set_non_atomic::<N>(chunk);
        if !slot_set.is_null()
            && SlotSet::check_possibly_empty_buckets(
                slot_set,
                MutablePage::buckets_in_slot_set(chunk),
                MutablePage::possibly_empty_buckets(chunk),
            )
        {
            MutablePage::release_slot_set(chunk, RememberedSetType::remembered_set_type(TYPE));
            return true;
        }
        false
    }

    /// Given a page and a typed slot in that page, this function adds the slot
    /// to the remembered set.
    #[inline]
    pub unsafe fn insert_typed<const N: usize>(memory_chunk: *mut MutablePage, slot_type: SlotType, offset: u32) {
        let mut slot_set = MutablePage::typed_slot_set::<N>(memory_chunk);
        if slot_set.is_null() {
            slot_set = MutablePage::allocate_typed_slot_set(memory_chunk, RememberedSetType::remembered_set_type(TYPE));
        }
        TypedSlots::insert(slot_set as *mut TypedSlots, slot_type, offset);
    }

    /// Given a page and a range of typed slots in that page, this function removes
    /// the slots from the remembered set.
    #[inline]
    pub unsafe fn remove_range_typed<const N: usize>(page: *mut MutablePage, start: usize, end: usize) {
        let slot_set = MutablePage::typed_slot_set::<N>(page);
        if !slot_set.is_null() {
            TypedSlotSet::iterate::<RemoveRangeTypedClosure<TYPE>>(
                slot_set,
                RemoveRangeTypedClosure::<TYPE> { start, end },
                IterationMode::FREE_EMPTY_CHUNKS,
            );
        }
    }

    /// Iterates and filters typed pointers in the given memory chunk with the
    /// given callback. The callback should take (SlotType slot_type, Address addr)
    /// and return SlotCallbackResult.
    #[inline]
    pub unsafe fn iterate_typed<Callback: Copy, const N: usize>(chunk: *mut MutablePage, callback: Callback) -> i32
    where
        Callback: mark_compact::Call_2,
    {
        let slot_set = MutablePage::typed_slot_set::<N>(chunk);
        if slot_set.is_null() {
            return 0;
        }
        Self::iterate_typed_typed_slot_set::<Callback>(slot_set, callback)
    }

    #[inline]
    pub unsafe fn iterate_typed_typed_slot_set<Callback: Copy>(slot_set: *mut TypedSlotSet, callback: Callback) -> i32
    where
        Callback: mark_compact::Call_2,
    {
        TypedSlotSet::iterate::<Callback>(slot_set, callback, IterationMode::KEEP_EMPTY_CHUNKS)
    }
}

impl RememberedSet<{ RememberedSetType::OLD_TO_NEW as u32 }> {
    /// Given a page and a slot set, this function merges the slot set to the set
    /// of the page. |other_slot_set| should not be used after calling this method.
    #[inline]
    pub unsafe fn merge_and_delete_typed(chunk: *mut MutablePage, other_typed_slot_set: *mut TypedSlotSet) {
        let typed_slot_set = MutablePage::typed_slot_set_non_atomic::<0>(chunk);
        if typed_slot_set.is_null() {
            MutablePage::set_typed_slot_set(chunk, other_typed_slot_set);
            return;
        }
        TypedSlots::merge(typed_slot_set as *mut TypedSlots, other_typed_slot_set as *mut TypedSlots);
        if !other_typed_slot_set.is_null() {
            ((**(other_typed_slot_set as *const *const TypedSlotSetVtable)).delete)(other_typed_slot_set);
        }
    }

    #[inline]
    pub unsafe fn delete_typed(other_typed_slot_set: *mut TypedSlotSet) {
        if !other_typed_slot_set.is_null() {
            ((**(other_typed_slot_set as *const *const TypedSlotSetVtable)).delete)(other_typed_slot_set);
        }
    }
}

impl RememberedSet<{ RememberedSetType::OLD_TO_OLD as u32 }> {
    #[inline]
    pub unsafe fn merge_typed(page: *mut MutablePage, mut other: UniquePtrTypedSlots) {
        let _other = rt::guard(&raw mut other);
        let mut slot_set = MutablePage::typed_slot_set::<2>(page);
        if slot_set.is_null() {
            slot_set = MutablePage::allocate_typed_slot_set(page, RememberedSetType::OLD_TO_OLD);
        }
        TypedSlots::merge(slot_set as *mut TypedSlots, other.get());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoveRangeTypedClosure<const TYPE: u32> {
    pub start: usize,
    pub end: usize,
}

impl<const TYPE: u32> RemoveRangeTypedClosure<TYPE> {
    #[inline]
    pub unsafe fn call(this: *const Self, slot_type: SlotType, slot_addr: usize) -> SlotCallbackResult {
        if (*this).start <= slot_addr && slot_addr < (*this).end {
            SlotCallbackResult::REMOVE_SLOT
        } else {
            SlotCallbackResult::KEEP_SLOT
        }
    }
}

impl<const TYPE: u32> mark_compact::Call_2 for RemoveRangeTypedClosure<TYPE> {
    #[inline(always)]
    unsafe fn call(this: *const Self, slot_type: SlotType, slot_addr: usize) -> SlotCallbackResult {
        RemoveRangeTypedClosure::<TYPE>::call(this, slot_type, slot_addr)
    }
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
    pub unsafe fn update_code_entry<Callback: Copy>(entry_address: usize, callback: Callback) -> SlotCallbackResult
    where
        Callback: Call_3,
    {
        let mut code = InstructionStream::from_entry_address(entry_address);
        let old_code = code;
        let result = <Callback as Call_3>::call(
            &raw const callback,
            FullMaybeObjectSlot::from_tagged_impl(&raw mut code.base.base),
        );
        if code.base.base.ne(old_code.base.base) {
            *memory::<usize>(entry_address) = InstructionStream::instruction_start(code.arrow());
        }
        result
    }

    /// Updates a code target slot using an untyped slot callback.
    /// The callback accepts FullMaybeObjectSlot and returns SlotCallbackResult.
    #[inline]
    pub unsafe fn update_code_target<Callback: Copy>(
        rinfo: *mut WritableRelocInfo,
        callback: Callback,
    ) -> SlotCallbackResult
    where
        Callback: Call_3,
    {
        let old_target = InstructionStream::from_target_address(RelocInfo::target_address(rinfo as *mut RelocInfo));
        let mut new_target = old_target;
        let result = <Callback as Call_3>::call(
            &raw const callback,
            FullMaybeObjectSlot::from_tagged_impl(&raw mut new_target.base.base),
        );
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
    pub unsafe fn update_embedded_pointer<Callback: Copy>(
        heap: *mut Heap,
        rinfo: *mut WritableRelocInfo,
        callback: Callback,
    ) -> SlotCallbackResult
    where
        Callback: Call_3,
    {
        let old_target = RelocInfo::target_object(rinfo as *mut RelocInfo);
        let mut new_target = old_target;
        let result = <Callback as Call_3>::call(
            &raw const callback,
            FullMaybeObjectSlot::from_tagged_impl(
                &raw mut new_target as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
            ),
        );
        if new_target.base.ne(old_target.base) {
            WritableRelocInfo::set_target_object(
                rinfo,
                cast::<TaggedHeapObject, TaggedHeapObject, HeapObject, HeapObject>(new_target),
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
    pub unsafe fn update_typed_slot<Callback: Copy>(
        jit_allocation: *mut WritableJitAllocation,
        heap: *mut Heap,
        slot_type: SlotType,
        addr: usize,
        callback: Callback,
    ) -> SlotCallbackResult
    where
        Callback: Call_3,
    {
        match slot_type {
            SlotType::CodeEntry => {
                let mut rinfo = WritableRelocInfo::new(jit_allocation, addr, RelocInfoMode::CODE_TARGET);
                return Self::update_code_target::<Callback>(&raw mut rinfo, callback);
            }
            SlotType::ConstPoolCodeEntry => return Self::update_code_entry::<Callback>(addr, callback),
            SlotType::EmbeddedObjectCompressed => {
                let mut rinfo = WritableRelocInfo::new(jit_allocation, addr, RelocInfoMode::COMPRESSED_EMBEDDED_OBJECT);
                return Self::update_embedded_pointer::<Callback>(heap, &raw mut rinfo, callback);
            }
            SlotType::EmbeddedObjectFull => {
                let mut rinfo = WritableRelocInfo::new(jit_allocation, addr, RelocInfoMode::FULL_EMBEDDED_OBJECT);
                return Self::update_embedded_pointer::<Callback>(heap, &raw mut rinfo, callback);
            }
            SlotType::ConstPoolEmbeddedObjectCompressed => {
                let old_target = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(
                    V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(*memory::<u32>(addr)),
                ));
                let mut new_target = old_target;
                let result = <Callback as Call_3>::call(
                    &raw const callback,
                    FullMaybeObjectSlot::from_tagged_impl(
                        &raw mut new_target as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
                    ),
                );
                if new_target.base.ne(old_target.base) {
                    WritableJitAllocation::write_value::<u32>(
                        jit_allocation,
                        addr,
                        V8HeapCompressionSchemeImpl::<MainCage>::compress_object(new_target.base.ptr()),
                    );
                }
                return result;
            }
            SlotType::ConstPoolEmbeddedObjectFull => {
                let old_target = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(
                    *memory::<usize>(addr),
                ));
                let mut new_target = old_target;
                let result = <Callback as Call_3>::call(
                    &raw const callback,
                    FullMaybeObjectSlot::from_tagged_impl(
                        &raw mut new_target as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
                    ),
                );
                if new_target.base.ne(old_target.base) {
                    WritableJitAllocation::write_value::<usize>(jit_allocation, addr, new_target.base.ptr());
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
                let full = V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(*memory::<u32>(addr));
                return cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(full));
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
