// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/marking-barrier-inl.h, src/heap/marking-barrier.cc, src/heap/marking-barrier.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__hash_table::{__hash_iterator, __hash_node_6e32};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Local_3566e, make_unique_MarkingWorklists_ptr_ref, unique_ptr_TypedSlots,
};
use crate::lib::__optional::optional::{
    __Cr___optional_destruct_base_85709, __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_Local_0,
    __optional_storage_base_Local,
};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, __hash_map_iterator, unordered_map_MutablePage_ptr_d661};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::code_memory_access::RwxMemoryWriteScope;
use crate::src::common::ptr_compr::{TrustedCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::large_spaces::{
    CodeLargeObjectSpace, LargeObjectSpace, NewLargeObjectSpace, OldLargeObjectSpace, SharedLargeObjectSpace,
    SharedTrustedLargeObjectSpace, TrustedLargeObjectSpace,
};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::mark_compact::MarkCompactCollector;
use crate::src::heap::marking::{MarkingHelper, marking_helper_worklist_target};
use crate::src::heap::marking_state::{MarkingState, MarkingStateBase};
use crate::src::heap::marking_worklist::MarkingWorklists_Local;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::minor_mark_sweep::MinorMarkSweepCollector;
use crate::src::heap::mutable_page::{MarkingMode, MutablePage, marking_mode};
use crate::src::heap::new_spaces::{NewSpace, NewSpace_vtable};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{CodeSpace, OldSpace, PagedSpaceBase, SharedSpace, SharedTrustedSpace, TrustedSpace};
use crate::src::heap::remembered_set::RememberedSet;
use crate::src::heap::safepoint::{GlobalSafepoint, IsolateSafepoint};
use crate::src::heap::slot_set::TypedSlots;
use crate::src::heap::spaces::PageIteratorImpl;
use crate::src::objects::casting::Cast_HeapObject_Object_Tagged;
use crate::src::objects::compressed_slots::{CompressedHeapObjectSlot, OffHeapCompressedObjectSlot};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array_buffer::{ArrayBufferExtension, JSArrayBuffer, array_buffer_extension_age};
use crate::src::objects::slots::TrustedPointerSlot;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::sandbox::isolate::IsolateForSandbox;

impl MarkingBarrier {
    // Include the non-inl header before the rest of the headers.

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
        slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
        value: Tagged_HeapObject,
    ) {
        Self::MarkValue(this, host, value);
        // When recording slots to young pointers, we need to call RecordSlot even if
        // IsCompacting() returns true. This is because IsCompacting() simply returns
        // false when there are no evacuation candidates. New space pages are not
        // considered evacuation candidates and may still be relocated.
        if slot.base.base.address() != 0 && Self::IsCompacting(this, host) {
            MarkCompactCollector::RecordSlot_Tagged_HeapObject::<V8HeapCompressionSchemeImpl<TrustedCage>>(
                host, slot, value,
            );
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
        // Value is either in read-only space or shared heap.
        // We should only reach this on client isolates (= worker isolates).
        // Mark shared object and push it onto shared heap worklist.
        if MarkingStateBase::<MarkingState, 0>::TryMark(&raw mut (*this).marking_state_.base, value) {
            MarkingWorklists_Local::Push(
                __Cr_optional_695cf::<MarkingWorklists_Local, __optional_move_base_Local_0>::__Cr_op_arrow_f3827(
                    &raw mut (*this).shared_heap_worklists_,
                ),
                value,
            );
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
            if !target_worklist.__Cr_to_bool_const_b2e93() {
                return;
            }
            MarkingHelper::TryMarkAndPush_MarkingState(
                (*this).heap_,
                (*this).current_worklists_.get(),
                &raw mut (*this).marking_state_,
                *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const target_worklist),
                value,
            );
        }
    }

    #[inline]
    pub unsafe fn IsCompacting(this: *const Self, object: Tagged_HeapObject) -> bool {
        if (*this).is_compacting_ {
            return true;
        }
        __optional_storage_base_Local::__Cr_has_value_const_c7ad7(
            &raw const (*this).shared_heap_worklists_.base.base.base.base.base,
        ) && HeapLayout::InWritableSharedSpace(object)
    }

    pub unsafe fn ctor(this: *mut Self, local_heap: *mut LocalHeap) {
        (*this).heap_ = LocalHeap::heap(local_heap);
        (*this).major_collector_ = Heap::mark_compact_collector((*this).heap_);
        (*this).minor_collector_ = Heap::minor_mark_sweep_collector((*this).heap_);
        (*this).incremental_marking_ = Heap::incremental_marking((*this).heap_);
        (*this).current_worklists_ = __Cr_unique_ptr_Local_3566e::new_157();
        __Cr_optional_695cf::<MarkingWorklists_Local, __optional_move_base_Local_0>::ctor(
            &raw mut (*this).shared_heap_worklists_,
        );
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
        unordered_map_MutablePage_ptr_d661::__Cr_dtor_8190d(&raw mut (*this).typed_slots_map_);
        __Cr_optional_695cf::<MarkingWorklists_Local, __optional_move_base_Local_0>::__Cr_dtor_e2621(
            &raw mut (*this).shared_heap_worklists_,
        );
        __Cr_unique_ptr_Local_3566e::__Cr_dtor_12a3c(&raw mut (*this).current_worklists_);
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
        // If the host is in shared space, the target must be in the shared trusted
        // space. No other edges indirect pointers are currently possible in shared
        // space.
        if HeapLayout::InReadOnlySpace(value) {
            return;
        }
        if (*this).uses_shared_heap_ && !(*this).is_shared_space_isolate_ {
            if HeapLayout::InWritableSharedSpace(value) {
                // References to the shared trusted space may only originate from the
                // shared space.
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

    /// Only usable when there's no valid JS host object for this write, e.g., when
    /// value is held alive from a global handle.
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
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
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
        host: internal_Tagged_c3d49<JSArrayBuffer, Tagged_HeapObject>,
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
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
        target: Tagged_HeapObject,
    ) {
        if !MarkCompactCollector::ShouldRecordRelocSlot(host, rinfo, target) {
            return;
        }
        let info = MarkCompactCollector::ProcessRelocInfo(host, rinfo, target);
        let typed_slots = unordered_map_MutablePage_ptr_d661::__Cr_op_index_MutablePage_ptr_ref_0279c(
            &raw mut (*this).typed_slots_map_,
            &raw const info.page_metadata,
        );
        if !(*typed_slots).to_bool() {
            unique_ptr_TypedSlots::reset_TypedSlots_ptr(
                typed_slots,
                rt::new_at(rt::operator_new(size_of::<TypedSlots>()) as *mut TypedSlots, TypedSlots::new()),
            );
        }
        TypedSlots::Insert((*typed_slots).op_arrow(), info.slot_type, info.offset);
    }
}

pub unsafe fn local_SetGenerationPageFlags_T_MarkingMode_164_c3f3f<Space: Copy>(
    space: *mut Space,
    marking_mode: MarkingMode,
) {
    let mut begin_1 = LargeObjectSpace::begin(space as *mut LargeObjectSpace);
    let end_1 = LargeObjectSpace::end(space as *mut LargeObjectSpace);
    while begin_1.internal_op_ne_T_const_55b61(end_1) {
        let p = PageIteratorImpl::<LargePage, *mut LargePage>::op_deref(&raw mut begin_1);
        MutablePage::SetOldGenerationPageFlags(p as *mut MutablePage, marking_mode);
        PageIteratorImpl::<LargePage, *mut LargePage>::internal_op_inc_79d15(&raw mut begin_1);
    }
}

pub unsafe fn local_SetGenerationPageFlags_T_MarkingMode_164_f4b21<Space: Copy>(
    space: *mut Space,
    marking_mode: MarkingMode,
) {
    let mut begin_1 = PagedSpaceBase::begin(space as *mut PagedSpaceBase);
    let end_1 = PagedSpaceBase::end(space as *mut PagedSpaceBase);
    while begin_1.internal_op_ne_T_const_55b61(end_1) {
        let p = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_1);
        MutablePage::SetOldGenerationPageFlags(p as *mut MutablePage, marking_mode);
        PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_1);
    }
}

pub unsafe fn SetGenerationPageFlags_NewLargeObjectSpace(space: *mut NewLargeObjectSpace, marking_mode: MarkingMode) {
    let mut begin_1 = LargeObjectSpace::begin(space as *mut LargeObjectSpace);
    let end_1 = LargeObjectSpace::end(space as *mut LargeObjectSpace);
    while begin_1.internal_op_ne_T_const_55b61(end_1) {
        let p = PageIteratorImpl::<LargePage, *mut LargePage>::op_deref(&raw mut begin_1);
        MutablePage::SetYoungGenerationPageFlags(p as *mut MutablePage, marking_mode);
        PageIteratorImpl::<LargePage, *mut LargePage>::internal_op_inc_79d15(&raw mut begin_1);
    }
}

pub unsafe fn SetGenerationPageFlags_NewSpace(space: *mut NewSpace, marking_mode: MarkingMode) {
    let mut begin_1: PageIteratorImpl<NormalPage, *mut NormalPage> =
        ((**(space as *const *const NewSpace_vtable)).begin)(space);
    let end_1: PageIteratorImpl<NormalPage, *mut NormalPage> =
        ((**(space as *const *const NewSpace_vtable)).end)(space);
    while begin_1.internal_op_ne_T_const_55b61(end_1) {
        let p = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_1);
        MutablePage::SetYoungGenerationPageFlags(p as *mut MutablePage, marking_mode);
        PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_1);
    }
}

pub unsafe fn local_ActivateSpace_T_MarkingMode_196_45ee1<Space: Copy>(space: *mut Space, marking_mode: MarkingMode) {
    local_SetGenerationPageFlags_T_MarkingMode_164_c3f3f::<Space>(space, marking_mode);
}

pub unsafe fn local_ActivateSpace_T_MarkingMode_196_525b1<Space: Copy>(space: *mut Space, marking_mode: MarkingMode) {
    local_SetGenerationPageFlags_T_MarkingMode_164_f4b21::<Space>(space, marking_mode);
}

pub unsafe fn ActivateSpace_NewLargeObjectSpace(space: *mut NewLargeObjectSpace, marking_mode: MarkingMode) {
    SetGenerationPageFlags_NewLargeObjectSpace(space, marking_mode);
}

pub unsafe fn ActivateSpace_NewSpace(space: *mut NewSpace, marking_mode: MarkingMode) {
    SetGenerationPageFlags_NewSpace(space, marking_mode);
}

pub unsafe fn local_DeactivateSpace_T_201_ad4eb<Space: Copy>(space: *mut Space) {
    local_SetGenerationPageFlags_T_MarkingMode_164_c3f3f::<Space>(space, marking_mode::kNoMarking);
}

pub unsafe fn local_DeactivateSpace_T_201_3a1d5<Space: Copy>(space: *mut Space) {
    local_SetGenerationPageFlags_T_MarkingMode_164_f4b21::<Space>(space, marking_mode::kNoMarking);
}

pub unsafe fn DeactivateSpace_NewLargeObjectSpace(space: *mut NewLargeObjectSpace) {
    SetGenerationPageFlags_NewLargeObjectSpace(space, marking_mode::kNoMarking);
}

pub unsafe fn DeactivateSpace_NewSpace(space: *mut NewSpace) {
    SetGenerationPageFlags_NewSpace(space, marking_mode::kNoMarking);
}

pub unsafe fn ActivateSpaces(heap: *mut Heap, marking_mode: MarkingMode) {
    local_ActivateSpace_T_MarkingMode_196_525b1::<OldSpace>(Heap::old_space(heap), marking_mode);
    local_ActivateSpace_T_MarkingMode_196_45ee1::<OldLargeObjectSpace>(Heap::lo_space(heap), marking_mode);
    if !Heap::new_space(heap).is_null() {
        ActivateSpace_NewSpace(Heap::new_space(heap), marking_mode);
    }
    ActivateSpace_NewLargeObjectSpace(Heap::new_lo_space(heap), marking_mode);
    {
        let _scope = rt::scoped(RwxMemoryWriteScope::new(c"For writing flags.".as_ptr()));
        local_ActivateSpace_T_MarkingMode_196_525b1::<CodeSpace>(Heap::code_space(heap), marking_mode);
        local_ActivateSpace_T_MarkingMode_196_45ee1::<CodeLargeObjectSpace>(Heap::code_lo_space(heap), marking_mode);
    }
    if marking_mode == marking_mode::kMajorMarking {
        if !Heap::shared_space(heap).is_null() {
            local_ActivateSpace_T_MarkingMode_196_525b1::<SharedSpace>(Heap::shared_space(heap), marking_mode);
        }
        if !Heap::shared_lo_space(heap).is_null() {
            local_ActivateSpace_T_MarkingMode_196_45ee1::<SharedLargeObjectSpace>(
                Heap::shared_lo_space(heap),
                marking_mode,
            );
        }
        if !Heap::shared_trusted_space(heap).is_null() {
            local_ActivateSpace_T_MarkingMode_196_525b1::<SharedTrustedSpace>(
                Heap::shared_trusted_space(heap),
                marking_mode,
            );
        }
        if !Heap::shared_trusted_lo_space(heap).is_null() {
            local_ActivateSpace_T_MarkingMode_196_45ee1::<SharedTrustedLargeObjectSpace>(
                Heap::shared_trusted_lo_space(heap),
                marking_mode,
            );
        }
    }
    local_ActivateSpace_T_MarkingMode_196_525b1::<TrustedSpace>(Heap::trusted_space(heap), marking_mode);
    local_ActivateSpace_T_MarkingMode_196_45ee1::<TrustedLargeObjectSpace>(Heap::trusted_lo_space(heap), marking_mode);
}

pub unsafe fn DeactivateSpaces(heap: *mut Heap, marking_mode: MarkingMode) {
    local_DeactivateSpace_T_201_3a1d5::<OldSpace>(Heap::old_space(heap));
    local_DeactivateSpace_T_201_ad4eb::<OldLargeObjectSpace>(Heap::lo_space(heap));
    if !Heap::new_space(heap).is_null() {
        DeactivateSpace_NewSpace(Heap::new_space(heap));
    }
    DeactivateSpace_NewLargeObjectSpace(Heap::new_lo_space(heap));
    {
        let _scope = rt::scoped(RwxMemoryWriteScope::new(c"For writing flags.".as_ptr()));
        local_DeactivateSpace_T_201_3a1d5::<CodeSpace>(Heap::code_space(heap));
        local_DeactivateSpace_T_201_ad4eb::<CodeLargeObjectSpace>(Heap::code_lo_space(heap));
    }
    if marking_mode == marking_mode::kMajorMarking {
        if !Heap::shared_space(heap).is_null() {
            local_DeactivateSpace_T_201_3a1d5::<SharedSpace>(Heap::shared_space(heap));
        }
        if !Heap::shared_lo_space(heap).is_null() {
            local_DeactivateSpace_T_201_ad4eb::<SharedLargeObjectSpace>(Heap::shared_lo_space(heap));
        }
        if !Heap::shared_trusted_space(heap).is_null() {
            local_DeactivateSpace_T_201_3a1d5::<SharedTrustedSpace>(Heap::shared_trusted_space(heap));
        }
        if !Heap::shared_trusted_lo_space(heap).is_null() {
            local_DeactivateSpace_T_201_ad4eb::<SharedTrustedLargeObjectSpace>(Heap::shared_trusted_lo_space(heap));
        }
    }
    local_DeactivateSpace_T_201_3a1d5::<TrustedSpace>(Heap::trusted_space(heap));
    local_DeactivateSpace_T_201_ad4eb::<TrustedLargeObjectSpace>(Heap::trusted_lo_space(heap));
}

impl MarkingBarrier {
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
        __Cr_unique_ptr_Local_3566e::__Cr_op_assign_unique_ptr_Local_ref_b63d2(
            &raw mut (*this).current_worklists_,
            &mut rt::scoped(make_unique_MarkingWorklists_ptr_ref(if Self::is_minor(this) {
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
        __Cr_optional_695cf::<MarkingWorklists_Local, __optional_move_base_Local_0>::emplace_MarkingWorklists_ptr_0(
            &raw mut (*this).shared_heap_worklists_,
            &mut MarkCompactCollector::marking_worklists(Heap::mark_compact_collector(Isolate::heap(shared_isolate))),
        );
    }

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
        __Cr_unique_ptr_Local_3566e::__Cr_reset_Local_ptr_9d447(
            &raw mut (*this).current_worklists_,
            std::ptr::null_mut::<MarkingWorklists_Local>(),
        );
    }

    pub unsafe fn DeactivateShared(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<MarkingWorklists_Local>::__Cr_reset_0878b(
            &raw mut (*this).shared_heap_worklists_.base.base.base.base.base.base,
        );
    }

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
            while !__Cr_op_eq_T_T_95895::<*mut MutablePage, unique_ptr_TypedSlots>(begin_1, end_1) {
                {
                    let it = begin_1.op_deref();
                    let memory_chunk = (*it).first;
                    // Access to TypeSlots need to be protected, since LocalHeaps might
                    // publish code in the background thread.
                    let _guard = rt::scoped(LockGuard::<Mutex>::new_Mutex_ref(MutablePage::mutex(memory_chunk)));
                    let typed_slots = &raw mut (*it).second;
                    RememberedSet::<2>::MergeTyped(memory_chunk, unique_ptr_TypedSlots::new(typed_slots));
                }
                __hash_map_iterator::<__hash_iterator<*mut __hash_node_6e32>>::op_inc(&raw mut begin_1);
            }
            unordered_map_MutablePage_ptr_d661::__Cr_clear_e79dc(&raw mut (*this).typed_slots_map_);
        }
    }

    pub unsafe fn PublishSharedIfNeeded(this: *mut Self) {
        if __Cr_optional_695cf::<MarkingWorklists_Local, __optional_move_base_Local_0>::__Cr_to_bool_const_a816d(
            &raw const (*this).shared_heap_worklists_,
        ) {
            MarkingWorklists_Local::Publish(
                __Cr_optional_695cf::<MarkingWorklists_Local, __optional_move_base_Local_0>::__Cr_op_arrow_f3827(
                    &raw mut (*this).shared_heap_worklists_,
                ),
            );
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
    pub shared_heap_worklists_: __Cr_optional_695cf<MarkingWorklists_Local, __optional_move_base_Local_0>,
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
