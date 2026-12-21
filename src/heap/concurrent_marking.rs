// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/concurrent-marking.cc, src/heap/concurrent-marking.h

use crate::include::v8_internal::KB;
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::array::array;
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicBool, MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl,
    atomic,
};
use crate::lib::functional::HashPtr;
use crate::lib::memory::{default_delete, make_unique, unique_ptr};
use crate::lib::optional::optional_2;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_13_VALUE, SOURCE_LOCATION_IMPL_563_VALUE, source_location};
use crate::lib::string_view::string_view;
use crate::lib::utility::PairMutablePage;
use crate::lib::vector::VectorTaskState;
use crate::src::base::atomic_utils::{AsAtomicImplCastHelper, AsAtomicWord};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::check;
use crate::src::base::synchronization_point_support::{synchronization_point, synchronization_point_test_only};
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::globals::{
    ACQUIRE_LOAD, CodeFlushMode, GarbageCollector, HeapObjectReferenceType, PtrComprCageBase, TAGGED_SIZE, ThreadKind,
    TrustedPointerMode,
};
use crate::src::copies::lib::memory::make_unique_task_state;
use crate::src::copies::lib::optional::eq_value_garbage_collector;
use crate::src::execution::isolate::SetCurrentIsolateScope;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::base::cached_unordered_map::CachedUnorderedMapMutablePage;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::gc_tracer::{GCTracerScope, ScopeId};
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_visitor::MaybeObjectSize;
use crate::src::heap::mark_compact::{MarkCompactCollector, RecordSlot};
use crate::src::heap::marking::MarkingHelper;
use crate::src::heap::marking_visitor::{FullMarkingVisitorBase, MarkingVisitorBase};
use crate::src::heap::marking_worklist::{MarkingWorklists, MarkingWorklistsLocal};
use crate::src::heap::memory_measurement::{NativeContextInferrer, NativeContextStats};
use crate::src::heap::minor_mark_sweep::YoungGenerationRememberedSetsMarkingWorklistLocal;
use crate::src::heap::mutable_page::{CastTraitsMutablePage, MutablePage, RememberedSetType};
use crate::src::heap::pending_allocations::YoungPendingAllocationsSnapshot;
use crate::src::heap::remembered_set::RememberedSet;
use crate::src::heap::slot_set::TypedSlots;
use crate::src::heap::weak_object_worklists::{Ephemeron, WeakObjects, WeakObjectsLocal};
use crate::src::heap::young_generation_marking_visitor::{
    YoungGenerationMarkingVisitationMode, YoungGenerationMarkingVisitor,
};
use crate::src::init::v8::V8;
use crate::src::objects::casting::sbx_cast_ptr;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::is_free_space_or_filler_map;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::map::{Map, VisitorId};
use crate::src::objects::objects_body_descriptors::{
    FIXED_BODY_DESCRIPTOR_SIZE_20, FixedBodyDescriptor, FixedRangeBodyDescriptor,
};
use crate::src::objects::slots::{ExternalPointerSlot, TrustedPointerSlot};
use crate::src::objects::string::{ConsString, SlicedString};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::MaybeObject;
use crate::src::objects::visitors::ObjectVisitor;
use crate::src::utils::utils::TimedScope;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyTypedSlots;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::ne_3;
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::heap_visitor::HeapVisitor;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::minor_mark_sweep::VisitObjectViaSlotInRememberedSet;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::compressed_slots::CompressedMaybeObjectSlot;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::slots::FullMaybeObjectSlot;
#[cfg(feature = "dchecks")]
use crate::{
    src::common::globals::OBJECT_ALIGNMENT8_GB_HEAP, src::copies::base::macros::is_aligned_isize_isize,
    src::heap::heap_layout::HeapLayout,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarking {
    pub job_handle: unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub heap: Ptr<Heap>,
    pub garbage_collector: optional_2<GarbageCollector>,
    pub marking_worklists: Ptr<MarkingWorklists>,
    pub weak_objects: Ptr<WeakObjects>,
    pub task_state: VectorTaskState,
    pub total_marked_bytes: atomic<usize, __atomic_base<usize>>,
    pub another_ephemeron_iteration: AtomicBool,
    pub current_job_trace_id: optional_2<usize>,
    pub minor_marking_state: unique_ptr<MinorMarkingState, default_delete<MinorMarkingState>>,
    pub estimate_concurrency: atomic<usize, __atomic_base<usize>>,
}

impl ConcurrentMarking {
    #[inline]
    pub unsafe fn set_another_ephemeron_iteration(&self, another_ephemeron_iteration: bool) {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
            &self.another_ephemeron_iteration,
            another_ephemeron_iteration,
            MEMORY_ORDER_SEQ_CST,
        );
    }

    #[inline]
    pub unsafe fn another_ephemeron_iteration(&self) -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(
            &self.another_ephemeron_iteration,
            MEMORY_ORDER_SEQ_CST,
        )
    }

    #[inline]
    pub unsafe fn fetch_and_reset_concurrency_estimate(&self) -> usize {
        let estimate = self.estimate_concurrency.exchange(0, MEMORY_ORDER_RELAXED);
        if estimate != 0 { estimate } else { 1 }
    }
}

/// This class caches page live bytes during concurrent marking. This
/// avoids costly CAS operations on MutablePage::live_byte_count for
/// each traced object.
///
/// Page live bytes are cached in a fixed-size hash map. In the case of
/// collisions the existing entry is simply written back to
/// MutablePage::live_byte_count with a CAS. Afterwards it can be
/// replaced with the new entry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryChunkLiveBytesMap {
    pub map: array<MemoryChunkLiveBytesMapEntry, 32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryChunkLiveBytesMapEntry {
    pub page: Ptr<MutablePage>,
    pub live_bytes: isize,
}

impl MemoryChunkLiveBytesMap {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().map = array::<MemoryChunkLiveBytesMapEntry, 32> {
            __elems: [MemoryChunkLiveBytesMapEntry { page: Ptr::null(), live_bytes: 0 }; 32],
        };
    }

    pub const TABLE_SIZE: usize = 32;

    #[inline]
    pub unsafe fn lookup_entry(&self, page: Ptr<MutablePage>) -> Ptr<MemoryChunkLiveBytesMapEntry> {
        let hash = HashPtr::<Ptr<MutablePage>> { _empty: 0, _of: PhantomData }.call(page);
        const { assert!(Self::TABLE_SIZE > 0 && (Self::TABLE_SIZE & (Self::TABLE_SIZE - 1)) == 0) };
        self.map.index_mut(hash % Self::TABLE_SIZE)
    }

    pub unsafe fn increment(&self, page: Ptr<MutablePage>, bytes: isize) {
        let entry = self.lookup_entry(page);
        if entry.page == page {
            entry.m().live_bytes = entry.live_bytes.wrapping_add(bytes);
        } else if entry.page.is_null() {
            entry.m().page = page;
            entry.m().live_bytes = bytes;
        } else {
            // Write back the existing entry.
            entry.page.increment_live_bytes_atomically(entry.live_bytes);
            // Now just replace it with the new entry.
            entry.m().page = page;
            entry.m().live_bytes = bytes;
        }
    }

    pub unsafe fn erase(&self, page: Ptr<MutablePage>) {
        let entry = self.lookup_entry(page);
        if entry.page == page {
            entry.m().page = Ptr::null();
            entry.m().live_bytes = 0;
        }
    }

    pub unsafe fn flush_and_clear(&self) {
        for entry in rt::each(self.map.begin_mut().__i, self.map.end_mut().__i) {
            if !entry.page.is_null() {
                entry.page.increment_live_bytes_atomically(entry.live_bytes);
                entry.m().page = Ptr::null();
                entry.m().live_bytes = 0;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingVisitor {
    pub base: FullMarkingVisitorBase<ConcurrentMarkingVisitor>,
    pub memory_chunk_live_bytes_map: Ptr<MemoryChunkLiveBytesMap>,
    pub memory_chunk_typed_slots_map: Ptr<CachedUnorderedMapMutablePage>,
}

rt::derives!(ConcurrentMarkingVisitor, base: FullMarkingVisitorBase<ConcurrentMarkingVisitor>);

impl ConcurrentMarkingVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { FullMarkingVisitorBase::<Self>::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        local_marking_worklists: Ptr<MarkingWorklistsLocal>,
        local_weak_objects: Ptr<WeakObjectsLocal>,
        heap: Ptr<Heap>,
        mark_compact_epoch: u32,
        code_flush_mode: EnumSet<CodeFlushMode>,
        should_keep_ages_unchanged: bool,
        code_flushing_increase: u16,
        memory_chunk_live_bytes_map: Ptr<MemoryChunkLiveBytesMap>,
        memory_chunk_typed_slots_map: Ptr<CachedUnorderedMapMutablePage>,
    ) {
        FullMarkingVisitorBase::<Self>::construct(
            self,
            local_marking_worklists,
            local_weak_objects,
            heap,
            mark_compact_epoch,
            code_flush_mode,
            should_keep_ages_unchanged,
            code_flushing_increase,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONCURRENT_MARKING_VISITOR_VTABLE));
        self.m().memory_chunk_live_bytes_map = memory_chunk_live_bytes_map;
        self.m().memory_chunk_typed_slots_map = memory_chunk_typed_slots_map;
    }

    /// Implements ephemeron semantics: Marks value if key is already reachable.
    /// Returns true if value was actually marked.
    #[inline]
    pub unsafe fn process_ephemeron(&self, key: TaggedHeapObject, value: TaggedHeapObject) -> bool {
        if self.marking_state().is_marked(key) {
            let target_worklist = MarkingHelper::should_mark_object(self.heap, value);
            // DCHECK(target_worklist.has_value());
            if self.mark_object(key, value, *target_worklist.value()) {
                return true;
            }
        } else if self.marking_state().is_unmarked(value) {
            self.local_weak_objects.next_ephemerons_local.push(Ephemeron { key, value });
        }
        false
    }

    #[inline]
    pub unsafe fn record_slot<TSlot: Copy, const RECORD_YOUNG: u8, const N: bool>(
        &self,
        object: TaggedHeapObject,
        slot: TSlot,
        target: TaggedHeapObject,
    ) where
        MarkCompactCollector: RecordSlot<TSlot, RECORD_YOUNG, N>,
    {
        MarkCompactCollector::record_slot::<TSlot, RECORD_YOUNG, N>(object, slot, target);
    }

    /// The main thread may turn such a string into an external string, whose fields
    /// aren't tagged, at any time. That is rare, but these strings are frequent and
    /// often lie next to each other. The threads would spend their time on waiting
    /// for the lock of the same page. So this reads the fields without a lock, and
    /// then checks that nothing had changed.
    #[inline(always)]
    pub unsafe fn visit_indirect_string<T: Copy>(&self, map: Tagged<Map>, string: Tagged<T>) -> usize {
        let values = array::<TaggedObject, 2>::new();
        let start = string.arrow().cast::<HeapObject>().raw_field(FixedRangeBodyDescriptor::<12, 20>::START_OFFSET);
        for i in 0..NUM_FIELDS {
            *values.index_mut(i as usize).m() = start.add(i as u32).acquire_load();
        }
        if self.heap.is_layout_changing(string.base)
            || string.arrow().cast::<HeapObject>().map_with_tag(ACQUIRE_LOAD).base.base.ne(map.base.base)
        {
            return self.visit_string_locked::<T>(string);
        }
        self.visit_map_pointer_if_needed::<{ VisitorId::VisitConsString as u32 }>(string.base);
        let mut has_slots_to_record = false;
        for value in rt::values(values.begin_mut().__i, values.end_mut().__i) {
            let mut heap_object = TaggedHeapObject::new();
            if !value.get_heap_object_with_result_strong(heap_object.p()) {
                continue;
            }
            let target_worklist = MarkingHelper::should_mark_object(self.heap, heap_object);
            if !target_worklist.to_bool() {
                continue;
            }
            self.mark_object(string.base, heap_object, *target_worklist.value());
            has_slots_to_record |= MarkCompactCollector::is_on_evacuation_candidate(TaggedUnion::<
                MaybeObject,
                TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
            >::from_tagged_heap_object(
                heap_object
            ));
        }
        // The string may have changed since the check above. Only with the lock, the
        // main thread can't have removed the slots of the string already.
        if has_slots_to_record {
            return self.visit_string_locked::<T>(string);
        }
        FixedBodyDescriptor::<12, 20, 20>::size_of::<{ FIXED_BODY_DESCRIPTOR_SIZE_20 }>(map, string.base) as usize
    }

    #[inline]
    pub unsafe fn increment_live_bytes_cached(&self, chunk: Ptr<MutablePage>, by: isize) {
        rt::dcheck!(!false || is_aligned_isize_isize(by, OBJECT_ALIGNMENT8_GB_HEAP));
        self.memory_chunk_live_bytes_map.increment(chunk, by);
    }

    #[inline(always)]
    pub unsafe fn visit_cons_string(&self, map: Tagged<Map>, string: Tagged<ConsString>, p3: MaybeObjectSize) -> usize {
        self.visit_indirect_string(map, string)
    }

    #[inline(always)]
    pub unsafe fn visit_sliced_string(
        &self,
        map: Tagged<Map>,
        string: Tagged<SlicedString>,
        p3: MaybeObjectSize,
    ) -> usize {
        self.visit_indirect_string(map, string)
    }
}

pub const NUM_FIELDS: i32 =
    (FixedRangeBodyDescriptor::<12, 20>::END_OFFSET - FixedRangeBodyDescriptor::<12, 20>::START_OFFSET) / TAGGED_SIZE;

impl ConcurrentMarkingVisitor {
    #[inline]
    pub unsafe fn record_reloc_slot(
        &self,
        host: Tagged<InstructionStream>,
        rinfo: Ptr<RelocInfo>,
        target: TaggedHeapObject,
    ) {
        if !MarkCompactCollector::should_record_reloc_slot(host, rinfo, target) {
            return;
        }
        let info = MarkCompactCollector::process_reloc_info(host, rinfo, target);
        let typed_slots = self.memory_chunk_typed_slots_map.index(info.page_metadata.p());
        if !typed_slots.to_bool() {
            typed_slots.reset::<(), (), (), ()>(rt::new_at(
                rt::operator_new(size_of::<TypedSlots>()).cast::<TypedSlots>(),
                TypedSlots::new(),
            ));
        }
        typed_slots.insert(info.slot_type, info.offset);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingVisitorVtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingVisitor),
    pub delete: unsafe fn(*mut ConcurrentMarkingVisitor),
    pub visit_pointers: unsafe fn(*mut ConcurrentMarkingVisitor, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut ConcurrentMarkingVisitor, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut ConcurrentMarkingVisitor, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut ConcurrentMarkingVisitor, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut ConcurrentMarkingVisitor, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut ConcurrentMarkingVisitor, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut ConcurrentMarkingVisitor, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut ConcurrentMarkingVisitor, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut ConcurrentMarkingVisitor, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut ConcurrentMarkingVisitor, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut ConcurrentMarkingVisitor, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut ConcurrentMarkingVisitor, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut ConcurrentMarkingVisitor, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut ConcurrentMarkingVisitor, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut ConcurrentMarkingVisitor, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut ConcurrentMarkingVisitor, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut ConcurrentMarkingVisitor, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut ConcurrentMarkingVisitor, usize, usize),
    pub visit_trusted_pointer_table_entry: unsafe fn(*mut ConcurrentMarkingVisitor, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut ConcurrentMarkingVisitor, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut ConcurrentMarkingVisitor, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut ConcurrentMarkingVisitor, usize),
}

pub static CONCURRENT_MARKING_VISITOR_VTABLE: rt::Const<(rt::VTable<ConcurrentMarkingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConcurrentMarkingVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>).visit_pointers(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                    .visit_pointers_compressed_maybe_object_slot(
                        rt::same_bytes(p1),
                        rt::same_bytes(p2),
                        rt::same_bytes(p3),
                    )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                    .visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>).visit_custom_weak_pointers(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                    .visit_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                    .visit_pointer_compressed_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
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
                Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                    .visit_code_target(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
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
            visit_external_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                    .visit_external_pointer(rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                    .visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>).visit_trusted_pointer(
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::from_raw(p3),
                )
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                    .visit_protected_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                    .visit_protected_pointer_protected_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                    .visit_trusted_pointer_table_entry(rt::same_bytes(p1), p2)
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                    .visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                    .visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_map_pointer: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>).visit_map_pointer(rt::same_bytes(p1))
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskState {
    pub marked_bytes: usize,
    pub memory_chunk_live_bytes_map: MemoryChunkLiveBytesMap,
    pub memory_chunk_typed_slots_map: CachedUnorderedMapMutablePage,
    pub native_context_stats: NativeContextStats,
}

impl TaskState {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().marked_bytes = 0;
        self.memory_chunk_live_bytes_map.construct();
        self.m().memory_chunk_typed_slots_map = CachedUnorderedMapMutablePage::new();
        self.m().native_context_stats = NativeContextStats::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.native_context_stats.destroy();
        self.memory_chunk_typed_slots_map.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobTaskMajor {
    pub base: JobTask,
    pub concurrent_marking: Ptr<ConcurrentMarking>,
    pub mark_compact_epoch: u32,
    pub code_flush_mode: EnumSet<CodeFlushMode>,
    pub should_keep_ages_unchanged: bool,
    pub trace_id: usize,
}

rt::derives!(JobTaskMajor, base: JobTask);

impl JobTaskMajor {
    #[inline]
    pub unsafe fn new(
        concurrent_marking: Ptr<ConcurrentMarking>,
        mark_compact_epoch: u32,
        code_flush_mode: EnumSet<CodeFlushMode>,
        should_keep_ages_unchanged: bool,
    ) -> Self {
        let mut this = Self {
            base: JobTask::new(),
            concurrent_marking,
            mark_compact_epoch,
            code_flush_mode,
            should_keep_ages_unchanged,
            trace_id: concurrent_marking.raw() as usize ^ concurrent_marking.heap.tracer().current_epoch() as usize,
        };
        this.vptr = Ptr::new(rt::table!(JOB_TASK_MAJOR_VTABLE));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<JobTaskMajorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { JobTask::destroy(self); }

    #[cfg(not(feature = "libv8.so"))]
    /// v8::JobTask overrides.
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.concurrent_marking.heap.isolate()));
        if delegate.is_joining_thread() {
            // TRACE_GC is not needed here because the caller opens the right scope.
            self.concurrent_marking.run_major(
                delegate,
                self.code_flush_mode,
                self.mark_compact_epoch,
                self.should_keep_ages_unchanged,
            );
        } else {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.concurrent_marking.heap.tracer(),
                ScopeId::MC_BACKGROUND_MARKING,
                ThreadKind::Background,
            ));
            self.concurrent_marking.run_major(
                delegate,
                self.code_flush_mode,
                self.mark_compact_epoch,
                self.should_keep_ages_unchanged,
            );
        }
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, worker_count: usize) -> usize {
        self.concurrent_marking.get_major_max_concurrency(worker_count)
    }

    #[inline]
    pub unsafe fn trace_id(&self) -> usize { self.trace_id }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobTaskMajorVtable {
    pub destroy: unsafe fn(*mut JobTaskMajor),
    pub delete: unsafe fn(*mut JobTaskMajor),
    pub run: unsafe fn(*mut JobTaskMajor, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const JobTaskMajor, usize) -> usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static JOB_TASK_MAJOR_VTABLE: rt::Const<(rt::VTable<JobTaskMajorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JobTaskMajorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobTaskMinor {
    pub base: JobTask,
    pub concurrent_marking: Ptr<ConcurrentMarking>,
    pub trace_id: usize,
}

rt::derives!(JobTaskMinor, base: JobTask);

impl JobTaskMinor {
    #[inline]
    pub unsafe fn new(concurrent_marking: Ptr<ConcurrentMarking>) -> Self {
        let mut this = Self {
            base: JobTask::new(),
            concurrent_marking,
            trace_id: concurrent_marking.raw() as usize ^ concurrent_marking.heap.tracer().current_epoch() as usize,
        };
        this.vptr = Ptr::new(rt::table!(JOB_TASK_MINOR_VTABLE));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<JobTaskMinorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { JobTask::destroy(self); }

    #[cfg(not(feature = "libv8.so"))]
    /// v8::JobTask overrides.
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.concurrent_marking.heap.isolate()));
        if delegate.is_joining_thread() {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MINOR_MS_MARK_PARALLEL);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MINOR_MS_MARK_PARALLEL);
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.concurrent_marking.heap.tracer(),
                ScopeId::MINOR_MS_MARK_PARALLEL,
                ThreadKind::Main,
            ));
            // TRACE_GC is not needed here because the caller opens the right scope.
            self.concurrent_marking.run_minor(delegate);
        } else {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                self.concurrent_marking.heap.tracer(),
                ScopeId::MINOR_MS_BACKGROUND_MARKING,
                ThreadKind::Background,
            ));
            self.concurrent_marking.run_minor(delegate);
        }
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, worker_count: usize) -> usize {
        self.concurrent_marking.get_minor_max_concurrency(worker_count)
    }

    #[inline]
    pub unsafe fn trace_id(&self) -> usize { self.trace_id }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobTaskMinorVtable {
    pub destroy: unsafe fn(*mut JobTaskMinor),
    pub delete: unsafe fn(*mut JobTaskMinor),
    pub run: unsafe fn(*mut JobTaskMinor, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const JobTaskMinor, usize) -> usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static JOB_TASK_MINOR_VTABLE: rt::Const<(rt::VTable<JobTaskMinorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JobTaskMinorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorMarkingState {
    pub active_markers: atomic<i32, __atomic_base<i32>>,
}

impl MinorMarkingState {
    #[inline]
    pub unsafe fn new() -> Self { Self { active_markers: atomic::from_value(0) } }

    #[inline(always)]
    pub unsafe fn marker_started(&self) { self.active_markers.fetch_add(1, MEMORY_ORDER_RELAXED); }

    /// Returns true if all markers are done.
    #[inline(always)]
    pub unsafe fn marker_done(&self) -> bool { self.active_markers.fetch_sub(1, MEMORY_ORDER_RELAXED) == 1 }
}

impl ConcurrentMarking {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(&self, heap: Ptr<Heap>, weak_objects: Ptr<WeakObjects>) {
        self.m().job_handle = unique_ptr::<JobHandle, default_delete<JobHandle>>::new();
        self.m().heap = heap;
        self.m().garbage_collector = optional_2::<GarbageCollector>::new();
        self.m().weak_objects = weak_objects;
        self.m().task_state = VectorTaskState::new();
        self.m().total_marked_bytes = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().another_ephemeron_iteration = AtomicBool::from_value(false);
        self.m().current_job_trace_id = optional_2::<usize>::new();
        self.m().minor_marking_state = unique_ptr::<MinorMarkingState, default_delete<MinorMarkingState>>::new();
        self.m().estimate_concurrency = atomic::<usize, __atomic_base<usize>>::from_value(0);
        let max_tasks: u32 = if V8_FLAGS.concurrent_marking_max_worker_num.to_value() == 0 {
            let num_threads = V8::get_current_platform().number_of_worker_threads();
            rt::dcheck!(num_threads >= 0);
            num_threads as u32
        } else {
            V8_FLAGS.concurrent_marking_max_worker_num.to_value()
        };
        self.task_state.reserve(max_tasks.wrapping_add(1) as usize);
        let mut i: u32 = 0;
        while i <= max_tasks {
            self.task_state.emplace_back_with_arg::<unique_ptr<TaskState, default_delete<TaskState>>, Ptr<unique_ptr<TaskState, default_delete<TaskState>>>>(Ptr::to(&mut rt::scoped(make_unique_task_state()).0));
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn destroy(&self) {
        self.minor_marking_state.destroy_2();
        self.task_state.destroy_2();
        self.job_handle.destroy::<(), (), (), ()>();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn run_major(
        &self,
        delegate: Ptr<JobDelegate>,
        code_flush_mode: EnumSet<CodeFlushMode>,
        mark_compact_epoch: u32,
        should_keep_ages_unchanged: bool,
    ) {
        let bytes_until_interrupt_check = (64 * KB) as usize;
        let objects_until_interrupt_check: i32 = 1000;
        let is_joining_thread = delegate.is_joining_thread();
        synchronization_point!(
            (if is_joining_thread {
                string_view::of(c"ConcurrentMarkerMajorMainThread")
            } else {
                string_view::of(c"ConcurrentMarkerMajorBgThread")
            })
        );
        let task_id = delegate.get_task_id().wrapping_add(1);
        let task_state = self.task_state.index_mut(task_id as usize).get();
        let cpp_heap = CppHeap::from(self.heap.cpp_heap());
        rt::object!(
            local_marking_worklists =
                MarkingWorklistsLocal::construct(self.marking_worklists, cpp_heap.create_cpp_marking_state())
        );
        rt::object!(local_weak_objects = WeakObjectsLocal::construct(self.weak_objects));
        rt::local!(
            visitor = ConcurrentMarkingVisitor::construct(
                local_marking_worklists,
                local_weak_objects,
                self.heap,
                mark_compact_epoch,
                code_flush_mode,
                should_keep_ages_unchanged,
                self.heap.tracer().code_flushing_increase(),
                task_state.memory_chunk_live_bytes_map.p(),
                task_state.memory_chunk_typed_slots_map.p()
            )
        );
        let native_context_inferrer = rt::room!(NativeContextInferrer);
        let native_context_stats = task_state.native_context_stats.p();
        let mut time_ms = 0.0f64;
        let mut marked_bytes: usize = 0;
        let isolate = self.heap.isolate();
        if V8_FLAGS.trace_concurrent_marking.to_value() {
            isolate.print_with_timestamp(c"Starting major concurrent marking task %d\n".p(), rt::va!(task_id as i32));
        }
        let mut another_ephemeron_iteration = false;
        let young_pending_allocations = self.heap.young_pending_allocations();
        let mut young_pending_snapshot = YoungPendingAllocationsSnapshot::new();
        {
            let _scope = rt::scoped(TimedScope::new(time_ms.p()));
            let mut ephemeron = Ephemeron::new();
            while local_weak_objects.current_ephemerons_local.pop(ephemeron.p()) {
                if visitor.process_ephemeron(ephemeron.key, ephemeron.value) {
                    another_ephemeron_iteration = true;
                }
            }
            let cage_base = PtrComprCageBase::from_isolate(isolate);
            let is_per_context_mode = local_marking_worklists.is_per_context_mode();
            let mut done = false;
            while !done {
                let mut current_marked_bytes: usize = 0;
                let mut objects_processed: i32 = 0;
                while current_marked_bytes < bytes_until_interrupt_check
                    && objects_processed < objects_until_interrupt_check
                {
                    let mut object = TaggedHeapObject::new();
                    if !local_marking_worklists.pop(object.p()) {
                        done = true;
                        break;
                    }
                    synchronization_point_test_only!(
                        (if is_joining_thread {
                            string_view::of(c"ConcurrentMarkerMajorPerItemMainThread")
                        } else {
                            string_view::of(c"ConcurrentMarkerMajorPerItemBgThread")
                        })
                    );
                    rt::dcheck!(!HeapLayout::in_read_only_space(object));
                    // DCHECK_EQ(HeapUtils::GetOwnerHeap(object), heap);
                    objects_processed += 1;
                    young_pending_allocations.update_snapshot_if_outdated(young_pending_snapshot.p());
                    let addr = object.address();
                    if young_pending_snapshot.contains(addr) {
                        local_marking_worklists.push_on_hold(object);
                    } else {
                        let map = object.map_with_tag(ACQUIRE_LOAD);
                        // The marking worklist should never contain filler objects.
                        check!(!is_free_space_or_filler_map(map), c"!IsFreeSpaceOrFillerMap(map)");
                        if is_per_context_mode {
                            let mut context: usize = 0;
                            if native_context_inferrer.infer(cage_base, map, object, context.p()) {
                                local_marking_worklists.switch_to_context(context);
                            }
                        }
                        let visited_size = visitor.visit_map_concurrent_marking_visitor(map, object);
                        visitor.increment_live_bytes_cached(
                            sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(BasePage::from_heap_object_isolate(
                                self.heap.isolate(),
                                object,
                            )),
                            visited_size as isize,
                        );
                        if is_per_context_mode {
                            native_context_stats.increment_size(
                                local_marking_worklists.context(),
                                map,
                                object,
                                visited_size,
                            );
                        }
                        current_marked_bytes = current_marked_bytes.wrapping_add(visited_size);
                    }
                }
                if objects_processed > 0 {
                    another_ephemeron_iteration = true;
                }
                marked_bytes = marked_bytes.wrapping_add(current_marked_bytes);
                AsAtomicWord::relaxed_store::<_, AsAtomicImplCastHelper<isize, usize>>(
                    task_state.marked_bytes.p(),
                    marked_bytes,
                );
                if delegate.should_yield() {
                    break;
                }
            }
            check!(
                local_weak_objects.current_ephemerons_local.is_local_empty(),
                c"local_weak_objects.current_ephemerons_local.IsLocalEmpty()"
            );
            local_marking_worklists.publish();
            local_weak_objects.publish();
            AsAtomicWord::relaxed_store::<_, AsAtomicImplCastHelper<isize, usize>>(task_state.marked_bytes.p(), 0);
            self.total_marked_bytes.add_assign(marked_bytes);
            if another_ephemeron_iteration {
                self.set_another_ephemeron_iteration(true);
            }
        }
        if V8_FLAGS.trace_concurrent_marking.to_value() {
            self.heap.isolate().print_with_timestamp(
                c"Major task %d concurrently marked %dKB in %.2fms\n".p(),
                rt::va!(task_id as i32, (marked_bytes / KB as usize) as i32, time_ms),
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn run_minor_impl<const MARKING_MODE: i32, const N: usize>(&self, delegate: Ptr<JobDelegate>) -> usize
    where
        YoungGenerationMarkingVisitor<MARKING_MODE>: Construct
            + VisitObjectViaSlotInRememberedSet<CompressedMaybeObjectSlot>
            + VisitObjectViaSlotInRememberedSet<FullMaybeObjectSlot>,
        HeapVisitor<YoungGenerationMarkingVisitor<MARKING_MODE>>: Visit,
    {
        let is_joining_thread = delegate.is_joining_thread();
        let mut marked_bytes: usize = 0;
        let mut current_marked_bytes: usize = 0;
        let mut objects_processed: i32 = 0;
        let young_pending_allocations = self.heap.young_pending_allocations();
        let mut young_pending_snapshot = YoungPendingAllocationsSnapshot::new();
        rt::object!(
            YoungGenerationMarkingVisitor<MARKING_MODE>,
            visitor = <YoungGenerationMarkingVisitor<MARKING_MODE> as Construct>::construct(self.heap)
        );
        let remembered_sets = YoungGenerationRememberedSetsMarkingWorklistLocal::new(
            self.heap.minor_mark_sweep_collector().remembered_sets_marking_handler(),
        );
        let marking_worklists_local = visitor.marking_worklists_local();
        let isolate = self.heap.isolate();
        self.minor_marking_state.marker_started();
        loop {
            {
                if delegate.is_joining_thread() {
                    marking_worklists_local.merge_on_hold();
                }
                let mut heap_object = TaggedHeapObject::new();
                let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                    self.heap.tracer(),
                    ScopeId::MINOR_MS_BACKGROUND_MARKING_CLOSURE,
                    ThreadKind::Background,
                ));
                while marking_worklists_local.pop(heap_object.p()) {
                    synchronization_point_test_only!(
                        (if is_joining_thread {
                            string_view::of(c"ConcurrentMarkerMinorPerItemMainThread")
                        } else {
                            string_view::of(c"ConcurrentMarkerMinorPerItemBgThread")
                        })
                    );
                    young_pending_allocations.update_snapshot_if_outdated(young_pending_snapshot.p());
                    if young_pending_snapshot.contains(heap_object.arrow().address()) {
                        visitor.marking_worklists_local().push_on_hold(heap_object);
                    } else {
                        let map = heap_object.map();
                        let visited_size = <HeapVisitor<YoungGenerationMarkingVisitor<MARKING_MODE>> as Visit>::visit(
                            &visitor,
                            map,
                            heap_object,
                        );
                        if visited_size != 0 {
                            current_marked_bytes = current_marked_bytes.wrapping_add(visited_size);
                            visitor.increment_live_bytes_cached::<N>(
                                MutablePage::from_heap_object(isolate, heap_object),
                                visited_size as isize,
                            );
                        }
                    }
                    if current_marked_bytes >= BYTES_UNTIL_INTERRUPT_CHECK || {
                        objects_processed = objects_processed.wrapping_add(1);
                        objects_processed
                    } >= OBJECTS_UNTIL_INTERRUPT_CHECK
                    {
                        marked_bytes = marked_bytes.wrapping_add(current_marked_bytes);
                        if delegate.should_yield() {
                            self.minor_marking_state.marker_done();
                            return marked_bytes;
                        }
                        objects_processed = 0;
                        current_marked_bytes = 0;
                    }
                }
            }
            if !remembered_sets.process_next_item(visitor) {
                break;
            }
        }
        if self.minor_marking_state.marker_done() {
            // This is the last active marker and it ran out of work. Request GC
            // finalization.
            self.heap.minor_mark_sweep_collector().request_gc();
        }
        marked_bytes.wrapping_add(current_marked_bytes)
    }
}

#[cfg(not(feature = "libv8.so"))]
pub trait Visit: Sized {
    unsafe fn visit(&self, map: Tagged<Map>, object: TaggedHeapObject) -> usize;
}

#[cfg(not(feature = "libv8.so"))]
pub trait Construct: Sized {
    unsafe fn construct(&self, heap: Ptr<Heap>);
}

pub const BYTES_UNTIL_INTERRUPT_CHECK: usize = (64 * KB) as usize;

pub const OBJECTS_UNTIL_INTERRUPT_CHECK: i32 = 1000;

impl ConcurrentMarking {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn run_minor(&self, delegate: Ptr<JobDelegate>) {
        rt::dcheck!(self.heap.use_new_space());
        rt::dcheck!(!self.heap.new_lo_space().is_null());
        let task_id = delegate.get_task_id().wrapping_add(1);
        // DCHECK_LT(task_id, task_state.size());
        let mut time_ms = 0.0f64;
        let isolate = self.heap.isolate();
        if V8_FLAGS.trace_concurrent_marking.to_value() {
            isolate.print_with_timestamp(c"Starting minor concurrent marking task %d\n".p(), rt::va!(task_id as i32));
        }
        let marked_bytes: usize = {
            let _scope = rt::scoped(TimedScope::new(time_ms.p()));
            if self.heap.minor_mark_sweep_collector().is_in_atomic_pause() {
                // This gets a lower bound for estimated concurrency as we may have marked
                // most of the graph concurrently already and may not be using parallism
                // as much.
                self.estimate_concurrency.fetch_add(1, MEMORY_ORDER_RELAXED);
                self.run_minor_impl::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }, { YoungGenerationMarkingVisitor::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::ENTRIES_MASK_PARALLEL }>(delegate)
            } else {
                self.run_minor_impl::<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }, { YoungGenerationMarkingVisitor::<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>::ENTRIES_MASK_CONCURRENT }>(delegate)
            }
        };
        if V8_FLAGS.trace_concurrent_marking.to_value() {
            self.heap.isolate().print_with_timestamp(
                c"Minor task %d concurrently marked %dKB in %.2fms\n".p(),
                rt::va!(task_id as i32, (marked_bytes / KB as usize) as i32, time_ms),
            );
        }
    }

    pub unsafe fn get_major_max_concurrency(&self, worker_count: usize) -> usize {
        let mut marking_items = self.marking_worklists.default_worklist().size();
        let range = self.marking_worklists.context_worklists();
        for worklist in rt::each(range.begin().__i, range.end().__i) {
            marking_items = marking_items.wrapping_add(worklist.worklist.arrow().size());
        }
        let work = marking_items.max(self.weak_objects.current_ephemerons.size());
        let mut jobs = worker_count.wrapping_add(work);
        jobs = self.task_state.size().wrapping_sub(1).min(jobs);
        if self.heap.should_optimize_for_battery() {
            return jobs.min(1);
        }
        jobs
    }

    pub unsafe fn get_minor_max_concurrency(&self, worker_count: usize) -> usize {
        let marking_items = self.marking_worklists.default_worklist().size().wrapping_add(
            self.heap
                .minor_mark_sweep_collector()
                .remembered_sets_marking_handler()
                .remaining_remembered_sets_marking_iteams(),
        );
        rt::dcheck!(!self.marking_worklists.is_per_context_mode());
        let mut jobs = worker_count.wrapping_add(marking_items);
        jobs = self.task_state.size().wrapping_sub(1).min(jobs);
        if self.heap.should_optimize_for_battery() {
            return jobs.min(1);
        }
        jobs
    }

    /// Schedules asynchronous job to perform concurrent marking at |priority|.
    /// Objects in the heap should not be moved while these are active (can be
    /// stopped safely via stop() or PauseScope).
    pub unsafe fn try_schedule_job(&self, garbage_collector: GarbageCollector, mut priority: TaskPriority) {
        // DCHECK(v8_flags.parallel_marking || v8_flags.concurrent_marking || v8_flags.concurrent_minor_ms_marking);
        rt::dcheck!(!self.heap.is_tearing_down());
        rt::dcheck!(self.is_stopped());
        rt::dcheck!(!matches!(garbage_collector, GarbageCollector::SCAVENGER));
        if matches!(garbage_collector, GarbageCollector::MARK_COMPACTOR)
            && !self.heap.mark_compact_collector().use_background_threads_in_cycle()
        {
            return;
        }
        if matches!(garbage_collector, GarbageCollector::MINOR_MARK_SWEEPER)
            && !self.heap.minor_mark_sweep_collector().use_background_threads_in_cycle()
        {
            return;
        }
        if V8_FLAGS.concurrent_marking_high_priority_threads.to_value() {
            priority = TaskPriority::UserBlocking;
        }
        self.m().garbage_collector = optional_2::from_value_2(garbage_collector);
        if matches!(garbage_collector, GarbageCollector::MARK_COMPACTOR) {
            self.heap.mark_compact_collector().local_marking_worklists().publish();
            self.m().marking_worklists = self.heap.mark_compact_collector().marking_worklists();
            rt::scoped!(unique_ptr<JobTaskMajor, default_delete<JobTaskMajor>>, job = make_unique::<_, unique_ptr<JobTaskMajor, default_delete<JobTaskMajor>>>(JobTaskMajor::new(self.p(), self.heap.mark_compact_collector().epoch(), self.heap.mark_compact_collector().code_flush_mode(), self.heap.should_current_gc_keep_ages_unchanged())));
            self.current_job_trace_id.emplace::<usize>(Ptr::to(&mut job.trace_id()));
            self.job_handle.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(V8::get_current_platform().post_job(
                    priority,
                    unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(job.p()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_13_VALUE.p() }),
                ))
                .0,
            ));
        } else {
            rt::dcheck!(matches!(garbage_collector, GarbageCollector::MINOR_MARK_SWEEPER));
            self.minor_marking_state.assign_move_unique_ptr_move(Ptr::to(
                &mut rt::scoped(make_unique::<_, unique_ptr<MinorMarkingState, default_delete<MinorMarkingState>>>(
                    MinorMarkingState::new(),
                ))
                .0,
            ));
            self.heap.minor_mark_sweep_collector().local_marking_worklists().publish();
            self.m().marking_worklists = self.heap.minor_mark_sweep_collector().marking_worklists();
            rt::scoped!(unique_ptr<JobTaskMinor, default_delete<JobTaskMinor>>, job = make_unique::<_, unique_ptr<JobTaskMinor, default_delete<JobTaskMinor>>>(JobTaskMinor::new(self.p())));
            self.current_job_trace_id.emplace::<usize>(Ptr::to(&mut job.trace_id()));
            self.job_handle.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(V8::get_current_platform().post_job(
                    priority,
                    unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(job.p()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_563_VALUE.p() }),
                ))
                .0,
            ));
        }
        // DCHECK(job_handle->is_valid());
    }

    pub unsafe fn is_work_left(&self) -> bool {
        // DCHECK(garbage_collector.has_value());
        if eq_value_garbage_collector(self.garbage_collector.p(), Ptr::to(&mut GarbageCollector::MARK_COMPACTOR)) {
            return !self.marking_worklists.is_empty() || !self.weak_objects.current_ephemerons.is_empty();
        }
        // DCHECK_EQ(GarbageCollector::MINOR_MARK_SWEEPER, garbage_collector);
        !self.marking_worklists.default_worklist().is_empty()
            || self
                .heap
                .minor_mark_sweep_collector()
                .remembered_sets_marking_handler()
                .remaining_remembered_sets_marking_iteams()
                > 0
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Schedules asynchronous job to perform concurrent marking at |priority| if
    /// not already running, otherwise adjusts the number of workers running job
    /// and the priority if different from the default UserVisible.
    pub unsafe fn reschedule_job_if_needed(&self, garbage_collector: GarbageCollector, priority: TaskPriority) {
        // DCHECK(v8_flags.parallel_marking || v8_flags.concurrent_marking || v8_flags.concurrent_minor_ms_marking);
        if matches!(garbage_collector, GarbageCollector::MARK_COMPACTOR)
            && !self.heap.mark_compact_collector().use_background_threads_in_cycle()
        {
            return;
        }
        if matches!(garbage_collector, GarbageCollector::MINOR_MARK_SWEEPER)
            && !self.heap.minor_mark_sweep_collector().use_background_threads_in_cycle()
        {
            return;
        }
        if self.heap.is_tearing_down() {
            return;
        }
        if self.is_stopped() {
            // This DCHECK is for the case that concurrent marking was paused.
            // DCHECK_IMPLIES(garbage_collector.has_value(), garbage_collector == garbage_collector);
            self.try_schedule_job(garbage_collector, priority);
        } else {
            // DCHECK(garbage_collector.has_value());
            // DCHECK_EQ(garbage_collector, garbage_collector.value());
            if matches!(garbage_collector, GarbageCollector::MARK_COMPACTOR) {
                self.heap.mark_compact_collector().local_marking_worklists().publish();
            } else {
                self.heap.minor_mark_sweep_collector().local_marking_worklists().publish();
            }
            if !self.is_work_left() {
                return;
            }
            if !matches!(priority, TaskPriority::UserVisible) {
                self.job_handle.dyn_update_priority(priority);
            }
            // DCHECK(current_job_trace_id.has_value());
            self.job_handle.notify_concurrency_increase();
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Waits for scheduled job to complete.
    pub unsafe fn join(&self) {
        // DCHECK(v8_flags.parallel_marking || v8_flags.concurrent_marking || v8_flags.concurrent_minor_ms_marking);
        rt::dcheck!(
            !eq_value_garbage_collector(self.garbage_collector.p(), Ptr::to(&mut GarbageCollector::MARK_COMPACTOR))
                || self.heap.mark_compact_collector().use_background_threads_in_cycle()
        );
        if !self.job_handle.to_bool() || !self.job_handle.is_valid() {
            return;
        }
        self.job_handle.join();
        self.current_job_trace_id.reset();
        self.garbage_collector.reset();
        self.minor_marking_state.reset_ptr(Ptr::null());
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Joins scheduled job for testing.
    pub unsafe fn join_job_for_testing(&self) {
        if !self.job_handle.to_bool() || !self.job_handle.is_valid() {
            return;
        }
        self.job_handle.join();
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Preempts ongoing job ASAP. Returns true if concurrent marking was in
    /// progress, false otherwise.
    pub unsafe fn pause(&self) -> bool {
        // DCHECK(v8_flags.parallel_marking || v8_flags.concurrent_marking);
        if !self.job_handle.to_bool() || !self.job_handle.is_valid() {
            return false;
        }
        self.job_handle.cancel();
        // DCHECK(current_job_trace_id.has_value());
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Checks if all threads are stopped.
    pub unsafe fn is_stopped(&self) -> bool {
        if !V8_FLAGS.concurrent_marking.to_value() && !V8_FLAGS.parallel_marking.to_value() {
            return true;
        }
        !self.job_handle.to_bool() || !self.job_handle.is_valid()
    }

    pub unsafe fn resume(&self) {
        // DCHECK(garbage_collector.has_value());
        // DCHECK(current_job_trace_id.has_value());
        self.reschedule_job_if_needed(*self.garbage_collector.value_mut(), TaskPriority::UserVisible);
    }

    /// Flushes native context sizes to the given table of the main thread.
    pub unsafe fn flush_native_contexts(&self, main_stats: Ptr<NativeContextStats>) {
        // DCHECK(!job_handle || !job_handle->is_valid());
        let mut i: usize = 1;
        while i < self.task_state.size() {
            main_stats.merge(self.task_state.index_mut(i).native_context_stats.p());
            self.task_state.index_mut(i).native_context_stats.clear();
            i += 1;
        }
    }

    /// Flushes memory chunk data.
    pub unsafe fn flush_memory_chunk_data(&self) {
        // DCHECK(!job_handle || !job_handle->is_valid());
        for task_state in rt::each(self.task_state.begin_mut().__i, self.task_state.end_mut().__i) {
            task_state.memory_chunk_live_bytes_map.flush_and_clear();
            let range = task_state.memory_chunk_typed_slots_map.p();
            let begin = range.begin();
            let end = range.end();
            while ne_3(begin.p(), end.p()) {
                let parts = begin.deref::<PairMutablePage, FlatHashMapPolicyTypedSlots>();
                let page = parts.first.p();
                let typed_slots = parts.second.p();
                RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::merge_typed(
                    *page,
                    unique_ptr::new_move(typed_slots),
                );
                begin.inc();
            }
            task_state.memory_chunk_typed_slots_map.clear();
            task_state.m().marked_bytes = 0;
        }
        self.total_marked_bytes.assign(0);
    }

    pub unsafe fn total_marked_bytes(&self) -> usize {
        let mut result: usize = 0;
        let mut i: usize = 1;
        while i < self.task_state.size() {
            result =
                result.wrapping_add(AsAtomicWord::relaxed_load_usize(self.task_state.index_mut(i).marked_bytes.p()));
            i += 1;
        }
        result = result.wrapping_add(self.total_marked_bytes.to_value());
        result
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/concurrent_marking.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
