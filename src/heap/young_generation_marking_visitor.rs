// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/young-generation-marking-visitor-inl.h, src/heap/young-generation-marking-visitor.h

use crate::include::v8_internal::{kArrayBufferExtensionTag, kNullAddress, kNullExternalPointerHandle};
use crate::include::v8_sandbox::kAnyCppHeapPointer;
use crate::include::v8_source_location::SourceLocation;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::globals::{TrustedPointerMode, garbage_collector};
use crate::src::copies::include::v8_internal::ExternalPointerTagRange;
use crate::src::copies::lib::__optional::optional::optional_Tagged_Object;
use crate::src::copies::lib::__utility::pair::pair_MutablePage_ptr_usize;
use crate::src::copies::lib::array::array_pair_MutablePage_ptr_usize_128;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base::worklist::Worklist_Tagged_EphemeronHashTable_128_Local;
use crate::src::heap::base_page::{BasePage, hash_BasePage_ptr};
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::cppgc_js::cpp_marking_state::CppMarkingState;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::{
    HeapVisitor_YoungGenerationMarkingVisitor_0, HeapVisitor_YoungGenerationMarkingVisitor_1, MaybeObjectSize,
    NewSpaceVisitor_YoungGenerationMarkingVisitor_0, NewSpaceVisitor_YoungGenerationMarkingVisitor_1,
};
use crate::src::heap::marking::MarkBit;
use crate::src::heap::marking_worklist::MarkingWorklists_Local;
use crate::src::heap::minor_mark_sweep::MinorMarkSweepCollector;
use crate::src::heap::mutable_page::{MutablePage, hash_MutablePage_ptr};
use crate::src::heap::remembered_set::RememberedSet_7;
use crate::src::objects::casting::SbxCast_MutablePage_BasePage;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::hash_table::{HashTableBase, ObjectHashTableBase_9f5f};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array_buffer::ArrayBufferExtension;
use crate::src::objects::objects_body_descriptors::EphemeronHashTable_BodyDescriptor;
use crate::src::objects::slots::{
    CppHeapPointerSlot, ExternalPointerSlot, FullMaybeObjectSlot, FullObjectSlot,
    SlotBase_CompressedMaybeObjectSlot_u32_4, SlotBase_CompressedObjectSlot_u32_4, TrustedPointerSlot,
};
use crate::src::objects::tagged::{Tagged_EphemeronHashTable, Tagged_HeapObject, Tagged_Map, Tagged_MaybeObject};
use crate::src::objects::visitors::ObjectVisitor;
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTable;
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;

impl YoungGenerationMarkingVisitor_1 {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        *(this as *mut NewSpaceVisitor_YoungGenerationMarkingVisitor_1) =
            NewSpaceVisitor_YoungGenerationMarkingVisitor_1::new(Heap::isolate(heap));
        *(this as *mut *const rt::Table) =
            &raw const YoungGenerationMarkingVisitor_1_VTABLE.0.0.slots as *const rt::Table;
        array_pair_MutablePage_ptr_usize_128::ctor(&raw mut (*this).live_bytes_data_);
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
}

impl YoungGenerationMarkingVisitor_0 {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        *(this as *mut NewSpaceVisitor_YoungGenerationMarkingVisitor_0) =
            NewSpaceVisitor_YoungGenerationMarkingVisitor_0::new(Heap::isolate(heap));
        *(this as *mut *const rt::Table) =
            &raw const YoungGenerationMarkingVisitor_0_VTABLE.0.0.slots as *const rt::Table;
        array_pair_MutablePage_ptr_usize_128::ctor(&raw mut (*this).live_bytes_data_);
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
}

impl YoungGenerationMarkingVisitor_1 {
    pub unsafe fn dtor(this: *mut Self) {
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
        NewSpaceVisitor_YoungGenerationMarkingVisitor_1::dtor(
            this as *mut NewSpaceVisitor_YoungGenerationMarkingVisitor_1,
        );
    }
}

impl YoungGenerationMarkingVisitor_0 {
    pub unsafe fn dtor(this: *mut Self) {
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
        NewSpaceVisitor_YoungGenerationMarkingVisitor_0::dtor(
            this as *mut NewSpaceVisitor_YoungGenerationMarkingVisitor_0,
        );
    }
}

impl YoungGenerationMarkingVisitor_1 {
    #[inline(always)]
    pub unsafe fn VisitCppHeapPointer(this: *mut Self, host: Tagged_HeapObject, slot: CppHeapPointerSlot) {
        if MarkingWorklists_Local::cpp_marking_state(&raw const (*this).marking_worklists_local_).is_null() {
            return;
        }
        let handle: u32 = slot.Relaxed_LoadHandle();
        if handle == kNullExternalPointerHandle {
            return;
        }
        let table: *const CppHeapPointerTable = Isolate::cpp_heap_pointer_table((*this).isolate_);
        let cpp_heap_pointer = CppHeapPointerTable::Get(table, handle, kAnyCppHeapPointer);
        if cpp_heap_pointer != 0 {
            CppMarkingState::MarkAndPush(
                MarkingWorklists_Local::cpp_marking_state(&raw const (*this).marking_worklists_local_),
                cpp_heap_pointer as *mut rt::c_void,
            );
        }
    }
}

impl YoungGenerationMarkingVisitor_0 {
    #[inline(always)]
    pub unsafe fn VisitCppHeapPointer(this: *mut Self, host: Tagged_HeapObject, slot: CppHeapPointerSlot) {
        if MarkingWorklists_Local::cpp_marking_state(&raw const (*this).marking_worklists_local_).is_null() {
            return;
        }
        let handle: u32 = slot.Relaxed_LoadHandle();
        if handle == kNullExternalPointerHandle {
            return;
        }
        let table: *const CppHeapPointerTable = Isolate::cpp_heap_pointer_table((*this).isolate_);
        let cpp_heap_pointer = CppHeapPointerTable::Get(table, handle, kAnyCppHeapPointer);
        if cpp_heap_pointer != 0 {
            CppMarkingState::MarkAndPush(
                MarkingWorklists_Local::cpp_marking_state(&raw const (*this).marking_worklists_local_),
                cpp_heap_pointer as *mut rt::c_void,
            );
        }
    }
}

impl YoungGenerationMarkingVisitor_1 {
    #[inline(always)]
    pub unsafe fn VisitEphemeronHashTable(
        this: *mut Self,
        map: Tagged_Map,
        table: Tagged_EphemeronHashTable,
        p3: MaybeObjectSize,
    ) -> usize {
        // Register table with Minor MC, so it can take care of the weak keys later.
        // This allows to only iterate the tables' values, which are treated as strong
        // independently of whether the key is live.
        Worklist_Tagged_EphemeronHashTable_128_Local::Push(&raw mut (*this).ephemeron_table_list_local_, table);
        let mut range_1 = HashTableBase::IterateEntries(&raw const (*table.op_arrow()).base.base.base);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let value_slot = TaggedArrayBase_FixedArray_Object::RawFieldOfElementAt(
                &raw const (*table.op_arrow()).base.base.base.base.base,
                ObjectHashTableBase_9f5f::EntryToValueIndex(i) as u32,
            );
            Self::VisitPointer(this, table.base, value_slot);
            InternalIndex::op_inc(&raw mut begin_1);
        }
        EphemeronHashTable_BodyDescriptor::SizeOf(map, table.base) as usize
    }
}

impl YoungGenerationMarkingVisitor_0 {
    #[inline(always)]
    pub unsafe fn VisitEphemeronHashTable(
        this: *mut Self,
        map: Tagged_Map,
        table: Tagged_EphemeronHashTable,
        p3: MaybeObjectSize,
    ) -> usize {
        // Register table with Minor MC, so it can take care of the weak keys later.
        // This allows to only iterate the tables' values, which are treated as strong
        // independently of whether the key is live.
        Worklist_Tagged_EphemeronHashTable_128_Local::Push(&raw mut (*this).ephemeron_table_list_local_, table);
        let mut range_1 = HashTableBase::IterateEntries(&raw const (*table.op_arrow()).base.base.base);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let value_slot = TaggedArrayBase_FixedArray_Object::RawFieldOfElementAt(
                &raw const (*table.op_arrow()).base.base.base.base.base,
                ObjectHashTableBase_9f5f::EntryToValueIndex(i) as u32,
            );
            Self::VisitPointer(this, table.base, value_slot);
            InternalIndex::op_inc(&raw mut begin_1);
        }
        EphemeronHashTable_BodyDescriptor::SizeOf(map, table.base) as usize
    }
}

impl YoungGenerationMarkingVisitor_1 {
    #[inline(always)]
    pub unsafe fn VisitExternalPointer(this: *mut Self, host: Tagged_HeapObject, slot: ExternalPointerSlot) {
        let mut maybe_extension: usize = kNullAddress;
        let handle: u32 = slot.Relaxed_LoadHandle();
        if handle != kNullExternalPointerHandle {
            let table: *mut ExternalPointerTable = Isolate::external_pointer_table((*this).isolate_);
            let space = Heap::young_external_pointer_space(Isolate::heap((*this).isolate_));
            ExternalPointerTable::Mark(table, space, handle, slot.base.address(), slot.tag_range());
            if slot.tag_range().op_eq(ExternalPointerTagRange::new(kArrayBufferExtensionTag)) {
                maybe_extension =
                    ExternalPointerTable::Get(table, handle, ExternalPointerTagRange::new(kArrayBufferExtensionTag));
            }
        }
        // Add to the remset whether the handle is null or not, as the slot could be
        // set to a non-null value before the marking pause.
        // TODO(342905179): Avoid adding null handle locations to the remset, and
        // instead make external pointer writes invoke a marking barrier.
        let slot_chunk = MutablePage::FromHeapObject((*this).isolate_, host);
        RememberedSet_7::Insert_0(slot_chunk, BasePage::Offset(slot_chunk as *const BasePage, slot.base.address()));
        let extension = maybe_extension as *mut ArrayBufferExtension;
        if !extension.is_null() {
            ArrayBufferExtension::YoungMark(extension);
        }
    }
}

impl YoungGenerationMarkingVisitor_0 {
    #[inline(always)]
    pub unsafe fn VisitExternalPointer(this: *mut Self, host: Tagged_HeapObject, slot: ExternalPointerSlot) {
        let mut maybe_extension: usize = kNullAddress;
        let handle: u32 = slot.Relaxed_LoadHandle();
        if handle != kNullExternalPointerHandle {
            let table: *mut ExternalPointerTable = Isolate::external_pointer_table((*this).isolate_);
            let space = Heap::young_external_pointer_space(Isolate::heap((*this).isolate_));
            ExternalPointerTable::Mark(table, space, handle, slot.base.address(), slot.tag_range());
            if slot.tag_range().op_eq(ExternalPointerTagRange::new(kArrayBufferExtensionTag)) {
                maybe_extension =
                    ExternalPointerTable::Get(table, handle, ExternalPointerTagRange::new(kArrayBufferExtensionTag));
            }
        }
        // Add to the remset whether the handle is null or not, as the slot could be
        // set to a non-null value before the marking pause.
        // TODO(342905179): Avoid adding null handle locations to the remset, and
        // instead make external pointer writes invoke a marking barrier.
        let slot_chunk = MutablePage::FromHeapObject((*this).isolate_, host);
        RememberedSet_7::Insert_0(slot_chunk, BasePage::Offset(slot_chunk as *const BasePage, slot.base.address()));
        let extension = maybe_extension as *mut ArrayBufferExtension;
        if !extension.is_null() {
            ArrayBufferExtension::YoungMark(extension);
        }
    }
}

impl YoungGenerationMarkingVisitor_1 {
    #[inline(always)]
    pub unsafe fn VisitPointersImpl_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            Self::VisitObjectViaSlot_1_0_CompressedMaybeObjectSlot(this, slot);
            SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc(&raw mut slot.base);
        }
    }

    #[inline(always)]
    pub unsafe fn VisitPointersImpl_CompressedObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            Self::VisitObjectViaSlot_1_0_CompressedObjectSlot(this, slot);
            SlotBase_CompressedObjectSlot_u32_4::op_inc(&raw mut slot.base);
        }
    }
}

impl YoungGenerationMarkingVisitor_0 {
    #[inline(always)]
    pub unsafe fn VisitPointersImpl_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            Self::VisitObjectViaSlot_1_1_CompressedMaybeObjectSlot(this, slot);
            SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc(&raw mut slot.base);
        }
    }

    #[inline(always)]
    pub unsafe fn VisitPointersImpl_CompressedObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            Self::VisitObjectViaSlot_1_1_CompressedObjectSlot(this, slot);
            SlotBase_CompressedObjectSlot_u32_4::op_inc(&raw mut slot.base);
        }
    }
}

impl YoungGenerationMarkingVisitor_1 {
    #[inline(always)]
    pub unsafe fn VisitObjectViaSlotInRememberedSet_CompressedMaybeObjectSlot(
        this: *mut Self,
        slot: CompressedMaybeObjectSlot,
    ) -> bool {
        Self::VisitObjectViaSlot_1_0_CompressedMaybeObjectSlot(this, slot)
    }

    #[inline(always)]
    pub unsafe fn VisitObjectViaSlotInRememberedSet_FullMaybeObjectSlot(
        this: *mut Self,
        slot: FullMaybeObjectSlot,
    ) -> bool {
        Self::VisitObjectViaSlot_1_0_FullMaybeObjectSlot(this, slot)
    }
}

impl YoungGenerationMarkingVisitor_0 {
    #[inline(always)]
    pub unsafe fn VisitObjectViaSlotInRememberedSet_CompressedMaybeObjectSlot(
        this: *mut Self,
        slot: CompressedMaybeObjectSlot,
    ) -> bool {
        Self::VisitObjectViaSlot_0_1_CompressedMaybeObjectSlot(this, slot)
    }

    #[inline(always)]
    pub unsafe fn VisitObjectViaSlotInRememberedSet_FullMaybeObjectSlot(
        this: *mut Self,
        slot: FullMaybeObjectSlot,
    ) -> bool {
        Self::VisitObjectViaSlot_0_1_FullMaybeObjectSlot(this, slot)
    }
}

impl YoungGenerationMarkingVisitor_1 {
    #[inline(always)]
    pub unsafe fn VisitObjectViaSlot_1_0_CompressedMaybeObjectSlot(
        this: *mut Self,
        slot: CompressedMaybeObjectSlot,
    ) -> bool {
        let optional_object =
            HeapVisitor_YoungGenerationMarkingVisitor_1::GetObjectFilterReadOnlyAndSmiFast_CompressedMaybeObjectSlot(
                this as *const HeapVisitor_YoungGenerationMarkingVisitor_1,
                slot,
            );
        if !optional_object.to_bool() {
            return false;
        }
        let target =
            Tagged_MaybeObject::new_Object(*optional_Tagged_Object::op_deref_const(&raw const optional_object));
        let mut heap_object = Tagged_HeapObject::new();
        // Treat weak references as strong.
        if !target.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object) {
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
    pub unsafe fn VisitObjectViaSlot_1_0_CompressedObjectSlot(this: *mut Self, slot: CompressedObjectSlot) -> bool {
        let optional_object =
            HeapVisitor_YoungGenerationMarkingVisitor_1::GetObjectFilterReadOnlyAndSmiFast_CompressedObjectSlot(
                this as *const HeapVisitor_YoungGenerationMarkingVisitor_1,
                slot,
            );
        if !optional_object.to_bool() {
            return false;
        }
        let target = *optional_Tagged_Object::op_deref_const(&raw const optional_object);
        let mut heap_object = Tagged_HeapObject::new();
        // Treat weak references as strong.
        if !target.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object) {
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
    pub unsafe fn VisitObjectViaSlot_1_0_FullMaybeObjectSlot(this: *mut Self, slot: FullMaybeObjectSlot) -> bool {
        let optional_object =
            HeapVisitor_YoungGenerationMarkingVisitor_1::GetObjectFilterReadOnlyAndSmiFast_FullMaybeObjectSlot(
                this as *const HeapVisitor_YoungGenerationMarkingVisitor_1,
                slot,
            );
        if !optional_object.to_bool() {
            return false;
        }
        let target =
            Tagged_MaybeObject::new_Object(*optional_Tagged_Object::op_deref_const(&raw const optional_object));
        let mut heap_object = Tagged_HeapObject::new();
        // Treat weak references as strong.
        if !target.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object) {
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

impl YoungGenerationMarkingVisitor_0 {
    #[inline(always)]
    pub unsafe fn VisitObjectViaSlot_1_0_FullObjectSlot(this: *mut Self, slot: FullObjectSlot) -> bool {
        let optional_object =
            HeapVisitor_YoungGenerationMarkingVisitor_0::GetObjectFilterReadOnlyAndSmiFast_FullObjectSlot(
                this as *const HeapVisitor_YoungGenerationMarkingVisitor_0,
                slot,
            );
        if !optional_object.to_bool() {
            return false;
        }
        let target = *optional_Tagged_Object::op_deref_const(&raw const optional_object);
        let mut heap_object = Tagged_HeapObject::new();
        // Treat weak references as strong.
        if !target.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object) {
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
    pub unsafe fn VisitObjectViaSlot_1_1_CompressedMaybeObjectSlot(
        this: *mut Self,
        slot: CompressedMaybeObjectSlot,
    ) -> bool {
        let optional_object =
            HeapVisitor_YoungGenerationMarkingVisitor_0::GetObjectFilterReadOnlyAndSmiFast_CompressedMaybeObjectSlot(
                this as *const HeapVisitor_YoungGenerationMarkingVisitor_0,
                slot,
            );
        if !optional_object.to_bool() {
            return false;
        }
        let target =
            Tagged_MaybeObject::new_Object(*optional_Tagged_Object::op_deref_const(&raw const optional_object));
        let mut heap_object = Tagged_HeapObject::new();
        // Treat weak references as strong.
        if !target.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object) {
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
    pub unsafe fn VisitObjectViaSlot_1_1_CompressedObjectSlot(this: *mut Self, slot: CompressedObjectSlot) -> bool {
        let optional_object =
            HeapVisitor_YoungGenerationMarkingVisitor_0::GetObjectFilterReadOnlyAndSmiFast_CompressedObjectSlot(
                this as *const HeapVisitor_YoungGenerationMarkingVisitor_0,
                slot,
            );
        if !optional_object.to_bool() {
            return false;
        }
        let target = *optional_Tagged_Object::op_deref_const(&raw const optional_object);
        let mut heap_object = Tagged_HeapObject::new();
        // Treat weak references as strong.
        if !target.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object) {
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
    pub unsafe fn VisitObjectViaSlot_1_1_FullObjectSlot(this: *mut Self, slot: FullObjectSlot) -> bool {
        let optional_object =
            HeapVisitor_YoungGenerationMarkingVisitor_0::GetObjectFilterReadOnlyAndSmiFast_FullObjectSlot(
                this as *const HeapVisitor_YoungGenerationMarkingVisitor_0,
                slot,
            );
        if !optional_object.to_bool() {
            return false;
        }
        let target = *optional_Tagged_Object::op_deref_const(&raw const optional_object);
        let mut heap_object = Tagged_HeapObject::new();
        // Treat weak references as strong.
        if !target.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object) {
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
    pub unsafe fn VisitObjectViaSlot_0_1_CompressedMaybeObjectSlot(
        this: *mut Self,
        slot: CompressedMaybeObjectSlot,
    ) -> bool {
        let optional_object =
            HeapVisitor_YoungGenerationMarkingVisitor_0::GetObjectFilterReadOnlyAndSmiFast_CompressedMaybeObjectSlot(
                this as *const HeapVisitor_YoungGenerationMarkingVisitor_0,
                slot,
            );
        if !optional_object.to_bool() {
            return false;
        }
        let target =
            Tagged_MaybeObject::new_Object(*optional_Tagged_Object::op_deref_const(&raw const optional_object));
        let mut heap_object = Tagged_HeapObject::new();
        // Treat weak references as strong.
        if !target.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object) {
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
        let visited_size = HeapVisitor_YoungGenerationMarkingVisitor_0::Visit(
            &raw mut (*(this as *mut NewSpaceVisitor_YoungGenerationMarkingVisitor_0)).base.base,
            map,
            heap_object,
        );
        if visited_size != 0 {
            Self::IncrementLiveBytesCached(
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
        let optional_object =
            HeapVisitor_YoungGenerationMarkingVisitor_0::GetObjectFilterReadOnlyAndSmiFast_FullMaybeObjectSlot(
                this as *const HeapVisitor_YoungGenerationMarkingVisitor_0,
                slot,
            );
        if !optional_object.to_bool() {
            return false;
        }
        let target =
            Tagged_MaybeObject::new_Object(*optional_Tagged_Object::op_deref_const(&raw const optional_object));
        let mut heap_object = Tagged_HeapObject::new();
        // Treat weak references as strong.
        if !target.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object) {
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
        let visited_size = HeapVisitor_YoungGenerationMarkingVisitor_0::Visit(
            &raw mut (*(this as *mut NewSpaceVisitor_YoungGenerationMarkingVisitor_0)).base.base,
            map,
            heap_object,
        );
        if visited_size != 0 {
            Self::IncrementLiveBytesCached(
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
}

impl YoungGenerationMarkingVisitor_1 {
    #[inline(always)]
    pub unsafe fn IncrementLiveBytesCached(this: *mut Self, chunk: *mut MutablePage, by: isize) {
        let hash: usize = (*(&mut rt::zeroed!(hash_MutablePage_ptr) as *mut hash_MutablePage_ptr
            as *const hash_BasePage_ptr))
            .call(chunk as *mut BasePage)
            & Self::kEntriesMask;
        let entry: *mut pair_MutablePage_ptr_usize =
            array_pair_MutablePage_ptr_usize_128::op_index(&raw mut (*this).live_bytes_data_, hash);
        if !(*entry).first.is_null() && (*entry).first != chunk {
            MutablePage::IncrementLiveBytesAtomically((*entry).first, (*entry).second as isize);
            (*entry).first = chunk;
            (*entry).second = 0;
        } else {
            (*entry).first = chunk;
        }
        (*entry).second = (*entry).second.wrapping_add(by as usize);
    }
}

impl YoungGenerationMarkingVisitor_0 {
    #[inline(always)]
    pub unsafe fn IncrementLiveBytesCached(this: *mut Self, chunk: *mut MutablePage, by: isize) {
        let hash: usize = (*(&mut rt::zeroed!(hash_MutablePage_ptr) as *mut hash_MutablePage_ptr
            as *const hash_BasePage_ptr))
            .call(chunk as *mut BasePage)
            & Self::kEntriesMask;
        let entry: *mut pair_MutablePage_ptr_usize =
            array_pair_MutablePage_ptr_usize_128::op_index(&raw mut (*this).live_bytes_data_, hash);
        if !(*entry).first.is_null() && (*entry).first != chunk {
            MutablePage::IncrementLiveBytesAtomically((*entry).first, (*entry).second as isize);
            (*entry).first = chunk;
            (*entry).second = 0;
        } else {
            (*entry).first = chunk;
        }
        (*entry).second = (*entry).second.wrapping_add(by as usize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationMarkingVisitor_1 {
    pub base: NewSpaceVisitor_YoungGenerationMarkingVisitor_1,
    // Fixed-size hashmap that caches live bytes. Hashmap entries are evicted to
    // the global counters on collision.
    pub live_bytes_data_: array_pair_MutablePage_ptr_usize_128,
    pub isolate_: *mut Isolate,
    pub marking_worklists_local_: MarkingWorklists_Local,
    pub ephemeron_table_list_local_: Worklist_Tagged_EphemeronHashTable_128_Local,
    pub shortcut_strings_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationMarkingVisitor_1_vtable {
    pub destroy: unsafe fn(*mut YoungGenerationMarkingVisitor_1),
    pub delete: unsafe fn(*mut YoungGenerationMarkingVisitor_1),
    pub VisitPointers: unsafe fn(*mut YoungGenerationMarkingVisitor_1, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut YoungGenerationMarkingVisitor_1, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut YoungGenerationMarkingVisitor_1, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut YoungGenerationMarkingVisitor_1, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut YoungGenerationMarkingVisitor_1, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut YoungGenerationMarkingVisitor_1, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut YoungGenerationMarkingVisitor_1, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut YoungGenerationMarkingVisitor_1, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut YoungGenerationMarkingVisitor_1, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut YoungGenerationMarkingVisitor_1, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut YoungGenerationMarkingVisitor_1, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut YoungGenerationMarkingVisitor_1, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut YoungGenerationMarkingVisitor_1, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut YoungGenerationMarkingVisitor_1, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut YoungGenerationMarkingVisitor_1, usize, usize),
    pub VisitTrustedPointer:
        unsafe fn(*mut YoungGenerationMarkingVisitor_1, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut YoungGenerationMarkingVisitor_1, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut YoungGenerationMarkingVisitor_1, usize, usize),
    pub VisitTrustedPointerTableEntry: unsafe fn(*mut YoungGenerationMarkingVisitor_1, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut YoungGenerationMarkingVisitor_1, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut YoungGenerationMarkingVisitor_1, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut YoungGenerationMarkingVisitor_1, usize),
}

impl rt::Destroy for YoungGenerationMarkingVisitor_1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut YoungGenerationMarkingVisitor_1) { YoungGenerationMarkingVisitor_1::dtor(this) }
}

pub static YoungGenerationMarkingVisitor_1_VTABLE: rt::Const<(rt::VTable<YoungGenerationMarkingVisitor_1_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: YoungGenerationMarkingVisitor_1_vtable {
            destroy: YoungGenerationMarkingVisitor_1::dtor,
            delete: |p0| unsafe {
                YoungGenerationMarkingVisitor_1::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointers: |p0, p1, p2, p3| unsafe {
                YoungGenerationMarkingVisitor_1::VisitPointers(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointers_2: |p0, p1, p2, p3| unsafe {
                YoungGenerationMarkingVisitor_1::VisitPointers_CompressedMaybeObjectSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
                NewSpaceVisitor_YoungGenerationMarkingVisitor_1::VisitInstructionStreamPointer(
                    p0 as *mut NewSpaceVisitor_YoungGenerationMarkingVisitor_1,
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
                YoungGenerationMarkingVisitor_1::VisitPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitPointer_2: |p0, p1, p2| unsafe {
                YoungGenerationMarkingVisitor_1::VisitPointer_CompressedMaybeObjectSlot(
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
                NewSpaceVisitor_YoungGenerationMarkingVisitor_1::VisitCodeTarget(
                    p0 as *mut NewSpaceVisitor_YoungGenerationMarkingVisitor_1,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            VisitEmbeddedPointer: |p0, p1, p2| unsafe {
                NewSpaceVisitor_YoungGenerationMarkingVisitor_1::VisitEmbeddedPointer(
                    p0 as *mut NewSpaceVisitor_YoungGenerationMarkingVisitor_1,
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
                YoungGenerationMarkingVisitor_1::VisitExternalPointer(p0, rt::same_bytes(p1), p2)
            },
            VisitCppHeapPointer: |p0, p1, p2| unsafe {
                YoungGenerationMarkingVisitor_1::VisitCppHeapPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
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
                NewSpaceVisitor_YoungGenerationMarkingVisitor_1::VisitMapPointer(
                    p0 as *mut NewSpaceVisitor_YoungGenerationMarkingVisitor_1,
                    rt::same_bytes(p1),
                )
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationMarkingVisitor_0 {
    pub base: NewSpaceVisitor_YoungGenerationMarkingVisitor_0,
    // Fixed-size hashmap that caches live bytes. Hashmap entries are evicted to
    // the global counters on collision.
    pub live_bytes_data_: array_pair_MutablePage_ptr_usize_128,
    pub isolate_: *mut Isolate,
    pub marking_worklists_local_: MarkingWorklists_Local,
    pub ephemeron_table_list_local_: Worklist_Tagged_EphemeronHashTable_128_Local,
    pub shortcut_strings_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationMarkingVisitor_0_vtable {
    pub destroy: unsafe fn(*mut YoungGenerationMarkingVisitor_0),
    pub delete: unsafe fn(*mut YoungGenerationMarkingVisitor_0),
    pub VisitPointers: unsafe fn(*mut YoungGenerationMarkingVisitor_0, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut YoungGenerationMarkingVisitor_0, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut YoungGenerationMarkingVisitor_0, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut YoungGenerationMarkingVisitor_0, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut YoungGenerationMarkingVisitor_0, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut YoungGenerationMarkingVisitor_0, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut YoungGenerationMarkingVisitor_0, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut YoungGenerationMarkingVisitor_0, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut YoungGenerationMarkingVisitor_0, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut YoungGenerationMarkingVisitor_0, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut YoungGenerationMarkingVisitor_0, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut YoungGenerationMarkingVisitor_0, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut YoungGenerationMarkingVisitor_0, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut YoungGenerationMarkingVisitor_0, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut YoungGenerationMarkingVisitor_0, usize, usize),
    pub VisitTrustedPointer:
        unsafe fn(*mut YoungGenerationMarkingVisitor_0, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut YoungGenerationMarkingVisitor_0, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut YoungGenerationMarkingVisitor_0, usize, usize),
    pub VisitTrustedPointerTableEntry: unsafe fn(*mut YoungGenerationMarkingVisitor_0, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut YoungGenerationMarkingVisitor_0, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut YoungGenerationMarkingVisitor_0, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut YoungGenerationMarkingVisitor_0, usize),
}

impl rt::Destroy for YoungGenerationMarkingVisitor_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut YoungGenerationMarkingVisitor_0) { YoungGenerationMarkingVisitor_0::dtor(this) }
}

pub static YoungGenerationMarkingVisitor_0_VTABLE: rt::Const<(rt::VTable<YoungGenerationMarkingVisitor_0_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: YoungGenerationMarkingVisitor_0_vtable {
            destroy: YoungGenerationMarkingVisitor_0::dtor,
            delete: |p0| unsafe {
                YoungGenerationMarkingVisitor_0::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointers: |p0, p1, p2, p3| unsafe {
                YoungGenerationMarkingVisitor_0::VisitPointers(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointers_2: |p0, p1, p2, p3| unsafe {
                YoungGenerationMarkingVisitor_0::VisitPointers_CompressedMaybeObjectSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
                NewSpaceVisitor_YoungGenerationMarkingVisitor_0::VisitInstructionStreamPointer(
                    p0 as *mut NewSpaceVisitor_YoungGenerationMarkingVisitor_0,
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
                YoungGenerationMarkingVisitor_0::VisitPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitPointer_2: |p0, p1, p2| unsafe {
                YoungGenerationMarkingVisitor_0::VisitPointer_CompressedMaybeObjectSlot(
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
                NewSpaceVisitor_YoungGenerationMarkingVisitor_0::VisitCodeTarget(
                    p0 as *mut NewSpaceVisitor_YoungGenerationMarkingVisitor_0,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            VisitEmbeddedPointer: |p0, p1, p2| unsafe {
                NewSpaceVisitor_YoungGenerationMarkingVisitor_0::VisitEmbeddedPointer(
                    p0 as *mut NewSpaceVisitor_YoungGenerationMarkingVisitor_0,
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
                YoungGenerationMarkingVisitor_0::VisitExternalPointer(p0, rt::same_bytes(p1), p2)
            },
            VisitCppHeapPointer: |p0, p1, p2| unsafe {
                YoungGenerationMarkingVisitor_0::VisitCppHeapPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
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
                NewSpaceVisitor_YoungGenerationMarkingVisitor_0::VisitMapPointer(
                    p0 as *mut NewSpaceVisitor_YoungGenerationMarkingVisitor_0,
                    rt::same_bytes(p1),
                )
            },
        },
    },));

impl YoungGenerationMarkingVisitor_1 {
    #[inline(always)]
    pub unsafe fn VisitPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::VisitPointersImpl_CompressedObjectSlot(this, host, start, end);
    }
}

impl YoungGenerationMarkingVisitor_0 {
    #[inline(always)]
    pub unsafe fn VisitPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::VisitPointersImpl_CompressedObjectSlot(this, host, start, end);
    }
}

impl YoungGenerationMarkingVisitor_1 {
    #[inline(always)]
    pub unsafe fn VisitPointers_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        Self::VisitPointersImpl_CompressedMaybeObjectSlot(this, host, start, end);
    }
}

impl YoungGenerationMarkingVisitor_0 {
    #[inline(always)]
    pub unsafe fn VisitPointers_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        Self::VisitPointersImpl_CompressedMaybeObjectSlot(this, host, start, end);
    }
}

impl YoungGenerationMarkingVisitor_1 {
    #[inline(always)]
    pub unsafe fn VisitPointer(this: *mut Self, host: Tagged_HeapObject, p: CompressedObjectSlot) {
        Self::VisitPointersImpl_CompressedObjectSlot(this, host, p, p.base.op_add(1));
    }
}

impl YoungGenerationMarkingVisitor_0 {
    #[inline(always)]
    pub unsafe fn VisitPointer(this: *mut Self, host: Tagged_HeapObject, p: CompressedObjectSlot) {
        Self::VisitPointersImpl_CompressedObjectSlot(this, host, p, p.base.op_add(1));
    }
}

impl YoungGenerationMarkingVisitor_1 {
    #[inline(always)]
    pub unsafe fn VisitPointer_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        Self::VisitPointersImpl_CompressedMaybeObjectSlot(this, host, p, p.base.op_add(1));
    }
}

impl YoungGenerationMarkingVisitor_0 {
    #[inline(always)]
    pub unsafe fn VisitPointer_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        Self::VisitPointersImpl_CompressedMaybeObjectSlot(this, host, p, p.base.op_add(1));
    }
}

impl YoungGenerationMarkingVisitor_1 {
    #[inline]
    pub unsafe fn marking_worklists_local(this: *mut Self) -> *mut MarkingWorklists_Local {
        &raw mut (*this).marking_worklists_local_
    }
}

impl YoungGenerationMarkingVisitor_0 {
    #[inline]
    pub unsafe fn marking_worklists_local(this: *mut Self) -> *mut MarkingWorklists_Local {
        &raw mut (*this).marking_worklists_local_
    }
}

impl YoungGenerationMarkingVisitor_1 {
    #[inline]
    pub unsafe fn PublishWorklists(this: *mut Self) {
        MarkingWorklists_Local::Publish(&raw mut (*this).marking_worklists_local_);
        Worklist_Tagged_EphemeronHashTable_128_Local::Publish(&raw mut (*this).ephemeron_table_list_local_);
    }
}

impl YoungGenerationMarkingVisitor_0 {
    #[inline]
    pub unsafe fn PublishWorklists(this: *mut Self) {
        MarkingWorklists_Local::Publish(&raw mut (*this).marking_worklists_local_);
        Worklist_Tagged_EphemeronHashTable_128_Local::Publish(&raw mut (*this).ephemeron_table_list_local_);
    }
}

impl YoungGenerationMarkingVisitor_1 {
    #[inline]
    pub unsafe fn TryMark(this: *mut Self, obj: Tagged_HeapObject) -> bool {
        MarkBit::Set_0(&mut MarkBit::From((*this).isolate_, obj))
    }
}

impl YoungGenerationMarkingVisitor_0 {
    #[inline]
    pub unsafe fn TryMark(this: *mut Self, obj: Tagged_HeapObject) -> bool {
        MarkBit::Set_0(&mut MarkBit::From((*this).isolate_, obj))
    }
}

impl YoungGenerationMarkingVisitor_1 {
    pub const kNumEntries: usize = 128;
}

impl YoungGenerationMarkingVisitor_0 {
    pub const kNumEntries: usize = 128;
}

impl YoungGenerationMarkingVisitor_1 {
    pub const kEntriesMask: usize = Self::kNumEntries - 1;
}

impl YoungGenerationMarkingVisitor_0 {
    pub const kEntriesMask: usize = Self::kNumEntries - 1;
}
