// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/young-generation-marking-visitor-inl.h, src/heap/young-generation-marking-visitor.h

use crate::include::v8_internal::{TagRange, kArrayBufferExtensionTag, kNullAddress, kNullExternalPointerHandle};
use crate::include::v8_sandbox::kAnyCppHeapPointer;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::array::array_pair_MutablePage_ptr_usize_128;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::globals::{TrustedPointerMode, garbage_collector};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base::worklist::Worklist_Tagged_EphemeronHashTable_128_Local;
use crate::src::heap::base_page::{BasePage, hash_BasePage_ptr};
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::cppgc_js::cpp_marking_state::CppMarkingState;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::{HeapVisitor, MaybeObjectSize, NewSpaceVisitor};
use crate::src::heap::marking::MarkBit;
use crate::src::heap::marking_worklist::MarkingWorklists_Local;
use crate::src::heap::minor_mark_sweep::MinorMarkSweepCollector;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::remembered_set::RememberedSet;
use crate::src::objects::casting::SbxCast_MutablePage_BasePage;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::hash_table::{EphemeronHashTable, EphemeronHashTableShape, HashTableBase, ObjectHashTableBase};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array_buffer::ArrayBufferExtension;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::objects_body_descriptors::EphemeronHashTable_BodyDescriptor;
use crate::src::objects::slots::{
    CppHeapPointerSlot, ExternalPointerSlot, FullMaybeObjectSlot, FullObjectSlot,
    SlotBase_CompressedMaybeObjectSlot_u32_4, SlotBase_CompressedObjectSlot_u32_4, TrustedPointerSlot,
    internal_kSlotDataSize_4d82c,
};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::visitors::ObjectVisitor;
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTable;
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;

impl YoungGenerationMarkingVisitor<1> {
    // Include the non-inl header before the rest of the headers.

    pub unsafe fn internal_ctor_Heap_ptr_13caa(this: *mut Self, heap: *mut Heap) {
        *(this as *mut NewSpaceVisitor<YoungGenerationMarkingVisitor<1>>) =
            NewSpaceVisitor::<YoungGenerationMarkingVisitor<1>>::internal_new_Isolate_ptr_e2115(Heap::isolate(heap));
        *(this as *mut *const rt::Table) =
            &raw const YoungGenerationMarkingVisitor_1_VTABLE.0.0.slots as *const rt::Table;
        array_pair_MutablePage_ptr_usize_128::__Cr_ctor_18989(&raw mut (*this).live_bytes_data_);
        (*this).isolate_ = Heap::isolate(heap);
        MarkingWorklists_Local::ctor(
            &raw mut (*this).marking_worklists_local_,
            MinorMarkSweepCollector::marking_worklists(Heap::minor_mark_sweep_collector(heap)),
            CppHeap::CreateCppMarkingState(CppHeap::From(Heap::cpp_heap(heap))),
        );
        (*this).ephemeron_table_list_local_ = Worklist_Tagged_EphemeronHashTable_128_Local::new(
            MinorMarkSweepCollector::ephemeron_table_list(Heap::minor_mark_sweep_collector(heap)),
        );
        (*this).shortcut_strings_ = Heap::CanShortcutStringsDuringGC(heap, garbage_collector::MINOR_MARK_SWEEPER);
    }

    pub unsafe fn internal_dtor_dc4b0(this: *mut Self) {
        Self::PublishWorklists(this);
        // Flush memory chunk live bytes. Atomics are used for incrementing the live
        // bytes counter of the page, so there is no need to defer flushing to the
        // main thread.
        for pair in rt::each(
            array_pair_MutablePage_ptr_usize_128::begin(&raw mut (*this).live_bytes_data_).__i_,
            array_pair_MutablePage_ptr_usize_128::end(&raw mut (*this).live_bytes_data_).__i_,
        ) {
            if !(*pair).first.is_null() {
                MutablePage::IncrementLiveBytesAtomically((*pair).first, (*pair).second as isize);
            }
        }
        Worklist_Tagged_EphemeronHashTable_128_Local::dtor(&raw mut (*this).ephemeron_table_list_local_);
        MarkingWorklists_Local::dtor(&raw mut (*this).marking_worklists_local_);
        NewSpaceVisitor::<YoungGenerationMarkingVisitor<1>>::internal_dtor_39fd1(
            this as *mut NewSpaceVisitor<YoungGenerationMarkingVisitor<1>>,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_VisitObjectViaSlotInRememberedSet_CompressedMaybeObjectSlot_CompressedMaybeObjectSlot_147_10a57(
        this: *mut Self,
        slot: CompressedMaybeObjectSlot,
    ) -> bool {
        Self::VisitObjectViaSlot_CompressedMaybeObjectSlot(this, slot)
    }

    #[inline(always)]
    pub unsafe fn internal_VisitObjectViaSlotInRememberedSet_FullMaybeObjectSlot_FullMaybeObjectSlot_147_906b5(
        this: *mut Self,
        slot: FullMaybeObjectSlot,
    ) -> bool {
        Self::VisitObjectViaSlot_1_0_FullMaybeObjectSlot(this, slot)
    }

    #[inline(always)]
    pub unsafe fn VisitObjectViaSlot_1_0_FullMaybeObjectSlot(this: *mut Self, slot: FullMaybeObjectSlot) -> bool {
        let optional_object = HeapVisitor::<YoungGenerationMarkingVisitor<1>>::GetObjectFilterReadOnlyAndSmiFast(
            this as *const HeapVisitor<YoungGenerationMarkingVisitor<1>>,
            slot,
        );
        if !optional_object.__Cr_to_bool_const_b2e93() {
            return false;
        }
        let target =
            Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(
                *__Cr_optional_15d95::<Tagged_Object>::__Cr_op_deref_const_d5249(&raw const optional_object),
            );
        let mut heap_object = Tagged_HeapObject::new();
        // Treat weak references as strong.
        if !target
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut heap_object,
            )
        {
            return false;
        }
        if !HeapLayout::InYoungGeneration_Tagged_HeapObject(heap_object) {
            return false;
        }
        if !Self::TryMark(this, heap_object) {
            return true;
        }
        // Maps won't change in the atomic pause, so the map can be read without
        // atomics.
        // Default case: Visit via worklist.
        MarkingWorklists_Local::Push(&raw mut (*this).marking_worklists_local_, heap_object);
        true
    }

    pub const internal_kEntriesMask_98963: usize = kNumEntries - 1;
}

impl YoungGenerationMarkingVisitor<0> {
    pub unsafe fn internal_ctor_Heap_ptr_96bfe(this: *mut Self, heap: *mut Heap) {
        *(this as *mut NewSpaceVisitor<YoungGenerationMarkingVisitor<0>>) =
            NewSpaceVisitor::<YoungGenerationMarkingVisitor<0>>::internal_new_Isolate_ptr_d7a07(Heap::isolate(heap));
        *(this as *mut *const rt::Table) =
            &raw const YoungGenerationMarkingVisitor_0_VTABLE.0.0.slots as *const rt::Table;
        array_pair_MutablePage_ptr_usize_128::__Cr_ctor_18989(&raw mut (*this).live_bytes_data_);
        (*this).isolate_ = Heap::isolate(heap);
        MarkingWorklists_Local::ctor(
            &raw mut (*this).marking_worklists_local_,
            MinorMarkSweepCollector::marking_worklists(Heap::minor_mark_sweep_collector(heap)),
            CppHeap::CreateCppMarkingState(CppHeap::From(Heap::cpp_heap(heap))),
        );
        (*this).ephemeron_table_list_local_ = Worklist_Tagged_EphemeronHashTable_128_Local::new(
            MinorMarkSweepCollector::ephemeron_table_list(Heap::minor_mark_sweep_collector(heap)),
        );
        (*this).shortcut_strings_ = Heap::CanShortcutStringsDuringGC(heap, garbage_collector::MINOR_MARK_SWEEPER);
    }

    pub unsafe fn internal_dtor_40b41(this: *mut Self) {
        Self::PublishWorklists(this);
        // Flush memory chunk live bytes. Atomics are used for incrementing the live
        // bytes counter of the page, so there is no need to defer flushing to the
        // main thread.
        for pair in rt::each(
            array_pair_MutablePage_ptr_usize_128::begin(&raw mut (*this).live_bytes_data_).__i_,
            array_pair_MutablePage_ptr_usize_128::end(&raw mut (*this).live_bytes_data_).__i_,
        ) {
            if !(*pair).first.is_null() {
                MutablePage::IncrementLiveBytesAtomically((*pair).first, (*pair).second as isize);
            }
        }
        Worklist_Tagged_EphemeronHashTable_128_Local::dtor(&raw mut (*this).ephemeron_table_list_local_);
        MarkingWorklists_Local::dtor(&raw mut (*this).marking_worklists_local_);
        NewSpaceVisitor::<YoungGenerationMarkingVisitor<0>>::internal_dtor_0c843(
            this as *mut NewSpaceVisitor<YoungGenerationMarkingVisitor<0>>,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_VisitObjectViaSlotInRememberedSet_CompressedMaybeObjectSlot_CompressedMaybeObjectSlot_147_3622f(
        this: *mut Self,
        slot: CompressedMaybeObjectSlot,
    ) -> bool {
        Self::VisitObjectViaSlot_0_1_CompressedMaybeObjectSlot(this, slot)
    }

    #[inline(always)]
    pub unsafe fn internal_VisitObjectViaSlotInRememberedSet_FullMaybeObjectSlot_FullMaybeObjectSlot_147_479b3(
        this: *mut Self,
        slot: FullMaybeObjectSlot,
    ) -> bool {
        Self::VisitObjectViaSlot_0_1_FullMaybeObjectSlot(this, slot)
    }

    #[inline(always)]
    pub unsafe fn VisitObjectViaSlot_0_1_CompressedMaybeObjectSlot(
        this: *mut Self,
        slot: CompressedMaybeObjectSlot,
    ) -> bool {
        let optional_object = HeapVisitor::<YoungGenerationMarkingVisitor<0>>::GetObjectFilterReadOnlyAndSmiFast_CompressedMaybeObjectSlot(this as *const HeapVisitor<YoungGenerationMarkingVisitor<0>>, slot);
        if !optional_object.__Cr_to_bool_const_b2e93() {
            return false;
        }
        let target =
            Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(
                *__Cr_optional_15d95::<Tagged_Object>::__Cr_op_deref_const_d5249(&raw const optional_object),
            );
        let mut heap_object = Tagged_HeapObject::new();
        // Treat weak references as strong.
        if !target
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut heap_object,
            )
        {
            return false;
        }
        if !HeapLayout::InYoungGeneration_Tagged_HeapObject(heap_object) {
            return false;
        }
        if !Self::TryMark(this, heap_object) {
            return true;
        }
        // Maps won't change in the atomic pause, so the map can be read without
        // atomics.
        let map = HeapObject::map(heap_object.op_arrow());
        let visited_size =
            HeapVisitor::<YoungGenerationMarkingVisitor<0>>::internal_Visit_Tagged_Map_Tagged_HeapObject_481ad(
                &raw mut (*(this as *mut NewSpaceVisitor<YoungGenerationMarkingVisitor<0>>)).base.base,
                map,
                heap_object,
            );
        if visited_size != 0 {
            Self::IncrementLiveBytesCached::<{ Self::internal_kEntriesMask_92283 }>(
                this,
                SbxCast_MutablePage_BasePage(
                    BasePage::FromHeapObject_Isolate_ptr((*this).isolate_, heap_object),
                    SourceLocation::CurrentIfDebug(),
                ),
                visited_size as isize,
            );
        }
        true
    }

    #[inline(always)]
    pub unsafe fn VisitObjectViaSlot_0_1_FullMaybeObjectSlot(this: *mut Self, slot: FullMaybeObjectSlot) -> bool {
        let optional_object = HeapVisitor::<YoungGenerationMarkingVisitor<0>>::GetObjectFilterReadOnlyAndSmiFast(
            this as *const HeapVisitor<YoungGenerationMarkingVisitor<0>>,
            slot,
        );
        if !optional_object.__Cr_to_bool_const_b2e93() {
            return false;
        }
        let target =
            Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(
                *__Cr_optional_15d95::<Tagged_Object>::__Cr_op_deref_const_d5249(&raw const optional_object),
            );
        let mut heap_object = Tagged_HeapObject::new();
        // Treat weak references as strong.
        if !target
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut heap_object,
            )
        {
            return false;
        }
        if !HeapLayout::InYoungGeneration_Tagged_HeapObject(heap_object) {
            return false;
        }
        if !Self::TryMark(this, heap_object) {
            return true;
        }
        // Maps won't change in the atomic pause, so the map can be read without
        // atomics.
        let map = HeapObject::map(heap_object.op_arrow());
        let visited_size =
            HeapVisitor::<YoungGenerationMarkingVisitor<0>>::internal_Visit_Tagged_Map_Tagged_HeapObject_481ad(
                &raw mut (*(this as *mut NewSpaceVisitor<YoungGenerationMarkingVisitor<0>>)).base.base,
                map,
                heap_object,
            );
        if visited_size != 0 {
            Self::IncrementLiveBytesCached::<{ Self::internal_kEntriesMask_92283 }>(
                this,
                SbxCast_MutablePage_BasePage(
                    BasePage::FromHeapObject_Isolate_ptr((*this).isolate_, heap_object),
                    SourceLocation::CurrentIfDebug(),
                ),
                visited_size as isize,
            );
        }
        true
    }

    pub const internal_kEntriesMask_92283: usize = kNumEntries - 1;
}

impl<const MARKING_MODE: i32> YoungGenerationMarkingVisitor<MARKING_MODE> {
    #[inline(always)]
    pub unsafe fn VisitCppHeapPointer(this: *mut Self, host: Tagged_HeapObject, slot: CppHeapPointerSlot) {
        if MarkingWorklists_Local::cpp_marking_state(&raw const (*this).marking_worklists_local_).is_null() {
            return;
        }
        // The table is not reclaimed in the young generation, so we only need to mark
        // through to the C++ pointer.

        let handle = slot.Relaxed_LoadHandle();
        if handle == kNullExternalPointerHandle {
            return;
        }
        let table = Isolate::cpp_heap_pointer_table((*this).isolate_) as *const CppHeapPointerTable;
        let cpp_heap_pointer = CppHeapPointerTable::Get(table, handle, kAnyCppHeapPointer);
        if cpp_heap_pointer != 0 {
            CppMarkingState::MarkAndPush(
                MarkingWorklists_Local::cpp_marking_state(&raw const (*this).marking_worklists_local_),
                cpp_heap_pointer as *mut rt::c_void,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn VisitEphemeronHashTable(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map>,
        table: internal_Tagged_c3d49<EphemeronHashTable>,
        p3: MaybeObjectSize,
    ) -> usize {
        // Register table with Minor MC, so it can take care of the weak keys later.
        // This allows to only iterate the tables' values, which are treated as strong
        // independently of whether the key is live.
        Worklist_Tagged_EphemeronHashTable_128_Local::Push(&raw mut (*this).ephemeron_table_list_local_, table);
        let mut range_1 = HashTableBase::IterateEntries(table.op_arrow() as *const HashTableBase);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let value_slot = <TaggedArrayBase<FixedArray, Object>>::internal_RawFieldOfElementAt_u32_const_0861e(
                table.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::EntryToValueIndex(i) as u32,
            );
            Self::VisitPointer(this, table.base, value_slot);
            InternalIndex::op_inc(&raw mut begin_1);
        }
        EphemeronHashTable_BodyDescriptor::SizeOf(map, table.base) as usize
    }

    #[inline(always)]
    pub unsafe fn VisitExternalPointer(this: *mut Self, host: Tagged_HeapObject, slot: ExternalPointerSlot) {
        // With sticky mark-bits the host object was already marked (old).
        let mut maybe_extension = kNullAddress;
        let handle = slot.Relaxed_LoadHandle();
        if handle != kNullExternalPointerHandle {
            let table = Isolate::external_pointer_table((*this).isolate_);
            let space = Heap::young_external_pointer_space(Isolate::heap((*this).isolate_));
            ExternalPointerTable::Mark(table, space, handle, slot.base.address(), slot.tag_range());
            if slot.tag_range().op_eq(TagRange::new(kArrayBufferExtensionTag)) {
                maybe_extension = ExternalPointerTable::Get(table, handle, TagRange::new(kArrayBufferExtensionTag));
            }
        }
        // Add to the remset whether the handle is null or not, as the slot could be
        // set to a non-null value before the marking pause.
        // TODO(342905179): Avoid adding null handle locations to the remset, and
        // instead make external pointer writes invoke a marking barrier.
        let slot_chunk = MutablePage::FromHeapObject((*this).isolate_, host);
        RememberedSet::<7>::internal_Insert_MutablePage_ptr_usize_95_e484f::<7>(
            slot_chunk,
            BasePage::Offset(slot_chunk as *const BasePage, slot.base.address()),
        );
        let extension = maybe_extension as *mut ArrayBufferExtension;
        if !extension.is_null() {
            ArrayBufferExtension::YoungMark(extension);
        }
    }

    #[inline(always)]
    pub unsafe fn VisitPointersImpl_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            Self::VisitObjectViaSlot_CompressedMaybeObjectSlot(this, slot);
            SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut slot as *mut SlotBase_CompressedMaybeObjectSlot_u32_4,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn VisitPointersImpl(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            Self::VisitObjectViaSlot_CompressedObjectSlot(this, slot);
            SlotBase_CompressedObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut slot as *mut SlotBase_CompressedObjectSlot_u32_4,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn VisitObjectViaSlot_CompressedMaybeObjectSlot(
        this: *mut Self,
        slot: CompressedMaybeObjectSlot,
    ) -> bool {
        let optional_object = HeapVisitor::<YoungGenerationMarkingVisitor<MARKING_MODE>>::GetObjectFilterReadOnlyAndSmiFast_CompressedMaybeObjectSlot(this as *const HeapVisitor<Self>, slot);
        if !optional_object.__Cr_to_bool_const_b2e93() {
            return false;
        }
        let target =
            Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(
                *__Cr_optional_15d95::<Tagged_Object>::__Cr_op_deref_const_d5249(&raw const optional_object),
            );
        let mut heap_object = Tagged_HeapObject::new();
        // Treat weak references as strong.
        if !target
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut heap_object,
            )
        {
            return false;
        }
        if !HeapLayout::InYoungGeneration_Tagged_HeapObject(heap_object) {
            return false;
        }
        if !Self::TryMark(this, heap_object) {
            return true;
        }
        // Maps won't change in the atomic pause, so the map can be read without
        // atomics.
        // Default case: Visit via worklist.
        MarkingWorklists_Local::Push(&raw mut (*this).marking_worklists_local_, heap_object);
        true
    }

    #[inline(always)]
    pub unsafe fn VisitObjectViaSlot_CompressedObjectSlot(this: *mut Self, slot: CompressedObjectSlot) -> bool {
        let optional_object = HeapVisitor::<YoungGenerationMarkingVisitor<MARKING_MODE>>::GetObjectFilterReadOnlyAndSmiFast_CompressedObjectSlot(this as *const HeapVisitor<Self>, slot);
        if !optional_object.__Cr_to_bool_const_b2e93() {
            return false;
        }
        let target = *__Cr_optional_15d95::<Tagged_Object>::__Cr_op_deref_const_d5249(&raw const optional_object);
        let mut heap_object = Tagged_HeapObject::new();
        // Treat weak references as strong.
        if !target
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                &raw mut heap_object,
            )
        {
            return false;
        }
        if !HeapLayout::InYoungGeneration_Tagged_HeapObject(heap_object) {
            return false;
        }
        if !Self::TryMark(this, heap_object) {
            return true;
        }
        // Maps won't change in the atomic pause, so the map can be read without
        // atomics.
        // Default case: Visit via worklist.
        MarkingWorklists_Local::Push(&raw mut (*this).marking_worklists_local_, heap_object);
        true
    }

    #[inline(always)]
    pub unsafe fn IncrementLiveBytesCached<const N: usize>(this: *mut Self, chunk: *mut MutablePage, by: isize) {
        let hash = hash_BasePage_ptr { _empty: 0 }.call(chunk as *mut BasePage) & N;
        let entry = array_pair_MutablePage_ptr_usize_128::op_index(&raw mut (*this).live_bytes_data_, hash);
        if !(*entry).first.is_null() && (*entry).first != chunk {
            MutablePage::IncrementLiveBytesAtomically((*entry).first, (*entry).second as isize);
            (*entry).first = chunk;
            (*entry).second = 0;
        } else {
            (*entry).first = chunk;
        }
        (*entry).second = (*entry).second.wrapping_add(by as usize);
    }

    #[inline(always)]
    pub unsafe fn VisitPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::VisitPointersImpl(this, host, start, end);
    }

    #[inline(always)]
    pub unsafe fn VisitPointers_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        Self::VisitPointersImpl_CompressedMaybeObjectSlot(this, host, start, end);
    }

    #[inline(always)]
    pub unsafe fn VisitPointer(this: *mut Self, host: Tagged_HeapObject, p: CompressedObjectSlot) {
        Self::VisitPointersImpl(this, host, p, p.base.internal_op_add_u32_const_c2153(1));
    }

    #[inline(always)]
    pub unsafe fn VisitPointer_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        Self::VisitPointersImpl_CompressedMaybeObjectSlot(this, host, p, p.base.internal_op_add_u32_const_28566(1));
    }

    #[inline]
    pub unsafe fn marking_worklists_local(this: *mut Self) -> *mut MarkingWorklists_Local {
        &raw mut (*this).marking_worklists_local_
    }

    #[inline]
    pub unsafe fn PublishWorklists(this: *mut Self) {
        MarkingWorklists_Local::Publish(&raw mut (*this).marking_worklists_local_);
        Worklist_Tagged_EphemeronHashTable_128_Local::Publish(&raw mut (*this).ephemeron_table_list_local_);
    }

    #[inline]
    pub unsafe fn TryMark(this: *mut Self, obj: Tagged_HeapObject) -> bool {
        MarkBit::Set_0(&mut MarkBit::From((*this).isolate_, obj))
    }
}

impl YoungGenerationMarkingVisitor<0> {
    #[inline(always)]
    pub unsafe fn VisitObjectViaSlot(this: *mut Self, slot: FullObjectSlot) -> bool {
        let optional_object =
            HeapVisitor::<YoungGenerationMarkingVisitor<0>>::GetObjectFilterReadOnlyAndSmiFast_FullObjectSlot(
                this as *const HeapVisitor<Self>,
                slot,
            );
        if !optional_object.__Cr_to_bool_const_b2e93() {
            return false;
        }
        let target = *__Cr_optional_15d95::<Tagged_Object>::__Cr_op_deref_const_d5249(&raw const optional_object);
        let mut heap_object = Tagged_HeapObject::new();
        // Treat weak references as strong.
        if !target
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                &raw mut heap_object,
            )
        {
            return false;
        }
        if !HeapLayout::InYoungGeneration_Tagged_HeapObject(heap_object) {
            return false;
        }
        if !Self::TryMark(this, heap_object) {
            return true;
        }
        // Maps won't change in the atomic pause, so the map can be read without
        // atomics.
        // Default case: Visit via worklist.
        MarkingWorklists_Local::Push(&raw mut (*this).marking_worklists_local_, heap_object);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationMarkingVisitor<const MARKING_MODE: i32> {
    pub base: NewSpaceVisitor<YoungGenerationMarkingVisitor<MARKING_MODE>>,
    /// Fixed-size hashmap that caches live bytes. Hashmap entries are evicted to
    /// the global counters on collision.
    pub live_bytes_data_: array_pair_MutablePage_ptr_usize_128,
    pub isolate_: *mut Isolate,
    pub marking_worklists_local_: MarkingWorklists_Local,
    pub ephemeron_table_list_local_: Worklist_Tagged_EphemeronHashTable_128_Local,
    pub shortcut_strings_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationMarkingVisitor_vtable<const MARKING_MODE: i32> {
    pub destroy: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>),
    pub delete: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>),
    pub VisitPointers: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, usize),
    pub VisitTrustedPointer:
        unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, usize),
    pub VisitTrustedPointerTableEntry:
        unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize),
}

impl rt::Destroy for YoungGenerationMarkingVisitor<1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut YoungGenerationMarkingVisitor<1>) {
        YoungGenerationMarkingVisitor::<1>::internal_dtor_dc4b0(this)
    }
}

pub static YoungGenerationMarkingVisitor_1_VTABLE: rt::Const<(rt::VTable<YoungGenerationMarkingVisitor_vtable<1>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: YoungGenerationMarkingVisitor_vtable::<1> {
            destroy: YoungGenerationMarkingVisitor::<1>::internal_dtor_dc4b0,
            delete: |p0| unsafe {
                YoungGenerationMarkingVisitor::<1>::internal_dtor_dc4b0(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointers: |p0, p1, p2, p3| unsafe {
                YoungGenerationMarkingVisitor::<1>::VisitPointers(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointers_2: |p0, p1, p2, p3| unsafe {
                YoungGenerationMarkingVisitor::<1>::VisitPointers_CompressedMaybeObjectSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
                NewSpaceVisitor::<YoungGenerationMarkingVisitor<1>>::VisitInstructionStreamPointer(
                    p0 as *mut NewSpaceVisitor<YoungGenerationMarkingVisitor<1>>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::VisitCustomWeakPointers(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointer: |p0, p1, p2| unsafe {
                YoungGenerationMarkingVisitor::<1>::VisitPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitPointer_2: |p0, p1, p2| unsafe {
                YoungGenerationMarkingVisitor::<1>::VisitPointer_CompressedMaybeObjectSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitCustomWeakPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCustomWeakPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitEphemeron: |p0, p1, p2, p3, p4| unsafe {
                ObjectVisitor::VisitEphemeron(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitCodeTarget: |p0, p1, p2| unsafe {
                NewSpaceVisitor::<YoungGenerationMarkingVisitor<1>>::VisitCodeTarget(
                    p0 as *mut NewSpaceVisitor<YoungGenerationMarkingVisitor<1>>,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            VisitEmbeddedPointer: |p0, p1, p2| unsafe {
                NewSpaceVisitor::<YoungGenerationMarkingVisitor<1>>::VisitEmbeddedPointer(
                    p0 as *mut NewSpaceVisitor<YoungGenerationMarkingVisitor<1>>,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            VisitExternalReference: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitExternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitInternalReference: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitInternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitOffHeapTarget: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitOffHeapTarget(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitExternalPointer: |p0, p1, p2| unsafe {
                YoungGenerationMarkingVisitor::<1>::VisitExternalPointer(p0, rt::same_bytes(p1), p2)
            },
            VisitCppHeapPointer: |p0, p1, p2| unsafe {
                YoungGenerationMarkingVisitor::<1>::VisitCppHeapPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::VisitTrustedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2, p3)
            },
            VisitProtectedPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitProtectedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitProtectedPointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitTrustedPointerTableEntry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitMapPointer: |p0, p1| unsafe {
                NewSpaceVisitor::<YoungGenerationMarkingVisitor<1>>::VisitMapPointer(
                    p0 as *mut NewSpaceVisitor<YoungGenerationMarkingVisitor<1>>,
                    rt::same_bytes(p1),
                )
            },
        },
    },));

impl rt::Destroy for YoungGenerationMarkingVisitor<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut YoungGenerationMarkingVisitor<0>) {
        YoungGenerationMarkingVisitor::<0>::internal_dtor_40b41(this)
    }
}

pub static YoungGenerationMarkingVisitor_0_VTABLE: rt::Const<(rt::VTable<YoungGenerationMarkingVisitor_vtable<0>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: YoungGenerationMarkingVisitor_vtable::<0> {
            destroy: YoungGenerationMarkingVisitor::<0>::internal_dtor_40b41,
            delete: |p0| unsafe {
                YoungGenerationMarkingVisitor::<0>::internal_dtor_40b41(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointers: |p0, p1, p2, p3| unsafe {
                YoungGenerationMarkingVisitor::<0>::VisitPointers(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointers_2: |p0, p1, p2, p3| unsafe {
                YoungGenerationMarkingVisitor::<0>::VisitPointers_CompressedMaybeObjectSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
                NewSpaceVisitor::<YoungGenerationMarkingVisitor<0>>::VisitInstructionStreamPointer(
                    p0 as *mut NewSpaceVisitor<YoungGenerationMarkingVisitor<0>>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::VisitCustomWeakPointers(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointer: |p0, p1, p2| unsafe {
                YoungGenerationMarkingVisitor::<0>::VisitPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitPointer_2: |p0, p1, p2| unsafe {
                YoungGenerationMarkingVisitor::<0>::VisitPointer_CompressedMaybeObjectSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitCustomWeakPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCustomWeakPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitEphemeron: |p0, p1, p2, p3, p4| unsafe {
                ObjectVisitor::VisitEphemeron(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitCodeTarget: |p0, p1, p2| unsafe {
                NewSpaceVisitor::<YoungGenerationMarkingVisitor<0>>::VisitCodeTarget(
                    p0 as *mut NewSpaceVisitor<YoungGenerationMarkingVisitor<0>>,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            VisitEmbeddedPointer: |p0, p1, p2| unsafe {
                NewSpaceVisitor::<YoungGenerationMarkingVisitor<0>>::VisitEmbeddedPointer(
                    p0 as *mut NewSpaceVisitor<YoungGenerationMarkingVisitor<0>>,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            VisitExternalReference: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitExternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitInternalReference: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitInternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitOffHeapTarget: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitOffHeapTarget(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitExternalPointer: |p0, p1, p2| unsafe {
                YoungGenerationMarkingVisitor::<0>::VisitExternalPointer(p0, rt::same_bytes(p1), p2)
            },
            VisitCppHeapPointer: |p0, p1, p2| unsafe {
                YoungGenerationMarkingVisitor::<0>::VisitCppHeapPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::VisitTrustedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2, p3)
            },
            VisitProtectedPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitProtectedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitProtectedPointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitTrustedPointerTableEntry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitMapPointer: |p0, p1| unsafe {
                NewSpaceVisitor::<YoungGenerationMarkingVisitor<0>>::VisitMapPointer(
                    p0 as *mut NewSpaceVisitor<YoungGenerationMarkingVisitor<0>>,
                    rt::same_bytes(p1),
                )
            },
        },
    },));

pub const kNumEntries: usize = 128;
