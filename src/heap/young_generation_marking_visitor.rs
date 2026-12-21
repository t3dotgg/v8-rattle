// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/young-generation-marking-visitor-inl.h, src/heap/young-generation-marking-visitor.h

use crate::include::v8_internal::{
    ARRAY_BUFFER_EXTENSION_TAG, CppHeapPointerTagRange, NULL_ADDRESS, NULL_EXTERNAL_POINTER_HANDLE,
};
use crate::include::v8_sandbox::ANY_CPP_HEAP_POINTER;
use crate::lib::array::array;
use crate::lib::optional::optional_3;
use crate::lib::utility::pair;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::globals::{AccessMode, GarbageCollector, HeapObjectReferenceType, TrustedPointerMode};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, BasicSlotSetAccessMode};
use crate::src::heap::base::worklist::WorklistLocal;
use crate::src::heap::base_page::{BasePage, HashBasePage};
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::{HeapVisitor, MaybeObjectSize, NewSpaceVisitor};
use crate::src::heap::marking::MarkBit;
use crate::src::heap::marking_worklist::MarkingWorklistsLocal;
use crate::src::heap::minor_mark_sweep::VisitObjectViaSlotInRememberedSet;
use crate::src::heap::mutable_page::{CastTraitsMutablePage, MutablePage, RememberedSetType};
use crate::src::heap::remembered_set::RememberedSet;
use crate::src::objects::casting::sbx_cast_ptr;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::hash_table::{EphemeronHashTable, EphemeronHashTableShape, ObjectHashTableBase};
use crate::src::objects::js_array_buffer::ArrayBufferExtension;
use crate::src::objects::map::Map;
use crate::src::objects::objects_body_descriptors::EphemeronHashTableBodyDescriptor;
use crate::src::objects::slots::{CppHeapPointerSlot, ExternalPointerSlot, SLOT_DATA_SIZE_U32, TrustedPointerSlot};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::MaybeObject;
use crate::src::objects::visitors::ObjectVisitor;
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::concurrent_marking::Construct;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum YoungGenerationMarkingVisitationMode {
    Parallel,
    Concurrent,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationMarkingVisitor<const MARKING_MODE: i32> {
    pub base: NewSpaceVisitor<YoungGenerationMarkingVisitor<MARKING_MODE>>,
    /// Fixed-size hashmap that caches live bytes. Hashmap entries are evicted to
    /// the global counters on collision.
    pub live_bytes_data: array<pair<Ptr<MutablePage>, usize>, 128>,
    pub isolate: Ptr<Isolate>,
    pub marking_worklists_local: MarkingWorklistsLocal,
    pub ephemeron_table_list_local: WorklistLocal<Tagged<EphemeronHashTable>, 128>,
    pub shortcut_strings: bool,
}

rt::derives!([const MARKING_MODE: i32] YoungGenerationMarkingVisitor<MARKING_MODE>, base: NewSpaceVisitor<YoungGenerationMarkingVisitor<MARKING_MODE>>);

impl<const MARKING_MODE: i32> YoungGenerationMarkingVisitor<MARKING_MODE> {
    #[inline(always)]
    pub unsafe fn visit_pointers(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        self.visit_pointers_impl_compressed_object_slot(host, start, end);
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        self.visit_pointers_impl(host, start, end);
    }

    #[inline(always)]
    pub unsafe fn visit_pointer(&self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        self.visit_pointers_impl_compressed_object_slot(host, p, p.add(1));
    }

    #[inline(always)]
    pub unsafe fn visit_pointer_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        self.visit_pointers_impl(host, p, p.add(1));
    }

    #[inline]
    pub unsafe fn marking_worklists_local(&self) -> Ptr<MarkingWorklistsLocal> { self.marking_worklists_local.p() }

    #[inline]
    pub unsafe fn publish_worklists(&self) {
        self.marking_worklists_local.publish();
        self.ephemeron_table_list_local.publish();
    }

    #[inline]
    pub unsafe fn try_mark(&self, obj: TaggedHeapObject) -> bool {
        MarkBit::set_atomic(Ptr::to(&mut MarkBit::from(self.isolate, obj)).raw())
    }

    pub unsafe fn destroy(&self) {
        self.publish_worklists();
        // Flush memory chunk live bytes. Atomics are used for incrementing the live
        // bytes counter of the page, so there is no need to defer flushing to the
        // main thread.
        for pair in rt::each(self.live_bytes_data.begin_mut().__i, self.live_bytes_data.end_mut().__i) {
            if !pair.first.is_null() {
                pair.first.increment_live_bytes_atomically(pair.second as isize);
            }
        }
        self.ephemeron_table_list_local.destroy();
        self.marking_worklists_local.destroy();
        NewSpaceVisitor::<YoungGenerationMarkingVisitor<MARKING_MODE>>::destroy(self);
    }

    #[inline(always)]
    pub unsafe fn visit_cpp_heap_pointer(&self, host: TaggedHeapObject, slot: CppHeapPointerSlot) {
        if self.marking_worklists_local.cpp_marking_state().is_null() {
            return;
        }
        // The table is not reclaimed in the young generation, so we only need to mark
        // through to the C++ pointer.

        let handle = slot.relaxed_load_handle();
        if handle == NULL_EXTERNAL_POINTER_HANDLE {
            return;
        }
        let table = self.isolate.cpp_heap_pointer_table();
        let cpp_heap_pointer = table.get(handle, ANY_CPP_HEAP_POINTER);
        if cpp_heap_pointer != 0 {
            self.marking_worklists_local
                .cpp_marking_state()
                .mark_and_push(Ptr::new(cpp_heap_pointer as *mut rt::c_void));
        }
    }

    #[inline(always)]
    pub unsafe fn visit_ephemeron_hash_table(
        &self,
        map: Tagged<Map>,
        table: Tagged<EphemeronHashTable>,
        p3: MaybeObjectSize,
    ) -> usize {
        // Register table with Minor MC, so it can take care of the weak keys later.
        // This allows to only iterate the tables' values, which are treated as strong
        // independently of whether the key is live.
        self.ephemeron_table_list_local.push(table);
        let range = table.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            let value_slot = table
                .raw_field_of_element_at(
                    ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_value_index(i) as u32,
                );
            self.visit_pointer(table.base, value_slot);
            begin.inc();
        }
        EphemeronHashTableBodyDescriptor::size_of(map, table.base) as usize
    }

    #[inline(always)]
    pub unsafe fn visit_external_pointer(&self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        // With sticky mark-bits the host object was already marked (old).
        // DCHECK_IMPLIES(!v8_flags.sticky_mark_bits, HeapLayout::in_young_generation(host));
        // DCHECK(!slot.tag_range().is_empty());
        // DCHECK(!is_shared_external_pointer_type(slot.tag_range()));
        let mut maybe_extension = NULL_ADDRESS;
        let handle = slot.relaxed_load_handle();
        if handle != NULL_EXTERNAL_POINTER_HANDLE {
            let table = self.isolate.external_pointer_table();
            let space = self.isolate.heap_mut().young_external_pointer_space();
            table.mark(space, handle, slot.address(), slot.tag_range());
            if slot.tag_range().eq(CppHeapPointerTagRange::new(ARRAY_BUFFER_EXTENSION_TAG)) {
                maybe_extension = table.get(handle, CppHeapPointerTagRange::new(ARRAY_BUFFER_EXTENSION_TAG));
            }
        }
        // Add to the remset whether the handle is null or not, as the slot could be
        // set to a non-null value before the marking pause.
        // TODO(342905179): Avoid adding null handle locations to the remset, and
        // instead make external pointer writes invoke a marking barrier.
        let slot_chunk = MutablePage::from_heap_object(self.isolate, host);
        RememberedSet::<{ RememberedSetType::SURVIVOR_TO_EXTERNAL_POINTER as u32 }>::insert::<
            { AccessMode::ATOMIC as i32 },
            { BasicSlotSetAccessMode::ATOMIC as u8 },
            { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
        >(slot_chunk, (*slot_chunk).offset(slot.address()));
        let extension = Ptr::new(maybe_extension as *mut ArrayBufferExtension);
        if !extension.is_null() {
            extension.young_mark();
        }
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_impl(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.lt(end.base) {
            self.visit_object_via_slot_push_to_worklist(slot);
            slot.inc::<{ SLOT_DATA_SIZE_U32 }>();
        }
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_impl_compressed_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut slot = start;
        while slot.lt(end.base) {
            self.visit_object_via_slot(slot);
            slot.inc::<{ SLOT_DATA_SIZE_U32 }>();
        }
    }

    #[inline(always)]
    pub unsafe fn visit_object_via_slot_push_to_worklist<TSlot: Copy>(&self, slot: TSlot) -> bool
    where
        HeapVisitor<Self>: GetObjectFilterReadOnlyAndSmiFast<TSlot>,
    {
        let optional_object =
            <HeapVisitor<Self> as GetObjectFilterReadOnlyAndSmiFast<TSlot>>::get_object_filter_read_only_and_smi_fast(
                self, slot,
            );
        if !optional_object.to_bool() {
            return false;
        }
        let target =
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_object(
                *optional_object.deref(),
            );
        let mut heap_object = TaggedHeapObject::new();
        // Treat weak references as strong.
        if !target.get_heap_object_with_result_weak(heap_object.p()) {
            return false;
        }
        if !HeapLayout::in_young_generation_heap_object(heap_object) {
            return false;
        }
        if !self.try_mark(heap_object) {
            return true;
        }
        // Maps won't change in the atomic pause, so the map can be read without
        // atomics.
        // Default case: Visit via worklist.
        self.marking_worklists_local.push(heap_object);
        true
    }

    #[inline(always)]
    pub unsafe fn visit_object_via_slot<TSlot: Copy>(&self, slot: TSlot) -> bool
    where
        HeapVisitor<Self>: GetObjectFilterReadOnlyAndSmiFastCompressedObjectSlot<TSlot>,
    {
        let optional_object = <HeapVisitor<Self> as GetObjectFilterReadOnlyAndSmiFastCompressedObjectSlot<TSlot>>::get_object_filter_read_only_and_smi_fast(self, slot);
        if !optional_object.to_bool() {
            return false;
        }
        let target = *optional_object.deref();
        let mut heap_object = TaggedHeapObject::new();
        // Treat weak references as strong.
        if !target.get_heap_object_with_result_strong(heap_object.p()) {
            return false;
        }
        if !HeapLayout::in_young_generation_heap_object(heap_object) {
            return false;
        }
        if !self.try_mark(heap_object) {
            return true;
        }
        // Maps won't change in the atomic pause, so the map can be read without
        // atomics.
        // Default case: Visit via worklist.
        self.marking_worklists_local.push(heap_object);
        true
    }

    #[inline(always)]
    pub unsafe fn increment_live_bytes_cached<const N: usize>(&self, chunk: Ptr<MutablePage>, by: isize) {
        // DCHECK_IMPLIES(V8_COMPRESS_POINTERS_8GB_BOOL, is_aligned(by, OBJECT_ALIGNMENT8_GB_HEAP));
        let hash = HashBasePage { _empty: 0 }.call(chunk.cast()) & N;
        let entry = self.live_bytes_data.index_mut(hash);
        if !entry.first.is_null() && entry.first != chunk {
            entry.first.increment_live_bytes_atomically(entry.second as isize);
            entry.m().first = chunk;
            entry.m().second = 0;
        } else {
            entry.m().first = chunk;
        }
        entry.m().second = entry.second.wrapping_add(by as usize);
    }
}

pub const NUM_ENTRIES: usize = 128;

impl YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }> {
    pub const ENTRIES_MASK_CONCURRENT: usize = NUM_ENTRIES - 1;

    // Include the non-inl header before the rest of the headers.

    pub unsafe fn construct_from_concurrent(&self, heap: Ptr<Heap>) {
        *self.p().cast::<NewSpaceVisitor<YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>>>().m() = NewSpaceVisitor::<YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>>::from_young_generation_marking_visitor_concurrent(heap.isolate());
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(YOUNG_GENERATION_MARKING_VISITOR_CONCURRENT_VTABLE));
        self.live_bytes_data.construct();
        self.m().isolate = heap.isolate();
        self.marking_worklists_local.construct(
            heap.minor_mark_sweep_collector().marking_worklists(),
            CppHeap::from(heap.cpp_heap()).create_cpp_marking_state(),
        );
        self.m().ephemeron_table_list_local =
            WorklistLocal::new(heap.minor_mark_sweep_collector().ephemeron_table_list());
        self.m().shortcut_strings = heap.can_shortcut_strings_during_gc(GarbageCollector::MINOR_MARK_SWEEPER);
    }
}

impl YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }> {
    pub const ENTRIES_MASK_PARALLEL: usize = NUM_ENTRIES - 1;

    pub unsafe fn construct_from_parallel(&self, heap: Ptr<Heap>) {
        *self.p().cast::<NewSpaceVisitor<YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>>>().m() = NewSpaceVisitor::<YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>>::from_young_generation_marking_visitor_parallel(heap.isolate());
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(YOUNG_GENERATION_MARKING_VISITOR_PARALLEL_VTABLE));
        self.live_bytes_data.construct();
        self.m().isolate = heap.isolate();
        self.marking_worklists_local.construct(
            heap.minor_mark_sweep_collector().marking_worklists(),
            CppHeap::from(heap.cpp_heap()).create_cpp_marking_state(),
        );
        self.m().ephemeron_table_list_local =
            WorklistLocal::new(heap.minor_mark_sweep_collector().ephemeron_table_list());
        self.m().shortcut_strings = heap.can_shortcut_strings_during_gc(GarbageCollector::MINOR_MARK_SWEEPER);
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>>>()).delete)(self.p().raw())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationMarkingVisitorVtable<const MARKING_MODE: i32> {
    pub destroy: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>),
    pub delete: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>),
    pub visit_pointers: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, usize),
    pub visit_trusted_pointer:
        unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, usize),
    pub visit_trusted_pointer_table_entry:
        unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut YoungGenerationMarkingVisitor<MARKING_MODE>, usize),
}

impl<const MARKING_MODE: i32> rt::Destroy for YoungGenerationMarkingVisitor<MARKING_MODE> {
    #[inline(always)]
    unsafe fn destroy(this: *mut YoungGenerationMarkingVisitor<MARKING_MODE>) {
        YoungGenerationMarkingVisitor::<MARKING_MODE>::destroy(&*this)
    }
}

pub static YOUNG_GENERATION_MARKING_VISITOR_CONCURRENT_VTABLE: rt::Const<(
    rt::VTable<YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_pointers: |p0, p1, p2, p3| unsafe {
            (*p0).visit_pointers(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_pointers_2: |p0, p1, p2, p3| unsafe {
            (*p0).visit_pointers_compressed_maybe_object_slot(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
            Ptr::new(
                p0 as *mut NewSpaceVisitor<
                    YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>,
                >,
            )
            .visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointers(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_pointer: |p0, p1, p2| unsafe { (*p0).visit_pointer(rt::same_bytes(p1), rt::same_bytes(p2)) },
        visit_pointer_2: |p0, p1, p2| unsafe {
            (*p0).visit_pointer_compressed_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_custom_weak_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_ephemeron(
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_code_target: |p0, p1, p2| unsafe {
            Ptr::new(
                p0 as *mut NewSpaceVisitor<
                    YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>,
                >,
            )
            .visit_code_target(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_embedded_pointer: |p0, p1, p2| unsafe {
            Ptr::new(
                p0 as *mut NewSpaceVisitor<
                    YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>,
                >,
            )
            .visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_external_reference: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_external_reference(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_internal_reference: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_internal_reference(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_off_heap_target: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_off_heap_target(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_external_pointer: |p0, p1, p2| unsafe { (*p0).visit_external_pointer(rt::same_bytes(p1), p2) },
        visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
            (*p0).visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer(
                rt::same_bytes(p1),
                p2,
                TrustedPointerMode::from_raw(p3),
            )
        },
        visit_protected_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_protected_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_protected_pointer_2: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor)
                .visit_protected_pointer_protected_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer_table_entry(rt::same_bytes(p1), p2)
        },
        visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor)
                .visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_map_pointer: |p0, p1| unsafe {
            Ptr::new(
                p0 as *mut NewSpaceVisitor<
                    YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>,
                >,
            )
            .visit_map_pointer(rt::same_bytes(p1))
        },
    },
},));

pub static YOUNG_GENERATION_MARKING_VISITOR_PARALLEL_VTABLE: rt::Const<(
    rt::VTable<YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_pointers: |p0, p1, p2, p3| unsafe {
            (*p0).visit_pointers(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_pointers_2: |p0, p1, p2, p3| unsafe {
            (*p0).visit_pointers_compressed_maybe_object_slot(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
            Ptr::new(
                p0 as *mut NewSpaceVisitor<
                    YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
                >,
            )
            .visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointers(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_pointer: |p0, p1, p2| unsafe { (*p0).visit_pointer(rt::same_bytes(p1), rt::same_bytes(p2)) },
        visit_pointer_2: |p0, p1, p2| unsafe {
            (*p0).visit_pointer_compressed_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_custom_weak_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_ephemeron(
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_code_target: |p0, p1, p2| unsafe {
            Ptr::new(
                p0 as *mut NewSpaceVisitor<
                    YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
                >,
            )
            .visit_code_target(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_embedded_pointer: |p0, p1, p2| unsafe {
            Ptr::new(
                p0 as *mut NewSpaceVisitor<
                    YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
                >,
            )
            .visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_external_reference: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_external_reference(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_internal_reference: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_internal_reference(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_off_heap_target: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_off_heap_target(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_external_pointer: |p0, p1, p2| unsafe { (*p0).visit_external_pointer(rt::same_bytes(p1), p2) },
        visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
            (*p0).visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer(
                rt::same_bytes(p1),
                p2,
                TrustedPointerMode::from_raw(p3),
            )
        },
        visit_protected_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_protected_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_protected_pointer_2: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor)
                .visit_protected_pointer_protected_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer_table_entry(rt::same_bytes(p1), p2)
        },
        visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor)
                .visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_map_pointer: |p0, p1| unsafe {
            Ptr::new(
                p0 as *mut NewSpaceVisitor<
                    YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
                >,
            )
            .visit_map_pointer(rt::same_bytes(p1))
        },
    },
},));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }> as Construct: construct(&self, heap: Ptr<Heap>) = Self::construct_from_concurrent);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }> as Construct: construct(&self, heap: Ptr<Heap>) = Self::construct_from_parallel);

impl YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }> {
    #[inline(always)]
    pub unsafe fn visit_object_via_slot_in_remembered_set<TSlot: Copy>(&self, slot: TSlot) -> bool
    where
        HeapVisitor<Self>: GetObjectFilterReadOnlyAndSmiFast<TSlot>,
    {
        self.visit_object_via_slot_push_to_worklist::<TSlot>(slot)
    }
}

impl YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }> {
    #[inline(always)]
    pub unsafe fn visit_object_via_slot_in_remembered_set_2<TSlot: Copy>(&self, slot: TSlot) -> bool
    where
        HeapVisitor<Self>: GetObjectFilterReadOnlyAndSmiFast<TSlot>,
    {
        self.visit_object_via_slot_visit_directly(slot)
    }

    #[inline(always)]
    pub unsafe fn visit_object_via_slot_visit_directly<TSlot: Copy>(&self, slot: TSlot) -> bool
    where
        HeapVisitor<Self>: GetObjectFilterReadOnlyAndSmiFast<TSlot>,
    {
        let optional_object =
            <HeapVisitor<Self> as GetObjectFilterReadOnlyAndSmiFast<TSlot>>::get_object_filter_read_only_and_smi_fast(
                self, slot,
            );
        if !optional_object.to_bool() {
            return false;
        }
        let target =
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_object(
                *optional_object.deref(),
            );
        let mut heap_object = TaggedHeapObject::new();
        // Treat weak references as strong.
        if !target.get_heap_object_with_result_weak(heap_object.p()) {
            return false;
        }
        if !HeapLayout::in_young_generation_heap_object(heap_object) {
            return false;
        }
        if !self.try_mark(heap_object) {
            return true;
        }
        // Maps won't change in the atomic pause, so the map can be read without
        // atomics.
        let map = heap_object.map();
        let visited_size = self.visit_map_young_generation_marking_visitor_parallel(map, heap_object);
        if visited_size != 0 {
            self.increment_live_bytes_cached::<{ YoungGenerationMarkingVisitor::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::ENTRIES_MASK_PARALLEL }>(sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(BasePage::from_heap_object_isolate(self.isolate, heap_object)), visited_size as isize);
        }
        true
    }
}

impl<TSlot: Copy> VisitObjectViaSlotInRememberedSet<TSlot>
    for YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>
where
    HeapVisitor<Self>: GetObjectFilterReadOnlyAndSmiFast<TSlot>,
{
    #[inline(always)]
    unsafe fn visit_object_via_slot_in_remembered_set(&self, slot: TSlot) -> bool {
        YoungGenerationMarkingVisitor::<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>::visit_object_via_slot_in_remembered_set::<TSlot>(self, slot)
    }
}

impl<TSlot: Copy> VisitObjectViaSlotInRememberedSet<TSlot>
    for YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>
where
    HeapVisitor<Self>: GetObjectFilterReadOnlyAndSmiFast<TSlot>,
{
    #[inline(always)]
    unsafe fn visit_object_via_slot_in_remembered_set(&self, slot: TSlot) -> bool {
        YoungGenerationMarkingVisitor::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::visit_object_via_slot_in_remembered_set_2::<TSlot>(self, slot)
    }
}

pub trait GetObjectFilterReadOnlyAndSmiFast<TSlot>: Sized {
    unsafe fn get_object_filter_read_only_and_smi_fast(&self, slot: TSlot) -> optional_3<TaggedObject>;
}

pub trait GetObjectFilterReadOnlyAndSmiFastCompressedObjectSlot<TSlot>: Sized {
    unsafe fn get_object_filter_read_only_and_smi_fast(&self, slot: TSlot) -> optional_3<TaggedObject>;
}
