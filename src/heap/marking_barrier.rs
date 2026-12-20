// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/marking-barrier-inl.h, src/heap/marking-barrier.cc, src/heap/marking-barrier.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::code_memory_access::RwxMemoryWriteScope;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Local_3566e, make_unique_Local_MarkingWorklists_ptr_0, unique_ptr_TypedSlots,
};
use crate::src::copies::lib::__optional::optional::{
    __optional_destruct_base_Local_0, __optional_storage_base_Local, optional_Local, optional_WorklistTarget,
};
use crate::src::copies::lib::__utility::pair::pair_71a7;
use crate::src::copies::lib::unordered_map::{
    __hash_map_iterator_59c7, op_eq___hash_map_iterator_59c7_ref, unordered_map_MutablePage_ptr_d661,
};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::large_spaces::{
    CodeLargeObjectSpace, LargeObjectSpace, NewLargeObjectSpace, OldLargeObjectSpace, SharedLargeObjectSpace,
    SharedTrustedLargeObjectSpace, TrustedLargeObjectSpace,
};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::mark_compact::MarkCompactCollector;
use crate::src::heap::marking::{MarkingHelper, marking_helper_worklist_target};
use crate::src::heap::marking_state::{MarkingState, MarkingStateBase_MarkingState_0};
use crate::src::heap::marking_worklist::MarkingWorklists_Local;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::minor_mark_sweep::MinorMarkSweepCollector;
use crate::src::heap::mutable_page::{MarkingMode, MutablePage, marking_mode};
use crate::src::heap::new_spaces::{NewSpace, NewSpace_vtable};
use crate::src::heap::paged_spaces::{CodeSpace, OldSpace, PagedSpaceBase, SharedSpace, SharedTrustedSpace, TrustedSpace};
use crate::src::heap::remembered_set::RememberedSet_2;
use crate::src::heap::safepoint::{GlobalSafepoint, IsolateSafepoint};
use crate::src::heap::slot_set::TypedSlots;
use crate::src::heap::spaces::{LargePageIterator, PageIterator};
use crate::src::objects::casting::Cast_HeapObject_Object_Tagged;
use crate::src::objects::compressed_slots::{CompressedHeapObjectSlot, ProtectedPointerSlot};
use crate::src::objects::js_array_buffer::{ArrayBufferExtension, array_buffer_extension_age};
use crate::src::objects::slots::TrustedPointerSlot;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_InstructionStream, Tagged_JSArrayBuffer};
use crate::src::sandbox::isolate::IsolateForSandbox;

impl MarkingBarrier {
    pub unsafe fn Write_CompressedHeapObjectSlot_0(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedHeapObjectSlot,
        value: Tagged_HeapObject,
    ) {
        Self::MarkValue(this, host, value);
        // When recording slots to young pointers, we need to call RecordSlot even if
        // IsCompacting() returns true. This is because IsCompacting() simply returns
        // false when there are no evacuation candidates. New space pages are not
        // considered evacuation candidates and may still be relocated.
        if slot.base.address() != 0 && Self::IsCompacting(this, host) {
            MarkCompactCollector::RecordSlot_CompressedHeapObjectSlot_0_Tagged_HeapObject(host, slot, value);
        }
    }

    pub unsafe fn Write_CompressedHeapObjectSlot_1(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedHeapObjectSlot,
        value: Tagged_HeapObject,
    ) {
        Self::MarkValue(this, host, value);
        // When recording slots to young pointers, we need to call RecordSlot even if
        // IsCompacting() returns true. This is because IsCompacting() simply returns
        // false when there are no evacuation candidates. New space pages are not
        // considered evacuation candidates and may still be relocated.
        if slot.base.address() != 0 {
            MarkCompactCollector::RecordSlot_CompressedHeapObjectSlot_1_Tagged_HeapObject(host, slot, value);
        }
    }

    pub unsafe fn Write_ProtectedPointerSlot_0(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: ProtectedPointerSlot,
        value: Tagged_HeapObject,
    ) {
        Self::MarkValue(this, host, value);
        // When recording slots to young pointers, we need to call RecordSlot even if
        // IsCompacting() returns true. This is because IsCompacting() simply returns
        // false when there are no evacuation candidates. New space pages are not
        // considered evacuation candidates and may still be relocated.
        if slot.base.base.address() != 0 && Self::IsCompacting(this, host) {
            MarkCompactCollector::RecordSlot_ProtectedPointerSlot_0_Tagged_HeapObject(host, slot, value);
        }
    }

    #[inline]
    pub unsafe fn MarkValue(this: *mut Self, host: Tagged_HeapObject, value: Tagged_HeapObject) {
        if HeapLayout::InReadOnlySpace(value) {
            return;
        }
        // When shared heap isn't enabled all objects are local, we can just run the
        // local marking barrier. Also from the point-of-view of the shared space
        // isolate (= main isolate) also shared objects are considered local.
        if (*this).uses_shared_heap_ && !(*this).is_shared_space_isolate_ {
            let host_chunk = MemoryChunk::FromHeapObject_HeapObject(host);
            // Check whether incremental marking is enabled for that object's space.
            if !MemoryChunk::IsMarking(host_chunk) {
                return;
            }
            let value_chunk = MemoryChunk::FromHeapObject_HeapObject(value);
            if MemoryChunk::IsBlackAllocated(value_chunk) {
                return;
            }
            if MemoryChunk::InWritableSharedSpace(host_chunk) {
                // Invoking shared marking barrier when storing into shared objects.
                Self::MarkValueShared(this, value);
                return;
            } else if MemoryChunk::InWritableSharedSpace(value_chunk) {
                // No marking needed when storing shared objects in local objects.
                return;
            }
        }
        Self::MarkValueLocal(this, value);
    }

    #[inline]
    pub unsafe fn MarkValueShared(this: *mut Self, value: Tagged_HeapObject) {
        // Mark shared object and push it onto shared heap worklist.
        if MarkingStateBase_MarkingState_0::TryMark(&raw mut (*this).marking_state_.base, value) {
            MarkingWorklists_Local::Push(optional_Local::op_arrow(&raw mut (*this).shared_heap_worklists_), value);
        }
    }

    #[inline]
    pub unsafe fn MarkValueLocal(this: *mut Self, value: Tagged_HeapObject) {
        if Self::is_minor(this) {
            // We do not need to insert into RememberedSet<OLD_TO_NEW> here because the
            // C++ marking barrier already does this for us.
            // TODO(v8:13012): Consider updating C++ barriers to respect
            // POINTERS_TO_HERE_ARE_INTERESTING and POINTERS_FROM_HERE_ARE_INTERESTING
            // page flags and make the following branch a DCHECK.
            if HeapLayout::InYoungGeneration_Tagged_HeapObject(value) {
                MarkingHelper::TryMarkAndPush_MarkingState(
                    (*this).heap_,
                    (*this).current_worklists_.get(),
                    &raw mut (*this).marking_state_,
                    marking_helper_worklist_target::kRegular,
                    value,
                );
            }
        } else {
            // At this point `ShouldMarkObject()` should always succeed here because
            // value has gone through all the necessary filters. However, we do want to
            // push to the right target worklist immediately.
            let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, value);
            if !target_worklist.to_bool() {
                return;
            }
            MarkingHelper::TryMarkAndPush_MarkingState(
                (*this).heap_,
                (*this).current_worklists_.get(),
                &raw mut (*this).marking_state_,
                *optional_WorklistTarget::value(&raw const target_worklist),
                value,
            );
        }
    }

    #[inline]
    pub unsafe fn IsCompacting(this: *const Self, object: Tagged_HeapObject) -> bool {
        if (*this).is_compacting_ {
            return true;
        }
        __optional_storage_base_Local::has_value(&raw const (*this).shared_heap_worklists_.base.base.base.base.base)
            && HeapLayout::InWritableSharedSpace(object)
    }

    pub unsafe fn ctor(this: *mut Self, local_heap: *mut LocalHeap) {
        (*this).heap_ = LocalHeap::heap(local_heap);
        (*this).major_collector_ = Heap::mark_compact_collector((*this).heap_);
        (*this).minor_collector_ = Heap::minor_mark_sweep_collector((*this).heap_);
        (*this).incremental_marking_ = Heap::incremental_marking((*this).heap_);
        (*this).current_worklists_ = __Cr_unique_ptr_Local_3566e::new_default_delete_Local_0();
        optional_Local::ctor(&raw mut (*this).shared_heap_worklists_);
        (*this).marking_state_ = MarkingState::new(Self::isolate(this));
        (*this).typed_slots_map_ = unordered_map_MutablePage_ptr_d661::new();
        (*this).is_compacting_ = false;
        (*this).is_activated_ = false;
        (*this).is_main_thread_barrier_ = LocalHeap::is_main_thread(local_heap);
        (*this).uses_shared_heap_ = Isolate::has_shared_space(Self::isolate(this));
        (*this).is_shared_space_isolate_ = Isolate::is_shared_space_isolate(Self::isolate(this));
        (*this).marking_mode_ = marking_mode::kNoMarking;
    }

    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_MutablePage_ptr_d661::dtor(&raw mut (*this).typed_slots_map_);
        optional_Local::dtor(&raw mut (*this).shared_heap_worklists_);
        __Cr_unique_ptr_Local_3566e::dtor(&raw mut (*this).current_worklists_);
    }

    pub unsafe fn Write(this: *mut Self, host: Tagged_HeapObject, slot: TrustedPointerSlot) {
        // An indirect pointer slot can only contain a Smi if it is uninitialized (in
        // which case the vaue will be Smi::zero()). However, at this point the slot
        // must have been initialized because it was just written to.
        // During deserialization, the referenced object may not yet have been
        // published. We can still mark it here.
        let value = Cast_HeapObject_Object_Tagged(
            TrustedPointerSlot::Relaxed_Load_AllowUnpublished(
                &raw const slot,
                IsolateForSandbox::new_Isolate(Self::isolate(this)),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        if HeapLayout::InReadOnlySpace(value) {
            return;
        }
        if (*this).uses_shared_heap_ && !(*this).is_shared_space_isolate_ {
            if HeapLayout::InWritableSharedSpace(value) {
                rt::check!(
                    HeapLayout::InWritableSharedSpace(host),
                    V8_Fatal,
                    c"HeapLayout::InWritableSharedSpace(host)"
                );
                Self::MarkValueShared(this, value);
            } else {
                Self::MarkValueLocal(this, value);
            }
        } else {
            Self::MarkValueLocal(this, value);
        }
        // We don't need to record a slot here because the entries in the pointer
        // tables are not compacted and because the pointers stored in the table
        // entries are updated after compacting GC.
    }

    pub unsafe fn WriteWithoutHost(this: *mut Self, value: Tagged_HeapObject) {
        // Without a shared heap and on the shared space isolate (= main isolate) all
        // objects are considered local.
        if (*this).uses_shared_heap_ && !(*this).is_shared_space_isolate_ {
            // On client isolates (= worker isolates) shared values can be ignored.
            if HeapLayout::InWritableSharedSpace(value) {
                return;
            }
        }
        if HeapLayout::InReadOnlySpace(value) {
            return;
        }
        Self::MarkValueLocal(this, value);
    }

    pub unsafe fn Write_Tagged_InstructionStream(
        this: *mut Self,
        host: Tagged_InstructionStream,
        reloc_info: *mut RelocInfo,
        value: Tagged_HeapObject,
    ) {
        Self::MarkValue(this, host.base, value);
        if (*this).is_compacting_ {
            if (*this).is_main_thread_barrier_ {
                // An optimization to avoid allocating additional typed slots for the
                // main thread.
                MarkCompactCollector::RecordRelocSlot(host, reloc_info, value);
            } else {
                Self::RecordRelocSlot(this, host, reloc_info, value);
            }
        }
    }

    pub unsafe fn Write_Tagged_JSArrayBuffer(
        this: *mut Self,
        host: Tagged_JSArrayBuffer,
        extension: *mut ArrayBufferExtension,
    ) {
        if Self::is_minor(this) {
            if ArrayBufferExtension::age(extension) == array_buffer_extension_age::kYoung {
                ArrayBufferExtension::YoungMark(extension);
            }
        } else {
            ArrayBufferExtension::Mark(extension);
        }
    }

    pub unsafe fn RecordRelocSlot(
        this: *mut Self,
        host: Tagged_InstructionStream,
        rinfo: *mut RelocInfo,
        target: Tagged_HeapObject,
    ) {
        if !MarkCompactCollector::ShouldRecordRelocSlot(host, rinfo, target) {
            return;
        }
        let info = MarkCompactCollector::ProcessRelocInfo(host, rinfo, target);
        let typed_slots: *mut unique_ptr_TypedSlots = unordered_map_MutablePage_ptr_d661::op_index(
            &raw mut (*this).typed_slots_map_,
            &raw const info.page_metadata,
        );
        if !(*typed_slots).to_bool() {
            unique_ptr_TypedSlots::reset(
                typed_slots,
                rt::new_at(rt::operator_new(size_of::<TypedSlots>()) as *mut TypedSlots, TypedSlots::new()),
            );
        }
        TypedSlots::Insert((*typed_slots).op_arrow(), info.slot_type, info.offset);
    }
}

pub unsafe fn SetGenerationPageFlags_CodeLargeObjectSpace(space: *mut CodeLargeObjectSpace, marking_mode: MarkingMode) {
    let range_1: *mut CodeLargeObjectSpace = space;
    let mut begin_1 = LargeObjectSpace::begin(range_1 as *mut LargeObjectSpace);
    let end_1 = LargeObjectSpace::end(range_1 as *mut LargeObjectSpace);
    while begin_1.op_ne(end_1) {
        let p = LargePageIterator::op_deref(&raw mut begin_1);
        MutablePage::SetOldGenerationPageFlags(p as *mut MutablePage, marking_mode);
        LargePageIterator::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn SetGenerationPageFlags_CodeSpace(space: *mut CodeSpace, marking_mode: MarkingMode) {
    let range_1: *mut CodeSpace = space;
    let mut begin_1 = PagedSpaceBase::begin(range_1 as *mut PagedSpaceBase);
    let end_1 = PagedSpaceBase::end(range_1 as *mut PagedSpaceBase);
    while begin_1.op_ne(end_1) {
        let p = PageIterator::op_deref(&raw mut begin_1);
        MutablePage::SetOldGenerationPageFlags(p as *mut MutablePage, marking_mode);
        PageIterator::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn SetGenerationPageFlags_NewLargeObjectSpace(space: *mut NewLargeObjectSpace, marking_mode: MarkingMode) {
    let range_1: *mut NewLargeObjectSpace = space;
    let mut begin_1 = LargeObjectSpace::begin(range_1 as *mut LargeObjectSpace);
    let end_1 = LargeObjectSpace::end(range_1 as *mut LargeObjectSpace);
    while begin_1.op_ne(end_1) {
        let p = LargePageIterator::op_deref(&raw mut begin_1);
        MutablePage::SetYoungGenerationPageFlags(p as *mut MutablePage, marking_mode);
        LargePageIterator::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn SetGenerationPageFlags_NewSpace(space: *mut NewSpace, marking_mode: MarkingMode) {
    let range_1: *mut NewSpace = space;
    let mut begin_1: PageIterator = ((**(range_1 as *const *const NewSpace_vtable)).begin)(range_1);
    let end_1: PageIterator = ((**(range_1 as *const *const NewSpace_vtable)).end)(range_1);
    while begin_1.op_ne(end_1) {
        let p = PageIterator::op_deref(&raw mut begin_1);
        MutablePage::SetYoungGenerationPageFlags(p as *mut MutablePage, marking_mode);
        PageIterator::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn SetGenerationPageFlags_OldLargeObjectSpace(space: *mut OldLargeObjectSpace, marking_mode: MarkingMode) {
    let range_1: *mut OldLargeObjectSpace = space;
    let mut begin_1 = LargeObjectSpace::begin(range_1 as *mut LargeObjectSpace);
    let end_1 = LargeObjectSpace::end(range_1 as *mut LargeObjectSpace);
    while begin_1.op_ne(end_1) {
        let p = LargePageIterator::op_deref(&raw mut begin_1);
        MutablePage::SetOldGenerationPageFlags(p as *mut MutablePage, marking_mode);
        LargePageIterator::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn SetGenerationPageFlags_OldSpace(space: *mut OldSpace, marking_mode: MarkingMode) {
    let range_1: *mut OldSpace = space;
    let mut begin_1 = PagedSpaceBase::begin(range_1 as *mut PagedSpaceBase);
    let end_1 = PagedSpaceBase::end(range_1 as *mut PagedSpaceBase);
    while begin_1.op_ne(end_1) {
        let p = PageIterator::op_deref(&raw mut begin_1);
        MutablePage::SetOldGenerationPageFlags(p as *mut MutablePage, marking_mode);
        PageIterator::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn SetGenerationPageFlags_SharedLargeObjectSpace(
    space: *mut SharedLargeObjectSpace,
    marking_mode: MarkingMode,
) {
    let range_1: *mut SharedLargeObjectSpace = space;
    let mut begin_1 = LargeObjectSpace::begin(range_1 as *mut LargeObjectSpace);
    let end_1 = LargeObjectSpace::end(range_1 as *mut LargeObjectSpace);
    while begin_1.op_ne(end_1) {
        let p = LargePageIterator::op_deref(&raw mut begin_1);
        MutablePage::SetOldGenerationPageFlags(p as *mut MutablePage, marking_mode);
        LargePageIterator::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn SetGenerationPageFlags_SharedSpace(space: *mut SharedSpace, marking_mode: MarkingMode) {
    let range_1: *mut SharedSpace = space;
    let mut begin_1 = PagedSpaceBase::begin(range_1 as *mut PagedSpaceBase);
    let end_1 = PagedSpaceBase::end(range_1 as *mut PagedSpaceBase);
    while begin_1.op_ne(end_1) {
        let p = PageIterator::op_deref(&raw mut begin_1);
        MutablePage::SetOldGenerationPageFlags(p as *mut MutablePage, marking_mode);
        PageIterator::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn SetGenerationPageFlags_SharedTrustedLargeObjectSpace(
    space: *mut SharedTrustedLargeObjectSpace,
    marking_mode: MarkingMode,
) {
    let range_1: *mut SharedTrustedLargeObjectSpace = space;
    let mut begin_1 = LargeObjectSpace::begin(range_1 as *mut LargeObjectSpace);
    let end_1 = LargeObjectSpace::end(range_1 as *mut LargeObjectSpace);
    while begin_1.op_ne(end_1) {
        let p = LargePageIterator::op_deref(&raw mut begin_1);
        MutablePage::SetOldGenerationPageFlags(p as *mut MutablePage, marking_mode);
        LargePageIterator::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn SetGenerationPageFlags_SharedTrustedSpace(space: *mut SharedTrustedSpace, marking_mode: MarkingMode) {
    let range_1: *mut SharedTrustedSpace = space;
    let mut begin_1 = PagedSpaceBase::begin(range_1 as *mut PagedSpaceBase);
    let end_1 = PagedSpaceBase::end(range_1 as *mut PagedSpaceBase);
    while begin_1.op_ne(end_1) {
        let p = PageIterator::op_deref(&raw mut begin_1);
        MutablePage::SetOldGenerationPageFlags(p as *mut MutablePage, marking_mode);
        PageIterator::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn SetGenerationPageFlags_TrustedLargeObjectSpace(
    space: *mut TrustedLargeObjectSpace,
    marking_mode: MarkingMode,
) {
    let range_1: *mut TrustedLargeObjectSpace = space;
    let mut begin_1 = LargeObjectSpace::begin(range_1 as *mut LargeObjectSpace);
    let end_1 = LargeObjectSpace::end(range_1 as *mut LargeObjectSpace);
    while begin_1.op_ne(end_1) {
        let p = LargePageIterator::op_deref(&raw mut begin_1);
        MutablePage::SetOldGenerationPageFlags(p as *mut MutablePage, marking_mode);
        LargePageIterator::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn SetGenerationPageFlags_TrustedSpace(space: *mut TrustedSpace, marking_mode: MarkingMode) {
    let range_1: *mut TrustedSpace = space;
    let mut begin_1 = PagedSpaceBase::begin(range_1 as *mut PagedSpaceBase);
    let end_1 = PagedSpaceBase::end(range_1 as *mut PagedSpaceBase);
    while begin_1.op_ne(end_1) {
        let p = PageIterator::op_deref(&raw mut begin_1);
        MutablePage::SetOldGenerationPageFlags(p as *mut MutablePage, marking_mode);
        PageIterator::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn ActivateSpace_CodeLargeObjectSpace(space: *mut CodeLargeObjectSpace, marking_mode: MarkingMode) {
    SetGenerationPageFlags_CodeLargeObjectSpace(space, marking_mode);
}

pub unsafe fn ActivateSpace_CodeSpace(space: *mut CodeSpace, marking_mode: MarkingMode) {
    SetGenerationPageFlags_CodeSpace(space, marking_mode);
}

pub unsafe fn ActivateSpace_NewLargeObjectSpace(space: *mut NewLargeObjectSpace, marking_mode: MarkingMode) {
    SetGenerationPageFlags_NewLargeObjectSpace(space, marking_mode);
}

pub unsafe fn ActivateSpace_NewSpace(space: *mut NewSpace, marking_mode: MarkingMode) {
    SetGenerationPageFlags_NewSpace(space, marking_mode);
}

pub unsafe fn ActivateSpace_OldLargeObjectSpace(space: *mut OldLargeObjectSpace, marking_mode: MarkingMode) {
    SetGenerationPageFlags_OldLargeObjectSpace(space, marking_mode);
}

pub unsafe fn ActivateSpace_OldSpace(space: *mut OldSpace, marking_mode: MarkingMode) {
    SetGenerationPageFlags_OldSpace(space, marking_mode);
}

pub unsafe fn ActivateSpace_SharedLargeObjectSpace(space: *mut SharedLargeObjectSpace, marking_mode: MarkingMode) {
    SetGenerationPageFlags_SharedLargeObjectSpace(space, marking_mode);
}

pub unsafe fn ActivateSpace_SharedSpace(space: *mut SharedSpace, marking_mode: MarkingMode) {
    SetGenerationPageFlags_SharedSpace(space, marking_mode);
}

pub unsafe fn ActivateSpace_SharedTrustedLargeObjectSpace(
    space: *mut SharedTrustedLargeObjectSpace,
    marking_mode: MarkingMode,
) {
    SetGenerationPageFlags_SharedTrustedLargeObjectSpace(space, marking_mode);
}

pub unsafe fn ActivateSpace_SharedTrustedSpace(space: *mut SharedTrustedSpace, marking_mode: MarkingMode) {
    SetGenerationPageFlags_SharedTrustedSpace(space, marking_mode);
}

pub unsafe fn ActivateSpace_TrustedLargeObjectSpace(space: *mut TrustedLargeObjectSpace, marking_mode: MarkingMode) {
    SetGenerationPageFlags_TrustedLargeObjectSpace(space, marking_mode);
}

pub unsafe fn ActivateSpace_TrustedSpace(space: *mut TrustedSpace, marking_mode: MarkingMode) {
    SetGenerationPageFlags_TrustedSpace(space, marking_mode);
}

pub unsafe fn DeactivateSpace_CodeLargeObjectSpace(space: *mut CodeLargeObjectSpace) {
    SetGenerationPageFlags_CodeLargeObjectSpace(space, marking_mode::kNoMarking);
}

pub unsafe fn DeactivateSpace_CodeSpace(space: *mut CodeSpace) {
    SetGenerationPageFlags_CodeSpace(space, marking_mode::kNoMarking);
}

pub unsafe fn DeactivateSpace_NewLargeObjectSpace(space: *mut NewLargeObjectSpace) {
    SetGenerationPageFlags_NewLargeObjectSpace(space, marking_mode::kNoMarking);
}

pub unsafe fn DeactivateSpace_NewSpace(space: *mut NewSpace) {
    SetGenerationPageFlags_NewSpace(space, marking_mode::kNoMarking);
}

pub unsafe fn DeactivateSpace_OldLargeObjectSpace(space: *mut OldLargeObjectSpace) {
    SetGenerationPageFlags_OldLargeObjectSpace(space, marking_mode::kNoMarking);
}

pub unsafe fn DeactivateSpace_OldSpace(space: *mut OldSpace) {
    SetGenerationPageFlags_OldSpace(space, marking_mode::kNoMarking);
}

pub unsafe fn DeactivateSpace_SharedLargeObjectSpace(space: *mut SharedLargeObjectSpace) {
    SetGenerationPageFlags_SharedLargeObjectSpace(space, marking_mode::kNoMarking);
}

pub unsafe fn DeactivateSpace_SharedSpace(space: *mut SharedSpace) {
    SetGenerationPageFlags_SharedSpace(space, marking_mode::kNoMarking);
}

pub unsafe fn DeactivateSpace_SharedTrustedLargeObjectSpace(space: *mut SharedTrustedLargeObjectSpace) {
    SetGenerationPageFlags_SharedTrustedLargeObjectSpace(space, marking_mode::kNoMarking);
}

pub unsafe fn DeactivateSpace_SharedTrustedSpace(space: *mut SharedTrustedSpace) {
    SetGenerationPageFlags_SharedTrustedSpace(space, marking_mode::kNoMarking);
}

pub unsafe fn DeactivateSpace_TrustedLargeObjectSpace(space: *mut TrustedLargeObjectSpace) {
    SetGenerationPageFlags_TrustedLargeObjectSpace(space, marking_mode::kNoMarking);
}

pub unsafe fn DeactivateSpace_TrustedSpace(space: *mut TrustedSpace) {
    SetGenerationPageFlags_TrustedSpace(space, marking_mode::kNoMarking);
}

pub unsafe fn ActivateSpaces(heap: *mut Heap, marking_mode: MarkingMode) {
    ActivateSpace_OldSpace(Heap::old_space(heap), marking_mode);
    ActivateSpace_OldLargeObjectSpace(Heap::lo_space(heap), marking_mode);
    if !Heap::new_space(heap).is_null() {
        ActivateSpace_NewSpace(Heap::new_space(heap), marking_mode);
    }
    ActivateSpace_NewLargeObjectSpace(Heap::new_lo_space(heap), marking_mode);
    {
        let _scope = rt::scoped(RwxMemoryWriteScope::new(c"For writing flags.".as_ptr()));
        ActivateSpace_CodeSpace(Heap::code_space(heap), marking_mode);
        ActivateSpace_CodeLargeObjectSpace(Heap::code_lo_space(heap), marking_mode);
    }
    if marking_mode == marking_mode::kMajorMarking {
        if !Heap::shared_space(heap).is_null() {
            ActivateSpace_SharedSpace(Heap::shared_space(heap), marking_mode);
        }
        if !Heap::shared_lo_space(heap).is_null() {
            ActivateSpace_SharedLargeObjectSpace(Heap::shared_lo_space(heap), marking_mode);
        }
        if !Heap::shared_trusted_space(heap).is_null() {
            ActivateSpace_SharedTrustedSpace(Heap::shared_trusted_space(heap), marking_mode);
        }
        if !Heap::shared_trusted_lo_space(heap).is_null() {
            ActivateSpace_SharedTrustedLargeObjectSpace(Heap::shared_trusted_lo_space(heap), marking_mode);
        }
    }
    ActivateSpace_TrustedSpace(Heap::trusted_space(heap), marking_mode);
    ActivateSpace_TrustedLargeObjectSpace(Heap::trusted_lo_space(heap), marking_mode);
}

pub unsafe fn DeactivateSpaces(heap: *mut Heap, marking_mode: MarkingMode) {
    DeactivateSpace_OldSpace(Heap::old_space(heap));
    DeactivateSpace_OldLargeObjectSpace(Heap::lo_space(heap));
    if !Heap::new_space(heap).is_null() {
        DeactivateSpace_NewSpace(Heap::new_space(heap));
    }
    DeactivateSpace_NewLargeObjectSpace(Heap::new_lo_space(heap));
    {
        let _scope = rt::scoped(RwxMemoryWriteScope::new(c"For writing flags.".as_ptr()));
        DeactivateSpace_CodeSpace(Heap::code_space(heap));
        DeactivateSpace_CodeLargeObjectSpace(Heap::code_lo_space(heap));
    }
    if marking_mode == marking_mode::kMajorMarking {
        if !Heap::shared_space(heap).is_null() {
            DeactivateSpace_SharedSpace(Heap::shared_space(heap));
        }
        if !Heap::shared_lo_space(heap).is_null() {
            DeactivateSpace_SharedLargeObjectSpace(Heap::shared_lo_space(heap));
        }
        if !Heap::shared_trusted_space(heap).is_null() {
            DeactivateSpace_SharedTrustedSpace(Heap::shared_trusted_space(heap));
        }
        if !Heap::shared_trusted_lo_space(heap).is_null() {
            DeactivateSpace_SharedTrustedLargeObjectSpace(Heap::shared_trusted_lo_space(heap));
        }
    }
    DeactivateSpace_TrustedSpace(Heap::trusted_space(heap));
    DeactivateSpace_TrustedLargeObjectSpace(Heap::trusted_lo_space(heap));
}

impl MarkingBarrier {
    // static
    pub unsafe fn ActivateAll(heap: *mut Heap, is_compacting: bool) {
        ActivateSpaces(heap, marking_mode::kMajorMarking);
        IsolateSafepoint::internal_IterateLocalHeaps_Lambda_Lambda_40_97492(
            Heap::safepoint(heap),
            MarkingBarrier_ActivateAll_Lambda_276 { is_compacting },
        );
        if Isolate::is_shared_space_isolate(Heap::isolate(heap)) {
            GlobalSafepoint::internal_IterateClientIsolates_Lambda_Lambda_195_aa6f4(
                Isolate::global_safepoint(Heap::isolate(heap)),
                MarkingBarrier_ActivateAll_Lambda_283 { _empty: 0 },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrier_ActivateAll_Lambda_276 {
    pub is_compacting: bool,
}

impl MarkingBarrier_ActivateAll_Lambda_276 {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkingBarrier::Activate(
            LocalHeap::marking_barrier(local_heap),
            (*this).is_compacting,
            marking_mode::kMajorMarking,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrier_ActivateAll_Lambda_283 {
    pub _empty: u8,
}

impl MarkingBarrier_ActivateAll_Lambda_283 {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        // Force the RecordWrite builtin into the incremental marking code
        // path.
        Heap::SetIsSharedMarkingFlag(Isolate::heap(client), true);
        IsolateSafepoint::internal_IterateLocalHeaps_Lambda_Lambda_40_1bbec(
            Heap::safepoint(Isolate::heap(client)),
            MarkingBarrier_ActivateAll_Lambda_call_Lambda { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrier_ActivateAll_Lambda_call_Lambda {
    pub _empty: u8,
}

impl MarkingBarrier_ActivateAll_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkingBarrier::ActivateShared(LocalHeap::marking_barrier(local_heap));
    }
}

impl MarkingBarrier {
    // static
    pub unsafe fn ActivateYoung(heap: *mut Heap) {
        ActivateSpaces(heap, marking_mode::kMinorMarking);
        IsolateSafepoint::internal_IterateLocalHeaps_Lambda_Lambda_40_35149(
            Heap::safepoint(heap),
            MarkingBarrier_ActivateYoung_Lambda { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrier_ActivateYoung_Lambda {
    pub _empty: u8,
}

impl MarkingBarrier_ActivateYoung_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkingBarrier::Activate(LocalHeap::marking_barrier(local_heap), false, marking_mode::kMinorMarking);
    }
}

impl MarkingBarrier {
    pub unsafe fn Activate(this: *mut Self, is_compacting: bool, marking_mode: MarkingMode) {
        (*this).is_compacting_ = is_compacting;
        (*this).marking_mode_ = marking_mode;
        __Cr_unique_ptr_Local_3566e::op_assign(
            &raw mut (*this).current_worklists_,
            &mut rt::scoped(make_unique_Local_MarkingWorklists_ptr_0(if Self::is_minor(this) {
                MinorMarkSweepCollector::marking_worklists((*this).minor_collector_)
            } else {
                MarkCompactCollector::marking_worklists((*this).major_collector_)
            }))
            .0,
        );
        (*this).is_activated_ = true;
    }

    pub unsafe fn ActivateShared(this: *mut Self) {
        let shared_isolate = Isolate::shared_space_isolate(Self::isolate(this));
        optional_Local::emplace_MarkingWorklists_ptr_0(
            &raw mut (*this).shared_heap_worklists_,
            &mut MarkCompactCollector::marking_worklists(Heap::mark_compact_collector(Isolate::heap(shared_isolate))),
        );
    }

    // static
    pub unsafe fn DeactivateAll(heap: *mut Heap) {
        DeactivateSpaces(heap, marking_mode::kMajorMarking);
        IsolateSafepoint::internal_IterateLocalHeaps_Lambda_Lambda_40_1803a(
            Heap::safepoint(heap),
            MarkingBarrier_DeactivateAll_Lambda_325 { _empty: 0 },
        );
        if Isolate::is_shared_space_isolate(Heap::isolate(heap)) {
            GlobalSafepoint::internal_IterateClientIsolates_Lambda_Lambda_195_56935(
                Isolate::global_safepoint(Heap::isolate(heap)),
                MarkingBarrier_DeactivateAll_Lambda_331 { _empty: 0 },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrier_DeactivateAll_Lambda_325 {
    pub _empty: u8,
}

impl MarkingBarrier_DeactivateAll_Lambda_325 {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkingBarrier::Deactivate(LocalHeap::marking_barrier(local_heap));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrier_DeactivateAll_Lambda_331 {
    pub _empty: u8,
}

impl MarkingBarrier_DeactivateAll_Lambda_331 {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        Heap::SetIsSharedMarkingFlag(Isolate::heap(client), false);
        IsolateSafepoint::internal_IterateLocalHeaps_Lambda_Lambda_40_f7cf8(
            Heap::safepoint(Isolate::heap(client)),
            MarkingBarrier_DeactivateAll_Lambda_call_Lambda { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrier_DeactivateAll_Lambda_call_Lambda {
    pub _empty: u8,
}

impl MarkingBarrier_DeactivateAll_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkingBarrier::DeactivateShared(LocalHeap::marking_barrier(local_heap));
    }
}

impl MarkingBarrier {
    // static
    pub unsafe fn DeactivateYoung(heap: *mut Heap) {
        DeactivateSpaces(heap, marking_mode::kMinorMarking);
        IsolateSafepoint::internal_IterateLocalHeaps_Lambda_Lambda_40_e0301(
            Heap::safepoint(heap),
            MarkingBarrier_DeactivateYoung_Lambda { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrier_DeactivateYoung_Lambda {
    pub _empty: u8,
}

impl MarkingBarrier_DeactivateYoung_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkingBarrier::Deactivate(LocalHeap::marking_barrier(local_heap));
    }
}

impl MarkingBarrier {
    pub unsafe fn Deactivate(this: *mut Self) {
        (*this).is_activated_ = false;
        (*this).is_compacting_ = false;
        (*this).marking_mode_ = marking_mode::kNoMarking;
        __Cr_unique_ptr_Local_3566e::reset(
            &raw mut (*this).current_worklists_,
            std::ptr::null_mut::<MarkingWorklists_Local>(),
        );
    }

    pub unsafe fn DeactivateShared(this: *mut Self) {
        __optional_destruct_base_Local_0::reset(&raw mut (*this).shared_heap_worklists_.base.base.base.base.base.base);
    }

    // static
    pub unsafe fn PublishAll(heap: *mut Heap) {
        IsolateSafepoint::internal_IterateLocalHeaps_Lambda_Lambda_40_47643(
            Heap::safepoint(heap),
            MarkingBarrier_PublishAll_Lambda_367 { _empty: 0 },
        );
        if Isolate::is_shared_space_isolate(Heap::isolate(heap)) {
            GlobalSafepoint::internal_IterateClientIsolates_Lambda_Lambda_195_2d9ef(
                Isolate::global_safepoint(Heap::isolate(heap)),
                MarkingBarrier_PublishAll_Lambda_373 { _empty: 0 },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrier_PublishAll_Lambda_367 {
    pub _empty: u8,
}

impl MarkingBarrier_PublishAll_Lambda_367 {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkingBarrier::PublishIfNeeded(LocalHeap::marking_barrier(local_heap));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrier_PublishAll_Lambda_373 {
    pub _empty: u8,
}

impl MarkingBarrier_PublishAll_Lambda_373 {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        IsolateSafepoint::internal_IterateLocalHeaps_Lambda_Lambda_40_d15b1(
            Heap::safepoint(Isolate::heap(client)),
            MarkingBarrier_PublishAll_Lambda_call_Lambda { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrier_PublishAll_Lambda_call_Lambda {
    pub _empty: u8,
}

impl MarkingBarrier_PublishAll_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkingBarrier::PublishSharedIfNeeded(LocalHeap::marking_barrier(local_heap));
    }
}

impl MarkingBarrier {
    // static
    pub unsafe fn PublishYoung(heap: *mut Heap) {
        IsolateSafepoint::internal_IterateLocalHeaps_Lambda_Lambda_40_b9fd5(
            Heap::safepoint(heap),
            MarkingBarrier_PublishYoung_Lambda { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrier_PublishYoung_Lambda {
    pub _empty: u8,
}

impl MarkingBarrier_PublishYoung_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkingBarrier::PublishIfNeeded(LocalHeap::marking_barrier(local_heap));
    }
}

impl MarkingBarrier {
    pub unsafe fn PublishIfNeeded(this: *mut Self) {
        if (*this).is_activated_ {
            MarkingWorklists_Local::Publish((*this).current_worklists_.op_arrow());
            let mut begin_1 = unordered_map_MutablePage_ptr_d661::begin(&raw mut (*this).typed_slots_map_);
            let end_1 = unordered_map_MutablePage_ptr_d661::end(&raw mut (*this).typed_slots_map_);
            while !op_eq___hash_map_iterator_59c7_ref(begin_1, end_1) {
                {
                    let it: *mut pair_71a7 = begin_1.op_deref();
                    let memory_chunk = (*it).first;
                    // Access to TypeSlots need to be protected, since LocalHeaps might
                    // publish code in the background thread.
                    let _guard = rt::scoped(MutexGuard::new_Mutex_ref(MutablePage::mutex(memory_chunk)));
                    let typed_slots: *mut unique_ptr_TypedSlots = &raw mut (*it).second;
                    RememberedSet_2::MergeTyped(memory_chunk, unique_ptr_TypedSlots::new(typed_slots));
                }
                __hash_map_iterator_59c7::op_inc(&raw mut begin_1);
            }
            unordered_map_MutablePage_ptr_d661::clear(&raw mut (*this).typed_slots_map_);
        }
    }

    pub unsafe fn PublishSharedIfNeeded(this: *mut Self) {
        if optional_Local::to_bool(&raw const (*this).shared_heap_worklists_) {
            MarkingWorklists_Local::Publish(optional_Local::op_arrow(&raw mut (*this).shared_heap_worklists_));
        }
    }

    pub unsafe fn IsCurrentMarkingBarrier(this: *mut Self, verification_candidate: Tagged_HeapObject) -> bool {
        WriteBarrier::CurrentMarkingBarrier(verification_candidate) == this
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { Heap::isolate((*this).heap_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrier {
    pub heap_: *mut Heap,
    pub major_collector_: *mut MarkCompactCollector,
    pub minor_collector_: *mut MinorMarkSweepCollector,
    pub incremental_marking_: *mut IncrementalMarking,
    pub current_worklists_: __Cr_unique_ptr_Local_3566e,
    pub shared_heap_worklists_: optional_Local,
    pub marking_state_: MarkingState,
    pub typed_slots_map_: unordered_map_MutablePage_ptr_d661,
    pub is_compacting_: bool,
    pub is_activated_: bool,
    pub is_main_thread_barrier_: bool,
    pub uses_shared_heap_: bool,
    pub is_shared_space_isolate_: bool,
    pub marking_mode_: MarkingMode,
}

impl MarkingBarrier {
    #[inline]
    pub unsafe fn is_activated(this: *const Self) -> bool { (*this).is_activated_ }

    #[inline]
    pub unsafe fn is_minor(this: *const Self) -> bool { (*this).marking_mode_ == marking_mode::kMinorMarking }

    #[inline]
    pub unsafe fn is_not_major(this: *const Self) -> bool {
        match (*this).marking_mode_ {
            marking_mode::kMajorMarking => return false,
            marking_mode::kNoMarking | marking_mode::kMinorMarking => return true,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap { (*this).heap_ }
}
