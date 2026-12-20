// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/young-generation-marking-visitor-inl.h, src/heap/young-generation-marking-visitor.h

use crate::include::v8_internal::{ARRAY_BUFFER_EXTENSION_TAG, NULL_ADDRESS, NULL_EXTERNAL_POINTER_HANDLE, TagRange};
use crate::include::v8_sandbox::ANY_CPP_HEAP_POINTER;
use crate::lib::array::ArrayMutablePage;
use crate::lib::optional::optional;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::globals::{AccessMode, GarbageCollector, TrustedPointerMode};
use crate::src::common::ptr_compr::MainCage;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, BasicSlotSetAccessMode};
use crate::src::heap::base::worklist::WorklistLocalEphemeronHashTable128;
use crate::src::heap::base_page::{BasePage, HashBasePage};
use crate::src::heap::collection_barrier::Construct;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::cppgc_js::cpp_marking_state::CppMarkingState;
use crate::src::heap::heap::{Heap, VisitCppHeapPointer, VisitExternalPointer};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::{
    GetObjectFilterReadOnlyAndSmiFast, GetObjectFilterReadOnlyAndSmiFast_2, HeapVisitorVtable, MaybeObjectSize,
    NewSpaceVisitor,
};
use crate::src::heap::mark_compact::{VisitPointer, VisitPointer_2, VisitPointers_2};
use crate::src::heap::marking::MarkBit;
use crate::src::heap::marking_worklist::MarkingWorklistsLocal;
use crate::src::heap::minor_mark_sweep::MinorMarkSweepCollector;
use crate::src::heap::mutable_page::{CastTraitsMutablePage, MutablePage, RememberedSetType};
use crate::src::heap::remembered_set::RememberedSet;
use crate::src::objects::casting::sbx_cast_ptr;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::hash_table::{EphemeronHashTable, EphemeronHashTableShape, HashTableBase, ObjectHashTableBase};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_array_buffer::ArrayBufferExtension;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::objects_body_descriptors::EphemeronHashTableBodyDescriptor;
use crate::src::objects::slots::{
    CppHeapPointerSlot, ExternalPointerSlot, SlotBaseCompressedMaybeObjectSlot, SlotBaseCompressedObjectSlot,
    TrustedPointerSlot,
};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedMaybeObject, TaggedObject};
use crate::src::objects::visitors::ObjectVisitor;
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTable;
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum YoungGenerationMarkingVisitationMode {
    Parallel,
    Concurrent,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationMarkingVisitorVtable<const MARKING_MODE: i32> {
    pub base: NewSpaceVisitor<YoungGenerationMarkingVisitorVtable<MARKING_MODE>>,
    /// Fixed-size hashmap that caches live bytes. Hashmap entries are evicted to
    /// the global counters on collision.
    pub live_bytes_data: ArrayMutablePage,
    pub isolate: *mut Isolate,
    pub marking_worklists_local: MarkingWorklistsLocal,
    pub ephemeron_table_list_local: WorklistLocalEphemeronHashTable128,
    pub shortcut_strings: bool,
}

impl<const MARKING_MODE: i32> YoungGenerationMarkingVisitorVtable<MARKING_MODE> {
    #[inline(always)]
    pub unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::visit_pointers_impl_compressed_object_slot(this, host, start, end);
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        Self::visit_pointers_impl(this, host, start, end);
    }

    #[inline(always)]
    pub unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        Self::visit_pointers_impl_compressed_object_slot(this, host, p, p.base.add(1));
    }

    #[inline(always)]
    pub unsafe fn visit_pointer_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        Self::visit_pointers_impl(this, host, p, p.base.add(1));
    }

    #[inline]
    pub unsafe fn marking_worklists_local(this: *mut Self) -> *mut MarkingWorklistsLocal {
        &raw mut (*this).marking_worklists_local
    }

    #[inline]
    pub unsafe fn publish_worklists(this: *mut Self) {
        MarkingWorklistsLocal::publish(&raw mut (*this).marking_worklists_local);
        WorklistLocalEphemeronHashTable128::publish(&raw mut (*this).ephemeron_table_list_local);
    }

    #[inline]
    pub unsafe fn try_mark(this: *mut Self, obj: TaggedHeapObject) -> bool {
        MarkBit::set_atomic(&mut MarkBit::from((*this).isolate, obj))
    }

    #[inline(always)]
    pub unsafe fn visit_cpp_heap_pointer(this: *mut Self, host: TaggedHeapObject, slot: CppHeapPointerSlot) {
        if MarkingWorklistsLocal::cpp_marking_state(&raw const (*this).marking_worklists_local).is_null() {
            return;
        }
        // The table is not reclaimed in the young generation, so we only need to mark
        // through to the C++ pointer.

        let handle = slot.relaxed_load_handle();
        if handle == NULL_EXTERNAL_POINTER_HANDLE {
            return;
        }
        let table = Isolate::cpp_heap_pointer_table((*this).isolate) as *const CppHeapPointerTable;
        let cpp_heap_pointer = CppHeapPointerTable::get(table, handle, ANY_CPP_HEAP_POINTER);
        if cpp_heap_pointer != 0 {
            CppMarkingState::mark_and_push(
                MarkingWorklistsLocal::cpp_marking_state(&raw const (*this).marking_worklists_local),
                cpp_heap_pointer as *mut rt::c_void,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn visit_ephemeron_hash_table(
        this: *mut Self,
        map: Tagged<Map>,
        table: Tagged<EphemeronHashTable>,
        p3: MaybeObjectSize,
    ) -> usize {
        // Register table with Minor MC, so it can take care of the weak keys later.
        // This allows to only iterate the tables' values, which are treated as strong
        // independently of whether the key is live.
        WorklistLocalEphemeronHashTable128::push(&raw mut (*this).ephemeron_table_list_local, table);
        let mut range = HashTableBase::iterate_entries(table.arrow() as *const HashTableBase);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            let value_slot =
                <TaggedArrayBase<FixedArray, Object>>::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
                    table.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_value_index(i) as u32,
                );
            Self::visit_pointer(this, table.base, value_slot);
            InternalIndex::inc(&raw mut begin);
        }
        EphemeronHashTableBodyDescriptor::size_of(map, table.base) as usize
    }

    #[inline(always)]
    pub unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        // With sticky mark-bits the host object was already marked (old).
        let mut maybe_extension = NULL_ADDRESS;
        let handle = slot.relaxed_load_handle();
        if handle != NULL_EXTERNAL_POINTER_HANDLE {
            let table = Isolate::external_pointer_table((*this).isolate);
            let space = Heap::young_external_pointer_space(Isolate::heap((*this).isolate));
            ExternalPointerTable::mark(table, space, handle, slot.base.address(), slot.tag_range());
            if slot.tag_range().eq(TagRange::new(ARRAY_BUFFER_EXTENSION_TAG)) {
                maybe_extension = ExternalPointerTable::get(table, handle, TagRange::new(ARRAY_BUFFER_EXTENSION_TAG));
            }
        }
        // Add to the remset whether the handle is null or not, as the slot could be
        // set to a non-null value before the marking pause.
        // TODO(342905179): Avoid adding null handle locations to the remset, and
        // instead make external pointer writes invoke a marking barrier.
        let slot_chunk = MutablePage::from_heap_object((*this).isolate, host);
        RememberedSet::<{ RememberedSetType::SURVIVOR_TO_EXTERNAL_POINTER as u32 }>::insert::<
            { AccessMode::ATOMIC as i32 },
            7,
            { BasicSlotSetAccessMode::ATOMIC as u8 },
            { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
        >(slot_chunk, BasePage::offset(slot_chunk as *const BasePage, slot.base.address()));
        let extension = maybe_extension as *mut ArrayBufferExtension;
        if !extension.is_null() {
            ArrayBufferExtension::young_mark(extension);
        }
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_impl(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.lt(end.base) {
            Self::visit_object_via_slot_push_to_worklist::<CompressedMaybeObjectSlot>(this, slot);
            SlotBaseCompressedMaybeObjectSlot::inc(&raw mut slot as *mut SlotBaseCompressedMaybeObjectSlot);
        }
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_impl_compressed_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.lt(end.base) {
            Self::visit_object_via_slot::<CompressedObjectSlot>(this, slot);
            SlotBaseCompressedObjectSlot::inc(&raw mut slot as *mut SlotBaseCompressedObjectSlot);
        }
    }

    #[inline(always)]
    pub unsafe fn visit_object_via_slot_push_to_worklist<TSlot: Copy>(this: *mut Self, slot: TSlot) -> bool
    where
        HeapVisitorVtable<Self>: GetObjectFilterReadOnlyAndSmiFast<TSlot>,
    {
        let optional_object = <HeapVisitorVtable<Self> as GetObjectFilterReadOnlyAndSmiFast<TSlot>>::get_object_filter_read_only_and_smi_fast(this as *const HeapVisitorVtable<Self>, slot);
        if !optional_object.to_bool() {
            return false;
        }
        let target =
            TaggedMaybeObject::from_tagged_object(*optional::<TaggedObject>::deref(&raw const optional_object));
        let mut heap_object = TaggedHeapObject::new();
        // Treat weak references as strong.
        if !target.base.get_heap_object_with_result(&raw mut heap_object) {
            return false;
        }
        if !HeapLayout::in_young_generation_heap_object(heap_object) {
            return false;
        }
        if !Self::try_mark(this, heap_object) {
            return true;
        }
        // Maps won't change in the atomic pause, so the map can be read without
        // atomics.
        // Default case: Visit via worklist.
        MarkingWorklistsLocal::push(&raw mut (*this).marking_worklists_local, heap_object);
        true
    }

    #[inline(always)]
    pub unsafe fn visit_object_via_slot<TSlot: Copy>(this: *mut Self, slot: TSlot) -> bool
    where
        HeapVisitorVtable<Self>: GetObjectFilterReadOnlyAndSmiFast_2<TSlot>,
    {
        let optional_object = <HeapVisitorVtable<Self> as GetObjectFilterReadOnlyAndSmiFast_2<TSlot>>::get_object_filter_read_only_and_smi_fast(this as *const HeapVisitorVtable<Self>, slot);
        if !optional_object.to_bool() {
            return false;
        }
        let target = *optional::<TaggedObject>::deref(&raw const optional_object);
        let mut heap_object = TaggedHeapObject::new();
        // Treat weak references as strong.
        if !target.base.get_heap_object_with_result(&raw mut heap_object) {
            return false;
        }
        if !HeapLayout::in_young_generation_heap_object(heap_object) {
            return false;
        }
        if !Self::try_mark(this, heap_object) {
            return true;
        }
        // Maps won't change in the atomic pause, so the map can be read without
        // atomics.
        // Default case: Visit via worklist.
        MarkingWorklistsLocal::push(&raw mut (*this).marking_worklists_local, heap_object);
        true
    }

    #[inline(always)]
    pub unsafe fn increment_live_bytes_cached<const N: usize>(this: *mut Self, chunk: *mut MutablePage, by: isize) {
        let hash = HashBasePage { _empty: 0 }.call(chunk as *mut BasePage) & N;
        let entry = ArrayMutablePage::index(&raw mut (*this).live_bytes_data, hash);
        if !(*entry).first.is_null() && (*entry).first != chunk {
            MutablePage::increment_live_bytes_atomically((*entry).first, (*entry).second as isize);
            (*entry).first = chunk;
            (*entry).second = 0;
        } else {
            (*entry).first = chunk;
        }
        (*entry).second = (*entry).second.wrapping_add(by as usize);
    }
}

pub const NUM_ENTRIES: usize = 128;

impl YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }> {
    pub const ENTRIES_MASK: usize = NUM_ENTRIES - 1;

    // Include the non-inl header before the rest of the headers.

    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        *(this as *mut NewSpaceVisitor<
            YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>,
        >) = NewSpaceVisitor::<
            YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>,
        >::new(Heap::isolate(heap));
        *(this as *mut *const rt::Table) =
            &raw const YOUNG_GENERATION_MARKING_VISITOR_CONCURRENT_VTABLE.0.0.slots as *const rt::Table;
        ArrayMutablePage::construct(&raw mut (*this).live_bytes_data);
        (*this).isolate = Heap::isolate(heap);
        MarkingWorklistsLocal::construct(
            &raw mut (*this).marking_worklists_local,
            MinorMarkSweepCollector::marking_worklists(Heap::minor_mark_sweep_collector(heap)),
            CppHeap::create_cpp_marking_state(CppHeap::from(Heap::cpp_heap(heap))),
        );
        (*this).ephemeron_table_list_local = WorklistLocalEphemeronHashTable128::new(
            MinorMarkSweepCollector::ephemeron_table_list(Heap::minor_mark_sweep_collector(heap)),
        );
        (*this).shortcut_strings = Heap::can_shortcut_strings_during_gc(heap, GarbageCollector::MINOR_MARK_SWEEPER);
    }

    pub unsafe fn destroy(this: *mut Self) {
        Self::publish_worklists(this);
        // Flush memory chunk live bytes. Atomics are used for incrementing the live
        // bytes counter of the page, so there is no need to defer flushing to the
        // main thread.
        for pair in rt::each(
            ArrayMutablePage::begin(&raw mut (*this).live_bytes_data).__i,
            ArrayMutablePage::end(&raw mut (*this).live_bytes_data).__i,
        ) {
            if !(*pair).first.is_null() {
                MutablePage::increment_live_bytes_atomically((*pair).first, (*pair).second as isize);
            }
        }
        WorklistLocalEphemeronHashTable128::destroy(&raw mut (*this).ephemeron_table_list_local);
        MarkingWorklistsLocal::destroy(&raw mut (*this).marking_worklists_local);
        NewSpaceVisitor::<
            YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>,
        >::destroy(
            this as *mut NewSpaceVisitor<
                YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>,
            >,
        );
    }
}

impl YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }> {
    pub const ENTRIES_MASK: usize = NUM_ENTRIES - 1;

    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        *(this as *mut NewSpaceVisitor<
            YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
        >) = NewSpaceVisitor::<
            YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
        >::new(Heap::isolate(heap));
        *(this as *mut *const rt::Table) =
            &raw const YOUNG_GENERATION_MARKING_VISITOR_PARALLEL_VTABLE.0.0.slots as *const rt::Table;
        ArrayMutablePage::construct(&raw mut (*this).live_bytes_data);
        (*this).isolate = Heap::isolate(heap);
        MarkingWorklistsLocal::construct(
            &raw mut (*this).marking_worklists_local,
            MinorMarkSweepCollector::marking_worklists(Heap::minor_mark_sweep_collector(heap)),
            CppHeap::create_cpp_marking_state(CppHeap::from(Heap::cpp_heap(heap))),
        );
        (*this).ephemeron_table_list_local = WorklistLocalEphemeronHashTable128::new(
            MinorMarkSweepCollector::ephemeron_table_list(Heap::minor_mark_sweep_collector(heap)),
        );
        (*this).shortcut_strings = Heap::can_shortcut_strings_during_gc(heap, GarbageCollector::MINOR_MARK_SWEEPER);
    }

    pub unsafe fn destroy(this: *mut Self) {
        Self::publish_worklists(this);
        // Flush memory chunk live bytes. Atomics are used for incrementing the live
        // bytes counter of the page, so there is no need to defer flushing to the
        // main thread.
        for pair in rt::each(
            ArrayMutablePage::begin(&raw mut (*this).live_bytes_data).__i,
            ArrayMutablePage::end(&raw mut (*this).live_bytes_data).__i,
        ) {
            if !(*pair).first.is_null() {
                MutablePage::increment_live_bytes_atomically((*pair).first, (*pair).second as isize);
            }
        }
        WorklistLocalEphemeronHashTable128::destroy(&raw mut (*this).ephemeron_table_list_local);
        MarkingWorklistsLocal::destroy(&raw mut (*this).marking_worklists_local);
        NewSpaceVisitor::<YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>>::destroy(this as *mut NewSpaceVisitor<YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationMarkingVisitorVtable_2<const MARKING_MODE: i32> {
    pub destroy: unsafe fn(*mut YoungGenerationMarkingVisitorVtable<MARKING_MODE>),
    pub delete: unsafe fn(*mut YoungGenerationMarkingVisitorVtable<MARKING_MODE>),
    pub visit_pointers: unsafe fn(*mut YoungGenerationMarkingVisitorVtable<MARKING_MODE>, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut YoungGenerationMarkingVisitorVtable<MARKING_MODE>, usize, usize, usize),
    pub visit_instruction_stream_pointer:
        unsafe fn(*mut YoungGenerationMarkingVisitorVtable<MARKING_MODE>, usize, usize),
    pub visit_custom_weak_pointers:
        unsafe fn(*mut YoungGenerationMarkingVisitorVtable<MARKING_MODE>, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut YoungGenerationMarkingVisitorVtable<MARKING_MODE>, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut YoungGenerationMarkingVisitorVtable<MARKING_MODE>, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut YoungGenerationMarkingVisitorVtable<MARKING_MODE>, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut YoungGenerationMarkingVisitorVtable<MARKING_MODE>, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut YoungGenerationMarkingVisitorVtable<MARKING_MODE>, usize, *mut RelocInfo),
    pub visit_embedded_pointer:
        unsafe fn(*mut YoungGenerationMarkingVisitorVtable<MARKING_MODE>, usize, *mut RelocInfo),
    pub visit_external_reference:
        unsafe fn(*mut YoungGenerationMarkingVisitorVtable<MARKING_MODE>, usize, *mut RelocInfo),
    pub visit_internal_reference:
        unsafe fn(*mut YoungGenerationMarkingVisitorVtable<MARKING_MODE>, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut YoungGenerationMarkingVisitorVtable<MARKING_MODE>, usize, *mut RelocInfo),
    pub visit_external_pointer:
        unsafe fn(*mut YoungGenerationMarkingVisitorVtable<MARKING_MODE>, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut YoungGenerationMarkingVisitorVtable<MARKING_MODE>, usize, usize),
    pub visit_trusted_pointer:
        unsafe fn(*mut YoungGenerationMarkingVisitorVtable<MARKING_MODE>, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut YoungGenerationMarkingVisitorVtable<MARKING_MODE>, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut YoungGenerationMarkingVisitorVtable<MARKING_MODE>, usize, usize),
    pub visit_trusted_pointer_table_entry:
        unsafe fn(*mut YoungGenerationMarkingVisitorVtable<MARKING_MODE>, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut YoungGenerationMarkingVisitorVtable<MARKING_MODE>, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut YoungGenerationMarkingVisitorVtable<MARKING_MODE>, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut YoungGenerationMarkingVisitorVtable<MARKING_MODE>, usize),
}

impl rt::Destroy for YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>,
    ) {
        YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>::destroy(
            this,
        )
    }
}

pub static YOUNG_GENERATION_MARKING_VISITOR_CONCURRENT_VTABLE: rt::Const<(
    rt::VTable<YoungGenerationMarkingVisitorVtable_2<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungGenerationMarkingVisitorVtable_2::<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }> {
        destroy:
            YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>::destroy,
        delete: |p0| unsafe {
            YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>::destroy(
                p0,
            );
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_pointers: |p0, p1, p2, p3| unsafe {
            YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>::visit_pointers(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_pointers_2: |p0, p1, p2, p3| unsafe {
            YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>::visit_pointers_compressed_maybe_object_slot(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor::<
                YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>,
            >::visit_instruction_stream_pointer(
                p0 as *mut NewSpaceVisitor<
                    YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>,
                >,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
            ObjectVisitor::visit_custom_weak_pointers(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_pointer: |p0, p1, p2| unsafe {
            YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>::visit_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_pointer_2: |p0, p1, p2| unsafe {
            YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>::visit_pointer_compressed_maybe_object_slot(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_custom_weak_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_custom_weak_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
            ObjectVisitor::visit_ephemeron(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_code_target: |p0, p1, p2| unsafe {
            NewSpaceVisitor::<
                YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>,
            >::visit_code_target(
                p0 as *mut NewSpaceVisitor<
                    YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>,
                >,
                rt::same_bytes(p1),
                p2,
            )
        },
        visit_embedded_pointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor::<
                YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>,
            >::visit_embedded_pointer(
                p0 as *mut NewSpaceVisitor<
                    YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>,
                >,
                rt::same_bytes(p1),
                p2,
            )
        },
        visit_external_reference: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_external_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_internal_reference: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_internal_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_off_heap_target: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_off_heap_target(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_external_pointer: |p0, p1, p2| unsafe {
            YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>::visit_external_pointer(p0, rt::same_bytes(p1), p2)
        },
        visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
            YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>::visit_cpp_heap_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
            ObjectVisitor::visit_trusted_pointer(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                p2,
                TrustedPointerMode::trusted_pointer_mode(p3),
            )
        },
        visit_protected_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_protected_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_protected_pointer_2: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_protected_pointer_protected_maybe_object_slot(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_trusted_pointer_table_entry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_js_dispatch_table_entry(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_js_dispatch_table_entry_instruction_stream(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_map_pointer: |p0, p1| unsafe {
            NewSpaceVisitor::<
                YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>,
            >::visit_map_pointer(
                p0 as *mut NewSpaceVisitor<
                    YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>,
                >,
                rt::same_bytes(p1),
            )
        },
    },
},));

impl rt::Destroy for YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
    ) {
        YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::destroy(this)
    }
}

pub static YOUNG_GENERATION_MARKING_VISITOR_PARALLEL_VTABLE: rt::Const<(
    rt::VTable<YoungGenerationMarkingVisitorVtable_2<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungGenerationMarkingVisitorVtable_2::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }> {
        destroy:
            YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::destroy,
        delete: |p0| unsafe {
            YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::destroy(
                p0,
            );
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_pointers: |p0, p1, p2, p3| unsafe {
            YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::visit_pointers(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_pointers_2: |p0, p1, p2, p3| unsafe {
            YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::visit_pointers_compressed_maybe_object_slot(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor::<
                YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
            >::visit_instruction_stream_pointer(
                p0 as *mut NewSpaceVisitor<
                    YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
                >,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
            ObjectVisitor::visit_custom_weak_pointers(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_pointer: |p0, p1, p2| unsafe {
            YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::visit_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_pointer_2: |p0, p1, p2| unsafe {
            YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::visit_pointer_compressed_maybe_object_slot(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_custom_weak_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_custom_weak_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
            ObjectVisitor::visit_ephemeron(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_code_target: |p0, p1, p2| unsafe {
            NewSpaceVisitor::<
                YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
            >::visit_code_target(
                p0 as *mut NewSpaceVisitor<
                    YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
                >,
                rt::same_bytes(p1),
                p2,
            )
        },
        visit_embedded_pointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor::<
                YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
            >::visit_embedded_pointer(
                p0 as *mut NewSpaceVisitor<
                    YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
                >,
                rt::same_bytes(p1),
                p2,
            )
        },
        visit_external_reference: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_external_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_internal_reference: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_internal_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_off_heap_target: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_off_heap_target(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_external_pointer: |p0, p1, p2| unsafe {
            YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::visit_external_pointer(p0, rt::same_bytes(p1), p2)
        },
        visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
            YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::visit_cpp_heap_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
            ObjectVisitor::visit_trusted_pointer(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                p2,
                TrustedPointerMode::trusted_pointer_mode(p3),
            )
        },
        visit_protected_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_protected_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_protected_pointer_2: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_protected_pointer_protected_maybe_object_slot(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_trusted_pointer_table_entry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_js_dispatch_table_entry(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_js_dispatch_table_entry_instruction_stream(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_map_pointer: |p0, p1| unsafe {
            NewSpaceVisitor::<
                YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
            >::visit_map_pointer(
                p0 as *mut NewSpaceVisitor<
                    YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
                >,
                rt::same_bytes(p1),
            )
        },
    },
},));

impl<const MARKING_MODE: i32> VisitPointers_2 for YoungGenerationMarkingVisitorVtable<MARKING_MODE> {
    #[inline(always)]
    unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        YoungGenerationMarkingVisitorVtable::<MARKING_MODE>::visit_pointers_compressed_maybe_object_slot(
            this, host, start, end,
        )
    }
}

impl<const MARKING_MODE: i32> VisitPointer for YoungGenerationMarkingVisitorVtable<MARKING_MODE> {
    #[inline(always)]
    unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        YoungGenerationMarkingVisitorVtable::<MARKING_MODE>::visit_pointer(this, host, p)
    }
}

impl<const MARKING_MODE: i32> VisitPointer_2 for YoungGenerationMarkingVisitorVtable<MARKING_MODE> {
    #[inline(always)]
    unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedMaybeObjectSlot) {
        YoungGenerationMarkingVisitorVtable::<MARKING_MODE>::visit_pointer_compressed_maybe_object_slot(this, host, p)
    }
}

impl Construct<Heap>
    for YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>::construct(
            this, heap,
        )
    }
}

impl Construct<Heap>
    for YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::construct(
            this, heap,
        )
    }
}

impl<const MARKING_MODE: i32> VisitCppHeapPointer for YoungGenerationMarkingVisitorVtable<MARKING_MODE> {
    #[inline(always)]
    unsafe fn visit_cpp_heap_pointer(this: *mut Self, host: TaggedHeapObject, slot: CppHeapPointerSlot) {
        YoungGenerationMarkingVisitorVtable::<MARKING_MODE>::visit_cpp_heap_pointer(this, host, slot)
    }
}

impl<const MARKING_MODE: i32> VisitExternalPointer for YoungGenerationMarkingVisitorVtable<MARKING_MODE> {
    #[inline(always)]
    unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        YoungGenerationMarkingVisitorVtable::<MARKING_MODE>::visit_external_pointer(this, host, slot)
    }
}

impl YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }> {
    #[inline(always)]
    pub unsafe fn visit_object_via_slot_in_remembered_set<TSlot: Copy>(this: *mut Self, slot: TSlot) -> bool
    where
        HeapVisitorVtable<Self>: GetObjectFilterReadOnlyAndSmiFast<TSlot>,
    {
        Self::visit_object_via_slot_push_to_worklist::<TSlot>(this, slot)
    }
}

pub trait VisitObjectViaSlotInRememberedSet<TSlot>: Sized {
    unsafe fn visit_object_via_slot_in_remembered_set(this: *mut Self, slot: TSlot) -> bool;
}

impl YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }> {
    #[inline(always)]
    pub unsafe fn visit_object_via_slot_in_remembered_set<TSlot: Copy>(this: *mut Self, slot: TSlot) -> bool
    where
        HeapVisitorVtable<Self>: GetObjectFilterReadOnlyAndSmiFast<TSlot>,
    {
        Self::visit_object_via_slot_visit_directly::<TSlot>(this, slot)
    }

    #[inline(always)]
    pub unsafe fn visit_object_via_slot_visit_directly<TSlot: Copy>(this: *mut Self, slot: TSlot) -> bool
    where
        HeapVisitorVtable<Self>: GetObjectFilterReadOnlyAndSmiFast<TSlot>,
    {
        let optional_object = <HeapVisitorVtable<Self> as GetObjectFilterReadOnlyAndSmiFast<TSlot>>::get_object_filter_read_only_and_smi_fast(this as *const HeapVisitorVtable<Self>, slot);
        if !optional_object.to_bool() {
            return false;
        }
        let target =
            TaggedMaybeObject::from_tagged_object(*optional::<TaggedObject>::deref(&raw const optional_object));
        let mut heap_object = TaggedHeapObject::new();
        // Treat weak references as strong.
        if !target.base.get_heap_object_with_result(&raw mut heap_object) {
            return false;
        }
        if !HeapLayout::in_young_generation_heap_object(heap_object) {
            return false;
        }
        if !Self::try_mark(this, heap_object) {
            return true;
        }
        // Maps won't change in the atomic pause, so the map can be read without
        // atomics.
        let map = HeapObject::map(heap_object.arrow());
        let visited_size =
            HeapVisitorVtable::<
                YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
            >::visit_map_(&raw mut (*(this as *mut NewSpaceVisitor<Self>)).base.base, map, heap_object);
        if visited_size != 0 {
            Self::increment_live_bytes_cached::<
                {
                    YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::ENTRIES_MASK
                },
            >(
                this,
                sbx_cast_ptr::<BasePage, MutablePage, CastTraitsMutablePage>(BasePage::from_heap_object_isolate(
                    (*this).isolate,
                    heap_object,
                )),
                visited_size as isize,
            );
        }
        true
    }
}

impl<TSlot: Copy> VisitObjectViaSlotInRememberedSet<TSlot>
    for YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>
where
    HeapVisitorVtable<Self>: GetObjectFilterReadOnlyAndSmiFast<TSlot>,
{
    #[inline(always)]
    unsafe fn visit_object_via_slot_in_remembered_set(this: *mut Self, slot: TSlot) -> bool {
        YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>::visit_object_via_slot_in_remembered_set::<TSlot>(this, slot)
    }
}

impl<TSlot: Copy> VisitObjectViaSlotInRememberedSet<TSlot>
    for YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>
where
    HeapVisitorVtable<Self>: GetObjectFilterReadOnlyAndSmiFast<TSlot>,
{
    #[inline(always)]
    unsafe fn visit_object_via_slot_in_remembered_set(this: *mut Self, slot: TSlot) -> bool {
        YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::visit_object_via_slot_in_remembered_set::<TSlot>(this, slot)
    }
}
