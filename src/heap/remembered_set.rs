// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/remembered-set-inl.h, src/heap/remembered-set.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::memory::{Memory_u32, Memory_usize};
use crate::src::codegen::reloc_info::{FLUSH_ICACHE_IF_NEEDED, RelocInfo, WritableRelocInfo};
use crate::src::common::code_memory_access::WritableJitAllocation;
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_TypedSlots;
use crate::src::heap::base::basic_slot_set::{
    BasicSlotSet_4, BasicSlotSet_4_EmptyBucketMode, KEEP_SLOT, REMOVE_SLOT, SlotCallbackResult,
};
use crate::src::heap::base::worklist::Worklist_MutablePage_ptr_64_Local;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::mark_compact::{
    MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2018,
    MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2044,
    MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2069,
    MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5617,
    MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5632,
    MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5649,
    MarkCompactCollector_UpdatePointersInClientHeap_Lambda_call_Lambda,
    RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5424,
    RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5430,
    RememberedSetUpdatingItem_UpdateTypedOldToOldPointers_Lambda,
    RememberedSetUpdatingItem_UpdateTypedOldToOldPointers_Lambda_call_Lambda,
    RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_0_Lambda,
    RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_1_Lambda,
    RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5287,
    RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5300,
    RememberedSetUpdatingItem_UpdateUntypedTrustedToCodePointers_Lambda,
    RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5377,
    RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5391,
};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::minor_mark_sweep::{
    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkTypedPointers_YoungGenerationMarkingVisitor_0_Lambda,
    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkTypedPointers_YoungGenerationMarkingVisitor_1_Lambda,
    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkUntypedPointers_YoungGenerationMarkingVisitor_0_Lambda,
    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkUntypedPointers_YoungGenerationMarkingVisitor_1_Lambda,
};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::scavenger::{
    Scavenger_ScavengePage_Lambda_2481, Scavenger_ScavengePage_Lambda_2502, Scavenger_ScavengePage_Lambda_2538,
    Scavenger_ScavengePage_Lambda_2550,
};
use crate::src::heap::slot_set::{
    PossiblyEmptyBuckets, SlotSet, SlotType, TypedSlotSet, TypedSlotSet_vtable, TypedSlots, slot_type,
};
use crate::src::objects::casting::{Cast_HeapObject_HeapObject_Tagged, Cast_HeapObject_Object_Tagged};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::slots::{FullHeapObjectSlot, FullMaybeObjectSlot};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object};
use crate::src::objects::tagged_impl::TaggedImpl_1_usize;

impl UpdateTypedSlotHelper {
    pub unsafe fn internal_UpdateTypedSlot_Lambda_WritableJitAllocation_ref_Heap_ptr_SlotType_usi_0c0c3(
        jit_allocation: *mut WritableJitAllocation,
        heap: *mut Heap,
        slot_type: SlotType,
        addr: usize,
        callback: RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5424,
    ) -> SlotCallbackResult {
        match slot_type {
            slot_type::kCodeEntry => {
                let mut rinfo = WritableRelocInfo::new(jit_allocation, addr, RelocInfo::CODE_TARGET);
                return Self::internal_UpdateCodeTarget_Lambda_WritableRelocInfo_ptr_Lambda_335_cca78(
                    &raw mut rinfo,
                    callback,
                );
            }
            slot_type::kConstPoolCodeEntry => {
                return Self::internal_UpdateCodeEntry_Lambda_usize_Lambda_319_f65b8(addr, callback);
            }
            slot_type::kEmbeddedObjectCompressed => {
                let mut rinfo = WritableRelocInfo::new(jit_allocation, addr, RelocInfo::COMPRESSED_EMBEDDED_OBJECT);
                return Self::internal_UpdateEmbeddedPointer_Lambda_Heap_ptr_WritableRelocInfo_ptr_Lambda_352_f27f3(
                    heap,
                    &raw mut rinfo,
                    callback,
                );
            }
            slot_type::kEmbeddedObjectFull => {
                let mut rinfo = WritableRelocInfo::new(jit_allocation, addr, RelocInfo::FULL_EMBEDDED_OBJECT);
                return Self::internal_UpdateEmbeddedPointer_Lambda_Heap_ptr_WritableRelocInfo_ptr_Lambda_352_f27f3(
                    heap,
                    &raw mut rinfo,
                    callback,
                );
            }
            slot_type::kConstPoolEmbeddedObjectCompressed => {
                let old_target = Cast_HeapObject_Object_Tagged(
                    Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(*Memory_u32(addr))),
                    SourceLocation::CurrentIfDebug(),
                );
                let mut new_target = old_target;
                let result = RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5424::call(
                    &raw const callback,
                    FullMaybeObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut new_target as *mut TaggedImpl_1_usize),
                );
                if new_target.base.op_ne_1_usize(old_target.base) {
                    WritableJitAllocation::WriteValue_u32(
                        jit_allocation,
                        addr,
                        V8HeapCompressionScheme::CompressObject(new_target.base.ptr()),
                    );
                }
                return result;
            }
            slot_type::kConstPoolEmbeddedObjectFull => {
                let old_target = Cast_HeapObject_Object_Tagged(
                    Tagged_Object::new_usize(*Memory_usize(addr)),
                    SourceLocation::CurrentIfDebug(),
                );
                let mut new_target = old_target;
                let result = RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5424::call(
                    &raw const callback,
                    FullMaybeObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut new_target as *mut TaggedImpl_1_usize),
                );
                if new_target.base.op_ne_1_usize(old_target.base) {
                    WritableJitAllocation::WriteValue_usize(jit_allocation, addr, new_target.base.ptr());
                }
                return result;
            }
            slot_type::kCleared => {}
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn internal_UpdateTypedSlot_Lambda_WritableJitAllocation_ref_Heap_ptr_SlotType_usi_e1781(
        jit_allocation: *mut WritableJitAllocation,
        heap: *mut Heap,
        slot_type: SlotType,
        addr: usize,
        callback: RememberedSetUpdatingItem_UpdateTypedOldToOldPointers_Lambda_call_Lambda,
    ) -> SlotCallbackResult {
        match slot_type {
            slot_type::kCodeEntry => {
                let mut rinfo = WritableRelocInfo::new(jit_allocation, addr, RelocInfo::CODE_TARGET);
                return Self::internal_UpdateCodeTarget_Lambda_WritableRelocInfo_ptr_Lambda_335_e50a3(
                    &raw mut rinfo,
                    callback,
                );
            }
            slot_type::kConstPoolCodeEntry => {
                return Self::internal_UpdateCodeEntry_Lambda_usize_Lambda_319_de6df(addr, callback);
            }
            slot_type::kEmbeddedObjectCompressed => {
                let mut rinfo = WritableRelocInfo::new(jit_allocation, addr, RelocInfo::COMPRESSED_EMBEDDED_OBJECT);
                return Self::internal_UpdateEmbeddedPointer_Lambda_Heap_ptr_WritableRelocInfo_ptr_Lambda_352_5c673(
                    heap,
                    &raw mut rinfo,
                    callback,
                );
            }
            slot_type::kEmbeddedObjectFull => {
                let mut rinfo = WritableRelocInfo::new(jit_allocation, addr, RelocInfo::FULL_EMBEDDED_OBJECT);
                return Self::internal_UpdateEmbeddedPointer_Lambda_Heap_ptr_WritableRelocInfo_ptr_Lambda_352_5c673(
                    heap,
                    &raw mut rinfo,
                    callback,
                );
            }
            slot_type::kConstPoolEmbeddedObjectCompressed => {
                let old_target = Cast_HeapObject_Object_Tagged(
                    Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(*Memory_u32(addr))),
                    SourceLocation::CurrentIfDebug(),
                );
                let mut new_target = old_target;
                let result = RememberedSetUpdatingItem_UpdateTypedOldToOldPointers_Lambda_call_Lambda::call(
                    &raw const callback,
                    FullMaybeObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut new_target as *mut TaggedImpl_1_usize),
                );
                if new_target.base.op_ne_1_usize(old_target.base) {
                    WritableJitAllocation::WriteValue_u32(
                        jit_allocation,
                        addr,
                        V8HeapCompressionScheme::CompressObject(new_target.base.ptr()),
                    );
                }
                return result;
            }
            slot_type::kConstPoolEmbeddedObjectFull => {
                let old_target = Cast_HeapObject_Object_Tagged(
                    Tagged_Object::new_usize(*Memory_usize(addr)),
                    SourceLocation::CurrentIfDebug(),
                );
                let mut new_target = old_target;
                let result = RememberedSetUpdatingItem_UpdateTypedOldToOldPointers_Lambda_call_Lambda::call(
                    &raw const callback,
                    FullMaybeObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut new_target as *mut TaggedImpl_1_usize),
                );
                if new_target.base.op_ne_1_usize(old_target.base) {
                    WritableJitAllocation::WriteValue_usize(jit_allocation, addr, new_target.base.ptr());
                }
                return result;
            }
            slot_type::kCleared => {}
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn internal_UpdateTypedSlot_Lambda_WritableJitAllocation_ref_Heap_ptr_SlotType_usi_c04a2(
        jit_allocation: *mut WritableJitAllocation,
        heap: *mut Heap,
        slot_type: SlotType,
        addr: usize,
        callback: MarkCompactCollector_UpdatePointersInClientHeap_Lambda_call_Lambda,
    ) -> SlotCallbackResult {
        match slot_type {
            slot_type::kCodeEntry => {
                let mut rinfo = WritableRelocInfo::new(jit_allocation, addr, RelocInfo::CODE_TARGET);
                return Self::internal_UpdateCodeTarget_Lambda_WritableRelocInfo_ptr_Lambda_335_f75ed(
                    &raw mut rinfo,
                    callback,
                );
            }
            slot_type::kConstPoolCodeEntry => {
                return Self::internal_UpdateCodeEntry_Lambda_usize_Lambda_319_7ca46(addr, callback);
            }
            slot_type::kEmbeddedObjectCompressed => {
                let mut rinfo = WritableRelocInfo::new(jit_allocation, addr, RelocInfo::COMPRESSED_EMBEDDED_OBJECT);
                return Self::internal_UpdateEmbeddedPointer_Lambda_Heap_ptr_WritableRelocInfo_ptr_Lambda_352_0672d(
                    heap,
                    &raw mut rinfo,
                    callback,
                );
            }
            slot_type::kEmbeddedObjectFull => {
                let mut rinfo = WritableRelocInfo::new(jit_allocation, addr, RelocInfo::FULL_EMBEDDED_OBJECT);
                return Self::internal_UpdateEmbeddedPointer_Lambda_Heap_ptr_WritableRelocInfo_ptr_Lambda_352_0672d(
                    heap,
                    &raw mut rinfo,
                    callback,
                );
            }
            slot_type::kConstPoolEmbeddedObjectCompressed => {
                let old_target = Cast_HeapObject_Object_Tagged(
                    Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(*Memory_u32(addr))),
                    SourceLocation::CurrentIfDebug(),
                );
                let mut new_target = old_target;
                let result = MarkCompactCollector_UpdatePointersInClientHeap_Lambda_call_Lambda::call(
                    &raw const callback,
                    FullMaybeObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut new_target as *mut TaggedImpl_1_usize),
                );
                if new_target.base.op_ne_1_usize(old_target.base) {
                    WritableJitAllocation::WriteValue_u32(
                        jit_allocation,
                        addr,
                        V8HeapCompressionScheme::CompressObject(new_target.base.ptr()),
                    );
                }
                return result;
            }
            slot_type::kConstPoolEmbeddedObjectFull => {
                let old_target = Cast_HeapObject_Object_Tagged(
                    Tagged_Object::new_usize(*Memory_usize(addr)),
                    SourceLocation::CurrentIfDebug(),
                );
                let mut new_target = old_target;
                let result = MarkCompactCollector_UpdatePointersInClientHeap_Lambda_call_Lambda::call(
                    &raw const callback,
                    FullMaybeObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut new_target as *mut TaggedImpl_1_usize),
                );
                if new_target.base.op_ne_1_usize(old_target.base) {
                    WritableJitAllocation::WriteValue_usize(jit_allocation, addr, new_target.base.ptr());
                }
                return result;
            }
            slot_type::kCleared => {}
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn internal_UpdateTypedSlot_Lambda_WritableJitAllocation_ref_Heap_ptr_SlotType_usi_3f2ec(
        jit_allocation: *mut WritableJitAllocation,
        heap: *mut Heap,
        slot_type: SlotType,
        addr: usize,
        callback: Scavenger_ScavengePage_Lambda_2538,
    ) -> SlotCallbackResult {
        match slot_type {
            slot_type::kCodeEntry => {
                let mut rinfo = WritableRelocInfo::new(jit_allocation, addr, RelocInfo::CODE_TARGET);
                return Self::internal_UpdateCodeTarget_Lambda_WritableRelocInfo_ptr_Lambda_335_94756(
                    &raw mut rinfo,
                    callback,
                );
            }
            slot_type::kConstPoolCodeEntry => {
                return Self::internal_UpdateCodeEntry_Lambda_usize_Lambda_319_663af(addr, callback);
            }
            slot_type::kEmbeddedObjectCompressed => {
                let mut rinfo = WritableRelocInfo::new(jit_allocation, addr, RelocInfo::COMPRESSED_EMBEDDED_OBJECT);
                return Self::internal_UpdateEmbeddedPointer_Lambda_Heap_ptr_WritableRelocInfo_ptr_Lambda_352_68900(
                    heap,
                    &raw mut rinfo,
                    callback,
                );
            }
            slot_type::kEmbeddedObjectFull => {
                let mut rinfo = WritableRelocInfo::new(jit_allocation, addr, RelocInfo::FULL_EMBEDDED_OBJECT);
                return Self::internal_UpdateEmbeddedPointer_Lambda_Heap_ptr_WritableRelocInfo_ptr_Lambda_352_68900(
                    heap,
                    &raw mut rinfo,
                    callback,
                );
            }
            slot_type::kConstPoolEmbeddedObjectCompressed => {
                let old_target = Cast_HeapObject_Object_Tagged(
                    Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(*Memory_u32(addr))),
                    SourceLocation::CurrentIfDebug(),
                );
                let mut new_target = old_target;
                let result = Scavenger_ScavengePage_Lambda_2538::call(
                    &raw const callback,
                    FullMaybeObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut new_target as *mut TaggedImpl_1_usize),
                );
                if new_target.base.op_ne_1_usize(old_target.base) {
                    WritableJitAllocation::WriteValue_u32(
                        jit_allocation,
                        addr,
                        V8HeapCompressionScheme::CompressObject(new_target.base.ptr()),
                    );
                }
                return result;
            }
            slot_type::kConstPoolEmbeddedObjectFull => {
                let old_target = Cast_HeapObject_Object_Tagged(
                    Tagged_Object::new_usize(*Memory_usize(addr)),
                    SourceLocation::CurrentIfDebug(),
                );
                let mut new_target = old_target;
                let result = Scavenger_ScavengePage_Lambda_2538::call(
                    &raw const callback,
                    FullMaybeObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut new_target as *mut TaggedImpl_1_usize),
                );
                if new_target.base.op_ne_1_usize(old_target.base) {
                    WritableJitAllocation::WriteValue_usize(jit_allocation, addr, new_target.base.ptr());
                }
                return result;
            }
            slot_type::kCleared => {}
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn GetTargetObject(heap: *mut Heap, slot_type: SlotType, addr: usize) -> Tagged_HeapObject {
        match slot_type {
            slot_type::kCodeEntry => {
                let mut rinfo = RelocInfo::new(addr, RelocInfo::CODE_TARGET);
                return InstructionStream::FromTargetAddress(RelocInfo::target_address(&raw mut rinfo)).base;
            }
            slot_type::kConstPoolCodeEntry => return InstructionStream::FromEntryAddress(addr).base,
            slot_type::kEmbeddedObjectCompressed => {
                let mut rinfo = RelocInfo::new(addr, RelocInfo::COMPRESSED_EMBEDDED_OBJECT);
                return RelocInfo::target_object(&raw mut rinfo);
            }
            slot_type::kEmbeddedObjectFull => {
                let mut rinfo = RelocInfo::new(addr, RelocInfo::FULL_EMBEDDED_OBJECT);
                return RelocInfo::target_object(&raw mut rinfo);
            }
            slot_type::kConstPoolEmbeddedObjectCompressed => {
                let full = V8HeapCompressionScheme::DecompressTagged(*Memory_u32(addr));
                return Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(full), SourceLocation::CurrentIfDebug());
            }
            slot_type::kConstPoolEmbeddedObjectFull => {
                let slot = FullHeapObjectSlot::new(addr);
                return slot.op_deref().base.GetHeapObjectAssumeStrong_Isolate_ptr(Heap::isolate(heap));
            }
            slot_type::kCleared => {}
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSetOperations {
    pub _empty: u8,
}

impl RememberedSetOperations {
    // Given a page and a slot in that page, this function adds the slot to the
    // remembered set.
    #[inline]
    pub unsafe fn Insert_0(slot_set: *mut SlotSet, slot_offset: usize) {
        BasicSlotSet_4::Insert_0(slot_set as *mut BasicSlotSet_4, slot_offset);
    }

    #[inline]
    pub unsafe fn Insert_1(slot_set: *mut SlotSet, slot_offset: usize) {
        BasicSlotSet_4::Insert_1(slot_set as *mut BasicSlotSet_4, slot_offset);
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_cd8df(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2018,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            slots = slots.wrapping_add(
                SlotSet::internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_1b10c(
                    slot_set,
                    BasePage::ChunkAddress(chunk as *const BasePage),
                    0,
                    MutablePage::BucketsInSlotSet(chunk),
                    callback,
                    mode,
                ) as i32,
            );
        }
        slots
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_f45fb(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2069,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            slots = slots.wrapping_add(
                SlotSet::internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_f2753(
                    slot_set,
                    BasePage::ChunkAddress(chunk as *const BasePage),
                    0,
                    MutablePage::BucketsInSlotSet(chunk),
                    callback,
                    mode,
                ) as i32,
            );
        }
        slots
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_3121a(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_0_Lambda,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            slots = slots.wrapping_add(
                SlotSet::internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_4dcf3(
                    slot_set,
                    BasePage::ChunkAddress(chunk as *const BasePage),
                    0,
                    MutablePage::BucketsInSlotSet(chunk),
                    callback,
                    mode,
                ) as i32,
            );
        }
        slots
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_72ebb(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_1_Lambda,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            slots = slots.wrapping_add(
                SlotSet::internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_66c40(
                    slot_set,
                    BasePage::ChunkAddress(chunk as *const BasePage),
                    0,
                    MutablePage::BucketsInSlotSet(chunk),
                    callback,
                    mode,
                ) as i32,
            );
        }
        slots
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_30a94(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5287,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            slots = slots.wrapping_add(
                SlotSet::internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_7531d(
                    slot_set,
                    BasePage::ChunkAddress(chunk as *const BasePage),
                    0,
                    MutablePage::BucketsInSlotSet(chunk),
                    callback,
                    mode,
                ) as i32,
            );
        }
        slots
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_db096(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5300,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            slots = slots.wrapping_add(
                SlotSet::internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_ec90e(
                    slot_set,
                    BasePage::ChunkAddress(chunk as *const BasePage),
                    0,
                    MutablePage::BucketsInSlotSet(chunk),
                    callback,
                    mode,
                ) as i32,
            );
        }
        slots
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_42d76(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: RememberedSetUpdatingItem_UpdateUntypedTrustedToCodePointers_Lambda,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            slots = slots.wrapping_add(
                SlotSet::internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_6cb54(
                    slot_set,
                    BasePage::ChunkAddress(chunk as *const BasePage),
                    0,
                    MutablePage::BucketsInSlotSet(chunk),
                    callback,
                    mode,
                ) as i32,
            );
        }
        slots
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_ecb70(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5377,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            slots = slots.wrapping_add(
                SlotSet::internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_c5885(
                    slot_set,
                    BasePage::ChunkAddress(chunk as *const BasePage),
                    0,
                    MutablePage::BucketsInSlotSet(chunk),
                    callback,
                    mode,
                ) as i32,
            );
        }
        slots
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_1a6ea(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5391,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            slots = slots.wrapping_add(
                SlotSet::internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_7c281(
                    slot_set,
                    BasePage::ChunkAddress(chunk as *const BasePage),
                    0,
                    MutablePage::BucketsInSlotSet(chunk),
                    callback,
                    mode,
                ) as i32,
            );
        }
        slots
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_bc776(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5617,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            slots = slots.wrapping_add(
                SlotSet::internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_7a3b0(
                    slot_set,
                    BasePage::ChunkAddress(chunk as *const BasePage),
                    0,
                    MutablePage::BucketsInSlotSet(chunk),
                    callback,
                    mode,
                ) as i32,
            );
        }
        slots
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_2d083(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5632,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            slots = slots.wrapping_add(
                SlotSet::internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_cc07b(
                    slot_set,
                    BasePage::ChunkAddress(chunk as *const BasePage),
                    0,
                    MutablePage::BucketsInSlotSet(chunk),
                    callback,
                    mode,
                ) as i32,
            );
        }
        slots
    }

    #[inline]
    pub unsafe fn internal_Iterate_1_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_a51c4(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkUntypedPointers_YoungGenerationMarkingVisitor_0_Lambda,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            slots = slots.wrapping_add(
                SlotSet::internal_Iterate_1_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_d0c94(
                    slot_set,
                    BasePage::ChunkAddress(chunk as *const BasePage),
                    0,
                    MutablePage::BucketsInSlotSet(chunk),
                    callback,
                    mode,
                ) as i32,
            );
        }
        slots
    }

    #[inline]
    pub unsafe fn internal_Iterate_1_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_d9baa(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkUntypedPointers_YoungGenerationMarkingVisitor_1_Lambda,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            slots = slots.wrapping_add(
                SlotSet::internal_Iterate_1_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_bafb7(
                    slot_set,
                    BasePage::ChunkAddress(chunk as *const BasePage),
                    0,
                    MutablePage::BucketsInSlotSet(chunk),
                    callback,
                    mode,
                ) as i32,
            );
        }
        slots
    }

    #[inline]
    pub unsafe fn RemoveRange(
        slot_set: *mut SlotSet,
        page: *mut MutablePage,
        start: usize,
        end: usize,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) {
        if !slot_set.is_null() {
            let chunk = BasePage::Chunk(page as *mut BasePage);
            let start_offset = MemoryChunk::Offset(chunk, start);
            let end_offset = MemoryChunk::OffsetMaybeOutOfRange(chunk, end);
            BasicSlotSet_4::RemoveRange(
                slot_set as *mut BasicSlotSet_4,
                start_offset,
                end_offset,
                MutablePage::BucketsInSlotSet(page),
                mode,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSet_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSet_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSet_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSet_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSet_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSet_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSet_6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSet_5 {
    pub _empty: u8,
}

impl RememberedSet_0 {
    // Given a page and a slot in that page, this function adds the slot to the
    // remembered set.
    #[inline]
    pub unsafe fn Insert_0(page: *mut MutablePage, slot_offset: usize) {
        let mut slot_set = MutablePage::slot_set_0_0(page);
        if slot_set.is_null() {
            slot_set = MutablePage::AllocateSlotSet(page, 0);
        }
        RememberedSetOperations::Insert_0(slot_set, slot_offset);
    }

    #[inline]
    pub unsafe fn Insert_1(page: *mut MutablePage, slot_offset: usize) {
        let mut slot_set = MutablePage::slot_set_0_1(page);
        if slot_set.is_null() {
            slot_set = MutablePage::AllocateSlotSet(page, 0);
        }
        RememberedSetOperations::Insert_1(slot_set, slot_offset);
    }
}

impl RememberedSet_1 {
    #[inline]
    pub unsafe fn Insert_0(page: *mut MutablePage, slot_offset: usize) {
        let mut slot_set = MutablePage::slot_set_1_0(page);
        if slot_set.is_null() {
            slot_set = MutablePage::AllocateSlotSet(page, 1);
        }
        RememberedSetOperations::Insert_0(slot_set, slot_offset);
    }
}

impl RememberedSet_2 {
    #[inline]
    pub unsafe fn Insert_0(page: *mut MutablePage, slot_offset: usize) {
        let mut slot_set = MutablePage::slot_set_2_0(page);
        if slot_set.is_null() {
            slot_set = MutablePage::AllocateSlotSet(page, 2);
        }
        RememberedSetOperations::Insert_0(slot_set, slot_offset);
    }

    #[inline]
    pub unsafe fn Insert_1(page: *mut MutablePage, slot_offset: usize) {
        let mut slot_set = MutablePage::slot_set_2_1(page);
        if slot_set.is_null() {
            slot_set = MutablePage::AllocateSlotSet(page, 2);
        }
        RememberedSetOperations::Insert_1(slot_set, slot_offset);
    }
}

impl RememberedSet_3 {
    #[inline]
    pub unsafe fn Insert_0(page: *mut MutablePage, slot_offset: usize) {
        let mut slot_set = MutablePage::slot_set_3_0(page);
        if slot_set.is_null() {
            slot_set = MutablePage::AllocateSlotSet(page, 3);
        }
        RememberedSetOperations::Insert_0(slot_set, slot_offset);
    }

    #[inline]
    pub unsafe fn Insert_1(page: *mut MutablePage, slot_offset: usize) {
        let mut slot_set = MutablePage::slot_set_3_1(page);
        if slot_set.is_null() {
            slot_set = MutablePage::AllocateSlotSet(page, 3);
        }
        RememberedSetOperations::Insert_1(slot_set, slot_offset);
    }
}

impl RememberedSet_7 {
    #[inline]
    pub unsafe fn Insert_0(page: *mut MutablePage, slot_offset: usize) {
        let mut slot_set = MutablePage::slot_set_7_0(page);
        if slot_set.is_null() {
            slot_set = MutablePage::AllocateSlotSet(page, 7);
        }
        RememberedSetOperations::Insert_0(slot_set, slot_offset);
    }
}

impl RememberedSet_4 {
    #[inline]
    pub unsafe fn Insert_0(page: *mut MutablePage, slot_offset: usize) {
        let mut slot_set = MutablePage::slot_set_4_0(page);
        if slot_set.is_null() {
            slot_set = MutablePage::AllocateSlotSet(page, 4);
        }
        RememberedSetOperations::Insert_0(slot_set, slot_offset);
    }

    #[inline]
    pub unsafe fn Insert_1(page: *mut MutablePage, slot_offset: usize) {
        let mut slot_set = MutablePage::slot_set_4_1(page);
        if slot_set.is_null() {
            slot_set = MutablePage::AllocateSlotSet(page, 4);
        }
        RememberedSetOperations::Insert_1(slot_set, slot_offset);
    }
}

impl RememberedSet_6 {
    #[inline]
    pub unsafe fn Insert_0(page: *mut MutablePage, slot_offset: usize) {
        let mut slot_set = MutablePage::slot_set_6_0(page);
        if slot_set.is_null() {
            slot_set = MutablePage::AllocateSlotSet(page, 6);
        }
        RememberedSetOperations::Insert_0(slot_set, slot_offset);
    }

    #[inline]
    pub unsafe fn Insert_1(page: *mut MutablePage, slot_offset: usize) {
        let mut slot_set = MutablePage::slot_set_6_1(page);
        if slot_set.is_null() {
            slot_set = MutablePage::AllocateSlotSet(page, 6);
        }
        RememberedSetOperations::Insert_1(slot_set, slot_offset);
    }
}

impl RememberedSet_5 {
    #[inline]
    pub unsafe fn Insert_0(page: *mut MutablePage, slot_offset: usize) {
        let mut slot_set = MutablePage::slot_set_5_0(page);
        if slot_set.is_null() {
            slot_set = MutablePage::AllocateSlotSet(page, 5);
        }
        RememberedSetOperations::Insert_0(slot_set, slot_offset);
    }

    #[inline]
    pub unsafe fn Insert_1(page: *mut MutablePage, slot_offset: usize) {
        let mut slot_set = MutablePage::slot_set_5_1(page);
        if slot_set.is_null() {
            slot_set = MutablePage::AllocateSlotSet(page, 5);
        }
        RememberedSetOperations::Insert_1(slot_set, slot_offset);
    }
}

impl RememberedSet_0 {
    // Given a page and a slot set, this function merges the slot set to the set
    // of the page. |other_slot_set| should not be used after calling this method.
    #[inline]
    pub unsafe fn MergeAndDelete(chunk: *mut MutablePage, other_slot_set: *mut SlotSet) {
        let slot_set = MutablePage::slot_set_0_1(chunk);
        if slot_set.is_null() {
            MutablePage::set_slot_set_0_1(chunk, other_slot_set);
            return;
        }
        SlotSet::Merge(slot_set, other_slot_set, MutablePage::BucketsInSlotSet(chunk));
        BasicSlotSet_4::Delete(other_slot_set as *mut BasicSlotSet_4);
    }
}

impl RememberedSet_1 {
    #[inline]
    pub unsafe fn MergeAndDelete(chunk: *mut MutablePage, other_slot_set: *mut SlotSet) {
        let slot_set = MutablePage::slot_set_1_1(chunk);
        if slot_set.is_null() {
            MutablePage::set_slot_set_1_1(chunk, other_slot_set);
            return;
        }
        SlotSet::Merge(slot_set, other_slot_set, MutablePage::BucketsInSlotSet(chunk));
        BasicSlotSet_4::Delete(other_slot_set as *mut BasicSlotSet_4);
    }
}

impl RememberedSet_0 {
    // Given a page and a slot set, this function merges the slot set to the set
    // of the page. |other_slot_set| should not be used after calling this method.
    #[inline]
    pub unsafe fn MergeAndDeleteTyped(chunk: *mut MutablePage, other_typed_slot_set: *mut TypedSlotSet) {
        let typed_slot_set = MutablePage::typed_slot_set_0_1(chunk);
        if typed_slot_set.is_null() {
            MutablePage::set_typed_slot_set_0_1(chunk, other_typed_slot_set);
            return;
        }
        TypedSlots::Merge(typed_slot_set as *mut TypedSlots, other_typed_slot_set as *mut TypedSlots);
        if !other_typed_slot_set.is_null() {
            ((**(other_typed_slot_set as *const *const TypedSlotSet_vtable)).delete)(other_typed_slot_set);
        }
    }

    #[inline]
    pub unsafe fn DeleteTyped(other_typed_slot_set: *mut TypedSlotSet) {
        if !other_typed_slot_set.is_null() {
            ((**(other_typed_slot_set as *const *const TypedSlotSet_vtable)).delete)(other_typed_slot_set);
        }
    }

    // Given a page and a range of slots in that page, this function removes the
    // slots from the remembered set.
    #[inline]
    pub unsafe fn RemoveRange(chunk: *mut MutablePage, start: usize, end: usize, mode: BasicSlotSet_4_EmptyBucketMode) {
        let slot_set = MutablePage::slot_set_0_0(chunk);
        RememberedSetOperations::RemoveRange(slot_set, chunk, start, end, mode);
    }
}

impl RememberedSet_1 {
    #[inline]
    pub unsafe fn RemoveRange(chunk: *mut MutablePage, start: usize, end: usize, mode: BasicSlotSet_4_EmptyBucketMode) {
        let slot_set = MutablePage::slot_set_1_0(chunk);
        RememberedSetOperations::RemoveRange(slot_set, chunk, start, end, mode);
    }
}

impl RememberedSet_2 {
    #[inline]
    pub unsafe fn RemoveRange(chunk: *mut MutablePage, start: usize, end: usize, mode: BasicSlotSet_4_EmptyBucketMode) {
        let slot_set = MutablePage::slot_set_2_0(chunk);
        RememberedSetOperations::RemoveRange(slot_set, chunk, start, end, mode);
    }
}

impl RememberedSet_3 {
    #[inline]
    pub unsafe fn RemoveRange(chunk: *mut MutablePage, start: usize, end: usize, mode: BasicSlotSet_4_EmptyBucketMode) {
        let slot_set = MutablePage::slot_set_3_0(chunk);
        RememberedSetOperations::RemoveRange(slot_set, chunk, start, end, mode);
    }
}

impl RememberedSet_6 {
    #[inline]
    pub unsafe fn RemoveRange(chunk: *mut MutablePage, start: usize, end: usize, mode: BasicSlotSet_4_EmptyBucketMode) {
        let slot_set = MutablePage::slot_set_6_0(chunk);
        RememberedSetOperations::RemoveRange(slot_set, chunk, start, end, mode);
    }
}

impl RememberedSet_5 {
    #[inline]
    pub unsafe fn RemoveRange(chunk: *mut MutablePage, start: usize, end: usize, mode: BasicSlotSet_4_EmptyBucketMode) {
        let slot_set = MutablePage::slot_set_5_0(chunk);
        RememberedSetOperations::RemoveRange(slot_set, chunk, start, end, mode);
    }
}

impl RememberedSet_0 {
    // Iterates and filters the remembered set in the given memory chunk with
    // the given callback. The callback should take (Address slot) and return
    // SlotCallbackResult.
    //
    // Notice that |mode| can only be of FREE* or PREFREE* if there are no other
    // threads concurrently inserting slots.
    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_87e39(
        chunk: *mut MutablePage,
        callback: RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_0_Lambda,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let slot_set = MutablePage::slot_set_0_0(chunk);
        Self::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_df06e(
            slot_set, chunk, callback, mode,
        )
    }
}

impl RememberedSet_1 {
    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_fecf5(
        chunk: *mut MutablePage,
        callback: RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_1_Lambda,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let slot_set = MutablePage::slot_set_1_0(chunk);
        Self::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_be0ca(
            slot_set, chunk, callback, mode,
        )
    }
}

impl RememberedSet_2 {
    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_e946a(
        chunk: *mut MutablePage,
        callback: RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5287,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let slot_set = MutablePage::slot_set_2_0(chunk);
        Self::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_2c6f1(
            slot_set, chunk, callback, mode,
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_41619(
        chunk: *mut MutablePage,
        callback: RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5300,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let slot_set = MutablePage::slot_set_2_0(chunk);
        Self::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_4f7d6(
            slot_set, chunk, callback, mode,
        )
    }
}

impl RememberedSet_3 {
    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_f1778(
        chunk: *mut MutablePage,
        callback: MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2018,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let slot_set = MutablePage::slot_set_3_0(chunk);
        Self::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_3fe12(
            slot_set, chunk, callback, mode,
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_3ea18(
        chunk: *mut MutablePage,
        callback: MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5617,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let slot_set = MutablePage::slot_set_3_0(chunk);
        Self::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_1f78f(
            slot_set, chunk, callback, mode,
        )
    }
}

impl RememberedSet_4 {
    #[inline]
    pub unsafe fn Iterate_0_Lambda(
        chunk: *mut MutablePage,
        callback: RememberedSetUpdatingItem_UpdateUntypedTrustedToCodePointers_Lambda,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let slot_set = MutablePage::slot_set_4_0(chunk);
        Self::Iterate_0_Lambda_SlotSet_ptr(slot_set, chunk, callback, mode)
    }
}

impl RememberedSet_6 {
    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_118e0(
        chunk: *mut MutablePage,
        callback: MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2069,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let slot_set = MutablePage::slot_set_6_0(chunk);
        Self::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_553bb(
            slot_set, chunk, callback, mode,
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_9b616(
        chunk: *mut MutablePage,
        callback: MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5632,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let slot_set = MutablePage::slot_set_6_0(chunk);
        Self::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_4d0da(
            slot_set, chunk, callback, mode,
        )
    }
}

impl RememberedSet_5 {
    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_f9538(
        chunk: *mut MutablePage,
        callback: RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5377,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let slot_set = MutablePage::slot_set_5_0(chunk);
        Self::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_2e407(
            slot_set, chunk, callback, mode,
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_d15b2(
        chunk: *mut MutablePage,
        callback: RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5391,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let slot_set = MutablePage::slot_set_5_0(chunk);
        Self::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_cbf59(
            slot_set, chunk, callback, mode,
        )
    }
}

impl RememberedSet_0 {
    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_df06e(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_0_Lambda,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        RememberedSetOperations::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_3121a(
            slot_set, chunk, callback, mode,
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_1_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_4bd3a(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkUntypedPointers_YoungGenerationMarkingVisitor_0_Lambda,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        RememberedSetOperations::internal_Iterate_1_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_a51c4(
            slot_set, chunk, callback, mode,
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_1_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_d4cf3(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkUntypedPointers_YoungGenerationMarkingVisitor_1_Lambda,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        RememberedSetOperations::internal_Iterate_1_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_d9baa(
            slot_set, chunk, callback, mode,
        )
    }
}

impl RememberedSet_1 {
    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_be0ca(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_1_Lambda,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        RememberedSetOperations::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_72ebb(
            slot_set, chunk, callback, mode,
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_1_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_27d25(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkUntypedPointers_YoungGenerationMarkingVisitor_0_Lambda,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        RememberedSetOperations::internal_Iterate_1_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_a51c4(
            slot_set, chunk, callback, mode,
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_1_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_5ce1f(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkUntypedPointers_YoungGenerationMarkingVisitor_1_Lambda,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        RememberedSetOperations::internal_Iterate_1_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_d9baa(
            slot_set, chunk, callback, mode,
        )
    }
}

impl RememberedSet_2 {
    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_2c6f1(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5287,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        RememberedSetOperations::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_30a94(
            slot_set, chunk, callback, mode,
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_4f7d6(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5300,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        RememberedSetOperations::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_db096(
            slot_set, chunk, callback, mode,
        )
    }
}

impl RememberedSet_3 {
    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_3fe12(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2018,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        RememberedSetOperations::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_cd8df(
            slot_set, chunk, callback, mode,
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_1f78f(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5617,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        RememberedSetOperations::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_bc776(
            slot_set, chunk, callback, mode,
        )
    }
}

impl RememberedSet_4 {
    #[inline]
    pub unsafe fn Iterate_0_Lambda_SlotSet_ptr(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: RememberedSetUpdatingItem_UpdateUntypedTrustedToCodePointers_Lambda,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        RememberedSetOperations::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_42d76(
            slot_set, chunk, callback, mode,
        )
    }
}

impl RememberedSet_6 {
    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_553bb(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2069,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        RememberedSetOperations::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_f45fb(
            slot_set, chunk, callback, mode,
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_4d0da(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5632,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        RememberedSetOperations::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_2d083(
            slot_set, chunk, callback, mode,
        )
    }
}

impl RememberedSet_5 {
    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_2e407(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5377,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        RememberedSetOperations::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_ecb70(
            slot_set, chunk, callback, mode,
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_cbf59(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5391,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        RememberedSetOperations::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_1a6ea(
            slot_set, chunk, callback, mode,
        )
    }
}

impl RememberedSet_0 {
    #[inline]
    pub unsafe fn IterateAndTrackEmptyBuckets_Lambda(
        chunk: *mut MutablePage,
        callback: Scavenger_ScavengePage_Lambda_2481,
        empty_chunks: *mut Worklist_MutablePage_ptr_64_Local,
    ) -> i32 {
        let slot_set = MutablePage::slot_set_0_0(chunk);
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            let possibly_empty_buckets = MutablePage::possibly_empty_buckets(chunk);
            slots = slots.wrapping_add(SlotSet::internal_IterateAndTrackEmptyBuckets_Lambda_usize_usize_usize_Lambda_PossiblyEmptyBuckets_p_90c34(slot_set, BasePage::ChunkAddress(chunk as *const BasePage), 0, MutablePage::BucketsInSlotSet(chunk), callback, possibly_empty_buckets) as i32);
            if !PossiblyEmptyBuckets::IsEmpty(possibly_empty_buckets) {
                Worklist_MutablePage_ptr_64_Local::Push(empty_chunks, chunk);
            }
        }
        slots
    }
}

impl RememberedSet_1 {
    #[inline]
    pub unsafe fn IterateAndTrackEmptyBuckets_Lambda(
        chunk: *mut MutablePage,
        callback: Scavenger_ScavengePage_Lambda_2550,
        empty_chunks: *mut Worklist_MutablePage_ptr_64_Local,
    ) -> i32 {
        let slot_set = MutablePage::slot_set_1_0(chunk);
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            let possibly_empty_buckets = MutablePage::possibly_empty_buckets(chunk);
            slots = slots.wrapping_add(SlotSet::internal_IterateAndTrackEmptyBuckets_Lambda_usize_usize_usize_Lambda_PossiblyEmptyBuckets_p_8f02e(slot_set, BasePage::ChunkAddress(chunk as *const BasePage), 0, MutablePage::BucketsInSlotSet(chunk), callback, possibly_empty_buckets) as i32);
            if !PossiblyEmptyBuckets::IsEmpty(possibly_empty_buckets) {
                Worklist_MutablePage_ptr_64_Local::Push(empty_chunks, chunk);
            }
        }
        slots
    }
}

impl RememberedSet_0 {
    #[inline]
    pub unsafe fn CheckPossiblyEmptyBuckets(chunk: *mut MutablePage) -> bool {
        let slot_set = MutablePage::slot_set_0_1(chunk);
        if !slot_set.is_null()
            && SlotSet::CheckPossiblyEmptyBuckets(
                slot_set,
                MutablePage::BucketsInSlotSet(chunk),
                MutablePage::possibly_empty_buckets(chunk),
            )
        {
            MutablePage::ReleaseSlotSet(chunk, 0);
            return true;
        }
        false
    }
}

impl RememberedSet_1 {
    #[inline]
    pub unsafe fn CheckPossiblyEmptyBuckets(chunk: *mut MutablePage) -> bool {
        let slot_set = MutablePage::slot_set_1_1(chunk);
        if !slot_set.is_null()
            && SlotSet::CheckPossiblyEmptyBuckets(
                slot_set,
                MutablePage::BucketsInSlotSet(chunk),
                MutablePage::possibly_empty_buckets(chunk),
            )
        {
            MutablePage::ReleaseSlotSet(chunk, 1);
            return true;
        }
        false
    }
}

impl RememberedSet_0 {
    // Given a page and a typed slot in that page, this function adds the slot
    // to the remembered set.
    #[inline]
    pub unsafe fn InsertTyped(memory_chunk: *mut MutablePage, slot_type: SlotType, offset: u32) {
        let mut slot_set = MutablePage::typed_slot_set_0_0(memory_chunk);
        if slot_set.is_null() {
            slot_set = MutablePage::AllocateTypedSlotSet(memory_chunk, 0);
        }
        TypedSlots::Insert(slot_set as *mut TypedSlots, slot_type, offset);
    }
}

impl RememberedSet_2 {
    #[inline]
    pub unsafe fn InsertTyped(memory_chunk: *mut MutablePage, slot_type: SlotType, offset: u32) {
        let mut slot_set = MutablePage::typed_slot_set_2_0(memory_chunk);
        if slot_set.is_null() {
            slot_set = MutablePage::AllocateTypedSlotSet(memory_chunk, 2);
        }
        TypedSlots::Insert(slot_set as *mut TypedSlots, slot_type, offset);
    }
}

impl RememberedSet_3 {
    #[inline]
    pub unsafe fn InsertTyped(memory_chunk: *mut MutablePage, slot_type: SlotType, offset: u32) {
        let mut slot_set = MutablePage::typed_slot_set_3_0(memory_chunk);
        if slot_set.is_null() {
            slot_set = MutablePage::AllocateTypedSlotSet(memory_chunk, 3);
        }
        TypedSlots::Insert(slot_set as *mut TypedSlots, slot_type, offset);
    }
}

impl RememberedSet_2 {
    #[inline]
    pub unsafe fn MergeTyped(page: *mut MutablePage, mut other: unique_ptr_TypedSlots) {
        let _other = rt::guard(&raw mut other);
        let mut slot_set = MutablePage::typed_slot_set_2_0(page);
        if slot_set.is_null() {
            slot_set = MutablePage::AllocateTypedSlotSet(page, 2);
        }
        TypedSlots::Merge(slot_set as *mut TypedSlots, other.get());
    }
}

impl RememberedSet_0 {
    // Given a page and a range of typed slots in that page, this function removes
    // the slots from the remembered set.
    #[inline]
    pub unsafe fn RemoveRangeTyped(page: *mut MutablePage, start: usize, end: usize) {
        let slot_set = MutablePage::typed_slot_set_0_0(page);
        if !slot_set.is_null() {
            TypedSlotSet::internal_Iterate_Lambda_Lambda_IterationMode_325_b5a66(
                slot_set,
                RememberedSet_0_RemoveRangeTyped_Lambda { start, end },
                TypedSlotSet::FREE_EMPTY_CHUNKS,
            );
        }
    }
}

impl RememberedSet_3 {
    #[inline]
    pub unsafe fn RemoveRangeTyped(page: *mut MutablePage, start: usize, end: usize) {
        let slot_set = MutablePage::typed_slot_set_3_0(page);
        if !slot_set.is_null() {
            TypedSlotSet::internal_Iterate_Lambda_Lambda_IterationMode_325_cf125(
                slot_set,
                RememberedSet_3_RemoveRangeTyped_Lambda { start, end },
                TypedSlotSet::FREE_EMPTY_CHUNKS,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSet_0_RemoveRangeTyped_Lambda {
    pub start: usize,
    pub end: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSet_3_RemoveRangeTyped_Lambda {
    pub start: usize,
    pub end: usize,
}

impl RememberedSet_0_RemoveRangeTyped_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, slot_type: SlotType, slot_addr: usize) -> SlotCallbackResult {
        if (*this).start <= slot_addr && slot_addr < (*this).end { REMOVE_SLOT } else { KEEP_SLOT }
    }
}

impl RememberedSet_3_RemoveRangeTyped_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, slot_type: SlotType, slot_addr: usize) -> SlotCallbackResult {
        if (*this).start <= slot_addr && slot_addr < (*this).end { REMOVE_SLOT } else { KEEP_SLOT }
    }
}

impl RememberedSet_0 {
    // Iterates and filters typed pointers in the given memory chunk with the
    // given callback. The callback should take (SlotType slot_type, Address addr)
    // and return SlotCallbackResult.
    #[inline]
    pub unsafe fn internal_IterateTyped_Lambda_MutablePage_ptr_Lambda_274_dcdcc(
        chunk: *mut MutablePage,
        callback: RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5430,
    ) -> i32 {
        let slot_set = MutablePage::typed_slot_set_0_0(chunk);
        if slot_set.is_null() {
            return 0;
        }
        Self::internal_IterateTyped_Lambda_TypedSlotSet_ptr_Lambda_281_07ec6(slot_set, callback)
    }

    #[inline]
    pub unsafe fn internal_IterateTyped_Lambda_MutablePage_ptr_Lambda_274_47fae(
        chunk: *mut MutablePage,
        callback: Scavenger_ScavengePage_Lambda_2502,
    ) -> i32 {
        let slot_set = MutablePage::typed_slot_set_0_0(chunk);
        if slot_set.is_null() {
            return 0;
        }
        Self::internal_IterateTyped_Lambda_TypedSlotSet_ptr_Lambda_281_24145(slot_set, callback)
    }
}

impl RememberedSet_2 {
    #[inline]
    pub unsafe fn IterateTyped_Lambda(
        chunk: *mut MutablePage,
        callback: RememberedSetUpdatingItem_UpdateTypedOldToOldPointers_Lambda,
    ) -> i32 {
        let slot_set = MutablePage::typed_slot_set_2_0(chunk);
        if slot_set.is_null() {
            return 0;
        }
        Self::IterateTyped_Lambda_TypedSlotSet_ptr(slot_set, callback)
    }
}

impl RememberedSet_3 {
    #[inline]
    pub unsafe fn internal_IterateTyped_Lambda_MutablePage_ptr_Lambda_274_adc50(
        chunk: *mut MutablePage,
        callback: MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2044,
    ) -> i32 {
        let slot_set = MutablePage::typed_slot_set_3_0(chunk);
        if slot_set.is_null() {
            return 0;
        }
        Self::internal_IterateTyped_Lambda_TypedSlotSet_ptr_Lambda_281_15ca5(slot_set, callback)
    }

    #[inline]
    pub unsafe fn internal_IterateTyped_Lambda_MutablePage_ptr_Lambda_274_94390(
        chunk: *mut MutablePage,
        callback: MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5649,
    ) -> i32 {
        let slot_set = MutablePage::typed_slot_set_3_0(chunk);
        if slot_set.is_null() {
            return 0;
        }
        Self::internal_IterateTyped_Lambda_TypedSlotSet_ptr_Lambda_281_0ad09(slot_set, callback)
    }
}

impl RememberedSet_0 {
    #[inline]
    pub unsafe fn internal_IterateTyped_Lambda_TypedSlotSet_ptr_Lambda_281_07ec6(
        slot_set: *mut TypedSlotSet,
        callback: RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5430,
    ) -> i32 {
        TypedSlotSet::internal_Iterate_Lambda_Lambda_IterationMode_325_ed9d3(
            slot_set,
            callback,
            TypedSlotSet::KEEP_EMPTY_CHUNKS,
        )
    }

    #[inline]
    pub unsafe fn internal_IterateTyped_Lambda_TypedSlotSet_ptr_Lambda_281_d7e83(
        slot_set: *mut TypedSlotSet,
        callback: YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkTypedPointers_YoungGenerationMarkingVisitor_1_Lambda,
    ) -> i32 {
        TypedSlotSet::internal_Iterate_Lambda_Lambda_IterationMode_325_82403(
            slot_set,
            callback,
            TypedSlotSet::KEEP_EMPTY_CHUNKS,
        )
    }

    #[inline]
    pub unsafe fn internal_IterateTyped_Lambda_TypedSlotSet_ptr_Lambda_281_575a6(
        slot_set: *mut TypedSlotSet,
        callback: YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkTypedPointers_YoungGenerationMarkingVisitor_0_Lambda,
    ) -> i32 {
        TypedSlotSet::internal_Iterate_Lambda_Lambda_IterationMode_325_f5463(
            slot_set,
            callback,
            TypedSlotSet::KEEP_EMPTY_CHUNKS,
        )
    }

    #[inline]
    pub unsafe fn internal_IterateTyped_Lambda_TypedSlotSet_ptr_Lambda_281_24145(
        slot_set: *mut TypedSlotSet,
        callback: Scavenger_ScavengePage_Lambda_2502,
    ) -> i32 {
        TypedSlotSet::internal_Iterate_Lambda_Lambda_IterationMode_325_6b792(
            slot_set,
            callback,
            TypedSlotSet::KEEP_EMPTY_CHUNKS,
        )
    }
}

impl RememberedSet_2 {
    #[inline]
    pub unsafe fn IterateTyped_Lambda_TypedSlotSet_ptr(
        slot_set: *mut TypedSlotSet,
        callback: RememberedSetUpdatingItem_UpdateTypedOldToOldPointers_Lambda,
    ) -> i32 {
        TypedSlotSet::internal_Iterate_Lambda_Lambda_IterationMode_325_2aae8(
            slot_set,
            callback,
            TypedSlotSet::KEEP_EMPTY_CHUNKS,
        )
    }
}

impl RememberedSet_3 {
    #[inline]
    pub unsafe fn internal_IterateTyped_Lambda_TypedSlotSet_ptr_Lambda_281_15ca5(
        slot_set: *mut TypedSlotSet,
        callback: MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2044,
    ) -> i32 {
        TypedSlotSet::internal_Iterate_Lambda_Lambda_IterationMode_325_db5e0(
            slot_set,
            callback,
            TypedSlotSet::KEEP_EMPTY_CHUNKS,
        )
    }

    #[inline]
    pub unsafe fn internal_IterateTyped_Lambda_TypedSlotSet_ptr_Lambda_281_0ad09(
        slot_set: *mut TypedSlotSet,
        callback: MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5649,
    ) -> i32 {
        TypedSlotSet::internal_Iterate_Lambda_Lambda_IterationMode_325_a0d59(
            slot_set,
            callback,
            TypedSlotSet::KEEP_EMPTY_CHUNKS,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdateTypedSlotHelper {
    pub _empty: u8,
}

impl UpdateTypedSlotHelper {
    // Updates a code entry slot using an untyped slot callback.
    // The callback accepts FullMaybeObjectSlot and returns SlotCallbackResult.
    #[inline]
    pub unsafe fn internal_UpdateCodeEntry_Lambda_usize_Lambda_319_f65b8(
        entry_address: usize,
        callback: RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5424,
    ) -> SlotCallbackResult {
        let mut code = InstructionStream::FromEntryAddress(entry_address);
        let old_code = code;
        let result = RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5424::call(
            &raw const callback,
            FullMaybeObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut code.base.base),
        );
        if code.base.base.op_ne_1_usize(old_code.base.base) {
            *Memory_usize(entry_address) = InstructionStream::instruction_start(code.op_arrow());
        }
        result
    }

    #[inline]
    pub unsafe fn internal_UpdateCodeEntry_Lambda_usize_Lambda_319_de6df(
        entry_address: usize,
        callback: RememberedSetUpdatingItem_UpdateTypedOldToOldPointers_Lambda_call_Lambda,
    ) -> SlotCallbackResult {
        let mut code = InstructionStream::FromEntryAddress(entry_address);
        let old_code = code;
        let result = RememberedSetUpdatingItem_UpdateTypedOldToOldPointers_Lambda_call_Lambda::call(
            &raw const callback,
            FullMaybeObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut code.base.base),
        );
        if code.base.base.op_ne_1_usize(old_code.base.base) {
            *Memory_usize(entry_address) = InstructionStream::instruction_start(code.op_arrow());
        }
        result
    }

    #[inline]
    pub unsafe fn internal_UpdateCodeEntry_Lambda_usize_Lambda_319_7ca46(
        entry_address: usize,
        callback: MarkCompactCollector_UpdatePointersInClientHeap_Lambda_call_Lambda,
    ) -> SlotCallbackResult {
        let mut code = InstructionStream::FromEntryAddress(entry_address);
        let old_code = code;
        let result = MarkCompactCollector_UpdatePointersInClientHeap_Lambda_call_Lambda::call(
            &raw const callback,
            FullMaybeObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut code.base.base),
        );
        if code.base.base.op_ne_1_usize(old_code.base.base) {
            *Memory_usize(entry_address) = InstructionStream::instruction_start(code.op_arrow());
        }
        result
    }

    #[inline]
    pub unsafe fn internal_UpdateCodeEntry_Lambda_usize_Lambda_319_663af(
        entry_address: usize,
        callback: Scavenger_ScavengePage_Lambda_2538,
    ) -> SlotCallbackResult {
        let mut code = InstructionStream::FromEntryAddress(entry_address);
        let old_code = code;
        let result = Scavenger_ScavengePage_Lambda_2538::call(
            &raw const callback,
            FullMaybeObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut code.base.base),
        );
        if code.base.base.op_ne_1_usize(old_code.base.base) {
            *Memory_usize(entry_address) = InstructionStream::instruction_start(code.op_arrow());
        }
        result
    }

    // Updates a code target slot using an untyped slot callback.
    // The callback accepts FullMaybeObjectSlot and returns SlotCallbackResult.
    #[inline]
    pub unsafe fn internal_UpdateCodeTarget_Lambda_WritableRelocInfo_ptr_Lambda_335_cca78(
        rinfo: *mut WritableRelocInfo,
        callback: RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5424,
    ) -> SlotCallbackResult {
        let old_target = InstructionStream::FromTargetAddress(RelocInfo::target_address(rinfo as *mut RelocInfo));
        let mut new_target = old_target;
        let result = RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5424::call(
            &raw const callback,
            FullMaybeObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut new_target.base.base),
        );
        if new_target.base.base.op_ne_1_usize(old_target.base.base) {
            WritableRelocInfo::set_target_address(
                rinfo,
                InstructionStream::instruction_start(new_target.op_arrow()),
                FLUSH_ICACHE_IF_NEEDED,
            );
        }
        result
    }

    #[inline]
    pub unsafe fn internal_UpdateCodeTarget_Lambda_WritableRelocInfo_ptr_Lambda_335_e50a3(
        rinfo: *mut WritableRelocInfo,
        callback: RememberedSetUpdatingItem_UpdateTypedOldToOldPointers_Lambda_call_Lambda,
    ) -> SlotCallbackResult {
        let old_target = InstructionStream::FromTargetAddress(RelocInfo::target_address(rinfo as *mut RelocInfo));
        let mut new_target = old_target;
        let result = RememberedSetUpdatingItem_UpdateTypedOldToOldPointers_Lambda_call_Lambda::call(
            &raw const callback,
            FullMaybeObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut new_target.base.base),
        );
        if new_target.base.base.op_ne_1_usize(old_target.base.base) {
            WritableRelocInfo::set_target_address(
                rinfo,
                InstructionStream::instruction_start(new_target.op_arrow()),
                FLUSH_ICACHE_IF_NEEDED,
            );
        }
        result
    }

    #[inline]
    pub unsafe fn internal_UpdateCodeTarget_Lambda_WritableRelocInfo_ptr_Lambda_335_f75ed(
        rinfo: *mut WritableRelocInfo,
        callback: MarkCompactCollector_UpdatePointersInClientHeap_Lambda_call_Lambda,
    ) -> SlotCallbackResult {
        let old_target = InstructionStream::FromTargetAddress(RelocInfo::target_address(rinfo as *mut RelocInfo));
        let mut new_target = old_target;
        let result = MarkCompactCollector_UpdatePointersInClientHeap_Lambda_call_Lambda::call(
            &raw const callback,
            FullMaybeObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut new_target.base.base),
        );
        if new_target.base.base.op_ne_1_usize(old_target.base.base) {
            WritableRelocInfo::set_target_address(
                rinfo,
                InstructionStream::instruction_start(new_target.op_arrow()),
                FLUSH_ICACHE_IF_NEEDED,
            );
        }
        result
    }

    #[inline]
    pub unsafe fn internal_UpdateCodeTarget_Lambda_WritableRelocInfo_ptr_Lambda_335_94756(
        rinfo: *mut WritableRelocInfo,
        callback: Scavenger_ScavengePage_Lambda_2538,
    ) -> SlotCallbackResult {
        let old_target = InstructionStream::FromTargetAddress(RelocInfo::target_address(rinfo as *mut RelocInfo));
        let mut new_target = old_target;
        let result = Scavenger_ScavengePage_Lambda_2538::call(
            &raw const callback,
            FullMaybeObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut new_target.base.base),
        );
        if new_target.base.base.op_ne_1_usize(old_target.base.base) {
            WritableRelocInfo::set_target_address(
                rinfo,
                InstructionStream::instruction_start(new_target.op_arrow()),
                FLUSH_ICACHE_IF_NEEDED,
            );
        }
        result
    }

    // Updates an embedded pointer slot using an untyped slot callback.
    // The callback accepts FullMaybeObjectSlot and returns SlotCallbackResult.
    #[inline]
    pub unsafe fn internal_UpdateEmbeddedPointer_Lambda_Heap_ptr_WritableRelocInfo_ptr_Lambda_352_f27f3(
        heap: *mut Heap,
        rinfo: *mut WritableRelocInfo,
        callback: RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5424,
    ) -> SlotCallbackResult {
        let old_target = RelocInfo::target_object(rinfo as *mut RelocInfo);
        let mut new_target = old_target;
        let result = RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5424::call(
            &raw const callback,
            FullMaybeObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut new_target as *mut TaggedImpl_1_usize),
        );
        if new_target.base.op_ne_1_usize(old_target.base) {
            WritableRelocInfo::set_target_object(
                rinfo,
                Cast_HeapObject_HeapObject_Tagged(new_target, SourceLocation::CurrentIfDebug()),
                FLUSH_ICACHE_IF_NEEDED,
            );
        }
        result
    }

    #[inline]
    pub unsafe fn internal_UpdateEmbeddedPointer_Lambda_Heap_ptr_WritableRelocInfo_ptr_Lambda_352_5c673(
        heap: *mut Heap,
        rinfo: *mut WritableRelocInfo,
        callback: RememberedSetUpdatingItem_UpdateTypedOldToOldPointers_Lambda_call_Lambda,
    ) -> SlotCallbackResult {
        let old_target = RelocInfo::target_object(rinfo as *mut RelocInfo);
        let mut new_target = old_target;
        let result = RememberedSetUpdatingItem_UpdateTypedOldToOldPointers_Lambda_call_Lambda::call(
            &raw const callback,
            FullMaybeObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut new_target as *mut TaggedImpl_1_usize),
        );
        if new_target.base.op_ne_1_usize(old_target.base) {
            WritableRelocInfo::set_target_object(
                rinfo,
                Cast_HeapObject_HeapObject_Tagged(new_target, SourceLocation::CurrentIfDebug()),
                FLUSH_ICACHE_IF_NEEDED,
            );
        }
        result
    }

    #[inline]
    pub unsafe fn internal_UpdateEmbeddedPointer_Lambda_Heap_ptr_WritableRelocInfo_ptr_Lambda_352_0672d(
        heap: *mut Heap,
        rinfo: *mut WritableRelocInfo,
        callback: MarkCompactCollector_UpdatePointersInClientHeap_Lambda_call_Lambda,
    ) -> SlotCallbackResult {
        let old_target = RelocInfo::target_object(rinfo as *mut RelocInfo);
        let mut new_target = old_target;
        let result = MarkCompactCollector_UpdatePointersInClientHeap_Lambda_call_Lambda::call(
            &raw const callback,
            FullMaybeObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut new_target as *mut TaggedImpl_1_usize),
        );
        if new_target.base.op_ne_1_usize(old_target.base) {
            WritableRelocInfo::set_target_object(
                rinfo,
                Cast_HeapObject_HeapObject_Tagged(new_target, SourceLocation::CurrentIfDebug()),
                FLUSH_ICACHE_IF_NEEDED,
            );
        }
        result
    }

    #[inline]
    pub unsafe fn internal_UpdateEmbeddedPointer_Lambda_Heap_ptr_WritableRelocInfo_ptr_Lambda_352_68900(
        heap: *mut Heap,
        rinfo: *mut WritableRelocInfo,
        callback: Scavenger_ScavengePage_Lambda_2538,
    ) -> SlotCallbackResult {
        let old_target = RelocInfo::target_object(rinfo as *mut RelocInfo);
        let mut new_target = old_target;
        let result = Scavenger_ScavengePage_Lambda_2538::call(
            &raw const callback,
            FullMaybeObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut new_target as *mut TaggedImpl_1_usize),
        );
        if new_target.base.op_ne_1_usize(old_target.base) {
            WritableRelocInfo::set_target_object(
                rinfo,
                Cast_HeapObject_HeapObject_Tagged(new_target, SourceLocation::CurrentIfDebug()),
                FLUSH_ICACHE_IF_NEEDED,
            );
        }
        result
    }
}
