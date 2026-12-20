// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/concurrent-marking.cc, src/heap/concurrent-marking.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::Construct;
use crate::include::v8_internal::KB;
use crate::include::v8_platform::{
    JobDelegate, JobDelegateVtable, JobHandleVtable, JobTask, Platform, PlatformVtable, TaskPriority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::array::array;
use crate::lib::atomic::{
    AtomicBaseBool, AtomicBaseTrue, AtomicBaseUsize, AtomicI32, AtomicUsize, MEMORY_ORDER_RELAXED,
    MEMORY_ORDER_SEQ_CST, atomic,
};
use crate::lib::functional::HashPtr;
use crate::lib::memory::{
    UniquePtrJobHandle, UniquePtrJobTask, UniquePtrJobTaskMajor, UniquePtrJobTaskMinor, UniquePtrMinorMarkingState,
    UniquePtrTaskState, UniquePtrTypedSlots, make_unique, make_unique_2,
};
use crate::lib::optional::{OptionalDestructBaseTrue, optional};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_454_VALUE, SOURCE_LOCATION_IMPL_97_VALUE, source_location};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorContextWorklistPair, VectorTaskState};
use crate::src::base::atomic_utils::{AsAtomicImpl, AsAtomicImplCastHelper};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::check;
use crate::src::base::synchronization_point_support::{SynchronizationPointSupport, synchronization_point};
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::globals::{
    ACQUIRE_LOAD, CodeFlushMode, GarbageCollector, PtrComprCageBase, ThreadKind, TrustedPointerMode,
};
use crate::src::copies::lib::optional::eq_v_garbage_collector;
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::{collection_barrier, mark_compact};
use crate::src::heap::base::cached_unordered_map::CachedUnorderedMapMutablePage;
use crate::src::heap::base::worklist::{Worklist, WorklistLocal};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::gc_tracer::{GCTracer, GCTracerScope, ScopeId};
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_visitor::{HeapVisitorVtable, Visit};
use crate::src::heap::mark_compact::MarkCompactCollector;
use crate::src::heap::marking::{MarkingHelper, WorklistTarget};
use crate::src::heap::marking_visitor::{FullMarkingVisitorBaseVtable, MarkingVisitorBase};
use crate::src::heap::marking_worklist::{MarkingWorklists, MarkingWorklistsLocal};
use crate::src::heap::memory_measurement::{NativeContextInferrer, NativeContextStats};
use crate::src::heap::minor_mark_sweep::{
    MinorMarkSweepCollector, YoungGenerationRememberedSetsMarkingWorklist,
    YoungGenerationRememberedSetsMarkingWorklistLocal,
};
use crate::src::heap::mutable_page::{CastTraitsMutablePage, HashMutablePage, MutablePage, RememberedSetType};
use crate::src::heap::pending_allocations::{YoungPendingAllocations, YoungPendingAllocationsSnapshot};
use crate::src::heap::remembered_set::RememberedSet;
use crate::src::heap::slot_set::TypedSlots;
use crate::src::heap::weak_object_worklists::{Ephemeron, WeakObjects, WeakObjectsLocal};
use crate::src::heap::young_generation_marking_visitor::{
    VisitObjectViaSlotInRememberedSet, YoungGenerationMarkingVisitationMode, YoungGenerationMarkingVisitorVtable,
};
use crate::src::init::v8::V8;
use crate::src::objects::casting::sbx_cast_ptr;
use crate::src::objects::compressed_slots::CompressedMaybeObjectSlot;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::is_free_space_or_filler_map;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::slots::{ExternalPointerSlot, FullMaybeObjectSlot, TrustedPointerSlot};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::objects::visitors::ObjectVisitor;
use crate::src::utils::utils::TimedScope;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{RawHashSetIteratorMutablePage, ne_2};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarking {
    pub job_handle: UniquePtrJobHandle,
    pub heap: *mut Heap,
    pub garbage_collector: optional<GarbageCollector>,
    pub marking_worklists: *mut MarkingWorklists,
    pub weak_objects: *mut WeakObjects,
    pub task_state: VectorTaskState,
    pub total_marked_bytes: AtomicUsize,
    pub another_ephemeron_iteration: atomic<bool, AtomicBaseBool>,
    pub current_job_trace_id: optional<usize>,
    pub minor_marking_state: UniquePtrMinorMarkingState,
    pub estimate_concurrency: AtomicUsize,
}

impl ConcurrentMarking {
    #[inline]
    pub unsafe fn set_another_ephemeron_iteration(this: *mut Self, another_ephemeron_iteration: bool) {
        AtomicBaseBool::store(
            &raw mut (*this).another_ephemeron_iteration.base,
            another_ephemeron_iteration,
            MEMORY_ORDER_SEQ_CST,
        );
    }

    #[inline]
    pub unsafe fn another_ephemeron_iteration(this: *mut Self) -> bool {
        AtomicBaseBool::load(&raw const (*this).another_ephemeron_iteration.base, MEMORY_ORDER_SEQ_CST)
    }

    #[inline]
    pub unsafe fn fetch_and_reset_concurrency_estimate(this: *mut Self) -> usize {
        let estimate =
            AtomicBaseUsize::exchange(&raw mut (*this).estimate_concurrency.base.base, 0, MEMORY_ORDER_RELAXED);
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
    pub page: *mut MutablePage,
    pub live_bytes: isize,
}

impl MemoryChunkLiveBytesMap {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).map = array::<MemoryChunkLiveBytesMapEntry, 32> {
            __elems: [MemoryChunkLiveBytesMapEntry { page: std::ptr::null_mut::<MutablePage>(), live_bytes: 0 }; 32],
        };
    }

    pub const TABLE_SIZE: usize = 32;

    #[inline]
    pub unsafe fn lookup_entry(this: *mut Self, page: *mut MutablePage) -> *mut MemoryChunkLiveBytesMapEntry {
        let hash = HashPtr::<*mut MutablePage> { _empty: 0, _of: std::marker::PhantomData }.call(page);
        array::<MemoryChunkLiveBytesMapEntry, 32>::index(&raw mut (*this).map, hash % Self::TABLE_SIZE)
    }

    pub unsafe fn increment(this: *mut Self, page: *mut MutablePage, bytes: isize) {
        let entry = Self::lookup_entry(this, page);
        if (*entry).page == page {
            (*entry).live_bytes = (*entry).live_bytes.wrapping_add(bytes);
        } else if (*entry).page.is_null() {
            (*entry).page = page;
            (*entry).live_bytes = bytes;
        } else {
            // Write back the existing entry.
            MutablePage::increment_live_bytes_atomically((*entry).page, (*entry).live_bytes);
            // Now just replace it with the new entry.
            (*entry).page = page;
            (*entry).live_bytes = bytes;
        }
    }

    pub unsafe fn erase(this: *mut Self, page: *mut MutablePage) {
        let entry = Self::lookup_entry(this, page);
        if (*entry).page == page {
            (*entry).page = std::ptr::null_mut::<MutablePage>();
            (*entry).live_bytes = 0;
        }
    }

    pub unsafe fn flush_and_clear(this: *mut Self) {
        for entry in rt::each(
            array::<MemoryChunkLiveBytesMapEntry, 32>::begin(&raw mut (*this).map).__i,
            array::<MemoryChunkLiveBytesMapEntry, 32>::end(&raw mut (*this).map).__i,
        ) {
            if !(*entry).page.is_null() {
                MutablePage::increment_live_bytes_atomically((*entry).page, (*entry).live_bytes);
                (*entry).page = std::ptr::null_mut::<MutablePage>();
                (*entry).live_bytes = 0;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingVisitor {
    pub base: FullMarkingVisitorBaseVtable<ConcurrentMarkingVisitor>,
    pub memory_chunk_live_bytes_map: *mut MemoryChunkLiveBytesMap,
    pub memory_chunk_typed_slots_map: *mut CachedUnorderedMapMutablePage,
}

impl ConcurrentMarkingVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FullMarkingVisitorBaseVtable::<Self>::destroy(this as *mut FullMarkingVisitorBaseVtable<Self>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        local_marking_worklists: *mut MarkingWorklistsLocal,
        local_weak_objects: *mut WeakObjectsLocal,
        heap: *mut Heap,
        mark_compact_epoch: u32,
        code_flush_mode: EnumSet<CodeFlushMode>,
        should_keep_ages_unchanged: bool,
        code_flushing_increase: u16,
        memory_chunk_live_bytes_map: *mut MemoryChunkLiveBytesMap,
        memory_chunk_typed_slots_map: *mut CachedUnorderedMapMutablePage,
    ) {
        FullMarkingVisitorBaseVtable::<Self>::construct(
            this as *mut FullMarkingVisitorBaseVtable<Self>,
            local_marking_worklists,
            local_weak_objects,
            heap,
            mark_compact_epoch,
            code_flush_mode,
            should_keep_ages_unchanged,
            code_flushing_increase,
        );
        *(this as *mut *const rt::Table) = &raw const CONCURRENT_MARKING_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).memory_chunk_live_bytes_map = memory_chunk_live_bytes_map;
        (*this).memory_chunk_typed_slots_map = memory_chunk_typed_slots_map;
    }

    /// Implements ephemeron semantics: Marks value if key is already reachable.
    /// Returns true if value was actually marked.
    #[inline]
    pub unsafe fn process_ephemeron(this: *mut Self, key: TaggedHeapObject, value: TaggedHeapObject) -> bool {
        if (*FullMarkingVisitorBaseVtable::<Self>::marking_state(this as *const FullMarkingVisitorBaseVtable<Self>))
            .base
            .is_marked(key)
        {
            let target_worklist = MarkingHelper::should_mark_object((*this).base.base.heap, value);
            if MarkingVisitorBase::<Self>::mark_object(
                this as *mut MarkingVisitorBase<Self>,
                key,
                value,
                *optional::<WorklistTarget>::value(&raw const target_worklist),
            ) {
                return true;
            }
        } else if (*FullMarkingVisitorBaseVtable::<Self>::marking_state(
            this as *const FullMarkingVisitorBaseVtable<Self>,
        ))
        .base
        .is_unmarked(value)
        {
            WorklistLocal::<Ephemeron, 64>::push(
                &raw mut (*(*this).base.base.local_weak_objects).next_ephemerons_local,
                Ephemeron { key, value },
            );
        }
        false
    }

    #[inline]
    pub unsafe fn record_slot<TSlot: Copy, const RECORD_YOUNG: u8, const N: bool>(
        this: *mut Self,
        object: TaggedHeapObject,
        slot: TSlot,
        target: TaggedHeapObject,
    ) where
        MarkCompactCollector: mark_compact::RecordSlot<TSlot, RECORD_YOUNG, N>,
    {
        MarkCompactCollector::record_slot::<TSlot, RECORD_YOUNG, N>(object, slot, target);
    }

    #[inline]
    pub unsafe fn increment_live_bytes_cached(this: *mut Self, chunk: *mut MutablePage, by: isize) {
        MemoryChunkLiveBytesMap::increment((*this).memory_chunk_live_bytes_map, chunk, by);
    }

    #[inline]
    pub unsafe fn record_reloc_slot(
        this: *mut Self,
        host: Tagged<InstructionStream>,
        rinfo: *mut RelocInfo,
        target: TaggedHeapObject,
    ) {
        if !MarkCompactCollector::should_record_reloc_slot(host, rinfo, target) {
            return;
        }
        let info = MarkCompactCollector::process_reloc_info(host, rinfo, target);
        let typed_slots =
            CachedUnorderedMapMutablePage::index((*this).memory_chunk_typed_slots_map, &raw const info.page_metadata);
        if !(*typed_slots).to_bool() {
            UniquePtrTypedSlots::reset_typed_slots(
                typed_slots,
                rt::new_at(rt::operator_new(size_of::<TypedSlots>()) as *mut TypedSlots, TypedSlots::new()),
            );
        }
        TypedSlots::insert((*typed_slots).arrow(), info.slot_type, info.offset);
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
        type_info: std::ptr::null(),
        slots: ConcurrentMarkingVisitorVtable {
            destroy: ConcurrentMarkingVisitor::destroy,
            delete: |p0| unsafe {
                ConcurrentMarkingVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_pointers(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_pointers_compressed_maybe_object_slot(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_instruction_stream_pointer(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_custom_weak_pointers(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_pointer(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_pointer_compressed_maybe_object_slot(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_custom_weak_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_custom_weak_pointer(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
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
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_code_target(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_embedded_pointer(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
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
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_external_pointer(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_cpp_heap_pointer(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_trusted_pointer(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::trusted_pointer_mode(p3),
                )
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_protected_pointer(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_protected_pointer_protected_maybe_object_slot(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_trusted_pointer_table_entry(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_js_dispatch_table_entry(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_js_dispatch_table_entry_instruction_stream(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_map_pointer: |p0, p1| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_map_pointer(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    rt::same_bytes(p1),
                )
            },
        },
    },));

pub trait RecordSlot<TSlot, const RECORD_YOUNG: u8, const N: bool>: Sized {
    unsafe fn record_slot(this: *mut Self, object: TaggedHeapObject, slot: TSlot, target: TaggedHeapObject);
}

impl<TSlot: Copy, const RECORD_YOUNG: u8, const N: bool> RecordSlot<TSlot, RECORD_YOUNG, N> for ConcurrentMarkingVisitor
where
    MarkCompactCollector: mark_compact::RecordSlot<TSlot, RECORD_YOUNG, N>,
{
    #[inline(always)]
    unsafe fn record_slot(this: *mut Self, object: TaggedHeapObject, slot: TSlot, target: TaggedHeapObject) {
        ConcurrentMarkingVisitor::record_slot::<TSlot, RECORD_YOUNG, N>(this, object, slot, target)
    }
}

pub trait RecordRelocSlot: Sized {
    unsafe fn record_reloc_slot(
        this: *mut Self,
        host: Tagged<InstructionStream>,
        rinfo: *mut RelocInfo,
        target: TaggedHeapObject,
    );
}

impl RecordRelocSlot for ConcurrentMarkingVisitor {
    #[inline(always)]
    unsafe fn record_reloc_slot(
        this: *mut Self,
        host: Tagged<InstructionStream>,
        rinfo: *mut RelocInfo,
        target: TaggedHeapObject,
    ) {
        ConcurrentMarkingVisitor::record_reloc_slot(this, host, rinfo, target)
    }
}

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
    pub unsafe fn construct(this: *mut Self) {
        (*this).marked_bytes = 0;
        MemoryChunkLiveBytesMap::construct(&raw mut (*this).memory_chunk_live_bytes_map);
        (*this).memory_chunk_typed_slots_map = CachedUnorderedMapMutablePage::new();
        (*this).native_context_stats = NativeContextStats::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        NativeContextStats::destroy(&raw mut (*this).native_context_stats);
        CachedUnorderedMapMutablePage::destroy(&raw mut (*this).memory_chunk_typed_slots_map);
    }
}

impl Construct for TaskState {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { TaskState::construct(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for TaskState {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TaskState::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobTaskMajor {
    pub base: JobTask,
    pub concurrent_marking: *mut ConcurrentMarking,
    pub mark_compact_epoch: u32,
    pub code_flush_mode: EnumSet<CodeFlushMode>,
    pub should_keep_ages_unchanged: bool,
    pub trace_id: usize,
}

impl JobTaskMajor {
    #[inline]
    pub unsafe fn new(
        concurrent_marking: *mut ConcurrentMarking,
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
            trace_id: concurrent_marking as usize
                ^ GCTracer::current_epoch(Heap::tracer((*concurrent_marking).heap)) as usize,
        };
        this.base.vptr = &raw const JOB_TASK_MAJOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JobTask::destroy(this as *mut JobTask); }

    /// v8::JobTask overrides.
    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*(*this).concurrent_marking).heap)));
        if ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate) {
            // TRACE_GC is not needed here because the caller opens the right scope.
            ConcurrentMarking::run_major(
                (*this).concurrent_marking,
                delegate,
                (*this).code_flush_mode,
                (*this).mark_compact_epoch,
                (*this).should_keep_ages_unchanged,
            );
        } else {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*(*this).concurrent_marking).heap),
                ScopeId::MC_BACKGROUND_MARKING,
                ThreadKind::Background,
            ));
            ConcurrentMarking::run_major(
                (*this).concurrent_marking,
                delegate,
                (*this).code_flush_mode,
                (*this).mark_compact_epoch,
                (*this).should_keep_ages_unchanged,
            );
        }
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        ConcurrentMarking::get_major_max_concurrency((*this).concurrent_marking, worker_count)
    }

    #[inline]
    pub unsafe fn trace_id(this: *const Self) -> usize { (*this).trace_id }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobTaskMajorVtable {
    pub destroy: unsafe fn(*mut JobTaskMajor),
    pub delete: unsafe fn(*mut JobTaskMajor),
    pub run: unsafe fn(*mut JobTaskMajor, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const JobTaskMajor, usize) -> usize,
}

pub static JOB_TASK_MAJOR_VTABLE: rt::Const<(rt::VTable<JobTaskMajorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JobTaskMajorVtable {
        destroy: JobTaskMajor::destroy,
        delete: |p0| unsafe {
            JobTaskMajor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: JobTaskMajor::run,
        get_max_concurrency: JobTaskMajor::get_max_concurrency,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobTaskMinor {
    pub base: JobTask,
    pub concurrent_marking: *mut ConcurrentMarking,
    pub trace_id: usize,
}

impl JobTaskMinor {
    #[inline]
    pub unsafe fn new(concurrent_marking: *mut ConcurrentMarking) -> Self {
        let mut this = Self {
            base: JobTask::new(),
            concurrent_marking,
            trace_id: concurrent_marking as usize
                ^ GCTracer::current_epoch(Heap::tracer((*concurrent_marking).heap)) as usize,
        };
        this.base.vptr = &raw const JOB_TASK_MINOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JobTask::destroy(this as *mut JobTask); }

    /// v8::JobTask overrides.
    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*(*this).concurrent_marking).heap)));
        if ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate) {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*(*this).concurrent_marking).heap),
                ScopeId::MINOR_MS_MARK_PARALLEL,
                ThreadKind::Main,
            ));
            // TRACE_GC is not needed here because the caller opens the right scope.
            ConcurrentMarking::run_minor((*this).concurrent_marking, delegate);
        } else {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*(*this).concurrent_marking).heap),
                ScopeId::MINOR_MS_BACKGROUND_MARKING,
                ThreadKind::Background,
            ));
            ConcurrentMarking::run_minor((*this).concurrent_marking, delegate);
        }
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        ConcurrentMarking::get_minor_max_concurrency((*this).concurrent_marking, worker_count)
    }

    #[inline]
    pub unsafe fn trace_id(this: *const Self) -> usize { (*this).trace_id }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobTaskMinorVtable {
    pub destroy: unsafe fn(*mut JobTaskMinor),
    pub delete: unsafe fn(*mut JobTaskMinor),
    pub run: unsafe fn(*mut JobTaskMinor, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const JobTaskMinor, usize) -> usize,
}

pub static JOB_TASK_MINOR_VTABLE: rt::Const<(rt::VTable<JobTaskMinorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JobTaskMinorVtable {
        destroy: JobTaskMinor::destroy,
        delete: |p0| unsafe {
            JobTaskMinor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: JobTaskMinor::run,
        get_max_concurrency: JobTaskMinor::get_max_concurrency,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorMarkingState {
    pub active_markers: AtomicI32,
}

impl MinorMarkingState {
    #[inline]
    pub unsafe fn new() -> Self { Self { active_markers: AtomicI32::from_d(0) } }

    #[inline(always)]
    pub unsafe fn marker_started(this: *mut Self) {
        AtomicBaseTrue::<i32>::fetch_add(&raw mut (*this).active_markers.base, 1, MEMORY_ORDER_RELAXED);
    }

    /// Returns true if all markers are done.
    #[inline(always)]
    pub unsafe fn marker_done(this: *mut Self) -> bool {
        AtomicBaseTrue::<i32>::fetch_sub(&raw mut (*this).active_markers.base, 1, MEMORY_ORDER_RELAXED) == 1
    }
}

impl ConcurrentMarking {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, weak_objects: *mut WeakObjects) {
        (*this).job_handle = UniquePtrJobHandle::new();
        (*this).heap = heap;
        (*this).garbage_collector = optional::<GarbageCollector>::new_garbage_collector();
        (*this).weak_objects = weak_objects;
        (*this).task_state = VectorTaskState::new();
        (*this).total_marked_bytes = AtomicUsize::from_d(0);
        (*this).another_ephemeron_iteration = atomic::<bool, AtomicBaseBool>::from_d(false);
        (*this).current_job_trace_id = optional::<usize>::new_2();
        (*this).minor_marking_state = UniquePtrMinorMarkingState::new();
        (*this).estimate_concurrency = AtomicUsize::from_d(0);
        let max_tasks: u32 = if (*V8_FLAGS.p()).concurrent_marking_max_worker_num.to_u32() == 0 {
            let object = V8::get_current_platform();
            let num_threads: i32 = ((**(object as *const *const PlatformVtable)).number_of_worker_threads)(object);
            num_threads as u32
        } else {
            (*V8_FLAGS.p()).concurrent_marking_max_worker_num.to_u32()
        };
        VectorTaskState::reserve(&raw mut (*this).task_state, max_tasks.wrapping_add(1) as usize);
        let mut i: u32 = 0;
        while i <= max_tasks {
            VectorTaskState::emplace_back_13::<*mut UniquePtrTaskState>(
                &raw mut (*this).task_state,
                &mut rt::scoped(make_unique_2::<TaskState>()).0,
            );
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrMinorMarkingState::destroy_3(&raw mut (*this).minor_marking_state);
        VectorTaskState::destroy_12(&raw mut (*this).task_state);
        UniquePtrJobHandle::destroy::<(), (), ()>(&raw mut (*this).job_handle);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for ConcurrentMarking {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ConcurrentMarking::destroy(this) }
}

impl ConcurrentMarking {
    pub unsafe fn run_major(
        this: *mut Self,
        delegate: *mut JobDelegate,
        code_flush_mode: EnumSet<CodeFlushMode>,
        mark_compact_epoch: u32,
        should_keep_ages_unchanged: bool,
    ) {
        let bytes_until_interrupt_check = (64 * KB) as usize;
        let objects_until_interrupt_check: i32 = 1000;
        let is_joining_thread: bool = ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate);
        synchronization_point!(if is_joining_thread {
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"ConcurrentMarkerMajorMainThread".as_ptr(),
                __size: 31,
                _of: std::marker::PhantomData,
            }
        } else {
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"ConcurrentMarkerMajorBgThread".as_ptr(),
                __size: 29,
                _of: std::marker::PhantomData,
            }
        });
        let task_id: u8 = ((**(delegate as *const *const JobDelegateVtable)).get_task_id)(delegate).wrapping_add(1);
        let task_state = (*VectorTaskState::index(&raw mut (*this).task_state, task_id as usize)).get();
        let cpp_heap = CppHeap::from(Heap::cpp_heap((*this).heap));
        rt::object!(
            local_marking_worklists = MarkingWorklistsLocal::construct(
                (*this).marking_worklists,
                CppHeap::create_cpp_marking_state(cpp_heap)
            )
        );
        rt::object!(local_weak_objects = WeakObjectsLocal::construct((*this).weak_objects));
        rt::local!(
            visitor = ConcurrentMarkingVisitor::construct(
                local_marking_worklists,
                local_weak_objects,
                (*this).heap,
                mark_compact_epoch,
                code_flush_mode,
                should_keep_ages_unchanged,
                GCTracer::code_flushing_increase(Heap::tracer((*this).heap)),
                &raw mut (*task_state).memory_chunk_live_bytes_map,
                &raw mut (*task_state).memory_chunk_typed_slots_map
            )
        );
        let mut native_context_inferrer = rt::room!(NativeContextInferrer);
        let native_context_stats = &raw mut (*task_state).native_context_stats;
        let mut time_ms = 0.0f64;
        let mut marked_bytes: usize = 0;
        let isolate = Heap::isolate((*this).heap);
        if (*V8_FLAGS.p()).trace_concurrent_marking.to_bool() {
            Isolate::print_with_timestamp(
                isolate,
                c"Starting major concurrent marking task %d\n".as_ptr(),
                rt::va!(task_id as i32),
            );
        }
        let mut another_ephemeron_iteration = false;
        let young_pending_allocations = Heap::young_pending_allocations((*this).heap);
        let mut young_pending_snapshot = YoungPendingAllocationsSnapshot::new();
        {
            let _scope = rt::scoped(TimedScope::new(&raw mut time_ms));
            let mut ephemeron = Ephemeron::new();
            while WorklistLocal::<Ephemeron, 64>::pop(
                &raw mut (*local_weak_objects).current_ephemerons_local,
                &raw mut ephemeron,
            ) {
                if ConcurrentMarkingVisitor::process_ephemeron(visitor, ephemeron.key, ephemeron.value) {
                    another_ephemeron_iteration = true;
                }
            }
            let cage_base = PtrComprCageBase::from_isolate(isolate);
            let is_per_context_mode = MarkingWorklistsLocal::is_per_context_mode(local_marking_worklists);
            let mut done = false;
            while !done {
                let mut current_marked_bytes: usize = 0;
                let mut objects_processed: i32 = 0;
                while current_marked_bytes < bytes_until_interrupt_check
                    && objects_processed < objects_until_interrupt_check
                {
                    let mut object = TaggedHeapObject::new();
                    if !MarkingWorklistsLocal::pop(local_marking_worklists, &raw mut object) {
                        done = true;
                        break;
                    }
                    SynchronizationPointSupport::block_if_requested(
                        SynchronizationPointSupport::get(),
                        if is_joining_thread {
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"ConcurrentMarkerMajorPerItemMainThread".as_ptr(),
                                __size: 38,
                                _of: std::marker::PhantomData,
                            }
                        } else {
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"ConcurrentMarkerMajorPerItemBgThread".as_ptr(),
                                __size: 36,
                                _of: std::marker::PhantomData,
                            }
                        },
                    );
                    objects_processed += 1;
                    YoungPendingAllocations::update_snapshot_if_outdated(
                        young_pending_allocations,
                        &raw mut young_pending_snapshot,
                    );
                    let addr = object.address();
                    if YoungPendingAllocationsSnapshot::contains(&raw const young_pending_snapshot, addr) {
                        MarkingWorklistsLocal::push_on_hold(local_marking_worklists, object);
                    } else {
                        let map = HeapObject::map_with_tag(object.arrow(), ACQUIRE_LOAD);
                        // The marking worklist should never contain filler objects.
                        check!(!is_free_space_or_filler_map(map), c"!IsFreeSpaceOrFillerMap(map)");
                        if is_per_context_mode {
                            let mut context: usize = 0;
                            if NativeContextInferrer::infer(
                                &raw mut native_context_inferrer,
                                cage_base,
                                map,
                                object,
                                &raw mut context,
                            ) {
                                MarkingWorklistsLocal::switch_to_context(local_marking_worklists, context);
                            }
                        }
                        let visited_size = HeapVisitorVtable::<ConcurrentMarkingVisitor>::visit_map_(
                            visitor as *mut HeapVisitorVtable<ConcurrentMarkingVisitor>,
                            map,
                            object,
                        );
                        ConcurrentMarkingVisitor::increment_live_bytes_cached(
                            visitor,
                            sbx_cast_ptr::<BasePage, MutablePage, CastTraitsMutablePage>(
                                BasePage::from_heap_object_isolate(Heap::isolate((*this).heap), object),
                            ),
                            visited_size as isize,
                        );
                        if is_per_context_mode {
                            NativeContextStats::increment_size(
                                native_context_stats,
                                MarkingWorklistsLocal::context(local_marking_worklists),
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
                AsAtomicImpl::<isize>::relaxed_store::<usize, AsAtomicImplCastHelper<isize, usize>>(
                    &raw mut (*task_state).marked_bytes,
                    marked_bytes,
                );
                if ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate) {
                    break;
                }
            }
            check!(
                WorklistLocal::<Ephemeron, 64>::is_local_empty(
                    &raw const (*local_weak_objects).current_ephemerons_local
                ),
                c"local_weak_objects.current_ephemerons_local.IsLocalEmpty()"
            );
            MarkingWorklistsLocal::publish(local_marking_worklists);
            WeakObjectsLocal::publish(local_weak_objects);
            AsAtomicImpl::<isize>::relaxed_store::<usize, AsAtomicImplCastHelper<isize, usize>>(
                &raw mut (*task_state).marked_bytes,
                0,
            );
            AtomicBaseTrue::<usize>::add_assign(&raw mut (*this).total_marked_bytes.base, marked_bytes);
            if another_ephemeron_iteration {
                Self::set_another_ephemeron_iteration(this, true);
            }
        }
        if (*V8_FLAGS.p()).trace_concurrent_marking.to_bool() {
            Isolate::print_with_timestamp(
                Heap::isolate((*this).heap),
                c"Major task %d concurrently marked %dKB in %.2fms\n".as_ptr(),
                rt::va!(task_id as i32, (marked_bytes / KB as usize) as i32, time_ms),
            );
        }
    }

    #[inline(always)]
    pub unsafe fn run_minor_impl<const MARKING_MODE: i32, const N: usize>(
        this: *mut Self,
        delegate: *mut JobDelegate,
    ) -> usize
    where
        YoungGenerationMarkingVisitorVtable<MARKING_MODE>: rt::Destroy
            + collection_barrier::Construct<Heap>
            + VisitObjectViaSlotInRememberedSet<CompressedMaybeObjectSlot>
            + VisitObjectViaSlotInRememberedSet<FullMaybeObjectSlot>,
        HeapVisitorVtable<YoungGenerationMarkingVisitorVtable<MARKING_MODE>>: Visit,
    {
        let is_joining_thread: bool = ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate);
        let mut marked_bytes: usize = 0;
        let mut current_marked_bytes: usize = 0;
        let mut objects_processed: i32 = 0;
        let young_pending_allocations = Heap::young_pending_allocations((*this).heap);
        let mut young_pending_snapshot = YoungPendingAllocationsSnapshot::new();
        rt::object!(
            YoungGenerationMarkingVisitorVtable<MARKING_MODE>,
            visitor =
                <YoungGenerationMarkingVisitorVtable<MARKING_MODE> as collection_barrier::Construct<Heap>>::construct(
                    (*this).heap
                )
        );
        let mut remembered_sets = YoungGenerationRememberedSetsMarkingWorklistLocal::new(
            MinorMarkSweepCollector::remembered_sets_marking_handler(Heap::minor_mark_sweep_collector((*this).heap)),
        );
        let marking_worklists_local =
            YoungGenerationMarkingVisitorVtable::<MARKING_MODE>::marking_worklists_local(visitor);
        let isolate = Heap::isolate((*this).heap);
        MinorMarkingState::marker_started((*this).minor_marking_state.arrow());
        loop {
            {
                if ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate) {
                    MarkingWorklistsLocal::merge_on_hold(marking_worklists_local);
                }
                let mut heap_object = TaggedHeapObject::new();
                let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                    Heap::tracer((*this).heap),
                    ScopeId::MINOR_MS_BACKGROUND_MARKING_CLOSURE,
                    ThreadKind::Background,
                ));
                while MarkingWorklistsLocal::pop(marking_worklists_local, &raw mut heap_object) {
                    SynchronizationPointSupport::block_if_requested(
                        SynchronizationPointSupport::get(),
                        if is_joining_thread {
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"ConcurrentMarkerMinorPerItemMainThread".as_ptr(),
                                __size: 38,
                                _of: std::marker::PhantomData,
                            }
                        } else {
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"ConcurrentMarkerMinorPerItemBgThread".as_ptr(),
                                __size: 36,
                                _of: std::marker::PhantomData,
                            }
                        },
                    );
                    YoungPendingAllocations::update_snapshot_if_outdated(
                        young_pending_allocations,
                        &raw mut young_pending_snapshot,
                    );
                    if YoungPendingAllocationsSnapshot::contains(
                        &raw const young_pending_snapshot,
                        HeapObject::address(heap_object.arrow()),
                    ) {
                        MarkingWorklistsLocal::push_on_hold(
                            YoungGenerationMarkingVisitorVtable::<MARKING_MODE>::marking_worklists_local(visitor),
                            heap_object,
                        );
                    } else {
                        let map = HeapObject::map(heap_object.arrow());
                        let visited_size =
                            <HeapVisitorVtable<YoungGenerationMarkingVisitorVtable<MARKING_MODE>> as Visit>::visit(
                                visitor as *mut HeapVisitorVtable<YoungGenerationMarkingVisitorVtable<MARKING_MODE>>,
                                map,
                                heap_object,
                            );
                        if visited_size != 0 {
                            current_marked_bytes = current_marked_bytes.wrapping_add(visited_size);
                            YoungGenerationMarkingVisitorVtable::<MARKING_MODE>::increment_live_bytes_cached::<N>(
                                visitor,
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
                        if ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate) {
                            MinorMarkingState::marker_done((*this).minor_marking_state.arrow());
                            return marked_bytes;
                        }
                        objects_processed = 0;
                        current_marked_bytes = 0;
                    }
                }
            }
            if !YoungGenerationRememberedSetsMarkingWorklistLocal::process_next_item::<MARKING_MODE>(
                &raw mut remembered_sets,
                visitor,
            ) {
                break;
            }
        }
        if MinorMarkingState::marker_done((*this).minor_marking_state.arrow()) {
            // This is the last active marker and it ran out of work. Request GC
            // finalization.
            MinorMarkSweepCollector::request_gc(Heap::minor_mark_sweep_collector((*this).heap));
        }
        marked_bytes.wrapping_add(current_marked_bytes)
    }
}

pub const BYTES_UNTIL_INTERRUPT_CHECK: usize = (64 * KB) as usize;

pub const OBJECTS_UNTIL_INTERRUPT_CHECK: i32 = 1000;

impl ConcurrentMarking {
    pub unsafe fn run_minor(this: *mut Self, delegate: *mut JobDelegate) {
        let task_id: u8 = ((**(delegate as *const *const JobDelegateVtable)).get_task_id)(delegate).wrapping_add(1);
        let mut time_ms = 0.0f64;
        let isolate = Heap::isolate((*this).heap);
        if (*V8_FLAGS.p()).trace_concurrent_marking.to_bool() {
            Isolate::print_with_timestamp(
                isolate,
                c"Starting minor concurrent marking task %d\n".as_ptr(),
                rt::va!(task_id as i32),
            );
        }
        let marked_bytes: usize = {
            let _scope = rt::scoped(TimedScope::new(&raw mut time_ms));
            if MinorMarkSweepCollector::is_in_atomic_pause(Heap::minor_mark_sweep_collector((*this).heap)) {
                // This gets a lower bound for estimated concurrency as we may have marked
                // most of the graph concurrently already and may not be using parallism
                // as much.
                AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).estimate_concurrency.base, 1, MEMORY_ORDER_RELAXED);
                Self::run_minor_impl::<
                    { YoungGenerationMarkingVisitationMode::Parallel as i32 },
                    {
                        YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::ENTRIES_MASK
                    },
                >(this, delegate)
            } else {
                Self::run_minor_impl::<
                    { YoungGenerationMarkingVisitationMode::Concurrent as i32 },
                    {
                        YoungGenerationMarkingVisitorVtable::<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>::ENTRIES_MASK
                    },
                >(this, delegate)
            }
        };
        if (*V8_FLAGS.p()).trace_concurrent_marking.to_bool() {
            Isolate::print_with_timestamp(
                Heap::isolate((*this).heap),
                c"Minor task %d concurrently marked %dKB in %.2fms\n".as_ptr(),
                rt::va!(task_id as i32, (marked_bytes / KB as usize) as i32, time_ms),
            );
        }
    }

    pub unsafe fn get_major_max_concurrency(this: *mut Self, worker_count: usize) -> usize {
        let mut marking_items =
            Worklist::<TaggedHeapObject, 64>::size(MarkingWorklists::default_worklist((*this).marking_worklists));
        let range = MarkingWorklists::context_worklists((*this).marking_worklists);
        for worklist in
            rt::each(VectorContextWorklistPair::begin_const(range).__i, VectorContextWorklistPair::end_const(range).__i)
        {
            marking_items =
                marking_items.wrapping_add(Worklist::<TaggedHeapObject, 64>::size((*worklist).worklist.arrow()));
        }
        let work =
            marking_items.max(Worklist::<Ephemeron, 64>::size(&raw const (*(*this).weak_objects).current_ephemerons));
        let mut jobs = worker_count.wrapping_add(work);
        jobs = VectorTaskState::size(&raw const (*this).task_state).wrapping_sub(1).min(jobs);
        if Heap::should_optimize_for_battery((*this).heap) {
            return jobs.min(1);
        }
        jobs
    }

    pub unsafe fn get_minor_max_concurrency(this: *mut Self, worker_count: usize) -> usize {
        let marking_items =
            Worklist::<TaggedHeapObject, 64>::size(MarkingWorklists::default_worklist((*this).marking_worklists))
                .wrapping_add(YoungGenerationRememberedSetsMarkingWorklist::remaining_remembered_sets_marking_iteams(
                    MinorMarkSweepCollector::remembered_sets_marking_handler(Heap::minor_mark_sweep_collector(
                        (*this).heap,
                    )),
                ));
        let mut jobs = worker_count.wrapping_add(marking_items);
        jobs = VectorTaskState::size(&raw const (*this).task_state).wrapping_sub(1).min(jobs);
        if Heap::should_optimize_for_battery((*this).heap) {
            return jobs.min(1);
        }
        jobs
    }

    /// Schedules asynchronous job to perform concurrent marking at |priority|.
    /// Objects in the heap should not be moved while these are active (can be
    /// stopped safely via stop() or PauseScope).
    pub unsafe fn try_schedule_job(this: *mut Self, garbage_collector: GarbageCollector, mut priority: TaskPriority) {
        if matches!(garbage_collector, GarbageCollector::MARK_COMPACTOR)
            && !MarkCompactCollector::use_background_threads_in_cycle(Heap::mark_compact_collector((*this).heap))
        {
            return;
        }
        if matches!(garbage_collector, GarbageCollector::MINOR_MARK_SWEEPER)
            && !MinorMarkSweepCollector::use_background_threads_in_cycle(Heap::minor_mark_sweep_collector((*this).heap))
        {
            return;
        }
        if (*V8_FLAGS.p()).concurrent_marking_high_priority_threads.to_bool() {
            priority = TaskPriority::UserBlocking;
        }
        (*this).garbage_collector = optional::<GarbageCollector>::from_v_ref(garbage_collector);
        if matches!(garbage_collector, GarbageCollector::MARK_COMPACTOR) {
            MarkingWorklistsLocal::publish(MarkCompactCollector::local_marking_worklists(
                Heap::mark_compact_collector((*this).heap),
            ));
            (*this).marking_worklists =
                MarkCompactCollector::marking_worklists(Heap::mark_compact_collector((*this).heap));
            rt::scoped!(
                UniquePtrJobTaskMajor,
                job = make_unique::<JobTaskMajor>(JobTaskMajor::new(
                    this,
                    MarkCompactCollector::epoch(Heap::mark_compact_collector((*this).heap)),
                    MarkCompactCollector::code_flush_mode(Heap::mark_compact_collector((*this).heap)),
                    Heap::should_current_gc_keep_ages_unchanged((*this).heap)
                ))
            );
            optional::<usize>::emplace(&raw mut (*this).current_job_trace_id, &mut JobTaskMajor::trace_id(job.arrow()));
            UniquePtrJobHandle::assign_move::<(), ()>(
                &raw mut (*this).job_handle,
                &mut rt::scoped(Platform::post_job(
                    V8::get_current_platform(),
                    priority,
                    UniquePtrJobTask::from_unique_ptr::<UniquePtrJobTaskMajor, JobTaskMajor>(&raw mut job),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_97_VALUE.p() }),
                ))
                .0,
            );
        } else {
            UniquePtrMinorMarkingState::assign_move_unique_ptr_move_2(
                &raw mut (*this).minor_marking_state,
                &mut rt::scoped(make_unique::<MinorMarkingState>(MinorMarkingState::new())).0,
            );
            MarkingWorklistsLocal::publish(MinorMarkSweepCollector::local_marking_worklists(
                Heap::minor_mark_sweep_collector((*this).heap),
            ));
            (*this).marking_worklists =
                MinorMarkSweepCollector::marking_worklists(Heap::minor_mark_sweep_collector((*this).heap));
            rt::scoped!(UniquePtrJobTaskMinor, job = make_unique::<JobTaskMinor>(JobTaskMinor::new(this)));
            optional::<usize>::emplace(&raw mut (*this).current_job_trace_id, &mut JobTaskMinor::trace_id(job.arrow()));
            UniquePtrJobHandle::assign_move::<(), ()>(
                &raw mut (*this).job_handle,
                &mut rt::scoped(Platform::post_job(
                    V8::get_current_platform(),
                    priority,
                    UniquePtrJobTask::from_unique_ptr::<UniquePtrJobTaskMinor, JobTaskMinor>(&raw mut job),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_454_VALUE.p() }),
                ))
                .0,
            );
        }
    }

    pub unsafe fn is_work_left(this: *const Self) -> bool {
        if eq_v_garbage_collector(&raw const (*this).garbage_collector, &GarbageCollector::MARK_COMPACTOR) {
            return !MarkingWorklists::is_empty((*this).marking_worklists)
                || !Worklist::<Ephemeron, 64>::is_empty(&raw const (*(*this).weak_objects).current_ephemerons);
        }
        !Worklist::<TaggedHeapObject, 64>::is_empty(MarkingWorklists::default_worklist((*this).marking_worklists))
            || YoungGenerationRememberedSetsMarkingWorklist::remaining_remembered_sets_marking_iteams(
                MinorMarkSweepCollector::remembered_sets_marking_handler(Heap::minor_mark_sweep_collector(
                    (*this).heap,
                )),
            ) > 0
    }

    /// Schedules asynchronous job to perform concurrent marking at |priority| if
    /// not already running, otherwise adjusts the number of workers running job
    /// and the priority if different from the default UserVisible.
    pub unsafe fn reschedule_job_if_needed(
        this: *mut Self,
        garbage_collector: GarbageCollector,
        priority: TaskPriority,
    ) {
        if matches!(garbage_collector, GarbageCollector::MARK_COMPACTOR)
            && !MarkCompactCollector::use_background_threads_in_cycle(Heap::mark_compact_collector((*this).heap))
        {
            return;
        }
        if matches!(garbage_collector, GarbageCollector::MINOR_MARK_SWEEPER)
            && !MinorMarkSweepCollector::use_background_threads_in_cycle(Heap::minor_mark_sweep_collector((*this).heap))
        {
            return;
        }
        if Heap::is_tearing_down((*this).heap) {
            return;
        }
        if Self::is_stopped(this) {
            // This DCHECK is for the case that concurrent marking was paused.
            Self::try_schedule_job(this, garbage_collector, priority);
        } else {
            if matches!(garbage_collector, GarbageCollector::MARK_COMPACTOR) {
                MarkingWorklistsLocal::publish(MarkCompactCollector::local_marking_worklists(
                    Heap::mark_compact_collector((*this).heap),
                ));
            } else {
                MarkingWorklistsLocal::publish(MinorMarkSweepCollector::local_marking_worklists(
                    Heap::minor_mark_sweep_collector((*this).heap),
                ));
            }
            if !Self::is_work_left(this) {
                return;
            }
            if !matches!(priority, TaskPriority::UserVisible) {
                let object = (*this).job_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).update_priority)(object, priority as u8);
            }
            let object = (*this).job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).notify_concurrency_increase)(object);
        }
    }

    /// Waits for scheduled job to complete.
    pub unsafe fn join(this: *mut Self) {
        if !(*this).job_handle.to_bool()
            || !{
                let object = (*this).job_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).is_valid)(object)
            }
        {
            return;
        }
        let object = (*this).job_handle.arrow();
        ((**(object as *const *const JobHandleVtable)).join)(object);
        OptionalDestructBaseTrue::<usize>::reset(&raw mut (*this).current_job_trace_id.base.base.base.base.base.base);
        OptionalDestructBaseTrue::<GarbageCollector>::reset(
            &raw mut (*this).garbage_collector.base.base.base.base.base.base,
        );
        UniquePtrMinorMarkingState::reset_ptr(
            &raw mut (*this).minor_marking_state,
            std::ptr::null_mut::<MinorMarkingState>(),
        );
    }

    /// Joins scheduled job for testing.
    pub unsafe fn join_job_for_testing(this: *mut Self) {
        if !(*this).job_handle.to_bool()
            || !{
                let object = (*this).job_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).is_valid)(object)
            }
        {
            return;
        }
        let object = (*this).job_handle.arrow();
        ((**(object as *const *const JobHandleVtable)).join)(object);
    }

    /// Preempts ongoing job ASAP. Returns true if concurrent marking was in
    /// progress, false otherwise.
    pub unsafe fn pause(this: *mut Self) -> bool {
        if !(*this).job_handle.to_bool()
            || !{
                let object = (*this).job_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).is_valid)(object)
            }
        {
            return false;
        }
        let object = (*this).job_handle.arrow();
        ((**(object as *const *const JobHandleVtable)).cancel)(object);
        true
    }

    /// Checks if all threads are stopped.
    pub unsafe fn is_stopped(this: *mut Self) -> bool {
        if !(*V8_FLAGS.p()).concurrent_marking.to_bool() && !(*V8_FLAGS.p()).parallel_marking.to_bool() {
            return true;
        }
        !(*this).job_handle.to_bool()
            || !{
                let object = (*this).job_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).is_valid)(object)
            }
    }

    pub unsafe fn resume(this: *mut Self) {
        Self::reschedule_job_if_needed(
            this,
            *optional::<GarbageCollector>::value_mut(&raw mut (*this).garbage_collector),
            TaskPriority::UserVisible,
        );
    }

    /// Flushes native context sizes to the given table of the main thread.
    pub unsafe fn flush_native_contexts(this: *mut Self, main_stats: *mut NativeContextStats) {
        let mut i: usize = 1;
        while i < VectorTaskState::size(&raw const (*this).task_state) {
            NativeContextStats::merge(
                main_stats,
                &raw const (*(*VectorTaskState::index(&raw mut (*this).task_state, i)).arrow()).native_context_stats,
            );
            NativeContextStats::clear(
                &raw mut (*(*VectorTaskState::index(&raw mut (*this).task_state, i)).arrow()).native_context_stats,
            );
            i += 1;
        }
    }

    /// Flushes memory chunk data.
    pub unsafe fn flush_memory_chunk_data(this: *mut Self) {
        for task_state in rt::each(
            VectorTaskState::begin(&raw mut (*this).task_state).__i,
            VectorTaskState::end(&raw mut (*this).task_state).__i,
        ) {
            MemoryChunkLiveBytesMap::flush_and_clear(&raw mut (*(*task_state).arrow()).memory_chunk_live_bytes_map);
            let range = &raw mut (*(*task_state).arrow()).memory_chunk_typed_slots_map;
            let mut begin = CachedUnorderedMapMutablePage::begin(range);
            let end = CachedUnorderedMapMutablePage::end(range);
            while ne_2::<
                FlatHashMapPolicy<*mut MutablePage, UniquePtrTypedSlots>,
                HashMutablePage,
                map_slot_type<*mut MutablePage, UniquePtrTypedSlots>,
            >(&raw const begin, &raw const end)
            {
                let parts = RawHashSetIteratorMutablePage::deref(&raw const begin);
                let page = &raw const (*parts).first;
                let typed_slots = &raw mut (*parts).second;
                RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::merge_typed(
                    *page,
                    UniquePtrTypedSlots::new_move(typed_slots),
                );
                RawHashSetIteratorMutablePage::inc(&raw mut begin);
            }
            CachedUnorderedMapMutablePage::clear(&raw mut (*(*task_state).arrow()).memory_chunk_typed_slots_map);
            (*(*task_state).arrow()).marked_bytes = 0;
        }
        AtomicUsize::assign(&raw mut (*this).total_marked_bytes, 0);
    }

    pub unsafe fn total_marked_bytes(this: *mut Self) -> usize {
        let mut result: usize = 0;
        let mut i: usize = 1;
        while i < VectorTaskState::size(&raw const (*this).task_state) {
            result = result.wrapping_add(AsAtomicImpl::<isize>::relaxed_load_usize(
                &raw mut (*(*VectorTaskState::index(&raw mut (*this).task_state, i)).arrow()).marked_bytes,
            ));
            i += 1;
        }
        result = result.wrapping_add(AtomicBaseUsize::to_usize(&raw const (*this).total_marked_bytes.base.base));
        result
    }
}
