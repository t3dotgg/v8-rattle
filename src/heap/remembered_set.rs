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
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::heap::slot_set;
use crate::src::heap::base::basic_slot_set::{
    BasicSlotSet, BasicSlotSetAccessMode, BasicSlotSetBucket, ClearCellBits, EmptyBucketMode, InsertAll, LoadCell,
    SlotCallbackResult,
};
use crate::src::heap::heap::Heap;
use crate::src::heap::mutable_page::{MutablePage, RememberedSetType};
use crate::src::heap::slot_set::{IterationMode, RemovedBuckets, SlotType, TypedSlotSet, TypedSlots};
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::CompressedMaybeObjectSlot;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::objects::Object;
use crate::src::objects::slots::{FullHeapObjectSlot, FullMaybeObjectSlot};
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSetOperations {
    pub _empty: u8,
}

impl RememberedSetOperations {
    /// Given a page and a slot in that page, this function adds the slot to the
    /// remembered set.
    #[inline]
    pub unsafe fn insert<const N: u8, const M: i32>(slot_set: Ptr<slot_set::SlotSet>, slot_offset: usize)
    where
        BasicSlotSet<4>: InsertAll<N, M>,
    {
        slot_set.insert::<N, M>(slot_offset);
    }

    #[inline]
    pub unsafe fn iterate<const N: u8>(
        slot_set: Ptr<slot_set::SlotSet>,
        chunk: Ptr<MutablePage>,
        callback: impl Fn(CompressedMaybeObjectSlot) -> SlotCallbackResult + Copy,
        mode: EmptyBucketMode,
    ) -> i32
    where
        BasicSlotSetBucket<4>: LoadCell<N> + ClearCellBits<N>,
    {
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            slots = slots.wrapping_add(slot_set.iterate::<N>(
                chunk.chunk_address(),
                0,
                chunk.buckets_in_slot_set(),
                callback,
                mode,
            ) as i32);
        }
        slots
    }

    #[inline]
    pub unsafe fn remove_range(
        slot_set: Ptr<slot_set::SlotSet>,
        page: Ptr<MutablePage>,
        start: usize,
        end: usize,
        mode: EmptyBucketMode,
    ) {
        if !slot_set.is_null() {
            let chunk = page.chunk_mut();
            let start_offset = (*chunk).offset(start);
            let end_offset = chunk.offset_maybe_out_of_range(end);
            rt::dcheck!(start_offset <= end_offset);
            slot_set
                .remove_range::<{ BasicSlotSet::<4>::BITS_PER_BUCKET }, { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 }>(
                    start_offset,
                    end_offset,
                    page.buckets_in_slot_set(),
                    mode,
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
    pub unsafe fn insert<const ACCESS_MODE: i32, const N: u8, const M: i32>(page: Ptr<MutablePage>, slot_offset: usize)
    where
        MutablePage: SlotSet<TYPE, ACCESS_MODE>,
        BasicSlotSet<4>: InsertAll<N, M>,
    {
        let mut slot_set = <MutablePage as SlotSet<TYPE, ACCESS_MODE>>::slot_set(&page);
        if slot_set.is_null() {
            slot_set = page.allocate_slot_set(RememberedSetType::from_raw(TYPE));
        }
        RememberedSetOperations::insert::<N, M>(slot_set, slot_offset);
    }

    /// Given a page and a slot set, this function merges the slot set to the set
    /// of the page. |other_slot_set| should not be used after calling this method.
    #[inline]
    pub unsafe fn merge_and_delete(chunk: Ptr<MutablePage>, other_slot_set: Ptr<slot_set::SlotSet>) {
        let slot_set = chunk.slot_set_non_atomic::<TYPE>();
        if slot_set.is_null() {
            chunk.set_slot_set::<TYPE>(other_slot_set);
            return;
        }
        slot_set.merge(other_slot_set, chunk.buckets_in_slot_set());
        BasicSlotSet::<4>::delete(other_slot_set.cast());
    }

    /// Given a page and a range of slots in that page, this function removes the
    /// slots from the remembered set.
    #[inline]
    pub unsafe fn remove_range(chunk: Ptr<MutablePage>, start: usize, end: usize, mode: EmptyBucketMode) {
        let slot_set = chunk.slot_set::<TYPE>();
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
        chunk: Ptr<MutablePage>,
        callback: impl Fn(CompressedMaybeObjectSlot) -> SlotCallbackResult + Copy,
        mode: EmptyBucketMode,
    ) -> i32 {
        let slot_set = chunk.slot_set::<TYPE>();
        Self::iterate_slot_set::<{ BasicSlotSetAccessMode::ATOMIC as u8 }>(slot_set, chunk, callback, mode)
    }

    #[inline]
    pub unsafe fn iterate_slot_set<const N: u8>(
        slot_set: Ptr<slot_set::SlotSet>,
        chunk: Ptr<MutablePage>,
        callback: impl Fn(CompressedMaybeObjectSlot) -> SlotCallbackResult + Copy,
        mode: EmptyBucketMode,
    ) -> i32
    where
        BasicSlotSetBucket<4>: LoadCell<N> + ClearCellBits<N>,
    {
        RememberedSetOperations::iterate::<N>(slot_set, chunk, callback, mode)
    }

    #[inline]
    pub unsafe fn remove_possibly_empty_buckets(chunk: Ptr<MutablePage>, removed_buckets: Ptr<RemovedBuckets>) -> bool {
        // DCHECK(type == OLD_TO_NEW || type == OLD_TO_NEW_BACKGROUND);
        let slot_set = chunk.slot_set_non_atomic::<TYPE>();
        if !slot_set.is_null()
            && slot_set.remove_possibly_empty_buckets(
                chunk.buckets_in_slot_set(),
                chunk.possibly_empty_buckets(),
                removed_buckets,
            )
        {
            chunk.release_slot_set(RememberedSetType::from_raw(TYPE));
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn check_possibly_empty_buckets(chunk: Ptr<MutablePage>) -> bool {
        rt::object!(removed_buckets = RemovedBuckets::construct());
        Self::remove_possibly_empty_buckets(chunk, removed_buckets)
    }

    /// Given a page and a typed slot in that page, this function adds the slot
    /// to the remembered set.
    #[inline]
    pub unsafe fn insert_typed(memory_chunk: Ptr<MutablePage>, slot_type: SlotType, offset: u32) {
        let mut slot_set = memory_chunk.typed_slot_set::<TYPE>();
        if slot_set.is_null() {
            slot_set = memory_chunk.allocate_typed_slot_set(RememberedSetType::from_raw(TYPE));
        }
        slot_set.insert(slot_type, offset);
    }

    /// Given a page and a range of typed slots in that page, this function removes
    /// the slots from the remembered set.
    #[inline]
    pub unsafe fn remove_range_typed(page: Ptr<MutablePage>, start: usize, end: usize) {
        let slot_set = page.typed_slot_set::<TYPE>();
        if !slot_set.is_null() {
            slot_set.iterate(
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
        chunk: Ptr<MutablePage>,
        callback: impl Fn(SlotType, usize) -> SlotCallbackResult + Copy,
    ) -> i32 {
        let slot_set = chunk.typed_slot_set::<TYPE>();
        if slot_set.is_null() {
            return 0;
        }
        Self::iterate_typed_typed_slot_set(slot_set, callback)
    }

    #[inline]
    // DCHECK_NOT_NULL(slot_set);
    pub unsafe fn iterate_typed_typed_slot_set(
        slot_set: Ptr<TypedSlotSet>,
        callback: impl Fn(SlotType, usize) -> SlotCallbackResult + Copy,
    ) -> i32 {
        slot_set.iterate(callback, IterationMode::KEEP_EMPTY_CHUNKS)
    }
}

impl RememberedSet<{ RememberedSetType::OLD_TO_NEW as u32 }> {
    /// Adds up to 32 slots that lie side by side, see BasicSlotSet::InsertAll().
    #[inline]
    pub unsafe fn insert_all(page: Ptr<MutablePage>, slot_offset: usize, slots: u32) {
        let mut slot_set = page.slot_set_non_atomic::<{ RememberedSetType::OLD_TO_NEW as u32 }>();
        if slot_set.is_null() {
            slot_set = page.allocate_slot_set(RememberedSetType::OLD_TO_NEW);
        }
        slot_set.insert_all_non_atomic(slot_offset, slots);
    }

    /// Given a page and a slot set, this function merges the slot set to the set
    /// of the page. |other_slot_set| should not be used after calling this method.
    #[inline]
    pub unsafe fn merge_and_delete_typed(chunk: Ptr<MutablePage>, other_typed_slot_set: Ptr<TypedSlotSet>) {
        let typed_slot_set = chunk.typed_slot_set_non_atomic::<{ RememberedSetType::OLD_TO_NEW as u32 }>();
        if typed_slot_set.is_null() {
            chunk.set_typed_slot_set(other_typed_slot_set);
            return;
        }
        typed_slot_set.merge(other_typed_slot_set.cast());
        if !other_typed_slot_set.is_null() {
            other_typed_slot_set.delete();
        }
    }

    #[inline]
    pub unsafe fn delete_typed(other_typed_slot_set: Ptr<TypedSlotSet>) {
        if !other_typed_slot_set.is_null() {
            other_typed_slot_set.delete();
        }
    }
}

impl RememberedSet<{ RememberedSetType::OLD_TO_OLD as u32 }> {
    #[inline]
    pub unsafe fn merge_typed(page: Ptr<MutablePage>, mut other: unique_ptr<TypedSlots, default_delete<TypedSlots>>) {
        let _other = rt::guard(other.p());
        let mut slot_set = page.typed_slot_set::<{ RememberedSetType::OLD_TO_OLD as u32 }>();
        if slot_set.is_null() {
            slot_set = page.allocate_typed_slot_set(RememberedSetType::OLD_TO_OLD);
        }
        slot_set.merge(other.get());
    }
}

pub trait SlotSet<const TYPE: u32, const ACCESS_MODE: i32>: Sized {
    unsafe fn slot_set(&self) -> Ptr<slot_set::SlotSet>;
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
        let result: SlotCallbackResult = callback(FullMaybeObjectSlot::from_tagged_impl(code.base.base.p()));
        // DCHECK(!HasWeakHeapObjectTag(code));
        if code.base.base.ne(old_code.base.base) {
            *memory::<usize>(entry_address).m() = code.instruction_start();
        }
        result
    }

    /// Updates a code target slot using an untyped slot callback.
    /// The callback accepts FullMaybeObjectSlot and returns SlotCallbackResult.
    #[inline]
    pub unsafe fn update_code_target(
        rinfo: Ptr<WritableRelocInfo>,
        callback: impl Fn(FullMaybeObjectSlot) -> SlotCallbackResult + Copy,
    ) -> SlotCallbackResult {
        // DCHECK(RelocInfo::is_code_target_mode(rinfo->rmode()));
        let old_target = InstructionStream::from_target_address(rinfo.target_address());
        let mut new_target = old_target;
        let result: SlotCallbackResult = callback(FullMaybeObjectSlot::from_tagged_impl(new_target.base.base.p()));
        // DCHECK(!HasWeakHeapObjectTag(new_target));
        if new_target.base.base.ne(old_target.base.base) {
            rinfo.set_target_address(new_target.instruction_start(), ICacheFlushMode::FLUSH_ICACHE_IF_NEEDED);
        }
        result
    }

    /// Updates an embedded pointer slot using an untyped slot callback.
    /// The callback accepts FullMaybeObjectSlot and returns SlotCallbackResult.
    #[inline]
    pub unsafe fn update_embedded_pointer(
        heap: Ptr<Heap>,
        rinfo: Ptr<WritableRelocInfo>,
        callback: impl Fn(FullMaybeObjectSlot) -> SlotCallbackResult + Copy,
    ) -> SlotCallbackResult {
        // DCHECK(RelocInfo::is_embedded_object_mode(rinfo->rmode()));
        let old_target = rinfo.target_object();
        let mut new_target = old_target;
        let result: SlotCallbackResult = callback(FullMaybeObjectSlot::from_tagged_impl(new_target.p().cast()));
        // DCHECK(!HasWeakHeapObjectTag(new_target));
        if new_target.base.ne(old_target.base) {
            rinfo.set_target_object(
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
        jit_allocation: Ptr<WritableJitAllocation>,
        heap: Ptr<Heap>,
        slot_type: SlotType,
        addr: usize,
        callback: impl Fn(FullMaybeObjectSlot) -> SlotCallbackResult + Copy,
    ) -> SlotCallbackResult {
        match slot_type {
            SlotType::CodeEntry => {
                let mut rinfo = WritableRelocInfo::new(jit_allocation, addr, RelocInfoMode::CODE_TARGET);
                return Self::update_code_target(rinfo.p(), callback);
            }
            SlotType::ConstPoolCodeEntry => return Self::update_code_entry(addr, callback),
            SlotType::EmbeddedObjectCompressed => {
                let mut rinfo = WritableRelocInfo::new(jit_allocation, addr, RelocInfoMode::COMPRESSED_EMBEDDED_OBJECT);
                return Self::update_embedded_pointer(heap, rinfo.p(), callback);
            }
            SlotType::EmbeddedObjectFull => {
                let mut rinfo = WritableRelocInfo::new(jit_allocation, addr, RelocInfoMode::FULL_EMBEDDED_OBJECT);
                return Self::update_embedded_pointer(heap, rinfo.p(), callback);
            }
            SlotType::ConstPoolEmbeddedObjectCompressed => {
                let old_target = cast::<HeapObject, Object, _, TaggedHeapObject>(TaggedObject::with_usize(
                    V8HeapCompressionScheme::decompress_tagged(*memory::<u32>(addr)),
                ));
                let mut new_target = old_target;
                let result: SlotCallbackResult = callback(FullMaybeObjectSlot::from_tagged_impl(new_target.p().cast()));
                // DCHECK(!HasWeakHeapObjectTag(new_target));
                if new_target.base.ne(old_target.base) {
                    jit_allocation.write_value(addr, V8HeapCompressionScheme::compress_object(new_target.base.ptr()));
                }
                return result;
            }
            SlotType::ConstPoolEmbeddedObjectFull => {
                let old_target =
                    cast::<HeapObject, Object, _, TaggedHeapObject>(TaggedObject::with_usize(*memory::<usize>(addr)));
                let mut new_target = old_target;
                let result: SlotCallbackResult = callback(FullMaybeObjectSlot::from_tagged_impl(new_target.p().cast()));
                if new_target.base.ne(old_target.base) {
                    jit_allocation.write_value(addr, new_target.base.ptr());
                }
                return result;
            }
            SlotType::Cleared => {}
        }
        unreachable!()
    }

    /// Returns the HeapObject referenced by the given typed slot entry.
    #[inline]
    pub unsafe fn get_target_object(heap: Ptr<Heap>, slot_type: SlotType, addr: usize) -> TaggedHeapObject {
        match slot_type {
            SlotType::CodeEntry => {
                let rinfo = RelocInfo::new(addr, RelocInfoMode::CODE_TARGET);
                return InstructionStream::from_target_address(rinfo.target_address()).base;
            }
            SlotType::ConstPoolCodeEntry => return InstructionStream::from_entry_address(addr).base,
            SlotType::EmbeddedObjectCompressed => {
                let rinfo = RelocInfo::new(addr, RelocInfoMode::COMPRESSED_EMBEDDED_OBJECT);
                return rinfo.target_object();
            }
            SlotType::EmbeddedObjectFull => {
                let rinfo = RelocInfo::new(addr, RelocInfoMode::FULL_EMBEDDED_OBJECT);
                return rinfo.target_object();
            }
            SlotType::ConstPoolEmbeddedObjectCompressed => {
                let full = V8HeapCompressionScheme::decompress_tagged(*memory::<u32>(addr));
                return cast::<HeapObject, Object, _, _>(TaggedObject::with_usize(full));
            }
            SlotType::ConstPoolEmbeddedObjectFull => {
                let slot = FullHeapObjectSlot::new(addr);
                return slot.deref().get_heap_object_assume_strong_with_isolate(heap.isolate());
            }
            SlotType::Cleared => {}
        }
        unreachable!()
    }
}
