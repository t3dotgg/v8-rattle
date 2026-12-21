// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/mark-compact-inl.h, src/heap/mark-compact.cc, src/heap/mark-compact.h

use std::marker::PhantomData;
use std::ptr;
use crate::builtin_definitions::builtin;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_internal::{CppHeapPointerTagRange, KB, MB, NULL_ADDRESS};
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::{__unwrap_iter_impl, copy_if, sort_with_comp_2};
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::compare::{CmpUnspecifiedParam, gt_strong_ordering_2};
use crate::lib::functional::{__policy_storage, function_5, function_7};
use crate::lib::iterator::{__wrap_iter, back_inserter};
use crate::lib::memory::{allocator, default_delete, make_unique, shared_ptr, unique_ptr};
use crate::lib::optional::{
    OptionalFnFunction_4, OptionalMutexGuard, OptionalProfilingMigrationObserver, OptionalRwxMemoryWriteScope,
    optional_2, optional_3,
};
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_176_VALUE, SOURCE_LOCATION_IMPL_291_VALUE, SOURCE_LOCATION_IMPL_55_VALUE, source_location,
};
use crate::lib::sstream::stringstream;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::{
    VectorEvacuator, VectorNativeContext, VectorParallelItem, VectorParallelWorkItem, VectorUpdatingItem,
    VectorUsizePairNormalPage, VectorWeakArrayList, vector,
};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq, check_implies, check_null, unreachable};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::small_vector::{ParallelItemList, SmallVector};
use crate::src::base::strong_alias::{ClearFreedMemoryMode, JSDispatchHandle, SafeHeapObjectSize, eq_2};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::assert_scope::AllowDeoptimization;
use crate::src::common::code_memory_access::{ThreadIsolation, WritableJitAllocation, WritableJitPage};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AccessMode, AllocationSpace, CodeFlushMode, CompactionSpaceKind, ConcurrencyMode, GarbageCollector,
    HeapObjectReferenceType, NULL_JS_DISPATCH_HANDLE, OBJECT_ALIGNMENT_MASK, PtrComprCageBase, RELAXED_LOAD,
    RELAXED_STORE, RELEASE_STORE, RecordYoungSlot, ThreadKind, TrustedPointerMode, ZAP_VALUE, to_string,
};
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::copies::lib::memory::{
    make_unique_evacuator, make_unique_main_marking_visitor, make_unique_parallel_clearing_job,
    make_unique_weak_objects_local, make_unique_with_args_marking_worklists_local,
    make_unique_with_args_page_evacuation_job, make_unique_with_args_parallel_item,
    make_unique_with_args_pointers_updating_job,
};
use crate::src::deoptimizer::deoptimize_reason::LazyDeoptimizeReason;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::frames::StackFrameIterator;
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::HandleScope;
use crate::src::heap::allocation_result::AllocationResult;
use crate::src::heap::array_buffer_sweeper::{ArrayBufferSweeperSweepingType, TreatAllYoungAsPromoted};
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, BasicSlotSetAccessMode, EmptyBucketMode, SlotCallbackResult};
use crate::src::heap::base::incremental_marking_schedule::IncrementalMarkingSchedule;
use crate::src::heap::base::worklist::WorklistLocal;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::cppgc_internal::heap_config::CollectionType;
use crate::src::heap::cppgc_js::cpp_heap::{CppHeap, GarbageCollectionFlagValues};
use crate::src::heap::evacuation_allocator::EvacuationAllocator;
use crate::src::heap::free_list::FreeMode;
use crate::src::heap::gc_tracer::{GCTracer, GCTracerScope, ScopeId};
use crate::src::heap::heap::{Heap, IterateRootsMode, SkipRoot, StackScanMode, WeakObjectRetainer};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::{HeapVisitor, UsePrecomputedObjectSize};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::index_generator::IndexGenerator;
use crate::src::heap::large_page::{CastTraitsLargePage, LargePage};
use crate::src::heap::large_spaces::{LargeObjectSpace, OldLargeObjectSpace};
use crate::src::heap::live_object_range::LiveObjectRange;
use crate::src::heap::mark_sweep_utilities::{ExternalStringTableCleanerVisitor, is_cpp_heap_marking_finished};
use crate::src::heap::marking::{LivenessMode, MarkBit, MarkingBitmap, MarkingHelper, WorklistTarget};
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::marking_state::{MarkingState, NonAtomicMarkingState};
use crate::src::heap::marking_visitor::{FullMarkingVisitorBase, MarkingVisitorBase};
use crate::src::heap::marking_worklist::{MarkingWorklists, MarkingWorklistsLocal};
use crate::src::heap::memory_allocator::MemoryAllocatorFreeMode;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::memory_measurement::{NativeContextInferrer, NativeContextStats};
use crate::src::heap::mutable_page::{CastTraitsMutablePage, MutablePage, RememberedSetType};
use crate::src::heap::new_spaces::SemiSpaceNewSpace;
use crate::src::heap::normal_page::{CastTraitsNormalPage, NormalPage};
use crate::src::heap::object_stats::ObjectStatsCollector;
use crate::src::heap::paged_spaces::{
    HeapObjectRange, OldGenerationMemoryChunkIterator, PagedSpace, PagedSpaceBase, StickySpace,
};
use crate::src::heap::parallel_work_item::ParallelWorkItem;
use crate::src::heap::remembered_set::{RememberedSet, UpdateTypedSlotHelper};
use crate::src::heap::slot_set::SlotType;
use crate::src::heap::spaces::{MemoryChunkIterator, ObjectIterator};
use crate::src::heap::sweeper::Sweeper;
use crate::src::heap::weak_object_worklists::{
    DispatchHandleAndCode, Ephemeron, HeapObjectAndCode, HeapObjectAndSlot, TrustedObjectAndSlot, WeakObjects,
    WeakObjectsLocal,
};
use crate::src::heap::zapping::{should_zap_garbage, zap_block};
use crate::src::init::v8::V8;
use crate::src::logging::tracing_flags::{GC_STATS, TracingFlags};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    CastTraitsImpl, cast, is, sbx_cast, sbx_cast_ptr, sbx_cast_ptr_const, trusted_cast, unchecked_cast,
};
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::{
    CompressObject, CompressedHeapObjectSlot, CompressedMaybeObjectSlot, CompressedObjectSlot, InstructionStreamSlot,
    OffHeapCompressedObjectSlot, OffHeapObjectSlot, ProtectedMaybeObjectSlot, ProtectedPointerSlot,
};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{FixedArray, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{ELEMENTS_START_INDEX, ENTRY_SIZE, EphemeronHashTable};
use crate::src::objects::heap_object::{
    HeapObject, is_descriptor_array_heap_object, is_external_string_heap_object, is_free_space_or_filler, is_map,
    is_uncompiled_data_heap_object,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, JSWeakRef, RemoveUnregisterTokenMode, WeakCell};
use crate::src::objects::map::{Map, VisitorId};
use crate::src::objects::map_word::MapWord;
use crate::src::objects::maybe_object::{cleared_trusted_value, cleared_value};
use crate::src::objects::name::Symbol;
use crate::src::objects::object_predicates::{is_heap_object, is_smi_object};
use crate::src::objects::objects::{CastTraitsBytecodeArray, CastTraitsUncompiledData, Object, WriteBarrierMode};
use crate::src::objects::objects_body_descriptors::InstructionStreamBodyDescriptor;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::property_details::INVALID_ENUM_CACHE_SENTINEL;
use crate::src::objects::shared_function_info::{SharedFunctionInfo, UncompiledData, UncompiledDataWithoutPreparseData};
use crate::src::objects::slots::{
    ExternalPointerSlot, FullMaybeObjectSlot, FullObjectSlot, SLOT_DATA_SIZE_U32, SLOT_DATA_SIZE_USIZE, SlotBase,
    TrustedPointerSlot, WriteProtectedSlot, memset_tagged_slot_base,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ExternalString, String, ThinString};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion, make_weak_heap_object};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::transitions::{TransitionArray, TransitionsAccessor};
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::union::{HeapObjectReference, MaybeObject, Union3};
use crate::src::objects::visitors::{
    ClientObjectVisitor, ClientRootVisitor, ObjectVisitor, ObjectVisitorWithCageBases, Root, RootVisitor,
    RootVisitorVtable, SyncTag,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
use crate::src::sandbox::external_entity_table::{ExternalEntityTable, ExternalEntityTableSpace};
use crate::src::sandbox::external_pointer_table::{
    ExternalPointerTable, ExternalPointerTableEntry, ExternalPointerTableSpace,
};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
use crate::src::sandbox::sandbox::outside_sandbox;
use crate::src::sandbox::segmented_table::SegmentedTable;
use crate::src::sandbox::trusted_pointer_table::{TrustedPointerTable, TrustedPointerTableEntry};
use crate::src::sandbox::trusted_pointer_tag::BYTECODE_ARRAY_TRUSTED_POINTER_TAG;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::tracing::tracing_category_observer::TracingCategoryObserver;
use crate::src::utils::utils::{TimedScope, print_isolate, printf};
use crate::src::wasm::wasm_code_pointer_table::{WasmCodePointerTableEntry, get_process_wide_wasm_code_pointer_table};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapHeapObject;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetNormalPage, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetHeapObject, RawHashSetIteratorHeapObject, ne_2, ne_4, raw_hash_set_2,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    include::v8_internal::is_shared_external_pointer_type, src::heap::heap_layout::TrustedHeapLayout,
    src::heap::read_only_heap::ReadOnlyHeap, src::heap::slot_set::TypedSlots,
    src::objects::heap_object::is_ephemeron_hash_table,
    src::objects::heap_object::is_js_finalization_registry_heap_object, src::objects::heap_object::is_thin_string,
    src::objects::heap_object::is_weak_cell,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootMarkingVisitor {
    pub base: RootVisitor,
    pub collector: Ptr<MarkCompactCollector>,
}

rt::derives!(RootMarkingVisitor, base: RootVisitor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootMarkingVisitorVtable {
    pub destroy: unsafe fn(*mut RootMarkingVisitor),
    pub delete: unsafe fn(*mut RootMarkingVisitor),
    pub visit_root_pointers: unsafe fn(*mut RootMarkingVisitor, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut RootMarkingVisitor, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut RootMarkingVisitor, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut RootMarkingVisitor, usize, usize),
    pub synchronize: unsafe fn(*mut RootMarkingVisitor, u32),
    pub collector: unsafe fn(*const RootMarkingVisitor) -> i32,
}

impl rt::Destroy for RootMarkingVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut RootMarkingVisitor) { RootMarkingVisitor::destroy(&*this) }
}

pub static ROOT_MARKING_VISITOR_VTABLE: rt::Const<(rt::VTable<RootMarkingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RootMarkingVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                (*p0).visit_root_pointers(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3), rt::same_bytes(p4))
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                (*p0).visit_root_pointer(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_compressed_root_pointers(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                (*p0).visit_running_code(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { Ptr::new(p0 as *mut RootVisitor).synchronize(SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
        },
    },));

/// Collector for young and old generation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector {
    pub heap: Ptr<Heap>,
    pub mutex: Mutex,
    pub page_parallel_job_semaphore: Semaphore,
    pub uses_shared_heap: bool,
    pub is_shared_space_isolate: bool,
    /// True if we are collecting slots to perform evacuation from evacuation
    /// candidates.
    pub compacting: bool,
    pub black_allocation: bool,
    pub have_code_to_deoptimize: bool,
    pub parallel_marking: bool,
    pub marking_worklists: MarkingWorklists,
    pub local_marking_worklists: unique_ptr<MarkingWorklistsLocal, default_delete<MarkingWorklistsLocal>>,
    pub weak_objects: WeakObjects,
    pub marking_visitor: unique_ptr<MainMarkingVisitor, default_delete<MainMarkingVisitor>>,
    pub local_weak_objects: unique_ptr<WeakObjectsLocal, default_delete<WeakObjectsLocal>>,
    pub native_context_inferrer: NativeContextInferrer,
    pub native_context_stats: NativeContextStats,
    /// Candidates for pages that should be evacuated.
    pub evacuation_candidates: vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>,
    /// Pages that are actually processed during evacuation.
    pub old_space_evacuation_pages: vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>,
    pub new_space_evacuation_pages: vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>,
    pub aborted_evacuation_candidates_due_to_oom: VectorUsizePairNormalPage,
    pub aborted_evacuation_candidates_due_to_flags: vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>,
    pub promoted_large_pages: vector<Ptr<LargePage>, allocator<Ptr<LargePage>>>,
    pub aborted_evacuation_candidates_due_to_running_code: FlatHashSetNormalPage,
    /// Map which stores ephemeron pairs for the linear-time algorithm.
    pub key_to_values: FlatHashMapHeapObject,
    pub marking_state: Ptr<MarkingState>,
    pub non_atomic_marking_state: Ptr<NonAtomicMarkingState>,
    pub sweeper: Ptr<Sweeper>,
    /// Counts the number of major mark-compact collections. The counter is
    /// incremented right after marking. This is used for:
    /// - marking descriptor arrays. See NumberOfMarkedDescriptors. Only the lower
    ///   two bits are used, so it is okay if this counter overflows and wraps
    ///   around.
    pub epoch: u32,
    /// Bytecode flushing is disabled when the code coverage mode is changed. Since
    /// that can happen while a GC is happening and we need the
    /// code_flush_mode to remain the same through out a GC, we record this at
    /// the start of each GC.
    pub code_flush_mode: EnumSet<CodeFlushMode>,
    pub empty_new_space_pages_to_be_swept: vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>,
    pub use_background_threads_in_cycle: bool,
    pub in_conservative_stack_scanning: bool,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StartCompactionMode {
    Incremental,
    Atomic,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MarkCompactCollectorCallOrigin {
    IncrementalMarkingStep,
    AtomicGC,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EphemeronResult {
    /// Both key and value are still unmarked.
    Unresolved,
    /// Value got marked because key was already marked.
    MarkedValue,
    /// Value is already marked or always live in this GC.
    Resolved,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordRelocSlotInfo {
    pub page_metadata: Ptr<MutablePage>,
    pub slot_type: SlotType,
    pub offset: u32,
}

impl MarkCompactCollector {
    #[inline]
    pub unsafe fn epoch(&self) -> u32 { self.epoch }

    #[inline]
    pub unsafe fn code_flush_mode(&self) -> EnumSet<CodeFlushMode> { self.code_flush_mode }

    #[inline]
    pub unsafe fn marking_worklists(&self) -> Ptr<MarkingWorklists> { self.marking_worklists.p() }

    #[inline]
    pub unsafe fn local_marking_worklists(&self) -> Ptr<MarkingWorklistsLocal> { self.local_marking_worklists.get() }

    #[inline]
    pub unsafe fn weak_objects(&self) -> Ptr<WeakObjects> { self.weak_objects.p() }

    #[inline]
    pub unsafe fn local_weak_objects(&self) -> Ptr<WeakObjectsLocal> { self.local_weak_objects.get() }

    #[inline]
    pub unsafe fn use_background_threads_in_cycle(&self) -> bool { self.use_background_threads_in_cycle }

    #[inline]
    pub unsafe fn heap_mut(&self) -> Ptr<Heap> { self.heap }

    #[inline]
    pub unsafe fn heap(&self) -> Ptr<Heap> { self.heap }

    // Include the non-inl header before the rest of the headers.

    /// Marks the object and adds it to the worklist.
    #[inline(always)]
    pub unsafe fn mark_object(&self, obj: TaggedHeapObject, target_worklist: WorklistTarget) {
        rt::dcheck!(ReadOnlyHeap::contains_heap_object(obj) || self.heap.contains(obj));
        MarkingHelper::try_mark_and_push(
            self.heap,
            self.local_marking_worklists.get(),
            self.marking_state,
            target_worklist,
            obj,
        );
    }

    /// Marks the root object and adds it to the worklist.
    #[inline(always)]
    pub unsafe fn mark_root_object(&self, root: Root, obj: TaggedHeapObject, target_worklist: WorklistTarget) {
        rt::dcheck!(ReadOnlyHeap::contains_heap_object(obj) || self.heap.contains(obj));
        MarkingHelper::try_mark_and_push(
            self.heap,
            self.local_marking_worklists.get(),
            self.marking_state,
            target_worklist,
            obj,
        );
        if self.in_conservative_stack_scanning {
            rt::dcheck!(matches!(root, Root::StackRoots));
            let chunk = MemoryChunk::from_heap_object_heap_object(obj);
            let page = sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(chunk.metadata());
            if page.is_evacuation_candidate() {
                rt::dcheck!(!chunk.in_young_generation());
                self.report_aborted_evacuation_candidate_due_to_flags(sbx_cast_ptr::<
                    NormalPage,
                    _,
                    CastTraitsNormalPage,
                >(page));
            } else if matches!(page.owner_identity(), AllocationSpace::NEW_SPACE) {
                rt::dcheck!(!BasePage::is_large(&*page));
                rt::dcheck!(chunk.is_to_page());
                if !page.is_quarantined() {
                    page.set_is_quarantined(true);
                }
            }
        }
    }

    #[inline(always)]
    pub unsafe fn record_slot<THeapObjectSlot: Copy, const RECORD_YOUNG: u8, const N: bool>(
        host: TaggedHeapObject,
        slot: THeapObjectSlot,
        value: TaggedHeapObject,
    ) where
        Self: RecordSlot<THeapObjectSlot, RECORD_YOUNG, N>,
    {
        let host_chunk = MemoryChunk::from_heap_object_heap_object(host);
        if host_chunk.should_skip_evacuation_slot_recording() {
            return;
        }
        <Self as RecordSlot<THeapObjectSlot, RECORD_YOUNG, N>>::record_slot(host_chunk, slot, value);
    }

    #[inline(always)]
    pub unsafe fn record_slot_memory_chunk<const N: bool>(
        host_chunk: Ptr<MemoryChunk>,
        slot: CompressedHeapObjectSlot,
        value: TaggedHeapObject,
    ) {
        let value_chunk = MemoryChunk::from_heap_object_heap_object(value);
        if !value_chunk.is_evacuation_candidate()
            && (matches!(RecordYoungSlot::from_raw(N as u8), RecordYoungSlot::No)
                || !HeapLayout::in_young_generation_memory_chunk(value_chunk, value))
        {
            return;
        }
        let isolate = Isolate::Current();
        let host_page =
            sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(host_chunk.metadata_with_isolate_mut(isolate));
        let value_page =
            sbx_cast_ptr_const::<MutablePage, CastTraitsMutablePage>(value_chunk.metadata_with_isolate(isolate));
        if !matches!(RecordYoungSlot::from_raw(N as u8), RecordYoungSlot::No)
            && HeapLayout::in_young_generation_memory_chunk(value_chunk, value)
        {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, (*host_chunk).offset(slot.address()));
        } else if value_page.is_executable() {
            // DCHECK(outside_sandbox(value_chunk->address()));
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_CODE as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, (*host_chunk).offset(slot.address()));
        } else if host_page.is_trusted() && value_page.is_trusted() {
            // DCHECK(outside_sandbox(value_chunk->address()));
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_TRUSTED as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, (*host_chunk).offset(slot.address()));
        } else if !value_page.is_writable_shared() || host_page.heap().isolate().is_shared_space_isolate() {
            // DCHECK_EQ(host_page->heap(), value_page->heap());
            RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, (*host_chunk).offset(slot.address()));
        } else {
            // The only case that we do not record are local->shared references from
            // client heaps, see the following DCHECKs.
            // DCHECK(!host_page->heap()->isolate()->is_shared_space_isolate());
            // DCHECK(value_page->heap()->isolate()->is_shared_space_isolate());
            // DCHECK(value_page->is_writable_shared());
            // DCHECK_EQ(value_page->is_writable_shared(), value_chunk->in_writable_shared_space());
        }
    }

    #[inline(always)]
    pub unsafe fn record_slot_memory_chunk_compressed_object_slot<const N: bool>(
        host_chunk: Ptr<MemoryChunk>,
        slot: CompressedObjectSlot,
        value: TaggedHeapObject,
    ) {
        let value_chunk = MemoryChunk::from_heap_object_heap_object(value);
        if !value_chunk.is_evacuation_candidate()
            && (matches!(RecordYoungSlot::from_raw(N as u8), RecordYoungSlot::No)
                || !HeapLayout::in_young_generation_memory_chunk(value_chunk, value))
        {
            return;
        }
        let isolate = Isolate::Current();
        let host_page =
            sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(host_chunk.metadata_with_isolate_mut(isolate));
        let value_page =
            sbx_cast_ptr_const::<MutablePage, CastTraitsMutablePage>(value_chunk.metadata_with_isolate(isolate));
        if !matches!(RecordYoungSlot::from_raw(N as u8), RecordYoungSlot::No)
            && HeapLayout::in_young_generation_memory_chunk(value_chunk, value)
        {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, (*host_chunk).offset(slot.address()));
        } else if value_page.is_executable() {
            // DCHECK(outside_sandbox(value_chunk->address()));
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_CODE as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, (*host_chunk).offset(slot.address()));
        } else if host_page.is_trusted() && value_page.is_trusted() {
            // DCHECK(outside_sandbox(value_chunk->address()));
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_TRUSTED as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, (*host_chunk).offset(slot.address()));
        } else if !value_page.is_writable_shared() || host_page.heap().isolate().is_shared_space_isolate() {
            // DCHECK_EQ(host_page->heap(), value_page->heap());
            RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, (*host_chunk).offset(slot.address()));
        } else {
            // The only case that we do not record are local->shared references from
            // client heaps, see the following DCHECKs.
            // DCHECK(!host_page->heap()->isolate()->is_shared_space_isolate());
            // DCHECK(value_page->heap()->isolate()->is_shared_space_isolate());
            // DCHECK(value_page->is_writable_shared());
            // DCHECK_EQ(value_page->is_writable_shared(), value_chunk->in_writable_shared_space());
        }
    }

    #[inline(always)]
    pub unsafe fn record_slot_memory_chunk_off_heap_compressed_object_slot<T: Copy>(
        host_chunk: Ptr<MemoryChunk>,
        slot: OffHeapCompressedObjectSlot<T>,
        value: TaggedHeapObject,
    ) {
        let value_chunk = MemoryChunk::from_heap_object_heap_object(value);
        if !value_chunk.is_evacuation_candidate()
            && (matches!(RecordYoungSlot::from_raw(false as u8), RecordYoungSlot::No)
                || !HeapLayout::in_young_generation_memory_chunk(value_chunk, value))
        {
            return;
        }
        let isolate = Isolate::Current();
        let host_page =
            sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(host_chunk.metadata_with_isolate_mut(isolate));
        let value_page =
            sbx_cast_ptr_const::<MutablePage, CastTraitsMutablePage>(value_chunk.metadata_with_isolate(isolate));
        if !matches!(RecordYoungSlot::from_raw(false as u8), RecordYoungSlot::No)
            && HeapLayout::in_young_generation_memory_chunk(value_chunk, value)
        {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, (*host_chunk).offset(slot.address()));
        } else if value_page.is_executable() {
            // DCHECK(outside_sandbox(value_chunk->address()));
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_CODE as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, (*host_chunk).offset(slot.address()));
        } else if host_page.is_trusted() && value_page.is_trusted() {
            // DCHECK(outside_sandbox(value_chunk->address()));
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_TRUSTED as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, (*host_chunk).offset(slot.address()));
        } else if !value_page.is_writable_shared() || host_page.heap().isolate().is_shared_space_isolate() {
            // DCHECK_EQ(host_page->heap(), value_page->heap());
            RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, (*host_chunk).offset(slot.address()));
        } else {
            // The only case that we do not record are local->shared references from
            // client heaps, see the following DCHECKs.
            // DCHECK(!host_page->heap()->isolate()->is_shared_space_isolate());
            // DCHECK(value_page->heap()->isolate()->is_shared_space_isolate());
            // DCHECK(value_page->is_writable_shared());
            // DCHECK_EQ(value_page->is_writable_shared(), value_chunk->in_writable_shared_space());
        }
    }
}

pub trait RecordSlot<THeapObjectSlot, const RECORD_YOUNG: u8, const N: bool>: Sized {
    unsafe fn record_slot(host_chunk: Ptr<MemoryChunk>, slot: THeapObjectSlot, value: TaggedHeapObject);
}

impl MarkCompactCollector {
    #[inline(always)]
    pub unsafe fn record_slot_memory_chunk_protected_maybe_object_slot(
        host_chunk: Ptr<MemoryChunk>,
        slot: ProtectedMaybeObjectSlot,
        value: TaggedHeapObject,
    ) {
        let value_chunk = MemoryChunk::from_heap_object_heap_object(value);
        if !value_chunk.is_evacuation_candidate()
            && (matches!(RecordYoungSlot::from_raw(false as u8), RecordYoungSlot::No)
                || !HeapLayout::in_young_generation_memory_chunk(value_chunk, value))
        {
            return;
        }
        let isolate = Isolate::Current();
        let host_page =
            sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(host_chunk.metadata_with_isolate_mut(isolate));
        let value_page =
            sbx_cast_ptr_const::<MutablePage, CastTraitsMutablePage>(value_chunk.metadata_with_isolate(isolate));
        if !matches!(RecordYoungSlot::from_raw(false as u8), RecordYoungSlot::No)
            && HeapLayout::in_young_generation_memory_chunk(value_chunk, value)
        {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, (*host_chunk).offset(slot.base.base.address()));
        } else if value_page.is_executable() {
            // DCHECK(outside_sandbox(value_chunk->address()));
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_CODE as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, (*host_chunk).offset(slot.base.base.address()));
        } else if host_page.is_trusted() && value_page.is_trusted() {
            // DCHECK(outside_sandbox(value_chunk->address()));
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_TRUSTED as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, (*host_chunk).offset(slot.base.base.address()));
        } else if !value_page.is_writable_shared() || host_page.heap().isolate().is_shared_space_isolate() {
            // DCHECK_EQ(host_page->heap(), value_page->heap());
            RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, (*host_chunk).offset(slot.base.base.address()));
        } else {
            // The only case that we do not record are local->shared references from
            // client heaps, see the following DCHECKs.
            // DCHECK(!host_page->heap()->isolate()->is_shared_space_isolate());
            // DCHECK(value_page->heap()->isolate()->is_shared_space_isolate());
            // DCHECK(value_page->is_writable_shared());
            // DCHECK_EQ(value_page->is_writable_shared(), value_chunk->in_writable_shared_space());
        }
    }
}

impl<const N: u8, const N_2: bool> RecordSlot<CompressedHeapObjectSlot, N, N_2> for MarkCompactCollector {
    #[inline(always)]
    unsafe fn record_slot(host_chunk: Ptr<MemoryChunk>, slot: CompressedHeapObjectSlot, value: TaggedHeapObject) {
        MarkCompactCollector::record_slot_memory_chunk::<N_2>(host_chunk, slot, value)
    }
}

impl<const N: u8, const N_2: bool> RecordSlot<CompressedObjectSlot, N, N_2> for MarkCompactCollector {
    #[inline(always)]
    unsafe fn record_slot(host_chunk: Ptr<MemoryChunk>, slot: CompressedObjectSlot, value: TaggedHeapObject) {
        MarkCompactCollector::record_slot_memory_chunk_compressed_object_slot::<N_2>(host_chunk, slot, value)
    }
}

rt::forward!(MarkCompactCollector as RecordSlot<ProtectedMaybeObjectSlot, { RecordYoungSlot::No as u8 }, false>: record_slot(host_chunk: Ptr<MemoryChunk>, slot: ProtectedMaybeObjectSlot, value: TaggedHeapObject) = Self::record_slot_memory_chunk_protected_maybe_object_slot);

impl<T: Copy> RecordSlot<OffHeapCompressedObjectSlot<T>, { RecordYoungSlot::No as u8 }, false>
    for MarkCompactCollector
{
    #[inline(always)]
    unsafe fn record_slot(host_chunk: Ptr<MemoryChunk>, slot: OffHeapCompressedObjectSlot<T>, value: TaggedHeapObject) {
        MarkCompactCollector::record_slot_memory_chunk_off_heap_compressed_object_slot::<T>(host_chunk, slot, value)
    }
}

impl MarkCompactCollector {
    #[inline(always)]
    pub unsafe fn add_transition_array(&self, array: Tagged<TransitionArray>) {
        self.local_weak_objects().transition_arrays_local.push(array);
    }

    #[inline]
    pub unsafe fn is_on_evacuation_candidate(
        obj: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        MemoryChunk::from_address(obj.ptr()).is_evacuation_candidate()
    }
}

impl RootMarkingVisitor {
    #[inline(always)]
    pub unsafe fn visit_root_pointer(&self, root: Root, description: Ptr<i8>, p: FullObjectSlot) {
        // DCHECK(!MapWord::IsPacked(p.relaxed_load().ptr()));
        self.mark_object_by_pointer(root, p);
    }

    #[inline(always)]
    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let p = start;
        while p.lt(end.base) {
            self.mark_object_by_pointer(root, p);
            p.inc::<{ SLOT_DATA_SIZE_USIZE }>();
        }
    }

    #[inline(always)]
    pub unsafe fn mark_object_by_pointer(&self, root: Root, p: FullObjectSlot) {
        let object = p.deref();
        if !is_heap_object(object) {
            return;
        }
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(object);
        let target_worklist = MarkingHelper::should_mark_object(self.collector.heap_mut(), heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        self.collector.mark_root_object(root, heap_object, *target_worklist.value());
    }
}

// ==================================================================
// MarkCompactCollector
// ==================================================================

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn number_of_available_cores() -> i32 {
    if NUM_CORES_GUARD.begin() {
        *NUM_CORES.p().m() = V8::get_current_platform().number_of_worker_threads().wrapping_add(1);
        NUM_CORES_GUARD.end();
    }
    // This number of cores should be greater than zero and never change.
    rt::dcheck!(*NUM_CORES.p() >= 1);
    rt::dcheck!(*NUM_CORES.p() == V8::get_current_platform().number_of_worker_threads().wrapping_add(1));
    *NUM_CORES.p()
}

pub static NUM_CORES: rt::Global<i32> = rt::Global::zeroed();

pub static NUM_CORES_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn number_of_parallel_compaction_tasks(heap: Ptr<Heap>) -> i32 {
    let mut tasks: i32 = if V8_FLAGS.parallel_compaction.to_value() { number_of_available_cores() } else { 1 };
    if !heap.can_promote_young_and_expand_old_generation(tasks.wrapping_mul(NormalPage::PAGE_SIZE) as usize) {
        // Optimize for memory usage near the heap limit.
        tasks = 1;
    }
    tasks
}

/// This visitor is used for marking on the main thread. It is cheaper than
/// the concurrent marking visitor because it does not snapshot JSObjects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainMarkingVisitor {
    pub base: FullMarkingVisitorBase<MainMarkingVisitor>,
}

rt::derives!(MainMarkingVisitor, base: FullMarkingVisitorBase<MainMarkingVisitor>);

impl MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MainMarkingVisitorVtable>>()).delete)(self.p().raw()) }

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
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MAIN_MARKING_VISITOR_VTABLE));
    }

    // Functions required by MarkingVisitorBase.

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

    #[inline]
    pub unsafe fn record_reloc_slot(
        &self,
        host: Tagged<InstructionStream>,
        rinfo: Ptr<RelocInfo>,
        target: TaggedHeapObject,
    ) {
        MarkCompactCollector::record_reloc_slot(host, rinfo, target);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainMarkingVisitorVtable {
    pub destroy: unsafe fn(*mut MainMarkingVisitor),
    pub delete: unsafe fn(*mut MainMarkingVisitor),
    pub visit_pointers: unsafe fn(*mut MainMarkingVisitor, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut MainMarkingVisitor, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut MainMarkingVisitor, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut MainMarkingVisitor, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut MainMarkingVisitor, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut MainMarkingVisitor, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut MainMarkingVisitor, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut MainMarkingVisitor, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut MainMarkingVisitor, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut MainMarkingVisitor, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut MainMarkingVisitor, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut MainMarkingVisitor, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut MainMarkingVisitor, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut MainMarkingVisitor, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut MainMarkingVisitor, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut MainMarkingVisitor, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut MainMarkingVisitor, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut MainMarkingVisitor, usize, usize),
    pub visit_trusted_pointer_table_entry: unsafe fn(*mut MainMarkingVisitor, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut MainMarkingVisitor, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut MainMarkingVisitor, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut MainMarkingVisitor, usize),
}

pub static MAIN_MARKING_VISITOR_VTABLE: rt::Const<(rt::VTable<MainMarkingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MainMarkingVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>).visit_pointers(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>).visit_pointers_compressed_maybe_object_slot(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>)
                    .visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>).visit_custom_weak_pointers(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>)
                    .visit_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>)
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
                Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>)
                    .visit_code_target(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>)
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
                Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>)
                    .visit_external_pointer(rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>)
                    .visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>).visit_trusted_pointer(
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::from_raw(p3),
                )
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>)
                    .visit_protected_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>)
                    .visit_protected_pointer_protected_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>)
                    .visit_trusted_pointer_table_entry(rt::same_bytes(p1), p2)
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>)
                    .visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>)
                    .visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_map_pointer: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>).visit_map_pointer(rt::same_bytes(p1))
            },
        },
    },));

impl MarkCompactCollector {
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        self.m().heap = heap;
        self.mutex.construct();
        self.page_parallel_job_semaphore.construct(0);
        self.m().uses_shared_heap = self.heap.isolate().has_shared_space();
        self.m().is_shared_space_isolate = self.heap.isolate().is_shared_space_isolate();
        self.m().compacting = false;
        self.m().black_allocation = false;
        self.m().have_code_to_deoptimize = false;
        self.m().parallel_marking = false;
        self.marking_worklists.construct();
        self.m().local_marking_worklists =
            unique_ptr::<MarkingWorklistsLocal, default_delete<MarkingWorklistsLocal>>::new();
        self.weak_objects.construct();
        self.m().marking_visitor = unique_ptr::<MainMarkingVisitor, default_delete<MainMarkingVisitor>>::new();
        self.m().local_weak_objects = unique_ptr::<WeakObjectsLocal, default_delete<WeakObjectsLocal>>::new();
        self.m().native_context_stats = NativeContextStats::new();
        self.m().evacuation_candidates = vector::<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>::new();
        self.m().old_space_evacuation_pages = vector::<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>::new();
        self.m().new_space_evacuation_pages = vector::<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>::new();
        self.m().aborted_evacuation_candidates_due_to_oom = VectorUsizePairNormalPage::new();
        self.m().aborted_evacuation_candidates_due_to_flags =
            vector::<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>::new();
        self.m().promoted_large_pages = vector::<Ptr<LargePage>, allocator<Ptr<LargePage>>>::new();
        self.m().aborted_evacuation_candidates_due_to_running_code = FlatHashSetNormalPage::new();
        self.m().key_to_values = FlatHashMapHeapObject::new();
        self.m().marking_state = self.heap.marking_state();
        self.m().non_atomic_marking_state = self.heap.non_atomic_marking_state();
        self.m().sweeper = self.heap.sweeper();
        self.m().epoch = 0;
        self.m().code_flush_mode = <EnumSet<CodeFlushMode>>::new();
        self.m().empty_new_space_pages_to_be_swept = vector::<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>::new();
        self.m().use_background_threads_in_cycle = false;
        self.m().in_conservative_stack_scanning = false;
    }

    pub unsafe fn destroy(&self) {
        self.empty_new_space_pages_to_be_swept.destroy();
        self.key_to_values.destroy::<0>();
        self.aborted_evacuation_candidates_due_to_running_code.destroy();
        self.promoted_large_pages.destroy();
        self.aborted_evacuation_candidates_due_to_flags.destroy();
        self.aborted_evacuation_candidates_due_to_oom.destroy();
        self.new_space_evacuation_pages.destroy();
        self.old_space_evacuation_pages.destroy();
        self.evacuation_candidates.destroy();
        self.native_context_stats.destroy();
        self.local_weak_objects.destroy::<(), (), (), ()>();
        self.marking_visitor.destroy::<(), (), (), ()>();
        self.weak_objects.destroy();
        self.local_marking_worklists.destroy::<(), (), (), ()>();
        self.marking_worklists.destroy();
        self.page_parallel_job_semaphore.destroy();
        self.mutex.destroy();
    }

    pub unsafe fn tear_down(&self) {
        if self.heap.incremental_marking().is_major_marking() {
            self.local_marking_worklists.publish();
            self.heap.main_thread_local_heap.marking_barrier().publish_if_needed();
            // Marking barriers of LocalHeaps will be published in their destructors.
            self.marking_worklists.clear();
            self.local_weak_objects().publish();
            self.weak_objects().clear();
        }
    }

    pub unsafe fn add_evacuation_candidate(&self, p: Ptr<NormalPage>) {
        rt::dcheck!(!BasePage::never_evacuate(&*p));
        rt::dcheck!(!BasePage::is_black_allocated(&*p));
        if V8_FLAGS.trace_evacuation_candidates.to_value() {
            print_isolate(
                self.heap.isolate().cast(),
                c"Evacuation candidate: Free bytes: %6zu. Free Lists length: %4d.\n".p(),
                rt::va!(p.area_size().wrapping_sub(p.allocated_bytes()), p.compute_free_lists_length()),
            );
        }
        p.mark_evacuation_candidate();
        self.evacuation_candidates.push_back_copy(p);
    }
}

pub unsafe fn trace_fragmentation(space: Ptr<PagedSpace>) {
    let number_of_pages = space.count_total_pages();
    let reserved = number_of_pages.wrapping_mul(space.area_size()) as isize;
    let free = reserved.wrapping_sub(space.size_of_objects() as isize);
    printf(
        c"[%s]: %d pages, %d (%.1f%%) free\n".p(),
        rt::va!(to_string(space.identity()), number_of_pages, free as i32, free as f64 * 1e02 / reserved as f64),
    );
}

impl MarkCompactCollector {
    /// Returns whether compaction is running.
    pub unsafe fn start_compaction(&self, mode: StartCompactionMode) -> bool {
        rt::dcheck!(!self.compacting);
        // DCHECK(evacuation_candidates.empty());
        // Bailouts for completely disabled compaction.
        if !V8_FLAGS.compact.to_value() || self.heap.isolate().serializer_enabled() {
            return false;
        }
        // We perform compaction when any of the following conditions are met:
        // 1) The 'compaction_on_regular_gcs' flag is enabled.
        // 2) A compaction testing or stress mode is enabled.
        // 3) We are in a memory reduction garbage collection.
        // 4) We should optimize for memory usage.
        if !V8_FLAGS.compaction_on_regular_gcs.to_value()
            && !V8_FLAGS.compact_on_every_full_gc.to_value()
            && !V8_FLAGS.stress_compaction.to_value()
            && !V8_FLAGS.stress_compaction_random.to_value()
            && !V8_FLAGS.manual_evacuation_candidates_selection.to_value()
            && !self.heap.should_reduce_memory()
            && !self.heap.should_optimize_for_memory_usage()
        {
            return false;
        }
        // For --no-compact-with-stack we can bail out for atomic GCs with a stack
        // present. For non-atomic GCs the final atomic pause could still be triggered
        // from a task.
        if !V8_FLAGS.compact_with_stack.to_value()
            && matches!(mode, StartCompactionMode::Atomic)
            && self.heap.is_gc_with_stack()
        {
            return false;
        }
        self.collect_evacuation_candidates(self.heap.old_space().cast());
        // Don't compact shared space when CSS is enabled, since there may be
        // DirectHandles on stacks of client isolates.
        if !matches!(self.heap.conservative_stack_scanning_mode_for_major_gc(), StackScanMode::Full)
            && !self.heap.shared_space().is_null()
        {
            self.collect_evacuation_candidates(self.heap.shared_space().cast());
        }
        self.collect_evacuation_candidates(self.heap.trusted_space().cast());
        if self.heap.isolate().allows_code_compaction() {
            self.collect_evacuation_candidates(self.heap.code_space().cast());
        } else if V8_FLAGS.trace_fragmentation.to_value() {
            trace_fragmentation(self.heap.code_space().cast());
        }
        self.m().compacting = !self.evacuation_candidates.empty();
        self.compacting
    }
}

/// Helper function to get the bytecode flushing mode based on the flags. This
/// is required because it is not safe to access flags in concurrent marker.
pub unsafe fn get_code_flush_mode(isolate: Ptr<Isolate>) -> EnumSet<CodeFlushMode> {
    if isolate.disable_bytecode_flushing() {
        return <EnumSet<CodeFlushMode>>::new();
    }
    let code_flush_mode = <EnumSet<CodeFlushMode>>::new();
    if V8_FLAGS.flush_bytecode.to_value() {
        code_flush_mode.add(CodeFlushMode::FlushBytecode);
    }
    if V8_FLAGS.flush_baseline_code.to_value() {
        code_flush_mode.add(CodeFlushMode::FlushBaselineCode);
    }
    if V8_FLAGS.stress_flush_code.to_value() {
        // This is to check tests accidentally don't miss out on adding either flush
        // bytecode or flush code along with stress flush code. stress_flush_code
        // doesn't do anything if either one of them isn't enabled.
        // DCHECK(v8_flags.fuzzing || v8_flags.flush_baseline_code || v8_flags.flush_bytecode);
        code_flush_mode.add(CodeFlushMode::ForceFlush);
    }
    if isolate.heap_mut().is_last_resort_gc() {
        code_flush_mode.add(CodeFlushMode::ForceFlush);
    }
    code_flush_mode
}

impl MarkCompactCollector {
    pub unsafe fn start_marking(&self, mut schedule: shared_ptr<IncrementalMarkingSchedule>) {
        let _schedule = rt::guard(schedule.p());
        // The state for background thread is saved here and maintained for the whole
        // GC cycle. Both CppHeap and regular V8 heap will refer to this flag.
        self.m().use_background_threads_in_cycle = self.heap.should_use_background_threads();
        if FlagValues::STICKY_MARK_BITS.to_value() {
            self.heap_mut().unmark();
        }
        // We can clear this remembered set once we start incremental marking. During
        // incremental marking the markers will record ephemeron keys in OLD_TO_NEW
        // instead.
        self.heap.ephemeron_remembered_set().tables().clear();
        self.heap.young_external_pointer_space().start_compacting_if_needed::<{
            ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT
        }, {
            ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRY_SIZE
        }, {
            SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT
        }>();
        self.heap.old_external_pointer_space().start_compacting_if_needed::<{
            ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT
        }, {
            ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRY_SIZE
        }, {
            SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT
        }>();
        self.heap.cpp_heap_pointer_space().start_compacting_if_needed::<{
            ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT
        }, { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::ENTRY_SIZE }, {
            SegmentedTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT
        }>();
        if self.heap.isolate().owns_shareable_data() {
            self.heap.isolate().shared_external_pointer_space().start_compacting_if_needed::<{
                ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT
            }, {
                ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRY_SIZE
            }, {
                SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT
            }>();
        }
        // CppHeap's marker must be initialized before the V8 marker to allow
        // exchanging of worklists.
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_EMBEDDER_PROLOGUE);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_EMBEDDER_PROLOGUE);
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap_mut().tracer(),
                ScopeId::MC_MARK_EMBEDDER_PROLOGUE,
                ThreadKind::Main,
            ));
            CppHeap::from(self.heap.cpp_heap()).initialize_marking(
                CollectionType::Major,
                shared_ptr::new_copy(schedule),
                <Flags<GarbageCollectionFlagValues, u8>>::from_flag_garbage_collection_flag_values(
                    GarbageCollectionFlagValues::NoFlags,
                ),
            );
        }
        rt::object!(vector<usize, allocator<usize>>, contexts = self.heap.memory_measurement().start_processing());
        if V8_FLAGS.stress_per_context_marking_worklist.to_value() {
            contexts.clear();
            let _handle_scope = rt::scoped(HandleScope::new(self.heap.isolate()));
            rt::object!(VectorNativeContext, range = self.heap.find_all_native_contexts());
            for context in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                contexts.push_back_usize(context.ptr());
            }
        }
        self.heap.tracer().notify_marking_start();
        self.m().code_flush_mode = get_code_flush_mode(self.heap.isolate());
        self.marking_worklists.create_context_worklists(contexts);
        self.local_marking_worklists.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique_with_args_marking_worklists_local(
                self.marking_worklists.p(),
                Ptr::to(
                    &mut rt::scoped(CppHeap::from(self.heap.cpp_heap).create_cpp_marking_state_for_mutator_thread()).0,
                ),
            ))
            .0,
        ));
        self.local_weak_objects
            .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_weak_objects_local(self.weak_objects())).0));
        self.marking_visitor.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique_main_marking_visitor(
                self.local_marking_worklists.get(),
                self.local_weak_objects.get(),
                self.heap,
                self.epoch(),
                self.code_flush_mode(),
                self.heap.should_current_gc_keep_ages_unchanged(),
                self.heap.tracer().code_flushing_increase(),
            ))
            .0,
        ));
        // This method evicts SFIs with flushed bytecode from the cache before
        // iterating the compilation cache as part of the root set. SFIs that get
        // flushed in this GC cycle will get evicted out of the cache in the next GC
        // cycle. The SFI will remain in the cache until then and may remain in the
        // cache even longer in case the SFI is re-compiled.
        self.heap.isolate().compilation_cache().mark_compact_prologue();
    }

    pub unsafe fn maybe_enable_background_threads_in_cycle(&self, origin: MarkCompactCollectorCallOrigin) {
        if V8_FLAGS.concurrent_marking.to_value() && !self.use_background_threads_in_cycle {
            // With --parallel_pause_for_gc_in_background we force background threads in
            // the atomic pause.
            let force_background_threads = V8_FLAGS.parallel_pause_for_gc_in_background.to_value()
                && matches!(origin, MarkCompactCollectorCallOrigin::AtomicGC);
            self.m().use_background_threads_in_cycle =
                force_background_threads || self.heap_mut().should_use_background_threads();
            if self.use_background_threads_in_cycle {
                self.heap
                    .concurrent_marking()
                    .reschedule_job_if_needed(GarbageCollector::MARK_COMPACTOR, TaskPriority::UserVisible);
                CppHeap::from(self.heap.cpp_heap).re_enable_concurrent_marking();
            }
        }
    }

    /// Performs a global garbage collection.
    pub unsafe fn collect_garbage(&self) {
        // Make sure that prepare() has been called. The individual steps below will
        // update the state as they proceed.
        // DCHECK(state == PREPARE_GC);
        self.maybe_enable_background_threads_in_cycle(MarkCompactCollectorCallOrigin::AtomicGC);
        self.mark_live_objects();
        CppHeap::from(self.heap.cpp_heap).process_cross_thread_weakness();
        // This will walk dead object graphs and so requires that all references are
        // still intact.
        self.record_object_stats();
        self.clear_non_live_references();
        self.verify_marking();
        CppHeap::from(self.heap.cpp_heap).finish_marking_and_process_weakness();
        self.heap.memory_measurement().finish_processing(self.native_context_stats.p());
        self.sweep();
        self.evacuate();
        self.finish();
    }

    pub unsafe fn compute_evacuation_heuristics(
        &self,
        area_size: usize,
        target_fragmentation_percent: Ptr<i32>,
        max_evacuated_bytes: Ptr<usize>,
    ) {
        // For memory reducing and optimize for memory mode we directly define both
        // constants.
        let target_fragmentation_percent_for_reduce_memory =
            V8_FLAGS.compaction_target_fragmentation_percent_for_reduce_memory.to_value();
        let max_evacuated_bytes_for_reduce_memory =
            V8_FLAGS.compaction_max_evacuated_bytes_mb_for_reduce_memory.to_value().wrapping_mul(MB) as usize;
        let target_fragmentation_percent_for_optimize_memory =
            V8_FLAGS.compaction_target_fragmentation_percent_for_optimize_memory.to_value();
        let max_evacuated_bytes_for_optimize_memory =
            V8_FLAGS.compaction_max_evacuated_bytes_mb_for_optimize_memory.to_value().wrapping_mul(MB) as usize;
        // For regular mode (which is latency critical) we define less aggressive
        // defaults to start and switch to a trace-based (using compaction speed)
        // approach as soon as we have enough samples.
        let target_fragmentation_percent_2: i32 = 70;
        let max_evacuated_bytes_2 = V8_FLAGS.compaction_max_evacuated_bytes_mb.to_value().wrapping_mul(MB) as usize;
        // Time to take for a single area (=payload of page). Used as soon as there
        // exist enough compaction speed samples.
        let target_ms_per_area = 0.5f64 as f32;
        if self.heap.should_reduce_memory() {
            *target_fragmentation_percent.m() = target_fragmentation_percent_for_reduce_memory;
            *max_evacuated_bytes.m() = max_evacuated_bytes_for_reduce_memory;
        } else if self.heap.should_optimize_for_memory_usage() {
            *target_fragmentation_percent.m() = target_fragmentation_percent_for_optimize_memory;
            *max_evacuated_bytes.m() = max_evacuated_bytes_for_optimize_memory;
        } else {
            let estimated_compaction_speed = self.heap.tracer().compaction_speed_in_bytes_per_millisecond();
            if estimated_compaction_speed.has_value() {
                // Estimate the target fragmentation based on traced compaction speed
                // and a goal for a single page.
                let estimated_ms_per_area: f64 = 1.0 + area_size as f64 / *estimated_compaction_speed.deref();
                *target_fragmentation_percent.m() =
                    rt::f64_to_i32(1e02 - (1e02 * target_ms_per_area) as f64 / estimated_ms_per_area);
                if *target_fragmentation_percent < target_fragmentation_percent_for_reduce_memory {
                    *target_fragmentation_percent.m() = target_fragmentation_percent_for_reduce_memory;
                }
            } else {
                *target_fragmentation_percent.m() = target_fragmentation_percent_2;
            }
            *max_evacuated_bytes.m() = max_evacuated_bytes_2;
        }
    }

    pub unsafe fn collect_evacuation_candidates(&self, space: Ptr<PagedSpace>) {
        rt::dcheck!(
            matches!(BaseSpace::identity(&*space), AllocationSpace::OLD_SPACE)
                || matches!(BaseSpace::identity(&*space), AllocationSpace::CODE_SPACE)
                || matches!(BaseSpace::identity(&*space), AllocationSpace::SHARED_SPACE)
                || matches!(BaseSpace::identity(&*space), AllocationSpace::TRUSTED_SPACE)
        );
        let number_of_pages = space.count_total_pages();
        let area_size = space.area_size() as usize;
        let in_standard_path = !(V8_FLAGS.manual_evacuation_candidates_selection.to_value()
            || V8_FLAGS.stress_compaction_random.to_value()
            || V8_FLAGS.stress_compaction.to_value()
            || V8_FLAGS.compact_on_every_full_gc.to_value());
        // Those variables will only be initialized if |in_standard_path|, and are not
        // used otherwise.
        let mut max_evacuated_bytes: usize = 0;
        let mut target_fragmentation_percent: i32 = 0;
        let mut free_bytes_threshold: usize = 0;
        if in_standard_path {
            // We use two conditions to decide whether a page qualifies as an evacuation
            // candidate, or not:
            // * Target fragmentation: How fragmented is a page, i.e., how is the ratio
            //   between live bytes and capacity of this page (= area).
            // * Evacuation quota: A global quota determining how much bytes should be
            //   compacted.
            self.compute_evacuation_heuristics(area_size, target_fragmentation_percent.p(), max_evacuated_bytes.p());
            free_bytes_threshold = (target_fragmentation_percent as usize).wrapping_mul(area_size / 100);
        }
        // Pairs of (live_bytes_in_page, page).
        rt::scoped!(VectorUsizePairNormalPage, pages = VectorUsizePairNormalPage::new());
        pages.reserve(number_of_pages as usize);
        rt::dcheck!(!self.sweeper.sweeping_in_progress());
        let begin = space.begin_mut();
        let end = space.end_mut();
        while begin.ne(end) {
            'next: {
                let p = begin.deref();
                if p.never_evacuate() || !p.can_allocate_on_chunk() {
                    break 'next;
                }
                if p.is_pinned_for_testing() {
                    break 'next;
                }
                // Invariant: Evacuation candidates are just created when marking is
                // started. This means that sweeping has finished. Furthermore, at the end
                // of a GC all evacuation candidates are cleared and their slot buffers are
                // released.
                check!(!p.is_evacuation_candidate(), c"!p->is_evacuation_candidate()");
                check_null!(
                    p.slot_set::<{ RememberedSetType::OLD_TO_OLD as u32 }>(),
                    c"(p->slot_set<OLD_TO_OLD>()) == nullptr"
                );
                check_null!(
                    p.typed_slot_set::<{ RememberedSetType::OLD_TO_OLD as u32 }>(),
                    c"(p->typed_slot_set<OLD_TO_OLD>()) == nullptr"
                );
                check!(p.sweeping_done(), c"p->SweepingDone()");
                rt::dcheck!(BasePage::area_size(&*p) == area_size);
                if in_standard_path {
                    // Only the pages with at more than |free_bytes_threshold| free bytes are
                    // considered for evacuation.
                    if area_size.wrapping_sub(p.allocated_bytes()) >= free_bytes_threshold {
                        pages.push_back_move(make_pair::<usize, Ptr<Ptr<NormalPage>>, _, _, usize, Ptr<NormalPage>>(
                            p.allocated_bytes(),
                            p,
                        ));
                    }
                } else {
                    pages.push_back_move(make_pair::<usize, Ptr<Ptr<NormalPage>>, _, _, usize, Ptr<NormalPage>>(
                        p.allocated_bytes(),
                        p,
                    ));
                }
            }
            begin.inc_normal_page();
        }
        let mut candidate_count: i32 = 0;
        let mut total_live_bytes: usize = 0;
        let reduce_memory = self.heap.should_reduce_memory();
        if V8_FLAGS.manual_evacuation_candidates_selection.to_value() {
            let mut i: usize = 0;
            while i < pages.size() {
                let p = pages.index_mut(i).second;
                if p.is_forced_evacuation_candidate_for_testing() {
                    candidate_count = candidate_count.wrapping_add(1);
                    total_live_bytes = total_live_bytes.wrapping_add(pages.index_mut(i).first);
                    p.set_forced_evacuation_candidate_for_testing(false);
                    self.add_evacuation_candidate(p);
                }
                i += 1;
            }
        } else if V8_FLAGS.stress_compaction_random.to_value() {
            let fraction = self.heap.isolate().fuzzer_rng().next_double();
            let pages_to_mark_count: usize = rt::f64_to_usize(fraction * pages.size().wrapping_add(1) as f64);
            rt::object!(vector<usize, allocator<usize>>, range = self.heap.isolate().fuzzer_rng().next_sample(pages.size(), pages_to_mark_count));
            for i in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                candidate_count = candidate_count.wrapping_add(1);
                total_live_bytes = total_live_bytes.wrapping_add(pages.index_mut(i).first);
                self.add_evacuation_candidate(pages.index_mut(i).second);
            }
        } else if V8_FLAGS.stress_compaction.to_value() {
            let mut i: usize = 0;
            while i < pages.size() {
                let p = pages.index_mut(i).second;
                candidate_count = candidate_count.wrapping_add(1);
                total_live_bytes = total_live_bytes.wrapping_add(pages.index_mut(i).first);
                self.add_evacuation_candidate(p);
                i += 1;
            }
        } else {
            // The following approach determines the pages that should be evacuated.
            //
            // Sort pages from the most free to the least free, then select
            // the first n pages for evacuation such that:
            // - the total size of evacuated objects does not exceed the specified
            // limit.
            // - fragmentation of (n+1)-th page does not exceed the specified limit.
            sort_with_comp_2::<
                _,
                pair<usize, Ptr<NormalPage>>,
                Ptr<pair<usize, Ptr<NormalPage>>>,
                __unwrap_iter_impl<__wrap_iter<Ptr<pair<usize, Ptr<NormalPage>>>>>,
            >(
                pages.begin_mut(),
                pages.end_mut(),
                |a: pair<usize, Ptr<NormalPage>>, b: pair<usize, Ptr<NormalPage>>| a.first < b.first,
            );
            let mut i: usize = 0;
            while i < pages.size() {
                let live_bytes = pages.index_mut(i).first;
                rt::dcheck!(area_size >= live_bytes);
                if V8_FLAGS.compact_on_every_full_gc.to_value()
                    || total_live_bytes.wrapping_add(live_bytes) <= max_evacuated_bytes
                {
                    candidate_count = candidate_count.wrapping_add(1);
                    total_live_bytes = total_live_bytes.wrapping_add(live_bytes);
                }
                if V8_FLAGS.trace_fragmentation_verbose.to_value() {
                    print_isolate(self.heap.isolate().cast(), c"compaction-selection-page: space=%s free_bytes_page=%zu fragmentation_limit_kb=%zu fragmentation_limit_percent=%d sum_compaction_kb=%zu compaction_limit_kb=%zu\n".p(), rt::va!(to_string(space.identity()), area_size.wrapping_sub(live_bytes) / KB as usize, free_bytes_threshold / KB as usize, target_fragmentation_percent, total_live_bytes / KB as usize, max_evacuated_bytes / KB as usize));
                }
                i += 1;
            }
            // How many pages we will allocated for the evacuated objects
            // in the worst case: ceil(total_live_bytes / area_size)
            let estimated_new_pages =
                rt::div(total_live_bytes.wrapping_add(area_size).wrapping_sub(1), area_size) as i32;
            rt::dcheck!(estimated_new_pages <= candidate_count);
            let estimated_released_pages = candidate_count.wrapping_sub(estimated_new_pages);
            // Avoid (compact -> expand) cycles.
            if estimated_released_pages == 0 && !V8_FLAGS.compact_on_every_full_gc.to_value() {
                candidate_count = 0;
            }
            for i in 0..candidate_count {
                self.add_evacuation_candidate(pages.index_mut(i as usize).second);
            }
        }
        if V8_FLAGS.trace_fragmentation.to_value() {
            print_isolate(
                self.heap.isolate().cast(),
                c"compaction-selection: space=%s reduce_memory=%d pages=%d total_live_bytes=%zu\n".p(),
                rt::va!(
                    to_string(space.identity()),
                    reduce_memory as i32,
                    candidate_count,
                    total_live_bytes / KB as usize
                ),
            );
        }
    }

    /// Prepares for GC by resetting relocation info in old and map spaces and
    /// choosing spaces to compact.
    pub unsafe fn prepare(&self) {
        rt::dcheck!(!self.sweeper.sweeping_in_progress());
        rt::dcheck!(
            !self.heap.incremental_marking().is_marking() || self.heap.incremental_marking().is_major_marking()
        );
        if !self.heap.incremental_marking().is_marking() {
            self.start_compaction(StartCompactionMode::Atomic);
            self.start_marking(shared_ptr::new());
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_EMBEDDER_PROLOGUE);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_EMBEDDER_PROLOGUE);
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_MARK_EMBEDDER_PROLOGUE,
                ThreadKind::Main,
            ));
            // `start_marking()` immediately starts marking which requires V8 worklists
            // to be set up.
            CppHeap::from(self.heap.cpp_heap).start_marking();
        }
        let new_space = self.heap.new_space();
        if !new_space.is_null() {
            new_space.dyn_garbage_collection_prologue();
        }
    }

    /// Stop concurrent marking (either by preempting it right away or waiting for
    /// it to complete as requested by |stop_request|).
    pub unsafe fn finish_concurrent_marking(&self) {
        // finish_concurrent_marking is called for both, concurrent and parallel,
        // marking. It is safe to call this function when tasks are already finished.
        // DCHECK_EQ(heap->concurrent_marking()->garbage_collector(), GarbageCollector::MARK_COMPACTOR);
        if V8_FLAGS.parallel_marking.to_value() || V8_FLAGS.concurrent_marking.to_value() {
            self.heap.concurrent_marking().join();
            self.heap.concurrent_marking().flush_memory_chunk_data();
            self.heap.concurrent_marking().flush_native_contexts(self.native_context_stats.p());
        }
        CppHeap::from(self.heap.cpp_heap).finish_concurrent_marking_if_needed();
    }

    pub unsafe fn verify_marking(&self) {
        check!(self.local_marking_worklists.is_empty(), c"local_marking_worklists_->IsEmpty()");
        rt::dcheck!(self.heap.incremental_marking().is_stopped());
    }
}

pub unsafe fn shrink_pages_to_object_sizes(heap: Ptr<Heap>, space: Ptr<OldLargeObjectSpace>) {
    let mut surviving_object_size: usize = 0;
    let it = space.begin_mut();
    while it.ne(space.end_mut()) {
        let current = (*Ptr::to(&mut it.post_inc(0))).deref();
        let object = current.get_object();
        let object_size = object.size() as usize;
        space.shrink_page_to_object_size(current, object, object_size);
        surviving_object_size = surviving_object_size.wrapping_add(object_size);
    }
    space.set_objects_size(surviving_object_size);
}

impl MarkCompactCollector {
    /// Finishes GC, performs heap verification if enabled.
    pub unsafe fn finish(&self) {
        {
            let _gc_tracer_scope =
                rt::scoped(GCTracerScope::with_thread_kind(self.heap.tracer(), ScopeId::MC_SWEEP, ThreadKind::Main));
            // Delay releasing empty new space pages and dead new large object pages
            // until after pointer updating is done because dead old space objects may
            // have slots pointing to these pages and will need to be updated.
            // DCHECK_IMPLIES(!v8_flags.minor_ms, empty_new_space_pages_to_be_swept.empty());
            if !self.empty_new_space_pages_to_be_swept.empty() {
                let _sweep_scope = rt::scoped(GCTracerScope::with_thread_kind(
                    self.heap.tracer(),
                    ScopeId::MC_SWEEP_NEW,
                    ThreadKind::Main,
                ));
                for p in rt::values(
                    self.empty_new_space_pages_to_be_swept.begin_mut().__i,
                    self.empty_new_space_pages_to_be_swept.end_mut().__i,
                ) {
                    // Sweeping empty pages already relinks them to the freelist.
                    self.sweeper.sweep_empty_new_space_page(p);
                }
                self.empty_new_space_pages_to_be_swept.clear();
            }
            if !self.heap.new_lo_space().is_null() {
                rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_SWEEP_NEW_LO);
                rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_SWEEP_NEW_LO);
                let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                    self.heap.tracer(),
                    ScopeId::MC_SWEEP_NEW_LO,
                    ThreadKind::Main,
                ));
                self.sweep_large_space(self.heap.new_lo_space().cast());
            }
        }
        if !self.heap.new_space().is_null() {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE);
            let _gc_tracer_scope_3 =
                rt::scoped(GCTracerScope::with_thread_kind(self.heap.tracer(), ScopeId::MC_EVACUATE, ThreadKind::Main));
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_REBALANCE);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_REBALANCE);
            let _gc_tracer_scope_4 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_EVACUATE_REBALANCE,
                ThreadKind::Main,
            ));
            self.heap.resize_new_space();
        }
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_FINISH);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_FINISH);
        let _gc_tracer_scope_5 =
            rt::scoped(GCTracerScope::with_thread_kind(self.heap.tracer(), ScopeId::MC_FINISH, ThreadKind::Main));
        if !self.heap.new_space().is_null() {
            rt::dcheck!(!self.heap.allocator().new_space_allocator().is_lab_valid());
            self.heap.new_space().garbage_collection_epilogue();
        }
        let isolate = self.heap.isolate();
        isolate.global_handles().clear_list_of_young_nodes();
        self.sweep_array_buffer_extensions();
        self.marking_visitor.reset::<(), (), (), ()>(Ptr::null());
        self.local_marking_worklists.reset::<(), (), (), ()>(Ptr::null());
        self.marking_worklists.release_context_worklists();
        self.native_context_stats.clear();
        RawHashSetHeapObject::clear::<false, 40>(&self.key_to_values);
        check!(self.weak_objects.current_ephemerons.is_empty(), c"weak_objects_.current_ephemerons.IsEmpty()");
        self.local_weak_objects.next_ephemerons_local.publish();
        self.local_weak_objects.reset::<(), (), (), ()>(Ptr::null());
        self.weak_objects.next_ephemerons.clear();
        self.sweeper.start_major_sweeper_tasks();
        // Release delayed pages now that the pointer-update phase is done.
        self.heap.memory_allocator_mut().release_delayed_pages();
        // Shrink pages if possible after processing and filtering slots.
        shrink_pages_to_object_sizes(self.heap, self.heap.lo_space());
        // Ensure that the GC and the incremental marking phase keep this remembered
        // set empty.
        // DCHECK(heap->ephemeron_remembered_set()->tables()->empty());
        if self.have_code_to_deoptimize {
            // Some code objects were marked for deoptimization during the GC.
            Deoptimizer::deoptimize_marked_code(isolate);
            self.m().have_code_to_deoptimize = false;
        }
    }

    /// Free unmarked ArrayBufferExtensions.
    pub unsafe fn sweep_array_buffer_extensions(&self) {
        rt::dcheck!(self.heap.new_space().is_null() || self.heap.new_space().cast::<BaseSpace>().size() == 0);
        rt::dcheck!(self.heap.new_lo_space().is_null() || self.heap.new_lo_space().size() == 0);
        self.heap
            .array_buffer_sweeper()
            .request_sweep(ArrayBufferSweeperSweepingType::Full, TreatAllYoungAsPromoted::Yes);
    }
}

/// This visitor is used to visit the body of special objects held alive by
/// other roots.
///
/// It is currently used for
/// - InstructionStream held alive by the top optimized frame. This code cannot
/// be deoptimized and thus have to be kept alive in an isolate way, i.e., it
/// should not keep alive other code objects reachable through the weak list but
/// they should keep alive its embedded pointers (which would otherwise be
/// dropped).
/// - Prefix of the string table.
/// - If V8_COMPRESS_POINTERS, client Isolates' waiter queue node
/// ExternalPointer_t in shared Isolates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomRootBodyMarkingVisitor {
    pub base: ObjectVisitorWithCageBases,
    pub collector: Ptr<MarkCompactCollector>,
}

rt::derives!(CustomRootBodyMarkingVisitor, base: ObjectVisitorWithCageBases);

impl CustomRootBodyMarkingVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { ObjectVisitorWithCageBases::destroy(self); }

    #[inline]
    pub unsafe fn new(collector: Ptr<MarkCompactCollector>) -> Self {
        let mut this = Self { base: ObjectVisitorWithCageBases::new(collector.heap.isolate()), collector };
        this.vptr = Ptr::new(rt::table!(CUSTOM_ROOT_BODY_MARKING_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_pointer(&self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        self.mark_object(p.load_with_cage_base(self.cage_base()));
    }

    #[inline]
    pub unsafe fn visit_map_pointer(&self, host: TaggedHeapObject) {
        self.mark_object(TaggedObject::from_tagged_impl(host.map().base.base));
    }

    #[inline]
    pub unsafe fn visit_pointers(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let p = start;
        while p.lt(end.base) {
            // The map slot should be handled in visit_map_pointer.
            // DCHECK_NE(host->map_slot(), p);
            // DCHECK(!HasWeakHeapObjectTag(p.load(cage_base())));
            self.mark_object(p.load_with_cage_base(self.cage_base()));
            p.inc::<{ SLOT_DATA_SIZE_U32 }>();
        }
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(&self, host: Tagged<Code>, slot: InstructionStreamSlot) {
        self.mark_object(slot.base.load_with_cage_base(self.code_cage_base()));
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        // At the moment, custom roots cannot contain weak pointers.
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_code_target(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        let target = InstructionStream::from_target_address(rinfo.target_address());
        self.mark_object(TaggedObject::from_tagged_impl(target.base.base));
    }

    #[inline]
    pub unsafe fn visit_embedded_pointer(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        self.mark_object(TaggedObject::from_tagged_impl(rinfo.target_object().base));
    }

    #[inline]
    pub unsafe fn visit_js_dispatch_table_entry(&self, host: TaggedHeapObject, handle: JSDispatchHandle) {
        let jdt = self.collector.heap_mut().isolate().js_dispatch_table();
        jdt.mark(handle);
        if !eq_2(handle, NULL_JS_DISPATCH_HANDLE) {
            self.mark_object(TaggedObject::from_tagged_impl(jdt.get_code(handle).base.base));
        } else {
            // The only case we are allowed to see a zero handle installed here is if
            // the code is already marked deoptimized for cleared weak references.
            // DCHECK(CheckedCast<InstructionStream>(host) ->code(ACQUIRE_LOAD) ->marked_for_deoptimization());
        }
    }

    #[inline(always)]
    pub unsafe fn mark_object(&self, object: TaggedObject) {
        if !is_heap_object(object) {
            return;
        }
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(object);
        let target_worklist = MarkingHelper::should_mark_object(self.collector.heap_mut(), heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        self.collector.mark_object(heap_object, *target_worklist.value());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomRootBodyMarkingVisitorVtable {
    pub destroy: unsafe fn(*mut CustomRootBodyMarkingVisitor),
    pub delete: unsafe fn(*mut CustomRootBodyMarkingVisitor),
    pub visit_pointers: unsafe fn(*mut CustomRootBodyMarkingVisitor, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut CustomRootBodyMarkingVisitor, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut CustomRootBodyMarkingVisitor, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut CustomRootBodyMarkingVisitor, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut CustomRootBodyMarkingVisitor, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut CustomRootBodyMarkingVisitor, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut CustomRootBodyMarkingVisitor, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut CustomRootBodyMarkingVisitor, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut CustomRootBodyMarkingVisitor, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut CustomRootBodyMarkingVisitor, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut CustomRootBodyMarkingVisitor, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut CustomRootBodyMarkingVisitor, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut CustomRootBodyMarkingVisitor, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut CustomRootBodyMarkingVisitor, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut CustomRootBodyMarkingVisitor, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut CustomRootBodyMarkingVisitor, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut CustomRootBodyMarkingVisitor, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut CustomRootBodyMarkingVisitor, usize, usize),
    pub visit_trusted_pointer_table_entry: unsafe fn(*mut CustomRootBodyMarkingVisitor, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut CustomRootBodyMarkingVisitor, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut CustomRootBodyMarkingVisitor, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut CustomRootBodyMarkingVisitor, usize),
}

pub static CUSTOM_ROOT_BODY_MARKING_VISITOR_VTABLE: rt::Const<(rt::VTable<CustomRootBodyMarkingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CustomRootBodyMarkingVisitorVtable {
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
                (*p0).visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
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
                Ptr::new(p0 as *mut ObjectVisitor)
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
            visit_code_target: |p0, p1, p2| unsafe { (*p0).visit_code_target(rt::same_bytes(p1), Ptr::new(p2)) },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                (*p0).visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2))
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
                Ptr::new(p0 as *mut ObjectVisitor).visit_external_pointer(rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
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
                (*p0).visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_map_pointer: |p0, p1| unsafe { (*p0).visit_map_pointer(rt::same_bytes(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapObjectVisitor {
    pub base: HeapVisitor<SharedHeapObjectVisitor>,
    pub collector: Ptr<MarkCompactCollector>,
}

rt::derives!(SharedHeapObjectVisitor, base: HeapVisitor<SharedHeapObjectVisitor>);

impl SharedHeapObjectVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { HeapVisitor::<Self>::destroy(self); }

    #[inline]
    pub unsafe fn new(collector: Ptr<MarkCompactCollector>) -> Self {
        let mut this = Self {
            base: HeapVisitor::<Self>::from_isolate_shared_heap_object_visitor(collector.heap.isolate()),
            collector,
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_HEAP_OBJECT_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_pointer(&self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        self.check_for_shared_object(host, p, p.load_with_cage_base(self.cage_base()));
    }

    #[inline]
    pub unsafe fn visit_pointer_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        let object = p.load_with_cage_base(self.cage_base());
        let mut heap_object = TaggedHeapObject::new();
        if object.get_heap_object_with_result_weak(heap_object.p()) {
            self.check_for_shared_object(
                host,
                CompressedObjectSlot::from_slot_base(p.base),
                TaggedObject::from_tagged_impl(heap_object.base),
            );
        }
    }

    #[inline]
    pub unsafe fn visit_map_pointer(&self, host: TaggedHeapObject) {
        self.check_for_shared_object(host, host.map_slot(), TaggedObject::from_tagged_impl(host.map().base.base));
    }

    #[inline]
    pub unsafe fn visit_pointers(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let p = start;
        while p.lt(end.base) {
            // The map slot should be handled in visit_map_pointer.
            // DCHECK_NE(host->map_slot(), p);
            // DCHECK(!HasWeakHeapObjectTag(p.load(cage_base())));
            self.check_for_shared_object(host, p, p.load_with_cage_base(self.cage_base()));
            p.inc::<{ SLOT_DATA_SIZE_U32 }>();
        }
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(&self, host: Tagged<Code>, slot: InstructionStreamSlot) {
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let p = start;
        while p.lt(end.base) {
            // The map slot should be handled in visit_map_pointer.
            // DCHECK_NE(host->map_slot(), ObjectSlot(p));
            self.visit_pointer_compressed_maybe_object_slot(host, p);
            p.inc::<{ SLOT_DATA_SIZE_U32 }>();
        }
    }

    #[inline]
    pub unsafe fn visit_code_target(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) { unreachable!() }

    #[inline]
    pub unsafe fn visit_embedded_pointer(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn check_for_shared_object(
        &self,
        host: TaggedHeapObject,
        slot: CompressedObjectSlot,
        object: TaggedObject,
    ) {
        rt::dcheck!(!HeapLayout::in_any_shared_space(host));
        let mut heap_object = TaggedHeapObject::new();
        if !object.get_heap_object_with_result_strong(heap_object.p()) {
            return;
        }
        if !HeapLayout::in_writable_shared_space(heap_object) {
            return;
        }
        rt::dcheck!(HeapLayout::in_writable_shared_space(heap_object));
        let host_chunk = MemoryChunk::from_heap_object_heap_object(host);
        let host_page = sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(host_chunk.metadata());
        rt::dcheck!(HeapLayout::in_young_generation_heap_object(host));
        // Temporarily record new-to-shared slots in the old-to-shared remembered
        // set so we don't need to iterate the page again later for updating the
        // references.
        RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
            { AccessMode::NON_ATOMIC as i32 },
            { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
            0,
        >(host_page, (*host_chunk).offset(slot.address()));
        if MarkingHelper::should_mark_object(self.collector.heap_mut(), heap_object).to_bool() {
            self.collector.mark_root_object(Root::ClientHeap, heap_object, WorklistTarget::Regular);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapObjectVisitorVtable {
    pub destroy: unsafe fn(*mut SharedHeapObjectVisitor),
    pub delete: unsafe fn(*mut SharedHeapObjectVisitor),
    pub visit_pointers: unsafe fn(*mut SharedHeapObjectVisitor, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut SharedHeapObjectVisitor, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut SharedHeapObjectVisitor, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut SharedHeapObjectVisitor, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut SharedHeapObjectVisitor, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut SharedHeapObjectVisitor, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut SharedHeapObjectVisitor, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut SharedHeapObjectVisitor, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut SharedHeapObjectVisitor, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut SharedHeapObjectVisitor, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut SharedHeapObjectVisitor, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut SharedHeapObjectVisitor, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut SharedHeapObjectVisitor, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut SharedHeapObjectVisitor, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut SharedHeapObjectVisitor, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut SharedHeapObjectVisitor, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut SharedHeapObjectVisitor, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut SharedHeapObjectVisitor, usize, usize),
    pub visit_trusted_pointer_table_entry: unsafe fn(*mut SharedHeapObjectVisitor, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut SharedHeapObjectVisitor, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut SharedHeapObjectVisitor, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut SharedHeapObjectVisitor, usize),
}

pub static SHARED_HEAP_OBJECT_VISITOR_VTABLE: rt::Const<(rt::VTable<SharedHeapObjectVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedHeapObjectVisitorVtable {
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
                (*p0).visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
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
            visit_code_target: |p0, p1, p2| unsafe { (*p0).visit_code_target(rt::same_bytes(p1), Ptr::new(p2)) },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                (*p0).visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2))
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
                Ptr::new(p0 as *mut ObjectVisitor).visit_external_pointer(rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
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
            visit_map_pointer: |p0, p1| unsafe { (*p0).visit_map_pointer(rt::same_bytes(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalizedStringTableCleaner {
    pub base: RootVisitor,
    pub heap: Ptr<Heap>,
    pub pointers_removed: i32,
}

rt::derives!(InternalizedStringTableCleaner, base: RootVisitor);

impl InternalizedStringTableCleaner {
    #[inline]
    pub unsafe fn destroy(&self) { RootVisitor::destroy(self); }

    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>) -> Self {
        let mut this = Self { base: RootVisitor::new(), heap, pointers_removed: 0 };
        this.vptr = Ptr::new(rt::table!(INTERNALIZED_STRING_TABLE_CLEANER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_compressed_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        rt::dcheck!(matches!(root, Root::StringTable));
        // Visit all HeapObject pointers in [start, end).
        let isolate = self.heap.isolate();
        let p = start;
        while p.base.base.lt(end.base.base) {
            let o = p.base.load_with_cage_base(PtrComprCageBase::from_isolate(isolate));
            if is_heap_object(o) {
                let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(o);
                rt::dcheck!(!HeapLayout::in_young_generation_heap_object(heap_object));
                if MarkingHelper::is_unmarked_and_not_always_live_marking_state(
                    self.heap,
                    self.heap.marking_state(),
                    heap_object,
                ) {
                    self.m().pointers_removed = self.pointers_removed.wrapping_add(1);
                    p.base.store(TaggedObject::from_tagged_impl(StringTable::deleted_element().base));
                }
            }
            SlotBase::<OffHeapObjectSlot, u32, 4>::inc::<{ SLOT_DATA_SIZE_U32 }>(&p);
        }
    }

    #[inline]
    pub unsafe fn pointers_removed(&self) -> i32 { self.pointers_removed }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalizedStringTableCleanerVtable {
    pub destroy: unsafe fn(*mut InternalizedStringTableCleaner),
    pub delete: unsafe fn(*mut InternalizedStringTableCleaner),
    pub visit_root_pointers: unsafe fn(*mut InternalizedStringTableCleaner, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut InternalizedStringTableCleaner, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut InternalizedStringTableCleaner, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut InternalizedStringTableCleaner, usize, usize),
    pub synchronize: unsafe fn(*mut InternalizedStringTableCleaner, u32),
    pub collector: unsafe fn(*const InternalizedStringTableCleaner) -> i32,
}

pub static INTERNALIZED_STRING_TABLE_CLEANER_VTABLE: rt::Const<(rt::VTable<InternalizedStringTableCleanerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InternalizedStringTableCleanerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                (*p0).visit_root_pointers(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3), rt::same_bytes(p4))
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_root_pointer(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                (*p0).visit_compressed_root_pointers(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_running_code(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { Ptr::new(p0 as *mut RootVisitor).synchronize(SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkExternalPointerFromExternalStringTable {
    pub base: RootVisitor,
    pub visitor: MarkExternalPointerTableVisitor,
}

rt::derives!(MarkExternalPointerFromExternalStringTable, base: RootVisitor);

impl MarkExternalPointerFromExternalStringTable {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.visitor.destroy();
        RootVisitor::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkExternalPointerTableVisitor {
    pub base: ObjectVisitor,
    pub table: Ptr<ExternalPointerTable>,
    pub space: Ptr<ExternalPointerTableSpace>,
}

rt::derives!(MarkExternalPointerTableVisitor, base: ObjectVisitor);

impl MarkExternalPointerTableVisitor {
    #[inline]
    pub unsafe fn new(table: Ptr<ExternalPointerTable>, space: Ptr<ExternalPointerTableSpace>) -> Self {
        let mut this = Self { base: ObjectVisitor::new(), table, space };
        this.vptr = Ptr::new(rt::table!(MARK_EXTERNAL_POINTER_TABLE_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_external_pointer(&self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        // DCHECK(!slot.tag_range().is_empty());
        rt::dcheck!(is_shared_external_pointer_type(slot.tag_range()));
        let handle = slot.relaxed_load_handle();
        self.table.mark(self.space, handle, slot.address(), slot.tag_range());
    }

    #[inline]
    pub unsafe fn visit_pointers(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(&self, host: Tagged<Code>, slot: InstructionStreamSlot) {
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_code_target(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) { unreachable!() }

    #[inline]
    pub unsafe fn visit_embedded_pointer(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        unreachable!()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkExternalPointerTableVisitorVtable {
    pub destroy: unsafe fn(*mut MarkExternalPointerTableVisitor),
    pub delete: unsafe fn(*mut MarkExternalPointerTableVisitor),
    pub visit_pointers: unsafe fn(*mut MarkExternalPointerTableVisitor, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut MarkExternalPointerTableVisitor, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut MarkExternalPointerTableVisitor, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut MarkExternalPointerTableVisitor, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut MarkExternalPointerTableVisitor, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut MarkExternalPointerTableVisitor, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut MarkExternalPointerTableVisitor, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut MarkExternalPointerTableVisitor, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut MarkExternalPointerTableVisitor, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut MarkExternalPointerTableVisitor, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut MarkExternalPointerTableVisitor, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut MarkExternalPointerTableVisitor, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut MarkExternalPointerTableVisitor, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut MarkExternalPointerTableVisitor, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut MarkExternalPointerTableVisitor, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut MarkExternalPointerTableVisitor, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut MarkExternalPointerTableVisitor, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut MarkExternalPointerTableVisitor, usize, usize),
    pub visit_trusted_pointer_table_entry: unsafe fn(*mut MarkExternalPointerTableVisitor, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut MarkExternalPointerTableVisitor, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut MarkExternalPointerTableVisitor, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut MarkExternalPointerTableVisitor, usize),
}

impl MarkExternalPointerFromExternalStringTable {
    #[inline]
    pub unsafe fn new(shared_table: Ptr<ExternalPointerTable>, space: Ptr<ExternalPointerTableSpace>) -> Self {
        let mut this =
            Self { base: RootVisitor::new(), visitor: MarkExternalPointerTableVisitor::new(shared_table, space) };
        this.vptr = Ptr::new(rt::table!(MARK_EXTERNAL_POINTER_FROM_EXTERNAL_STRING_TABLE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        // Visit all HeapObject pointers in [start, end).
        let p = start;
        while p.lt(end.base) {
            let o = p.deref();
            if is_heap_object(o) {
                let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(o);
                if is_external_string_heap_object(heap_object) {
                    let string = cast::<ExternalString, HeapObject, _, Tagged<ExternalString>>(heap_object);
                    string.visit_external_pointers(self.visitor.p().cast());
                } else {
                    // The original external string may have been internalized.
                    rt::dcheck!(is_thin_string(o));
                }
            }
            p.inc::<{ SLOT_DATA_SIZE_USIZE }>();
        }
    }
}

impl MarkExternalPointerTableVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { ObjectVisitor::destroy(self); }
}

pub static MARK_EXTERNAL_POINTER_TABLE_VISITOR_VTABLE: rt::Const<(rt::VTable<MarkExternalPointerTableVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MarkExternalPointerTableVisitorVtable {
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
                (*p0).visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointers(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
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
            visit_code_target: |p0, p1, p2| unsafe { (*p0).visit_code_target(rt::same_bytes(p1), Ptr::new(p2)) },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                (*p0).visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2))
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
                Ptr::new(p0 as *mut ObjectVisitor).visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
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
                Ptr::new(p0 as *mut ObjectVisitor).visit_map_pointer(rt::same_bytes(p1))
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkExternalPointerFromExternalStringTableVtable {
    pub destroy: unsafe fn(*mut MarkExternalPointerFromExternalStringTable),
    pub delete: unsafe fn(*mut MarkExternalPointerFromExternalStringTable),
    pub visit_root_pointers: unsafe fn(*mut MarkExternalPointerFromExternalStringTable, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut MarkExternalPointerFromExternalStringTable, i32, *const i8, usize),
    pub visit_compressed_root_pointers:
        unsafe fn(*mut MarkExternalPointerFromExternalStringTable, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut MarkExternalPointerFromExternalStringTable, usize, usize),
    pub synchronize: unsafe fn(*mut MarkExternalPointerFromExternalStringTable, u32),
    pub collector: unsafe fn(*const MarkExternalPointerFromExternalStringTable) -> i32,
}

pub static MARK_EXTERNAL_POINTER_FROM_EXTERNAL_STRING_TABLE_VTABLE: rt::Const<(
    rt::VTable<MarkExternalPointerFromExternalStringTableVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkExternalPointerFromExternalStringTableVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            (*p0).visit_root_pointers(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3), rt::same_bytes(p4))
        },
        visit_root_pointer: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut RootVisitor).visit_root_pointer(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3))
        },
        visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut RootVisitor).visit_compressed_root_pointers(
                Root::from_raw(p1),
                Ptr::new(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_running_code: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut RootVisitor).visit_running_code(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        synchronize: |p0, p1| unsafe { Ptr::new(p0 as *mut RootVisitor).synchronize(SyncTag::from_raw(p1)) },
        collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
    },
},));

/// Implementation of WeakObjectRetainer for mark compact GCs. All marked objects
/// are retained.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactWeakObjectRetainer {
    pub base: WeakObjectRetainer,
    pub mark_compact_collector: Ptr<MarkCompactCollector>,
    pub heap: Ptr<Heap>,
    pub marking_state: Ptr<MarkingState>,
}

rt::derives!(MarkCompactWeakObjectRetainer, base: WeakObjectRetainer);

impl MarkCompactWeakObjectRetainer {
    #[inline]
    pub unsafe fn destroy(&self) { WeakObjectRetainer::destroy(self); }

    #[inline]
    pub unsafe fn new(mark_compact_collector: Ptr<MarkCompactCollector>, marking_state: Ptr<MarkingState>) -> Self {
        let mut this = Self {
            base: WeakObjectRetainer::new(),
            mark_compact_collector,
            heap: Ptr::null(),
            marking_state: Ptr::null(),
        };
        this.vptr = Ptr::new(rt::table!(MARK_COMPACT_WEAK_OBJECT_RETAINER_VTABLE));
        this.heap = this.mark_compact_collector.heap();
        this.marking_state = marking_state;
        this
    }

    #[inline]
    pub unsafe fn retain_as(&self, object: TaggedObject) -> TaggedObject {
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(object);
        if MarkingHelper::is_marked_or_always_live_marking_state(self.heap, self.marking_state, heap_object) {
            object
        } else {
            TaggedObject::from_tagged_impl(Smi::zero().base)
        }
    }

    #[inline]
    pub unsafe fn should_record_slots(&self) -> bool { true }

    #[inline]
    pub unsafe fn record_slot(&self, host: TaggedHeapObject, slot: CompressedObjectSlot, object: TaggedHeapObject) {
        // `visit_weak_list` doesn't call write barriers. If `host` is old and
        // `object` is young, which may be possible for JSFinalizationRegistries,
        // record the slot for old-to-new.
        rt::dcheck!(
            !HeapLayout::in_young_generation_heap_object(host) || is_js_finalization_registry_heap_object(host)
        );
        rt::dcheck!(
            !HeapLayout::in_young_generation_heap_object(object) || is_js_finalization_registry_heap_object(object)
        );
        MarkCompactCollector::record_slot::<_, { RecordYoungSlot::Yes as u8 }, true>(host, slot, object);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactWeakObjectRetainerVtable {
    pub destroy: unsafe fn(*mut MarkCompactWeakObjectRetainer),
    pub delete: unsafe fn(*mut MarkCompactWeakObjectRetainer),
    pub retain_as: unsafe fn(*mut MarkCompactWeakObjectRetainer, usize) -> TaggedObject,
    pub should_record_slots: unsafe fn(*const MarkCompactWeakObjectRetainer) -> bool,
    pub record_slot: unsafe fn(*mut MarkCompactWeakObjectRetainer, usize, usize, usize),
}

pub static MARK_COMPACT_WEAK_OBJECT_RETAINER_VTABLE: rt::Const<(rt::VTable<MarkCompactWeakObjectRetainerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MarkCompactWeakObjectRetainerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            retain_as: |p0, p1| unsafe { (*p0).retain_as(rt::same_bytes(p1)) },
            should_record_slots: |p0| unsafe { (*p0).should_record_slots() },
            record_slot: |p0, p1, p2, p3| unsafe {
                (*p0).record_slot(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
        },
    },));

/// Visitor that can handle all recording of slots. In additon to regular slots
/// recording for mark_compact this includes:
/// - Full handling of old to shared pointers.
/// - Handling of aborted pages.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordMigratedSlotVisitor {
    pub base: HeapVisitor<RecordMigratedSlotVisitor>,
    pub heap: Ptr<Heap>,
}

rt::derives!(RecordMigratedSlotVisitor, base: HeapVisitor<RecordMigratedSlotVisitor>);

impl RecordMigratedSlotVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { HeapVisitor::<Self>::destroy(self); }

    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>) -> Self {
        let mut this =
            Self { base: HeapVisitor::<Self>::from_isolate_record_migrated_slot_visitor(heap.isolate()), heap };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RECORD_MIGRATED_SLOT_VISITOR_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn use_precomputed_object_size() -> bool { true }

    #[inline]
    pub unsafe fn visit_pointer(&self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        // DCHECK(!HasWeakHeapObjectTag(p.load(cage_base())));
        self.record_migrated_slot(
            host,
            TaggedUnion::from_tagged_object(p.load_with_cage_base(self.cage_base())),
            p.address(),
        );
    }

    #[inline]
    pub unsafe fn visit_map_pointer(&self, host: TaggedHeapObject) { self.visit_pointer(host, host.map_slot()); }

    #[inline]
    pub unsafe fn visit_pointer_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        // DCHECK(!MapWord::IsPacked(p.relaxed_load(cage_base()).ptr()));
        self.record_migrated_slot(host, p.load_with_cage_base(self.cage_base()), p.address());
    }

    #[inline]
    pub unsafe fn visit_pointers(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        while start.lt(end.base) {
            self.visit_pointer(host, start);
            start.inc::<{ SLOT_DATA_SIZE_U32 }>();
        }
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        while start.lt(end.base) {
            self.visit_pointer_compressed_maybe_object_slot(host, start);
            start.inc::<{ SLOT_DATA_SIZE_U32 }>();
        }
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(&self, host: Tagged<Code>, slot: InstructionStreamSlot) {
        // This code is similar to the implementation of visit_pointer() modulo
        // new kind of slot.
        // DCHECK(!HasWeakHeapObjectTag(slot.load(code_cage_base())));
        let code = slot.base.load_with_cage_base(self.code_cage_base());
        self.record_migrated_slot(host.base, TaggedUnion::from_tagged_object(code), slot.base.base.address());
    }

    #[inline]
    pub unsafe fn visit_ephemeron(
        &self,
        host: TaggedHeapObject,
        index: i32,
        key: CompressedObjectSlot,
        value: CompressedObjectSlot,
    ) {
        rt::dcheck!(is_ephemeron_hash_table(host));
        rt::dcheck!(
            !HeapLayout::in_young_generation_heap_object(host)
                || MemoryChunk::from_heap_object_heap_object(host).metadata().evacuation_was_aborted()
        );
        // Simply record ephemeron keys in OLD_TO_NEW if it points into the young
        // generation instead of recording it in ephemeron_remembered_set here for
        // migrated objects. OLD_TO_NEW is per page and we can therefore easily
        // record in OLD_TO_NEW on different pages in parallel without merging. Both
        // sets are anyways guaranteed to be empty after a full GC.
        self.visit_pointer(host, key);
        self.visit_pointer(host, value);
    }

    #[inline]
    pub unsafe fn visit_code_target(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        rt::dcheck!(RelocInfo::is_code_target_mode(rinfo.rmode()));
        let target = InstructionStream::from_target_address(rinfo.target_address());
        // The target is always in old space, we don't have to record the slot in
        // the old-to-new remembered set.
        rt::dcheck!(!HeapLayout::in_young_generation_heap_object(target.base));
        rt::dcheck!(!HeapLayout::in_writable_shared_space(target.base));
        self.record_reloc_slot(host, rinfo, target.base);
    }

    #[inline]
    pub unsafe fn visit_embedded_pointer(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        rt::dcheck!(RelocInfo::is_embedded_object_mode(rinfo.rmode()));
        let object = rinfo.target_object();
        WriteBarrier::generational_for_reloc_info(host, rinfo, object);
        WriteBarrier::shared_for_reloc_info(host, rinfo, object);
        self.record_reloc_slot(host, rinfo, object);
    }

    /// Entries that are skipped for recording.
    #[inline]
    pub unsafe fn visit_external_reference(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {}

    #[inline]
    pub unsafe fn visit_internal_reference(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {}

    #[inline]
    pub unsafe fn visit_external_pointer(&self, host: TaggedHeapObject, slot: ExternalPointerSlot) {}

    #[inline]
    pub unsafe fn visit_trusted_pointer(
        &self,
        host: TaggedHeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
    }

    #[inline]
    pub unsafe fn visit_trusted_pointer_table_entry(&self, host: TaggedHeapObject, slot: TrustedPointerSlot) {}

    #[inline]
    pub unsafe fn visit_protected_pointer(&self, host: Tagged<TrustedObject>, slot: ProtectedPointerSlot) {
        self.record_migrated_slot(
            host.base,
            TaggedUnion::from_tagged_object(slot.base.load()),
            slot.base.base.address(),
        );
    }

    #[inline]
    pub unsafe fn visit_protected_pointer_protected_maybe_object_slot(
        &self,
        host: Tagged<TrustedObject>,
        slot: ProtectedMaybeObjectSlot,
    ) {
        // DCHECK(!MapWord::IsPacked(slot.relaxed_load().ptr()));
        self.record_migrated_slot(host.base, slot.load(), slot.base.base.address());
    }

    #[inline]
    pub unsafe fn record_reloc_slot(
        &self,
        host: Tagged<InstructionStream>,
        rinfo: Ptr<RelocInfo>,
        value: TaggedHeapObject,
    ) {
        let value_chunk = MemoryChunk::from_heap_object_heap_object(value);
        if !value_chunk.is_evacuation_candidate() {
            return;
        }
        let info = MarkCompactCollector::process_reloc_info(host, rinfo, value);
        // Access to TypeSlots need to be protected, since LocalHeaps might
        // publish code in the background thread.
        rt::scoped!(OptionalMutexGuard, opt_guard = OptionalMutexGuard::new());
        if V8_FLAGS.concurrent_sparkplug.to_value() {
            opt_guard.emplace(info.page_metadata.mutex());
        }
        RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::insert_typed(
            info.page_metadata,
            info.slot_type,
            info.offset,
        );
    }

    #[inline]
    pub unsafe fn record_migrated_slot(
        &self,
        host: TaggedHeapObject,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        slot: usize,
    ) {
        if !value.is_strong_or_weak() {
            return;
        }
        let host_chunk = MemoryChunk::from_heap_object_heap_object(host);
        let value_chunk = MemoryChunk::from_address(value.ptr());
        if HeapLayout::in_young_generation_maybe_object(value) {
            let host_page = sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(host_chunk.metadata());
            // DCHECK_IMPLIES(value_chunk->is_to_page(), v8_flags.minor_ms || value_chunk->metadata()->is_large());
            rt::dcheck!(host_page.sweeping_done());
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::insert::<
                { AccessMode::NON_ATOMIC as i32 },
                { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                0,
            >(host_page, (*host_chunk).offset(slot));
            return;
        }
        if value_chunk.is_evacuation_candidate() {
            let host_page = sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(
                host_chunk.metadata_with_isolate_mut(self.heap.isolate()),
            );
            let value_page = sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(
                value_chunk.metadata_with_isolate_mut(self.heap.isolate()),
            );
            if value_page.is_executable() {
                rt::dcheck!(outside_sandbox(value_chunk.address()));
                RememberedSet::<{ RememberedSetType::TRUSTED_TO_CODE as u32 }>::insert::<
                    { AccessMode::NON_ATOMIC as i32 },
                    { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                    0,
                >(host_page, (*host_chunk).offset(slot));
            } else if value_page.is_trusted() && host_page.is_trusted() {
                // When the sandbox is disabled, we use plain tagged pointers to
                // reference trusted objects from untrusted ones. However, for these
                // references we want to use the OLD_TO_OLD remembered set, so here
                // we need to check that both the value chunk and the host chunk are
                // trusted space chunks.
                rt::dcheck!(outside_sandbox(value_chunk.address()));
                if value_page.is_writable_shared() {
                    RememberedSet::<{ RememberedSetType::TRUSTED_TO_SHARED_TRUSTED as u32 }>::insert::<
                        { AccessMode::NON_ATOMIC as i32 },
                        { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                        0,
                    >(host_page, (*host_chunk).offset(slot));
                } else {
                    RememberedSet::<{ RememberedSetType::TRUSTED_TO_TRUSTED as u32 }>::insert::<
                        { AccessMode::NON_ATOMIC as i32 },
                        { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                        0,
                    >(host_page, (*host_chunk).offset(slot));
                }
            } else {
                RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::insert::<
                    { AccessMode::NON_ATOMIC as i32 },
                    { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                    0,
                >(host_page, (*host_chunk).offset(slot));
            }
            return;
        }
        let host_page = host_chunk.metadata_with_isolate_mut(self.heap.isolate());
        let value_page = value_chunk.metadata_with_isolate_mut(self.heap.isolate());
        if value_page.is_writable_shared() && !host_page.is_writable_shared() {
            if value_page.is_trusted() && host_page.is_trusted() {
                RememberedSet::<{ RememberedSetType::TRUSTED_TO_SHARED_TRUSTED as u32 }>::insert::<
                    { AccessMode::NON_ATOMIC as i32 },
                    { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                    0,
                >(
                    sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(host_page), (*host_chunk).offset(slot)
                );
            } else {
                RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
                    { AccessMode::NON_ATOMIC as i32 },
                    { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                    0,
                >(
                    sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(host_page), (*host_chunk).offset(slot)
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordMigratedSlotVisitorVtable {
    pub destroy: unsafe fn(*mut RecordMigratedSlotVisitor),
    pub delete: unsafe fn(*mut RecordMigratedSlotVisitor),
    pub visit_pointers: unsafe fn(*mut RecordMigratedSlotVisitor, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut RecordMigratedSlotVisitor, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut RecordMigratedSlotVisitor, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut RecordMigratedSlotVisitor, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut RecordMigratedSlotVisitor, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut RecordMigratedSlotVisitor, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut RecordMigratedSlotVisitor, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut RecordMigratedSlotVisitor, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut RecordMigratedSlotVisitor, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut RecordMigratedSlotVisitor, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut RecordMigratedSlotVisitor, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut RecordMigratedSlotVisitor, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut RecordMigratedSlotVisitor, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut RecordMigratedSlotVisitor, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut RecordMigratedSlotVisitor, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut RecordMigratedSlotVisitor, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut RecordMigratedSlotVisitor, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut RecordMigratedSlotVisitor, usize, usize),
    pub visit_trusted_pointer_table_entry: unsafe fn(*mut RecordMigratedSlotVisitor, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut RecordMigratedSlotVisitor, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut RecordMigratedSlotVisitor, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut RecordMigratedSlotVisitor, usize),
}

pub static RECORD_MIGRATED_SLOT_VISITOR_VTABLE: rt::Const<(rt::VTable<RecordMigratedSlotVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RecordMigratedSlotVisitorVtable {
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
                (*p0).visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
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
                (*p0).visit_ephemeron(rt::same_bytes(p1), p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            visit_code_target: |p0, p1, p2| unsafe { (*p0).visit_code_target(rt::same_bytes(p1), Ptr::new(p2)) },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                (*p0).visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_external_reference: |p0, p1, p2| unsafe {
                (*p0).visit_external_reference(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_internal_reference: |p0, p1, p2| unsafe {
                (*p0).visit_internal_reference(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_off_heap_target: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_off_heap_target(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_external_pointer: |p0, p1, p2| unsafe { (*p0).visit_external_pointer(rt::same_bytes(p1), p2) },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                (*p0).visit_trusted_pointer(rt::same_bytes(p1), p2, TrustedPointerMode::from_raw(p3))
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                (*p0).visit_protected_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                (*p0).visit_protected_pointer_protected_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                (*p0).visit_trusted_pointer_table_entry(rt::same_bytes(p1), p2)
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_map_pointer: |p0, p1| unsafe { (*p0).visit_map_pointer(rt::same_bytes(p1)) },
        },
    },));

rt::forward!(RecordMigratedSlotVisitor as UsePrecomputedObjectSize: use_precomputed_object_size() -> bool = Self::use_precomputed_object_size);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MigrationObserver {
    pub vptr: Ptr<rt::Table>,
    pub heap: Ptr<Heap>,
}

impl MigrationObserver {
    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>) -> Self { Self { vptr: Ptr::new(rt::table!(MIGRATION_OBSERVER_VTABLE)), heap } }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MigrationObserverVtable {
    pub destroy: unsafe fn(*mut MigrationObserver),
    pub delete: unsafe fn(*mut MigrationObserver),
    pub move_: unsafe fn(*mut MigrationObserver, u32, usize, usize, i32),
}

pub static MIGRATION_OBSERVER_VTABLE: rt::Const<(rt::VTable<MigrationObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MigrationObserverVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            move_: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilingMigrationObserver {
    pub base: MigrationObserver,
}

rt::derives!(ProfilingMigrationObserver, base: MigrationObserver);

impl ProfilingMigrationObserver {
    #[inline]
    pub unsafe fn destroy(&self) { MigrationObserver::destroy(self); }

    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>) -> Self {
        let mut this = Self { base: MigrationObserver::new(heap) };
        this.vptr = Ptr::new(rt::table!(PROFILING_MIGRATION_OBSERVER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn move_(&self, dest: AllocationSpace, src: TaggedHeapObject, dst: TaggedHeapObject, size: i32) {
        // Note this method is called in a concurrent setting. The current object
        // (src and dst) is somewhat safe to access without precautions, but other
        // objects may be subject to concurrent modification.
        if matches!(dest, AllocationSpace::CODE_SPACE) {
            self.heap.isolate().logger().code_move_event(
                trusted_cast::<InstructionStream, HeapObject, _, Tagged<InstructionStream>>(src),
                trusted_cast::<InstructionStream, HeapObject, _, Tagged<InstructionStream>>(dst),
            );
        } else if matches!(dest, AllocationSpace::OLD_SPACE | AllocationSpace::TRUSTED_SPACE) {
            if is::<
                HeapObject,
                _,
                CastTraitsImpl<BytecodeArray>,
                CastTraitsBytecodeArray,
                (),
                _,
                CastTraitsBytecodeArray,
                (),
                _,
                _,
                _,
                _,
            >(dst)
            {
                let bytecode_array = trusted_cast::<BytecodeArray, HeapObject, _, Tagged<BytecodeArray>>(dst);
                // TODO(saelo): remove `dest == OLD_SPACE` once BytecodeArrays are
                // allocated in trusted space.
                self.heap.isolate().logger().bytecode_move_event(
                    trusted_cast::<BytecodeArray, HeapObject, _, Tagged<BytecodeArray>>(src),
                    bytecode_array,
                );
            }
        }
        self.heap.on_move_event(src, dst, size);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilingMigrationObserverVtable {
    pub destroy: unsafe fn(*mut ProfilingMigrationObserver),
    pub delete: unsafe fn(*mut ProfilingMigrationObserver),
    pub move_: unsafe fn(*mut ProfilingMigrationObserver, u32, usize, usize, i32),
}

pub static PROFILING_MIGRATION_OBSERVER_VTABLE: rt::Const<(rt::VTable<ProfilingMigrationObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProfilingMigrationObserverVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            move_: |p0, p1, p2, p3, p4| unsafe {
                (*p0).move_(AllocationSpace::from_raw(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4)
            },
        },
    },));

rt::forward!(ProfilingMigrationObserver as NewWithZone<Ptr<Heap>, false, (), (), (), false>: new(heap: Ptr<Heap>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectVisitor {
    pub vptr: Ptr<rt::Table>,
}

impl HeapObjectVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(HEAP_OBJECT_VISITOR_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectVisitorVtable {
    pub destroy: unsafe fn(*mut HeapObjectVisitor),
    pub delete: unsafe fn(*mut HeapObjectVisitor),
    pub visit: unsafe fn(*mut HeapObjectVisitor, usize, u32) -> bool,
}

pub static HEAP_OBJECT_VISITOR_VTABLE: rt::Const<(rt::VTable<HeapObjectVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HeapObjectVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateVisitorBase {
    pub base: HeapObjectVisitor,
    pub heap: Ptr<Heap>,
    pub local_allocator: Ptr<EvacuationAllocator>,
    pub record_visitor: Ptr<RecordMigratedSlotVisitor>,
    pub observers: vector<Ptr<MigrationObserver>, allocator<Ptr<MigrationObserver>>>,
    pub migration_function: Option<unsafe fn(*mut EvacuateVisitorBase, usize, usize, u32, u32)>,
    pub shared_string_table: bool,
    pub rng: optional_3<RandomNumberGenerator>,
}

rt::derives!(EvacuateVisitorBase, base: HeapObjectVisitor);

impl EvacuateVisitorBase {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(EVACUATE_VISITOR_BASE_VTABLE));
        self.observers.destroy();
        HeapObjectVisitor::destroy(self);
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MigrationMode {
    Fast,
    Observed,
}

impl EvacuateVisitorBase {
    #[inline]
    pub unsafe fn add_observer(&self, observer: Ptr<MigrationObserver>) {
        self.m().migration_function = Some(Self::raw_migrate_object_plain_observed);
        self.observers.push_back_copy(observer);
    }
}

impl MigrationMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::Observed as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl EvacuateVisitorBase {
    #[inline]
    pub unsafe fn raw_migrate_object<const MODE: u32>(
        base: Ptr<Self>,
        dst: TaggedHeapObject,
        src: TaggedHeapObject,
        object_size: SafeHeapObjectSize,
        dest: AllocationSpace,
    ) {
        let size = *object_size.value_mut();
        let dst_addr = dst.address();
        let src_addr = src.address();
        // DCHECK(base->heap->allowed_to_be_migrated(src->map(), src, dest));
        // DCHECK_NE(dest, LO_SPACE);
        // DCHECK_NE(dest, CODE_LO_SPACE);
        // DCHECK_NE(dest, TRUSTED_LO_SPACE);
        // DCHECK_NE(dest, NEW_SPACE);
        if !matches!(dest, AllocationSpace::CODE_SPACE) {
            // DCHECK_VALID_REGULAR_OBJECT_SIZE(size);
            // DCHECK(is_aligned(size, TAGGED_SIZE));
            Heap::copy_block(dst_addr, src_addr, object_size);
            if MODE != MigrationMode::Fast as u32 {
                base.execute_migration_observers(dest, src, dst, size as i32);
            }
            // In case the object's map gets relocated during GC we load the old map
            // here. This is fine since they store the same content.
            base.record_visitor.visit_map_with_object_size(dst.map(), dst, size as i32);
            src.set_map_word_forwarded(dst, RELAXED_STORE);
        } else {
            // DCHECK_EQ(dest, CODE_SPACE);
            // DCHECK_VALID_REGULAR_CODEOBJECT_SIZE(size);
            {
                rt::object!(
                    WritableJitAllocation,
                    writable_allocation =
                        ThreadIsolation::register_instruction_stream_allocation(dst_addr, size as usize, false)
                );
                // DCHECK_GT(size, InstructionStream::HEADER_SIZE);
                writable_allocation.copy_data(
                    0,
                    Ptr::new(src_addr as *mut u8),
                    InstructionStream::HEADER_SIZE as usize,
                );
                writable_allocation.copy_code(
                    InstructionStream::HEADER_SIZE as usize,
                    Ptr::new(src_addr.wrapping_add(InstructionStream::HEADER_SIZE as usize) as *mut u8),
                    size.wrapping_sub(InstructionStream::HEADER_SIZE) as usize,
                );
                let istream = trusted_cast::<InstructionStream, HeapObject, _, Tagged<InstructionStream>>(dst);
                istream.relocate(writable_allocation, dst_addr.wrapping_sub(src_addr) as isize);
            }
            if MODE != MigrationMode::Fast as u32 {
                base.execute_migration_observers(dest, src, dst, size as i32);
            }
            // In case the object's map gets relocated during GC we load the old map
            // here. This is fine since they store the same content.
            base.record_visitor.visit_map_with_object_size(dst.map(), dst, size as i32);
            rt::object!(
                jit_allocation = WritableJitAllocation::for_instruction_stream(trusted_cast::<
                    InstructionStream,
                    HeapObject,
                    _,
                    Tagged<InstructionStream>,
                >(src))
            );
            jit_allocation.write_header_slot_map_word(MapWord::from_forwarding_address(src, dst));
        }
    }

    pub unsafe fn raw_migrate_object_plain_fast(p0: *mut Self, p1: usize, p2: usize, p3: u32, p4: u32) {
        Self::raw_migrate_object::<{ MigrationMode::Fast as u32 }>(
            Ptr::new(p0),
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            AllocationSpace::from_raw(p4),
        )
    }

    pub unsafe fn raw_migrate_object_plain_observed(p0: *mut Self, p1: usize, p2: usize, p3: u32, p4: u32) {
        Self::raw_migrate_object::<{ MigrationMode::Observed as u32 }>(
            Ptr::new(p0),
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            AllocationSpace::from_raw(p4),
        )
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        local_allocator: Ptr<EvacuationAllocator>,
        record_visitor: Ptr<RecordMigratedSlotVisitor>,
    ) {
        *self.p().cast::<HeapObjectVisitor>().m() = HeapObjectVisitor::new();
        self.m().vptr = Ptr::new(rt::table!(EVACUATE_VISITOR_BASE_VTABLE));
        self.m().heap = heap;
        self.m().local_allocator = local_allocator;
        self.m().record_visitor = record_visitor;
        self.m().observers = vector::<Ptr<MigrationObserver>, allocator<Ptr<MigrationObserver>>>::new();
        self.m().shared_string_table = FlagValues::SHARED_STRING_TABLE.to_value() && heap.isolate().has_shared_space();
        self.m().rng = optional_3::<RandomNumberGenerator>::new();
        self.m().migration_function = Some(Self::raw_migrate_object_plain_fast);
    }

    #[inline]
    pub unsafe fn try_evacuate_object(
        &self,
        target_space: AllocationSpace,
        object: TaggedHeapObject,
        size: SafeHeapObjectSize,
        target_object: Ptr<TaggedHeapObject>,
    ) -> bool {
        // GCMole suppression: try_evacuate_object runs inside GC compaction and
        // cannot trigger re-entrant GC.
        let map = object.map();
        let allocation: AllocationResult =
            if matches!(target_space, AllocationSpace::OLD_SPACE) && self.should_promote_into_shared_heap(map) {
                let alignment = HeapObject::required_alignment(AllocationSpace::SHARED_SPACE, map);
                self.local_allocator.allocate(AllocationSpace::SHARED_SPACE, size, alignment)
            } else {
                let alignment = HeapObject::required_alignment(target_space, map);
                self.local_allocator.allocate(target_space, size, alignment)
            };
        if allocation.to::<HeapObject, _>(target_object) {
            self.migrate_object(*target_object, object, size, target_space);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn should_promote_into_shared_heap(&self, map: Tagged<Map>) -> bool {
        if self.shared_string_table {
            return String::is_in_place_internalizable_excluding_external(map.instance_type());
        }
        false
    }

    #[inline]
    pub unsafe fn execute_migration_observers(
        &self,
        dest: AllocationSpace,
        src: TaggedHeapObject,
        dst: TaggedHeapObject,
        size: i32,
    ) {
        for obs in rt::values(self.observers.begin_mut().__i, self.observers.end_mut().__i) {
            obs.cast::<ProfilingMigrationObserver>().move_(dest, src, dst, size);
        }
    }

    #[inline]
    pub unsafe fn migrate_object(
        &self,
        dst: TaggedHeapObject,
        src: TaggedHeapObject,
        size: SafeHeapObjectSize,
        dest: AllocationSpace,
    ) {
        rt::known(self.migration_function)(
            self.p().raw(),
            rt::same_bytes(dst),
            rt::same_bytes(src),
            rt::same_bytes(size),
            dest as u32,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateVisitorBaseVtable {
    pub destroy: unsafe fn(*mut EvacuateVisitorBase),
    pub delete: unsafe fn(*mut EvacuateVisitorBase),
    pub visit: unsafe fn(*mut EvacuateVisitorBase, usize, u32) -> bool,
}

pub static EVACUATE_VISITOR_BASE_VTABLE: rt::Const<(rt::VTable<EvacuateVisitorBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EvacuateVisitorBaseVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateNewSpaceVisitor {
    pub base: EvacuateVisitorBase,
    pub promoted_size: isize,
    pub is_incremental_marking: bool,
    pub shortcut_strings: bool,
}

rt::derives!(EvacuateNewSpaceVisitor, base: EvacuateVisitorBase);

impl EvacuateNewSpaceVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { EvacuateVisitorBase::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        local_allocator: Ptr<EvacuationAllocator>,
        record_visitor: Ptr<RecordMigratedSlotVisitor>,
    ) {
        EvacuateVisitorBase::construct(self, heap, local_allocator, record_visitor);
        self.m().vptr = Ptr::new(rt::table!(EVACUATE_NEW_SPACE_VISITOR_VTABLE));
        self.m().promoted_size = 0;
        self.m().is_incremental_marking = heap.incremental_marking().is_marking();
        self.m().shortcut_strings = !self.heap.is_gc_with_stack() || V8_FLAGS.shortcut_strings_with_stack.to_value();
        rt::dcheck!(!self.is_incremental_marking || heap.incremental_marking().is_major_marking());
    }

    #[inline]
    pub unsafe fn visit(&self, object: TaggedHeapObject, size: SafeHeapObjectSize) -> bool {
        if self.try_evacuate_without_copy(object) {
            return true;
        }
        let mut target_object = TaggedHeapObject::new();
        if !self.try_evacuate_object(AllocationSpace::OLD_SPACE, object, size, target_object.p()) {
            if !V8_FLAGS.page_promotion_on_evacuation_failure.to_value() {
                self.heap.fatal_process_out_of_memory(c"MarkCompactCollector: young object promotion failed".p());
            }
            return false;
        }
        self.m().promoted_size = self.promoted_size.wrapping_add(*size.value_mut() as isize);
        true
    }

    #[inline]
    pub unsafe fn promoted_size(&self) -> isize { self.promoted_size }

    #[inline]
    pub unsafe fn try_evacuate_without_copy(&self, object: TaggedHeapObject) -> bool {
        rt::dcheck!(!self.is_incremental_marking);
        if !self.shortcut_strings {
            return false;
        }
        let map = object.map();
        // Some objects can be evacuated without creating a copy.
        if matches!(map.visitor_id(), VisitorId::VisitThinString) {
            let actual = cast::<ThinString, HeapObject, _, Tagged<ThinString>>(object).unchecked_actual();
            if MarkCompactCollector::is_on_evacuation_candidate(TaggedUnion::<
                MaybeObject,
                TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
            >::from_tagged_heap_object(actual))
            {
                return false;
            }
            object.set_map_word_forwarded(actual, RELAXED_STORE);
            return true;
        }
        // TODO(mlippautz): Handle ConsString.

        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateNewSpaceVisitorVtable {
    pub destroy: unsafe fn(*mut EvacuateNewSpaceVisitor),
    pub delete: unsafe fn(*mut EvacuateNewSpaceVisitor),
    pub visit: unsafe fn(*mut EvacuateNewSpaceVisitor, usize, u32) -> bool,
}

pub static EVACUATE_NEW_SPACE_VISITOR_VTABLE: rt::Const<(rt::VTable<EvacuateNewSpaceVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EvacuateNewSpaceVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit: |p0, p1, p2| unsafe { (*p0).visit(rt::same_bytes(p1), rt::same_bytes(p2)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateNewToOldSpacePageVisitor {
    pub base: HeapObjectVisitor,
    pub record_visitor: Ptr<RecordMigratedSlotVisitor>,
    pub moved_bytes: isize,
}

rt::derives!(EvacuateNewToOldSpacePageVisitor, base: HeapObjectVisitor);

impl EvacuateNewToOldSpacePageVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { HeapObjectVisitor::destroy(self); }

    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>, record_visitor: Ptr<RecordMigratedSlotVisitor>) -> Self {
        let mut this = Self { base: HeapObjectVisitor::new(), record_visitor, moved_bytes: 0 };
        this.vptr = Ptr::new(rt::table!(EVACUATE_NEW_TO_OLD_SPACE_PAGE_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn move_(page: Ptr<NormalPage>) {
        page.set_will_be_promoted(true);
        page.heap().new_space().promote_page_to_old_space(
            page,
            if V8_FLAGS.minor_ms.to_value() { FreeMode::DoNotLinkCategory } else { FreeMode::LinkCategory },
        );
        // The flag is cleared on promoting the page but we need it to be set
        // throughout the cycle.
        page.set_will_be_promoted(true);
    }

    #[inline]
    pub unsafe fn visit(&self, object: TaggedHeapObject, size: SafeHeapObjectSize) -> bool {
        rt::dcheck!(!TrustedHeapLayout::in_code_space(object));
        self.record_visitor.visit_map_with_object_size(object.map(), object, *size.value_mut() as i32);
        true
    }

    #[inline]
    pub unsafe fn moved_bytes(&self) -> isize { self.moved_bytes }

    #[inline]
    pub unsafe fn account_moved_bytes(&self, bytes: isize) {
        self.m().moved_bytes = self.moved_bytes.wrapping_add(bytes);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateNewToOldSpacePageVisitorVtable {
    pub destroy: unsafe fn(*mut EvacuateNewToOldSpacePageVisitor),
    pub delete: unsafe fn(*mut EvacuateNewToOldSpacePageVisitor),
    pub visit: unsafe fn(*mut EvacuateNewToOldSpacePageVisitor, usize, u32) -> bool,
}

pub static EVACUATE_NEW_TO_OLD_SPACE_PAGE_VISITOR_VTABLE: rt::Const<(
    rt::VTable<EvacuateNewToOldSpacePageVisitorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EvacuateNewToOldSpacePageVisitorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit: |p0, p1, p2| unsafe { (*p0).visit(rt::same_bytes(p1), rt::same_bytes(p2)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateOldSpaceVisitor {
    pub base: EvacuateVisitorBase,
}

rt::derives!(EvacuateOldSpaceVisitor, base: EvacuateVisitorBase);

impl EvacuateOldSpaceVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { EvacuateVisitorBase::destroy(self); }

    #[inline]
    pub unsafe fn new(
        heap: Ptr<Heap>,
        local_allocator: Ptr<EvacuationAllocator>,
        record_visitor: Ptr<RecordMigratedSlotVisitor>,
    ) -> Self {
        let mut this = Self { base: rt::room!(EvacuateVisitorBase) };
        EvacuateVisitorBase::construct(&this, heap, local_allocator, record_visitor);
        this.vptr = Ptr::new(rt::table!(EVACUATE_OLD_SPACE_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit(&self, object: TaggedHeapObject, size: SafeHeapObjectSize) -> bool {
        let mut target_object = TaggedHeapObject::new();
        if self.try_evacuate_object(
            NormalPage::from_heap_object(object).owner_identity(),
            object,
            size,
            target_object.p(),
        ) {
            rt::dcheck!(object.arrow().map_word(RELAXED_LOAD).is_forwarding_address());
            return true;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateOldSpaceVisitorVtable {
    pub destroy: unsafe fn(*mut EvacuateOldSpaceVisitor),
    pub delete: unsafe fn(*mut EvacuateOldSpaceVisitor),
    pub visit: unsafe fn(*mut EvacuateOldSpaceVisitor, usize, u32) -> bool,
}

pub static EVACUATE_OLD_SPACE_VISITOR_VTABLE: rt::Const<(rt::VTable<EvacuateOldSpaceVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EvacuateOldSpaceVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit: |p0, p1, p2| unsafe { (*p0).visit(rt::same_bytes(p1), rt::same_bytes(p2)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateRecordOnlyVisitor {
    pub base: HeapObjectVisitor,
    pub heap: Ptr<Heap>,
    pub cage_base: PtrComprCageBase,
    pub live_object_size: usize,
}

rt::derives!(EvacuateRecordOnlyVisitor, base: HeapObjectVisitor);

impl EvacuateRecordOnlyVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { HeapObjectVisitor::destroy(self); }

    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>) -> Self {
        let mut this = Self {
            base: HeapObjectVisitor::new(),
            heap,
            cage_base: PtrComprCageBase::from_isolate(heap.isolate()),
            live_object_size: 0,
        };
        this.vptr = Ptr::new(rt::table!(EVACUATE_RECORD_ONLY_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit(&self, object: TaggedHeapObject, size: SafeHeapObjectSize) -> bool {
        let visitor = RecordMigratedSlotVisitor::new(self.heap);
        let map = object.map();
        // Instead of calling object.IterateFast(cage_base(), &visitor) here
        // we can shortcut and use the precomputed size value passed to the visitor.
        // DCHECK_EQ(object->size_from_map(map), size.value());
        self.m().live_object_size = self.live_object_size.wrapping_add(*size.value_mut() as usize);
        visitor.visit_map_with_object_size(map, object, *size.value_mut() as i32);
        true
    }

    #[inline]
    pub unsafe fn live_object_size(&self) -> usize { self.live_object_size }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateRecordOnlyVisitorVtable {
    pub destroy: unsafe fn(*mut EvacuateRecordOnlyVisitor),
    pub delete: unsafe fn(*mut EvacuateRecordOnlyVisitor),
    pub visit: unsafe fn(*mut EvacuateRecordOnlyVisitor, usize, u32) -> bool,
}

pub static EVACUATE_RECORD_ONLY_VISITOR_VTABLE: rt::Const<(rt::VTable<EvacuateRecordOnlyVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EvacuateRecordOnlyVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit: |p0, p1, p2| unsafe { (*p0).visit(rt::same_bytes(p1), rt::same_bytes(p2)) },
        },
    },));

impl MarkCompactCollector {
    /// Callback function for telling whether the object *p is an unmarked
    /// heap object.
    pub unsafe fn is_unmarked_heap_object(heap: Ptr<Heap>, p: FullObjectSlot) -> bool {
        let o = p.deref();
        if !is_heap_object(o) {
            return false;
        }
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(o);
        MarkingHelper::is_unmarked_and_not_always_live_non_atomic_marking_state(
            heap,
            heap.non_atomic_marking_state(),
            heap_object,
        )
    }

    pub unsafe fn is_unmarked_heap_object_plain(p0: *mut Heap, p1: usize) -> bool {
        Self::is_unmarked_heap_object(Ptr::new(p0), rt::same_bytes(p1))
    }

    pub unsafe fn is_unmarked_shared_heap_object(client_heap: Ptr<Heap>, p: FullObjectSlot) -> bool {
        let o = p.deref();
        if !is_heap_object(o) {
            return false;
        }
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(o);
        let shared_space_heap = client_heap.isolate().shared_space_isolate().heap_mut();
        if !HeapLayout::in_writable_shared_space(heap_object) {
            return false;
        }
        MarkingHelper::is_unmarked_and_not_always_live_non_atomic_marking_state(
            shared_space_heap,
            shared_space_heap.non_atomic_marking_state(),
            heap_object,
        )
    }

    pub unsafe fn is_unmarked_shared_heap_object_plain(p0: *mut Heap, p1: usize) -> bool {
        Self::is_unmarked_shared_heap_object(Ptr::new(p0), rt::same_bytes(p1))
    }

    /// Mark the heap roots and all objects reachable from them.
    pub unsafe fn mark_roots(&self, root_visitor: Ptr<RootVisitor>) {
        let isolate = self.heap.isolate();
        // Mark the heap roots including global variables, stack variables,
        // etc., and all objects reachable from them.
        self.heap.iterate_roots(
            root_visitor,
            EnumSet::<SkipRoot, i32> { bits: 900, _of: PhantomData },
            IterateRootsMode::MainIsolate,
        );
        // Custom marking for top optimized frame.
        let mut custom_root_body_visitor = CustomRootBodyMarkingVisitor::new(self.p());
        self.process_top_optimized_frame(custom_root_body_visitor.base.base.p(), isolate);
        if isolate.is_shared_space_isolate() {
            let mut client_root_visitor = ClientRootVisitor::new(root_visitor);
            let mut client_custom_root_body_visitor = ClientObjectVisitor::new(custom_root_body_visitor.p().cast());
            isolate.global_safepoint().iterate_client_isolates({
                let client_root_visitor = client_root_visitor.p();
                let client_custom_root_body_visitor = client_custom_root_body_visitor.p();
                move |client: Ptr<Isolate>| {
                    client.heap_mut().iterate_roots(
                        client_root_visitor.cast(),
                        EnumSet::<SkipRoot, i32> { bits: 896, _of: PhantomData },
                        IterateRootsMode::MainIsolate,
                    );
                    self.process_top_optimized_frame(client_custom_root_body_visitor.base.base.p(), client);
                }
            });
        }
    }

    /// Mark the stack roots and all objects reachable from them.
    pub unsafe fn mark_roots_from_conservative_stack(&self, root_visitor: Ptr<RootVisitor>) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::CONSERVATIVE_STACK_SCANNING);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::CONSERVATIVE_STACK_SCANNING);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.heap.tracer(),
            ScopeId::CONSERVATIVE_STACK_SCANNING,
            ThreadKind::Main,
        ));
        rt::dcheck!(!self.in_conservative_stack_scanning);
        self.m().in_conservative_stack_scanning = true;
        self.heap.iterate_conservative_stack_roots(root_visitor, IterateRootsMode::MainIsolate);
        let isolate = self.heap.isolate();
        if isolate.is_shared_space_isolate() {
            let mut client_root_visitor = ClientRootVisitor::new(root_visitor);
            // For client isolates, use the stack marker to conservatively scan the
            // stack.
            isolate.global_safepoint().iterate_client_isolates({
                let v = client_root_visitor.p();
                move |client: Ptr<Isolate>| {
                    client.heap_mut().iterate_conservative_stack_roots(v.cast(), IterateRootsMode::ClientIsolate);
                }
            });
        }
        self.m().in_conservative_stack_scanning = false;
    }

    /// Mark all objects that are directly referenced from one of the clients
    /// heaps.
    pub unsafe fn mark_objects_from_client_heaps(&self) {
        let isolate = self.heap.isolate();
        if !isolate.is_shared_space_isolate() {
            return;
        }
        isolate.global_safepoint().iterate_client_isolates({
            let collector = self.p();
            move |client: Ptr<Isolate>| {
                collector.mark_objects_from_client_heap(client);
            }
        });
    }

    pub unsafe fn mark_objects_from_client_heap(&self, client: Ptr<Isolate>) {
        // There is no OLD_TO_SHARED remembered set for the young generation. We
        // therefore need to iterate each object and check whether it points into the
        // shared heap. As an optimization and to avoid a second heap iteration in the
        // "update pointers" phase, all pointers into the shared heap are recorded in
        // the OLD_TO_SHARED remembered set as well.
        let visitor = SharedHeapObjectVisitor::new(self.p());
        let cage_base = PtrComprCageBase::from_isolate(client);
        let client_heap = client.heap_mut();
        // Finish sweeping quarantined pages for Scavenger's new space in order to
        // iterate objects in it.
        client_heap.ensure_quarantined_pages_sweeping_completed();
        // Finish sweeping for new space in order to iterate objects in it.
        client_heap.sweeper().finish_minor_jobs();
        // Finish sweeping for old generation in order to iterate OLD_TO_SHARED.
        client_heap.sweeper().finish_major_jobs();
        let new_space = client_heap.new_space();
        if !new_space.is_null() {
            rt::dcheck!(!client_heap.allocator().new_space_allocator().is_lab_valid());
            let begin = new_space.begin();
            let end = new_space.end();
            while begin.ne(end) {
                let mut page = begin.deref();
                let range = HeapObjectRange::new(page);
                let begin_2 = range.begin();
                let end_2 = range.end();
                while begin_2.ne(end_2) {
                    let mut obj = begin_2.deref();
                    visitor.visit(obj);
                    begin_2.inc();
                }
                begin.inc_normal_page();
            }
        }
        if !client_heap.new_lo_space().is_null() {
            rt::scoped!(unique_ptr<ObjectIterator, default_delete<ObjectIterator>>, iterator = client_heap.new_lo_space().get_object_iterator(client_heap));
            let mut obj = iterator.next();
            while !obj.is_null() {
                visitor.visit(obj);
                obj = iterator.next();
            }
        }
        // In the old generation we can simply use the OLD_TO_SHARED remembered set to
        // find all incoming pointers into the shared heap.
        let page_iterator = OldGenerationMemoryChunkIterator::new(client_heap);
        // Tracking OLD_TO_SHARED requires the write barrier.
        // DCHECK(!v8_flags.disable_write_barriers);
        let mut page = page_iterator.next();
        while !page.is_null() {
            let slot_count = RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::iterate(
                page,
                {
                    let collector = self.p();
                    move |slot: CompressedMaybeObjectSlot| -> SlotCallbackResult {
                        let mut obj = slot.relaxed_load(cage_base);
                        let mut heap_object = TaggedHeapObject::new();
                        if obj.get_heap_object_with_result_weak(heap_object.p())
                            && HeapLayout::in_writable_shared_space(heap_object)
                        {
                            // If the object points to the black allocated shared page, don't
                            // mark the object, but still keep the slot.
                            if MarkingHelper::should_mark_object(collector.heap_mut(), heap_object).to_bool() {
                                collector.mark_root_object(Root::ClientHeap, heap_object, WorklistTarget::Regular);
                            }
                            SlotCallbackResult::KEEP_SLOT
                        } else {
                            SlotCallbackResult::REMOVE_SLOT
                        }
                    }
                },
                EmptyBucketMode::FREE_EMPTY_BUCKETS,
            );
            if slot_count == 0 {
                page.release_slot_set(RememberedSetType::OLD_TO_SHARED);
            }
            let typed_slot_count = RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::iterate_typed(page, {
                let collector = self.p();
                move |slot_type: SlotType, slot: usize| -> SlotCallbackResult {
                    let mut heap_object = UpdateTypedSlotHelper::get_target_object(client_heap, slot_type, slot);
                    if HeapLayout::in_writable_shared_space(heap_object) {
                        // If the object points to the black allocated shared page, don't
                        // mark the object, but still keep the slot.
                        if MarkingHelper::should_mark_object(collector.heap_mut(), heap_object).to_bool() {
                            collector.mark_root_object(Root::ClientHeap, heap_object, WorklistTarget::Regular);
                        }
                        SlotCallbackResult::KEEP_SLOT
                    } else {
                        SlotCallbackResult::REMOVE_SLOT
                    }
                }
            });
            if typed_slot_count == 0 {
                page.release_typed_slot_set(RememberedSetType::OLD_TO_SHARED);
            }
            let protected_slot_count =
                RememberedSet::<{ RememberedSetType::TRUSTED_TO_SHARED_TRUSTED as u32 }>::iterate(
                    page,
                    {
                        let collector = self.p();
                        move |slot: CompressedMaybeObjectSlot| -> SlotCallbackResult {
                            let protected_slot = ProtectedPointerSlot::new(slot.address());
                            let mut obj = TaggedUnion::<
                                MaybeObject,
                                TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
                            >::from_tagged_object(
                                protected_slot.base.relaxed_load()
                            );
                            let mut heap_object = TaggedHeapObject::new();
                            if obj.get_heap_object_with_result_weak(heap_object.p())
                                && HeapLayout::in_writable_shared_space(heap_object)
                            {
                                // If the object points to the black allocated shared page,
                                // don't mark the object, but still keep the slot.
                                if MarkingHelper::should_mark_object(collector.heap_mut(), heap_object).to_bool() {
                                    collector.mark_root_object(Root::ClientHeap, heap_object, WorklistTarget::Regular);
                                }
                                SlotCallbackResult::KEEP_SLOT
                            } else {
                                SlotCallbackResult::REMOVE_SLOT
                            }
                        }
                    },
                    EmptyBucketMode::FREE_EMPTY_BUCKETS,
                );
            if protected_slot_count == 0 {
                page.release_slot_set(RememberedSetType::TRUSTED_TO_SHARED_TRUSTED);
            }
            page = page_iterator.next();
        }
        // DCHECK(is_shared_external_pointer_type(EXTERNAL_STRING_RESOURCE_DATA_TAG));
        // All ExternalString resources are stored in the shared external pointer
        // table. Mark entries from client heaps.
        let shared_table = client.shared_external_pointer_table();
        let shared_space = client.shared_external_pointer_space();
        let mut external_string_visitor = MarkExternalPointerFromExternalStringTable::new(shared_table, shared_space);
        client_heap.external_string_table.iterate(external_string_visitor.p().cast());
    }

    /// Drains the cppgc and V8 marking worklists in a loop until ephemeron
    /// processing reaches a fixpoint or a maximum number of iterations is reached.
    /// Returns true if the fixpoint was reached.
    /// It will also make use of parallel marking when enabled.
    pub unsafe fn mark_transitive_closure_fixpoint(&self) -> bool {
        let mut iterations: i32 = 0;
        let iterations = iterations.p();
        let process_ephemerons_to_fixpoint = move || -> bool {
            let mut another_ephemeron_iteration_main_thread = false;
            loop {
                if *iterations >= V8_FLAGS.ephemeron_fixpoint_iterations.to_value() {
                    return false;
                }
                // Move ephemerons from next_ephemerons into current_ephemerons to
                // drain them in this iteration.
                // DCHECK(local_weak_objects() ->current_ephemerons_local.is_local_and_global_empty());
                self.weak_objects.current_ephemerons.merge(self.weak_objects.next_ephemerons.p());
                self.heap.concurrent_marking().set_another_ephemeron_iteration(false);
                another_ephemeron_iteration_main_thread = false;
                let mut ephemeron = Ephemeron::new();
                // Drain current_ephemerons and push ephemerons where key and value are
                // still unreachable into next_ephemerons.
                while self.local_weak_objects().current_ephemerons_local.pop(ephemeron.p()) {
                    if self.process_ephemeron(ephemeron.key, ephemeron.value) {
                        another_ephemeron_iteration_main_thread = true;
                    }
                }
                {
                    rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_WEAK_CLOSURE_EPHEMERON_MARKING);
                    rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_WEAK_CLOSURE_EPHEMERON_MARKING);
                    let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                        self.heap.tracer(),
                        ScopeId::MC_MARK_WEAK_CLOSURE_EPHEMERON_MARKING,
                        ThreadKind::Main,
                    ));
                    // In case any V8 object got marked, we need to reprocess ephemerons.
                    let did_work = self.reach_transitive_closure_with_embedder_default();
                    another_ephemeron_iteration_main_thread |= did_work;
                }
                // Flush local ephemerons for main task to global pool.
                self.local_weak_objects().ephemeron_hash_tables_local.publish();
                self.local_weak_objects().next_ephemerons_local.publish();
                check!(
                    self.local_weak_objects().current_ephemerons_local.is_local_and_global_empty(),
                    c"local_weak_objects() ->current_ephemerons_local.IsLocalAndGlobalEmpty()"
                );
                check!(
                    self.local_weak_objects().next_ephemerons_local.is_local_empty(),
                    c"local_weak_objects()->next_ephemerons_local.IsLocalEmpty()"
                );
                *iterations.m() = (*iterations).wrapping_add(1);
                if !(another_ephemeron_iteration_main_thread
                    || self.heap.concurrent_marking().another_ephemeron_iteration())
                {
                    break;
                }
            }
            true
        };
        if !self.parallel_marking {
            return process_ephemerons_to_fixpoint();
        }
        loop {
            self.heap
                .concurrent_marking()
                .reschedule_job_if_needed(GarbageCollector::MARK_COMPACTOR, TaskPriority::UserBlocking);
            // Drain marking worklist and process ephemerons in a loop until either a
            // fixpoint or the maximum number of iterations is reached.
            let reached_fixpoint: bool = process_ephemerons_to_fixpoint();
            self.finish_concurrent_marking();
            if !reached_fixpoint {
                return false;
            }
            // Because cppgc concurrent marking is finished after the one for V8, we
            // can have leftover V8 objects in the worklist. Check here whether this
            // is the case and run another iteration to avoid a potentially costly
            // single-threaded marking phase.
            if !(self.heap.concurrent_marking().another_ephemeron_iteration()
                || !self.local_marking_worklists.is_empty()
                || !is_cpp_heap_marking_finished(self.heap, self.local_marking_worklists.get()))
            {
                break;
            }
        }
        true
    }

    /// Drains marking worklists for both V8 and the embedder in a loop until the
    /// transitive closure is reached. Is used by both the fixpoint and linear-time
    /// algorithms for ephemeron processing.
    pub unsafe fn reach_transitive_closure_with_embedder_default(&self) -> bool {
        let mut total_objects_processed: usize = 0;
        loop {
            self.process_cpp_heap_worklist();
            // Drain marking worklist and push discovered ephemerons into
            // next_ephemerons.
            let objects_processed = self.process_marking_worklist_default(TimeDelta::max(), usize::MAX).second;
            total_objects_processed = total_objects_processed.wrapping_add(objects_processed);
            if !(!self.local_marking_worklists.is_empty()
                || !is_cpp_heap_marking_finished(self.heap, self.local_marking_worklists.get()))
            {
                break;
            }
        }
        total_objects_processed > 0
    }

    pub unsafe fn reach_transitive_closure_with_embedder_process_remembered_ephemerons(&self) -> bool {
        let mut total_objects_processed: usize = 0;
        loop {
            self.process_cpp_heap_worklist();
            // Drain marking worklist and push discovered ephemerons into
            // next_ephemerons.
            let objects_processed =
                self.process_marking_worklist_process_remembered_ephemerons(TimeDelta::max(), usize::MAX).second;
            total_objects_processed = total_objects_processed.wrapping_add(objects_processed);
            if !(!self.local_marking_worklists.is_empty()
                || !is_cpp_heap_marking_finished(self.heap, self.local_marking_worklists.get()))
            {
                break;
            }
        }
        total_objects_processed > 0
    }

    /// Runs the linear-time ephemeron processing algorithm. It builds the
    /// key_to_values map for ephemeron pairs and uses it when draining the cppgc
    /// and V8 marking worklists. This phase doesn't support parallel marking.
    pub unsafe fn mark_transitive_closure_linear(&self) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_WEAK_CLOSURE_EPHEMERON_LINEAR);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_WEAK_CLOSURE_EPHEMERON_LINEAR);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.heap.tracer(),
            ScopeId::MC_MARK_WEAK_CLOSURE_EPHEMERON_LINEAR,
            ThreadKind::Main,
        ));
        // This phase doesn't support parallel marking.
        rt::dcheck!(self.heap.concurrent_marking().is_stopped());
        rt::dcheck!(!self.parallel_marking);
        // DCHECK(key_to_values.empty());
        // DCHECK(local_weak_objects()->current_ephemerons_local.is_local_and_global_empty());
        // Update visitor to directly add new ephemerons to key_to_values.
        self.marking_visitor.set_key_to_values(self.key_to_values.p());
        let mut ephemeron = Ephemeron::new();
        while self.local_weak_objects().next_ephemerons_local.pop(ephemeron.p()) {
            if matches!(self.apply_ephemeron_semantics(ephemeron.key, ephemeron.value), EphemeronResult::Unresolved) {
                let it = raw_hash_map::<RawHashSetHeapObject>::try_emplace_3::<
                    TaggedHeapObject,
                    RawHashSetIteratorHeapObject,
                >(&self.key_to_values, ephemeron.key.p())
                .first;
                it.arrow().second.push_back(ephemeron.value);
            }
        }
        self.reach_transitive_closure_with_embedder_process_remembered_ephemerons();
        // Check post-conditions after reaching the final transitive closure.
        check!(
            self.local_weak_objects().current_ephemerons_local.is_local_and_global_empty(),
            c"local_weak_objects()->current_ephemerons_local.IsLocalAndGlobalEmpty()"
        );
        check!(
            self.local_weak_objects().next_ephemerons_local.is_local_and_global_empty(),
            c"local_weak_objects()->next_ephemerons_local.IsLocalAndGlobalEmpty()"
        );
        check!(self.local_marking_worklists.is_empty(), c"local_marking_worklists_->IsEmpty()");
        // Flush local ephemerons for main task to global pool.
        self.local_weak_objects().ephemeron_hash_tables_local.publish();
    }

    /// Perform wrapper tracing if in use.
    pub unsafe fn process_cpp_heap_worklist(&self) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_EMBEDDER_TRACING);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_EMBEDDER_TRACING);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.heap.tracer(),
            ScopeId::MC_MARK_EMBEDDER_TRACING,
            ThreadKind::Main,
        ));
        CppHeap::from(self.heap.cpp_heap).advance_marking(
            TimeDelta::max(),
            optional_2::<usize>::from_value(usize::MAX),
            EmbedderStackState::MayContainHeapPointers,
        );
    }
}

pub const DEADLINE_CHECK_INTERVAL: usize = 128;

impl MarkCompactCollector {
    pub unsafe fn process_marking_worklist_default(
        &self,
        max_duration: TimeDelta,
        max_bytes_to_process: usize,
    ) -> pair<usize, usize> {
        let mut object = TaggedHeapObject::new();
        let mut bytes_processed: usize = 0;
        let mut objects_processed: usize = 0;
        let is_per_context_mode = self.local_marking_worklists.is_per_context_mode();
        let isolate = self.heap.isolate();
        let start = TimeTicks::now();
        let cage_base = PtrComprCageBase::from_isolate(isolate);
        if self.parallel_marking && self.use_background_threads_in_cycle() {
            self.heap
                .concurrent_marking()
                .reschedule_job_if_needed(GarbageCollector::MARK_COMPACTOR, TaskPriority::UserBlocking);
        }
        while self.local_marking_worklists.pop(object.p()) || self.local_marking_worklists.pop_on_hold(object.p()) {
            // The marking worklist should never contain filler objects.
            check!(!is_free_space_or_filler(object), c"!IsFreeSpaceOrFiller(object)");
            // DCHECK(is_heap_object(object));
            // DCHECK(!HeapLayout::in_read_only_space(object));
            // DCHECK_EQ(HeapUtils::GetOwnerHeap(object), heap);
            // DCHECK(heap->Contains(object));
            // DCHECK(!(marking_state->is_unmarked(object)));
            let map = object.map();
            if is_per_context_mode {
                let mut context: usize = 0;
                if self.native_context_inferrer.infer(cage_base, map, object, context.p()) {
                    self.local_marking_worklists.switch_to_context(context);
                }
            }
            let visited_size = self.marking_visitor.visit_map_main_marking_visitor(map, object);
            if visited_size != 0 {
                MutablePage::from_heap_object(self.heap.isolate(), object)
                    .increment_live_bytes_atomically(visited_size as isize);
            }
            if is_per_context_mode {
                self.native_context_stats.increment_size(
                    self.local_marking_worklists.context(),
                    map,
                    object,
                    visited_size,
                );
            }
            bytes_processed = bytes_processed.wrapping_add(visited_size);
            objects_processed = objects_processed.wrapping_add(1);
            // The below check is an optimized version of
            // `(objects_processed % DEADLINE_CHECK_INTERVAL) == 0`
            if (objects_processed & (DEADLINE_CHECK_INTERVAL - 1)) == 0
                && gt_strong_ordering_2(
                    TimeTicks::now().sub(start).cmp(max_duration),
                    CmpUnspecifiedParam { _empty: 0 },
                )
            {
                break;
            }
            if bytes_processed >= max_bytes_to_process {
                break;
            }
        }
        make_pair::<Ptr<usize>, Ptr<usize>, _, _, _, _>(bytes_processed, objects_processed)
    }

    pub unsafe fn process_marking_worklist_process_remembered_ephemerons(
        &self,
        max_duration: TimeDelta,
        max_bytes_to_process: usize,
    ) -> pair<usize, usize> {
        let mut object = TaggedHeapObject::new();
        let mut bytes_processed: usize = 0;
        let mut objects_processed: usize = 0;
        let is_per_context_mode = self.local_marking_worklists.is_per_context_mode();
        let isolate = self.heap.isolate();
        let start = TimeTicks::now();
        let cage_base = PtrComprCageBase::from_isolate(isolate);
        if self.parallel_marking && self.use_background_threads_in_cycle() {
            self.heap
                .concurrent_marking()
                .reschedule_job_if_needed(GarbageCollector::MARK_COMPACTOR, TaskPriority::UserBlocking);
        }
        while self.local_marking_worklists.pop(object.p()) || self.local_marking_worklists.pop_on_hold(object.p()) {
            // The marking worklist should never contain filler objects.
            check!(!is_free_space_or_filler(object), c"!IsFreeSpaceOrFiller(object)");
            // DCHECK(is_heap_object(object));
            // DCHECK(!HeapLayout::in_read_only_space(object));
            // DCHECK_EQ(HeapUtils::GetOwnerHeap(object), heap);
            // DCHECK(heap->Contains(object));
            // DCHECK(!(marking_state->is_unmarked(object)));
            let it = RawHashSetHeapObject::find::<
                TaggedHeapObject,
                map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
                pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
            >(&self.key_to_values, object.p());
            if ne_4(
                it.p(),
                Ptr::to(&mut RawHashSetHeapObject::end_mut::<
                    map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
                >(&self.key_to_values)),
            ) {
                let range = it.arrow().second.p();
                for value in rt::values(range.begin_mut(), range.end_mut()) {
                    let target_worklist = MarkingHelper::should_mark_object(self.heap, value);
                    if target_worklist.to_bool() {
                        self.mark_object(value, *target_worklist.value());
                    }
                }
                RawHashSetHeapObject::erase(&self.key_to_values, it);
            }
            let map = object.map();
            if is_per_context_mode {
                let mut context: usize = 0;
                if self.native_context_inferrer.infer(cage_base, map, object, context.p()) {
                    self.local_marking_worklists.switch_to_context(context);
                }
            }
            let visited_size = self.marking_visitor.visit_map_main_marking_visitor(map, object);
            if visited_size != 0 {
                MutablePage::from_heap_object(self.heap.isolate(), object)
                    .increment_live_bytes_atomically(visited_size as isize);
            }
            if is_per_context_mode {
                self.native_context_stats.increment_size(
                    self.local_marking_worklists.context(),
                    map,
                    object,
                    visited_size,
                );
            }
            bytes_processed = bytes_processed.wrapping_add(visited_size);
            objects_processed = objects_processed.wrapping_add(1);
            // The below check is an optimized version of
            // `(objects_processed % DEADLINE_CHECK_INTERVAL) == 0`
            if (objects_processed & (DEADLINE_CHECK_INTERVAL - 1)) == 0
                && gt_strong_ordering_2(
                    TimeTicks::now().sub(start).cmp(max_duration),
                    CmpUnspecifiedParam { _empty: 0 },
                )
            {
                break;
            }
            if bytes_processed >= max_bytes_to_process {
                break;
            }
        }
        make_pair::<Ptr<usize>, Ptr<usize>, _, _, _, _>(bytes_processed, objects_processed)
    }

    /// Wrapper around `apply_ephemeron_semantics`. Pushes unresolved ephemerons
    /// into next_ephemerons. Returns true if the ephemeron value was warked by
    /// this method.
    pub unsafe fn process_ephemeron(&self, key: TaggedHeapObject, value: TaggedHeapObject) -> bool {
        let result = self.apply_ephemeron_semantics(key, value);
        if matches!(result, EphemeronResult::Unresolved) {
            self.local_weak_objects().next_ephemerons_local.push(Ephemeron { key, value });
            return true;
        }
        matches!(result, EphemeronResult::MarkedValue)
    }

    /// Implements ephemeron semantics: Marks value if key is already reachable.
    pub unsafe fn apply_ephemeron_semantics(&self, key: TaggedHeapObject, value: TaggedHeapObject) -> EphemeronResult {
        // Objects in the shared heap are prohibited from being used as keys in
        // WeakMaps and WeakSets and therefore cannot be ephemeron keys, because that
        // would enable thread local -> shared heap edges.
        rt::dcheck!(!HeapLayout::in_writable_shared_space(key));
        // Usually values that should not be marked are not added to the ephemeron
        // worklist. However, minor collection during incremental marking may promote
        // strings from the younger generation into the shared heap. This
        // should_mark_object call catches those cases.
        let target_worklist = MarkingHelper::should_mark_object(self.heap, value);
        if !target_worklist.to_bool() {
            // The value doesn't need to be marked in this GC, so no need to track
            // ephemeron further.
            return EphemeronResult::Resolved;
        }
        if MarkingHelper::is_marked_or_always_live_marking_state(self.heap, self.marking_state, key) {
            if MarkingHelper::try_mark_and_push(
                self.heap,
                self.local_marking_worklists.get(),
                self.marking_state,
                *target_worklist.value(),
                value,
            ) {
                EphemeronResult::MarkedValue
            } else {
                EphemeronResult::Resolved
            }
        } else if self.marking_state.is_marked(value) {
            EphemeronResult::Resolved
        } else {
            EphemeronResult::Unresolved
        }
    }

    /// Verify that ephemeron marking works as expected.
    pub unsafe fn verify_ephemeron_marking(&self) {}

    /// If the call-site of the top optimized code was not prepared for
    /// deoptimization, then treat embedded pointers in the code as strong as
    /// otherwise they can die and try to deoptimize the underlying code.
    pub unsafe fn process_top_optimized_frame(&self, visitor: Ptr<ObjectVisitor>, isolate: Ptr<Isolate>) {
        rt::local!(it = StackFrameIterator::construct_with_thread_local_top(isolate, isolate.thread_local_top_mut()));
        while !it.done() {
            if it.frame().is_unoptimized_js() {
                return;
            }
            if it.frame().is_optimized_js() {
                let lookup_result = it.frame().gc_safe_lookup_code();
                if !lookup_result.has_instruction_stream() {
                    return;
                }
                if !lookup_result.can_deopt_at(isolate, it.frame().maybe_unauthenticated_pc()) {
                    let istream = unchecked_cast::<Tagged<InstructionStream>>(lookup_result.raw_instruction_stream());
                    InstructionStreamBodyDescriptor::iterate_body_object_visitor(istream.map(), istream.base, visitor);
                }
                return;
            }
            it.advance();
        }
    }

    pub unsafe fn record_object_stats(&self) {
        if !TracingFlags::is_gc_stats_enabled() {
            return;
        }
        // Cannot run during bootstrapping due to incomplete objects.
        if self.heap.isolate().bootstrapper().is_active() {
            return;
        }
        self.heap.create_object_stats();
        let collector =
            ObjectStatsCollector::new(self.heap, self.heap.live_object_stats.get(), self.heap.dead_object_stats.get());
        collector.collect();
        if (GC_STATS.p().load(MEMORY_ORDER_RELAXED) & TracingCategoryObserver::ENABLED_BY_TRACING) != 0 {
            rt::object!(live = stringstream::construct());
            rt::object!(dead = stringstream::construct());
            self.heap.live_object_stats.dump(live);
            self.heap.dead_object_stats.dump(dead);
        }
        if V8_FLAGS.trace_gc_object_stats.to_value() {
            self.heap.live_object_stats.print_json(c"live".p());
            self.heap.dead_object_stats.print_json(c"dead".p());
        }
        self.heap.live_object_stats.checkpoint_object_stats();
        self.heap.dead_object_stats.clear_object_stats(false);
    }
}

pub unsafe fn should_retain_map(heap: Ptr<Heap>, marking_state: Ptr<MarkingState>, map: Tagged<Map>, age: i32) -> bool {
    if age == 0 {
        // The map has aged. Do not retain this map.
        return false;
    }
    let constructor = map.get_constructor();
    if !is_heap_object(constructor)
        || MarkingHelper::is_unmarked_and_not_always_live_marking_state(
            heap,
            marking_state,
            cast::<HeapObject, Object, _, _>(constructor),
        )
    {
        // The constructor is dead, no new objects with this map can
        // be created. Do not retain this map.
        return false;
    }
    true
}

impl MarkCompactCollector {
    /// Retain dying maps for `v8_flags.retain_maps_for_n_gc` garbage collections
    /// to increase chances of reusing of map transition tree in future.
    pub unsafe fn retain_maps(&self) {
        // Retaining maps increases the chances of reusing map transitions at some
        // memory cost, hence disable it when trying to reduce memory footprint more
        // aggressively.
        let should_retain_maps = !self.heap.should_reduce_memory() && V8_FLAGS.retain_maps_for_n_gc.to_value() != 0;
        rt::object!(VectorWeakArrayList, range = self.heap.find_all_retained_maps());
        for retained_maps in rt::values(range.begin_mut().__i, range.end_mut().__i) {
            let retained_maps_len = *Ptr::to(&mut retained_maps.length()).value_move();
            rt::dcheck!(0 == retained_maps_len % 2);
            let mut i: u32 = 0;
            while i < retained_maps_len {
                'next: {
                    let value = retained_maps.get(i);
                    let mut map_heap_object = TaggedHeapObject::new();
                    if !value.get_heap_object_if_weak_weak(map_heap_object.p()) {
                        break 'next;
                    }
                    let age = retained_maps.get(i + 1).to_smi().value();
                    let map = cast::<Map, HeapObject, _, Tagged<Map>>(map_heap_object);
                    let new_age: i32 = if should_retain_maps
                        && MarkingHelper::is_unmarked_and_not_always_live_marking_state(
                            self.heap,
                            self.marking_state,
                            map.base,
                        ) {
                        if should_retain_map(self.heap, self.marking_state, map, age) {
                            if MarkingHelper::should_mark_object(self.heap, map.base).to_bool() {
                                MarkingHelper::try_mark_and_push(
                                    self.heap,
                                    self.local_marking_worklists.get(),
                                    self.marking_state,
                                    WorklistTarget::Regular,
                                    map.base,
                                );
                            }
                        }
                        if age > 0 { age - 1 } else { 0 }
                    } else {
                        V8_FLAGS.retain_maps_for_n_gc.to_value()
                    };
                    // Compact the array and update the age.
                    if new_age != age {
                        retained_maps.set(i + 1, Smi::from_int(new_age));
                    }
                }
                i = i.wrapping_add(2);
            }
        }
    }

    pub unsafe fn mark_live_objects(&self) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK);
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(self.heap.tracer(), ScopeId::MC_MARK, ThreadKind::Main));
        let was_marked_incrementally = !self.heap.incremental_marking().is_stopped();
        if was_marked_incrementally {
            let incremental_marking = self.heap.incremental_marking();
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_FINISH_INCREMENTAL);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_FINISH_INCREMENTAL);
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_MARK_FINISH_INCREMENTAL,
                ThreadKind::Main,
            ));
            rt::dcheck!(incremental_marking.is_major_marking());
            incremental_marking.stop();
            MarkingBarrier::publish_all(self.heap);
            // Incremental marking might leave ephemerons in main task's local
            // buffer, flush it into global pool.
            self.local_weak_objects().next_ephemerons_local.publish();
        }
        CppHeap::from(self.heap.cpp_heap).enter_final_pause(self.heap.embedder_stack_state);
        rt::object!(root_visitor = RootMarkingVisitor::construct(self.p()));
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_ROOTS);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_ROOTS);
            let _gc_tracer_scope_3 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_MARK_ROOTS,
                ThreadKind::Main,
            ));
            self.mark_roots(root_visitor.cast());
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_CLIENT_HEAPS);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_CLIENT_HEAPS);
            let _gc_tracer_scope_4 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_MARK_CLIENT_HEAPS,
                ThreadKind::Main,
            ));
            self.mark_objects_from_client_heaps();
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_RETAIN_MAPS);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_RETAIN_MAPS);
            let _gc_tracer_scope_5 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_MARK_RETAIN_MAPS,
                ThreadKind::Main,
            ));
            self.retain_maps();
        }
        if V8_FLAGS.parallel_marking.to_value() && self.use_background_threads_in_cycle() {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_FULL_CLOSURE_PARALLEL);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_FULL_CLOSURE_PARALLEL);
            let _gc_tracer_scope_6 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_MARK_FULL_CLOSURE_PARALLEL,
                ThreadKind::Main,
            ));
            self.m().parallel_marking = true;
            self.mark_transitive_closure_fixpoint();
            self.m().parallel_marking = false;
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_ROOTS);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_ROOTS);
            let _gc_tracer_scope_7 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_MARK_ROOTS,
                ThreadKind::Main,
            ));
            self.mark_roots_from_conservative_stack(root_visitor.cast());
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_FULL_CLOSURE_SERIAL);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_FULL_CLOSURE_SERIAL);
            let _gc_tracer_scope_8 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_MARK_FULL_CLOSURE_SERIAL,
                ThreadKind::Main,
            ));
            // Complete the transitive closure single-threaded to avoid races with
            // multiple threads when processing weak maps and embedder heaps.
            check!(self.heap.concurrent_marking().is_stopped(), c"heap_->concurrent_marking()->IsStopped()");
            // Lock the process-global mutex here and mark cross-thread roots again.
            // This is done as late as possible to keep locking durations short.
            CppHeap::from(self.heap.cpp_heap()).enter_process_global_atomic_pause();
            if !self.mark_transitive_closure_fixpoint() {
                self.mark_transitive_closure_linear();
            }
            check!(self.local_marking_worklists.is_empty(), c"local_marking_worklists_->IsEmpty()");
            check!(
                self.local_weak_objects().current_ephemerons_local.is_local_and_global_empty(),
                c"local_weak_objects()->current_ephemerons_local.IsLocalAndGlobalEmpty()"
            );
            check!(
                is_cpp_heap_marking_finished(self.heap, self.local_marking_worklists.get()),
                c"IsCppHeapMarkingFinished(heap_, local_marking_worklists_.get())"
            );
            self.verify_ephemeron_marking();
        }
        if was_marked_incrementally {
            // Disable the marking barrier after concurrent/parallel marking has
            // finished as it will reset page flags that share the same bitmap as
            // the evacuation candidate bit.
            MarkingBarrier::deactivate_all(self.heap);
            self.heap.isolate().traced_handles().set_is_marking(false);
        }
        self.m().epoch = self.epoch.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelItem {
    pub name: Ptr<i8>,
    pub successors: ParallelItemList,
    pub predecessors: ParallelItemList,
    pub finished_predecessors: usize,
    pub trace_id: usize,
    pub action: function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
    pub is_done: bool,
}

impl ParallelItem {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.action.destroy();
        self.predecessors.destroy();
        self.successors.destroy();
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        name: Ptr<i8>,
        action: Ptr<function_5<*const __policy_storage, *mut Self, *mut JobDelegate>>,
        dependencies: Ptr<ParallelItemList>,
    ) {
        self.m().name = name;
        self.successors.construct();
        self.predecessors.construct_move::<{ INLINE_SIZE_4 }, 32>(dependencies);
        self.m().finished_predecessors = 0;
        self.m().trace_id = self.p().raw() as usize;
        self.m().action = function_5::new_move(action);
        self.m().is_done = false;
        for item in rt::values(self.predecessors.begin_mut(), self.predecessors.end_mut()) {
            item.add_successor(self.p());
        }
    }

    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) { self.action.call(self.p(), delegate); }

    #[inline]
    pub unsafe fn successors(&self) -> Ptr<ParallelItemList> { self.successors.p() }

    #[inline]
    pub unsafe fn predecessors(&self) -> Ptr<ParallelItemList> { self.predecessors.p() }

    #[inline]
    pub unsafe fn is_done(&self) -> bool { self.is_done }

    #[inline]
    pub unsafe fn set_done(&self) { self.m().is_done = true; }

    #[inline]
    pub unsafe fn name(&self) -> Ptr<i8> { self.name }

    #[inline]
    pub unsafe fn add_successor(&self, item: Ptr<Self>) { self.successors.push_back(item); }

    #[inline]
    pub unsafe fn all_predecessor_finished(&self) -> bool {
        self.m().finished_predecessors = self.finished_predecessors.wrapping_add(1);
        self.finished_predecessors == self.predecessors.size()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelClearingJob {
    pub base: JobTask,
    pub collector: Ptr<MarkCompactCollector>,
    pub ready_items_mutex: Mutex,
    pub ready_items: vector<Ptr<ParallelItem>, allocator<Ptr<ParallelItem>>>,
    pub all_items: VectorParallelItem,
}

rt::derives!(ParallelClearingJob, base: JobTask);

impl ParallelClearingJob {
    #[inline]
    pub unsafe fn construct(&self, collector: Ptr<MarkCompactCollector>) {
        *self.p().cast::<JobTask>().m() = JobTask::new();
        self.m().vptr = Ptr::new(rt::table!(PARALLEL_CLEARING_JOB_VTABLE));
        self.m().collector = collector;
        self.ready_items_mutex.construct();
        self.m().ready_items = vector::<Ptr<ParallelItem>, allocator<Ptr<ParallelItem>>>::new();
        self.m().all_items = VectorParallelItem::new();
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ParallelClearingJobVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.check_all_items_done();
        self.all_items.destroy_2();
        self.ready_items.destroy();
        self.ready_items_mutex.destroy();
        JobTask::destroy(self);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// v8::JobTask overrides.
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        let item: Ptr<ParallelItem>;
        {
            let _guard = rt::scoped(MutexGuard::new(self.ready_items_mutex.p()));
            if self.ready_items.empty() {
                return;
            }
            item = *self.ready_items.back_mut();
            check!(!item.is_done(), c"!item->is_done()");
            self.ready_items.pop_back();
            let range = item.predecessors();
            for dependency in rt::values(range.begin(), range.end()) {
                check!(dependency.is_done(), c"dependency->is_done()");
            }
        }
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.collector.heap_mut().isolate()));
        item.run(delegate);
        let mut added_to_ready = false;
        {
            let _guard = rt::scoped(MutexGuard::new(self.ready_items_mutex.p()));
            item.set_done();
            let range = item.successors();
            for dependent_item in rt::values(range.begin(), range.end()) {
                if dependent_item.all_predecessor_finished() {
                    self.ready_items.push_back_copy(dependent_item);
                    added_to_ready = true;
                }
            }
        }
        if added_to_ready {
            delegate.notify_concurrency_increase();
        }
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, worker_count: usize) -> usize {
        let _guard = rt::scoped(MutexGuard::new(self.ready_items_mutex.p()));
        let wanted = self.ready_items.size().wrapping_add(worker_count);
        if !V8_FLAGS.parallel_gc_clearing.to_value() || !self.collector.use_background_threads_in_cycle() {
            return wanted.min(1);
        }
        wanted
    }

    #[inline]
    pub unsafe fn enqueue(
        &self,
        mut item: unique_ptr<ParallelItem, default_delete<ParallelItem>>,
    ) -> Ptr<ParallelItem> {
        let _item = rt::guard(item.p());
        if item.predecessors().empty() {
            self.ready_items.push_back_move(item.get());
        }
        let result = item.get();
        self.all_items.push_back(item.p());
        result
    }

    #[inline]
    pub unsafe fn check_all_items_done(&self) {
        check!(self.ready_items.empty(), c"ready_items_.empty()");
        for item in rt::each(self.all_items.begin_mut().__i, self.all_items.end_mut().__i) {
            check!(item.is_done(), c"item->is_done()");
        }
    }

    #[inline]
    pub unsafe fn dump_graph(&self) {
        printf(c"digraph clearing_dependency_graph {\n".p(), rt::va!());
        for item in rt::each(self.all_items.begin_mut().__i, self.all_items.end_mut().__i) {
            printf(c"  \"%p\" [label=\"%s\"];\n".p(), rt::va!(item.get(), item.name()));
            let range = item.successors();
            for dependent in rt::each(range.begin(), range.end()) {
                printf(c"  \"%p\" -> \"%p\";\n".p(), rt::va!(item.get(), *dependent));
            }
        }
        printf(c"}\n".p(), rt::va!());
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelClearingJobVtable {
    pub destroy: unsafe fn(*mut ParallelClearingJob),
    pub delete: unsafe fn(*mut ParallelClearingJob),
    pub run: unsafe fn(*mut ParallelClearingJob, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const ParallelClearingJob, usize) -> usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static PARALLEL_CLEARING_JOB_VTABLE: rt::Const<(rt::VTable<ParallelClearingJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ParallelClearingJobVtable {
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
pub struct ParallelItemBuilder {
    pub name: Ptr<i8>,
    pub action: function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
    pub dependencies: ParallelItemList,
}

impl ParallelItemBuilder {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.dependencies.destroy();
        self.action.destroy();
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        name: Ptr<i8>,
        action: Ptr<function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>>,
    ) {
        self.m().name = name;
        self.m().action = function_5::new_copy(action);
        self.dependencies.construct();
    }

    #[inline]
    pub unsafe fn depends_on(&self, dependency: Ptr<ParallelItem>, enable_if: bool) -> Ptr<Self> {
        if dependency.is_null() || !enable_if {
            return self.p();
        }
        self.dependencies.push_back(dependency);
        self.p()
    }

    #[inline]
    pub unsafe fn enqueue(
        &self,
        job: Ptr<unique_ptr<ParallelClearingJob, default_delete<ParallelClearingJob>>>,
    ) -> Ptr<ParallelItem> {
        rt::scoped!(unique_ptr<ParallelItem, default_delete<ParallelItem>>, item = make_unique_with_args_parallel_item(self.name, self.action.p(), self.dependencies.p()));
        let ptr = item.get();
        job.enqueue(unique_ptr::new_move(item.p()));
        ptr
    }
}

impl rt::Destroy for ParallelItemBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParallelItemBuilder) { ParallelItemBuilder::destroy(&*this) }
}

pub unsafe fn make_parallel_item(
    ret: Ptr<ParallelItemBuilder>,
    name: Ptr<i8>,
    action: Ptr<function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>>,
) {
    ret.construct(name, Ptr::to(&mut rt::scoped(function_5::new_copy(action)).0));
}

impl MarkCompactCollector {
    #[cfg(not(feature = "libv8.so"))]
    /// Clear non-live references in weak cells, transition and descriptor arrays,
    /// and deoptimize dependent code of non-live maps.
    pub unsafe fn clear_non_live_references(&self) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_CLEAR);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_CLEAR);
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(self.heap.tracer(), ScopeId::MC_CLEAR, ThreadKind::Main));
        rt::scoped!(unique_ptr<ParallelClearingJob, default_delete<ParallelClearingJob>>, parallel_clearing_job = make_unique_parallel_clearing_job(self.p()));
        let isolate = self.heap.isolate();
        let mut string_table_removed_count = atomic::<i32, __atomic_base<i32>>::from_value(0);
        // Clear Isolate::topmost_script_having_context slot if it's not alive.
        let maybe_caller_context = TaggedObject::from_tagged_impl(isolate.topmost_script_having_context().base.base);
        if maybe_caller_context.is_heap_object_strong()
            && MarkingHelper::is_unmarked_and_not_always_live_marking_state(
                self.heap,
                self.marking_state,
                cast::<HeapObject, Object, _, _>(maybe_caller_context),
            )
        {
            isolate.clear_topmost_script_having_context();
        }
        // Clear the enqueue_microtask cache if the NativeContext is not alive.
        let cached_context = isolate.current_microtask_native_context();
        if cached_context.is_heap_object_strong()
            && MarkingHelper::is_unmarked_and_not_always_live_marking_state(
                self.heap,
                self.marking_state,
                cast::<HeapObject, Object, _, _>(cached_context),
            )
        {
            isolate.set_current_microtask_native_context(TaggedObject::from_tagged_impl(Smi::zero().base));
            isolate.isolate_data_mut().set_current_microtask_queue(Ptr::null());
        }
        if isolate.owns_string_tables() {
            let string_table = isolate.string_table();
            string_table.drop_old_data();
            // Splitting the string table into chunks for parallel processing. Never
            // choose more than kMaxStringTableChunks and each chunk should have at
            // least kMinStringTableChunkSize entries.
            let max_string_table_chunks: i32 = 8;
            let min_string_table_chunk_size: i32 = 1024;
            let capacity = string_table.capacity();
            let target_chunk_count =
                capacity.wrapping_add(min_string_table_chunk_size).wrapping_sub(1) / min_string_table_chunk_size;
            let chunk_count = max_string_table_chunks.min(target_chunk_count).max(1);
            let chunk_size: i32 = rt::div(capacity.wrapping_add(chunk_count).wrapping_sub(1), chunk_count);
            for chunk in 0..chunk_count {
                let start = chunk.wrapping_mul(chunk_size);
                let end = capacity.min(start.wrapping_add(chunk_size));
                rt::dcheck!(start < end);
                rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
                rt::temp!(t_2, ParallelItemBuilder);
                ({
                    let string_table_removed_count = string_table_removed_count.p();
                    *t.p().m() = rt::function!(move |item: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                        rt::dcheck!(isolate.owns_string_tables());
                        let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::new(
                            self.heap_mut().tracer(),
                            ScopeId::MC_CLEAR_STRING_TABLE,
                            delegate,
                        ));
                        // Prune the string table removing all strings only pointed to
                        // by the string table.  Cannot use string_table() here because
                        // the string table is marked.
                        let string_table = isolate.string_table();
                        let mut internalized_visitor = InternalizedStringTableCleaner::new(self.heap_mut());
                        string_table.iterate_elements_range(internalized_visitor.p().cast(), start, end);
                        let removed = internalized_visitor.pointers_removed();
                        if removed > 0 {
                            string_table_removed_count.fetch_add(removed, MEMORY_ORDER_RELAXED);
                        }
                    });
                    make_parallel_item(t_2.p(), c"ClearStringTable".p(), t.live());
                    t_2.live()
                })
                .enqueue(parallel_clearing_job.p());
            }
        }
        let clear_external_string_table: Ptr<ParallelItem> = {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_3 = rt::scoped(GCTracerScope::new(
                        self.heap.tracer(),
                        ScopeId::MC_CLEAR_EXTERNAL_STRING_TABLE,
                        delegate,
                    ));
                    let mut external_visitor = ExternalStringTableCleanerVisitor::new(self.heap);
                    self.heap.external_string_table.iterate(external_visitor.p().cast());
                    self.heap.external_string_table.clean_up();
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"ClearExternalStringTable".p(), t.p()));
            t_2.enqueue(parallel_clearing_job.p())
        };
        let clear_weak_global_handles: Ptr<ParallelItem> = {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_4 = rt::scoped(GCTracerScope::new(
                        self.heap.tracer(),
                        ScopeId::MC_CLEAR_WEAK_GLOBAL_HANDLES,
                        delegate,
                    ));
                    isolate
                        .global_handles()
                        .iterate_weak_roots_for_phantom_handles(Some(Self::is_unmarked_heap_object_plain));
                    isolate.traced_handles().reset_dead_nodes(Some(Self::is_unmarked_heap_object_plain));
                    if isolate.is_shared_space_isolate() {
                        isolate.global_safepoint().iterate_client_isolates(|client: Ptr<Isolate>| {
                            client.global_handles().iterate_weak_roots_for_phantom_handles(Some(
                                Self::is_unmarked_shared_heap_object_plain,
                            ));
                            // No need to reset traced handles since they are always strong.
                        });
                    }
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"ClearWeakGlobalHandles".p(), t.p()));
            t_2.enqueue(parallel_clearing_job.p())
        };
        // We depend on `iterate_weak_roots_for_phantom_handles()` being called
        // before `process_old_code_candidates()` in order to identify flushed
        // bytecode in the CPU profiler.
        let process_old_code_candidates_item: Ptr<ParallelItem> = {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_5 = rt::scoped(GCTracerScope::new(
                        self.heap.tracer(),
                        ScopeId::MC_CLEAR_FLUSHABLE_BYTECODE,
                        delegate,
                    ));
                    self.process_old_code_candidates();
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"ProcessOldCodeCandidates".p(), t.p()));
            t_2.depends_on(clear_weak_global_handles, true).enqueue(parallel_clearing_job.p())
        };
        let mark_dependent_code_for_deopt: Ptr<ParallelItem> = {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    // This method may be called from within a DisallowDeoptimizations
                    // scope. Temporarily allow deopts for marking code for deopt. This
                    // is not doing the deopt yet and the actual deopts will be bailed
                    // out on later if the current safepoint is not safe for deopts.
                    // TODO(357636610): Reconsider whether the DisallowDeoptimization
                    // scopes are truly needed.
                    rt::object!(
                        allow_deoptimization = AllowDeoptimization::construct_with_isolate(self.heap.isolate())
                    );
                    self.mark_dependent_code_for_deoptimization();
                })
            );
            rt::object!(
                ParallelItemBuilder,
                t_2 = make_parallel_item(c"MarkDependentCodeForDeoptimization".p(), t.p())
            );
            t_2.enqueue(parallel_clearing_job.p())
        };
        // mark_dependent_code_for_deoptimization updates dispatch table entries.
        {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_6 = rt::scoped(GCTracerScope::new(
                        self.heap.tracer(),
                        ScopeId::MC_CLEAR_SWEEP_JS_DISPATCH_TABLE,
                        delegate,
                    ));
                    let jdt = isolate.js_dispatch_table();
                    let compile_lazy = self.heap.isolate().builtins().code(builtin::CompileLazy);
                    let mark_flushed = self.heap.isolate().builtins().code(builtin::MarkFlushed);
                    jdt.sweep(
                        self.heap.js_dispatch_table_space(),
                        self.heap.isolate().counters(),
                        move |entry: Ptr<JSDispatchEntry>| {
                            let code = entry.get_code();
                            if MarkingHelper::is_unmarked_and_not_always_live_marking_state(
                                self.heap,
                                self.marking_state,
                                code.base,
                            ) {
                                // Baseline flushing: if the Code object is no longer
                                // alive, it must have been flushed and so we replace it
                                // with the compile_lazy builtin. Once we use leaptiering
                                // on all platforms, we can probably simplify the other
                                // code related to baseline flushing.

                                // Currently, we can also see optimized code here. This
                                // happens when a FeedbackCell for which no JSFunctions
                                // remain references optimized code. However, in that
                                // case we probably do want to delete the optimized code,
                                // so that is working as intended. It does mean, however,
                                // that we cannot DCHECK here that we only see baseline
                                // code.
                                // DCHECK(code->kind() == CodeKind::FOR_TESTING_JS || code->kind() == CodeKind::BASELINE || code->kind() ==
                                //     CodeKind::MAGLEV || code->kind() == CodeKind::TURBOFAN_JS || code->is_interpreter_trampoline_builtin());
                                entry.set_code_and_entrypoint_pointer(
                                    compile_lazy.base.base.ptr(),
                                    mark_flushed.instruction_start(),
                                    isolate,
                                );
                            }
                        },
                    );
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"SweepJSDispatchTable".p(), t.p()));
            t_2.depends_on(mark_dependent_code_for_deopt, true).enqueue(parallel_clearing_job.p());
        }
        // TODO(olivf, 42204201): If we make the bytecode accessible from the dispatch
        // table this could also be implemented during JSDispatchTable::sweep.
        {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_7 = rt::scoped(GCTracerScope::new(
                        self.heap.tracer(),
                        ScopeId::MC_CLEAR_FLUSHED_JS_FUNCTIONS,
                        delegate,
                    ));
                    self.clear_flushed_js_functions();
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"ClearFlushedJsFunctions".p(), t.p()));
            t_2.enqueue(parallel_clearing_job.p());
        }
        let process_all_weak_references: Ptr<ParallelItem> = {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_8 =
                        rt::scoped(GCTracerScope::new(self.heap.tracer(), ScopeId::MC_CLEAR_WEAK_LISTS, delegate));
                    // Process the weak references.
                    let mut mark_compact_object_retainer =
                        MarkCompactWeakObjectRetainer::new(self.p(), self.marking_state);
                    self.heap.process_all_weak_references(mark_compact_object_retainer.p().cast());
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"ProcessAllWeakReferences".p(), t.p()));
            t_2.enqueue(parallel_clearing_job.p())
        };
        let clear_maps_items: Ptr<ParallelItem> = {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_9 =
                        rt::scoped(GCTracerScope::new(self.heap.tracer(), ScopeId::MC_CLEAR_MAPS, delegate));
                    // clear_full_map_transitions must be called before weak references are
                    // cleared.
                    self.clear_full_map_transitions();
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"ClearMaps".p(), t.p()));
            t_2.enqueue(parallel_clearing_job.p())
        };
        {
            // Do not run before these items finished, these may change
            // the value of weak references.
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |item: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_10 = rt::scoped(GCTracerScope::new(
                        self.heap_mut().tracer(),
                        ScopeId::MC_CLEAR_WEAK_REFERENCES_TRIVIAL,
                        delegate,
                    ));
                    self.clear_trivial_weak_references();
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"ClearTrivialWeakRefs".p(), t.p()));
            t_2.depends_on(process_old_code_candidates_item, true)
                .depends_on(process_all_weak_references, true)
                .depends_on(clear_maps_items, true)
                .enqueue(parallel_clearing_job.p());
        }
        {
            // Do not run before these items finished, these may change
            // the value of weak references.
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |item: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_11 = rt::scoped(GCTracerScope::new(
                        self.heap_mut().tracer(),
                        ScopeId::MC_CLEAR_WEAK_REFERENCES_TRUSTED,
                        delegate,
                    ));
                    self.clear_trusted_weak_references();
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"ClearTrustedWeakRefs".p(), t.p()));
            t_2.depends_on(process_old_code_candidates_item, true)
                .depends_on(process_all_weak_references, true)
                .depends_on(clear_maps_items, true)
                .enqueue(parallel_clearing_job.p());
        }
        {
            // Do not run before these items finished, these may change
            // the value of weak references.
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |item: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_12 = rt::scoped(GCTracerScope::new(
                        self.heap_mut().tracer(),
                        ScopeId::MC_CLEAR_WEAK_REFERENCES_NON_TRIVIAL,
                        delegate,
                    ));
                    self.clear_non_trivial_weak_references();
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"ClearNonTrivialWeakRefs".p(), t.p()));
            t_2.depends_on(process_old_code_candidates_item, true)
                .depends_on(process_all_weak_references, true)
                .depends_on(clear_maps_items, true)
                .enqueue(parallel_clearing_job.p());
        }
        // The external string table needs to be processed first. Dropping
        // external strings also updates their entries in the external pointer
        // table.
        // collect_phantom_callback_data() accesses the external pointer table for
        // embedder fields.
        {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_13 = rt::scoped(GCTracerScope::new(
                        self.heap.tracer(),
                        ScopeId::MC_CLEAR_SWEEP_EXTERNAL_POINTER_TABLE,
                        delegate,
                    ));
                    let isolate = self.heap.isolate();
                    // External pointer table sweeping needs to happen before evacuating
                    // live objects as it may perform table compaction, which requires
                    // objects to still be at the same location as during marking.
                    //
                    // Note we explicitly do NOT run sweep_and_compact on
                    // read_only_external_pointer_space since these entries are all immortal
                    // by definition.
                    isolate.external_pointer_table().evacuate_and_sweep_and_compact(
                        isolate.heap_mut().old_external_pointer_space(),
                        isolate.heap_mut().young_external_pointer_space(),
                        isolate.counters(),
                    );
                    isolate.heap_mut().young_external_pointer_space().assert_empty();
                    if isolate.owns_shareable_data() {
                        isolate
                            .shared_external_pointer_table()
                            .sweep_and_compact(isolate.shared_external_pointer_space(), isolate.counters());
                    }
                    isolate
                        .cpp_heap_pointer_table()
                        .sweep_and_compact(isolate.heap_mut().cpp_heap_pointer_space(), isolate.counters());
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"SweepExternalPointerTable".p(), t.p()));
            t_2.depends_on(clear_external_string_table, true)
                .depends_on(clear_weak_global_handles, true)
                .enqueue(parallel_clearing_job.p());
        }
        // Flushing old SFIs modifies trusted pointer table.
        {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_14 = rt::scoped(GCTracerScope::new(
                        self.heap.tracer(),
                        ScopeId::MC_CLEAR_SWEEP_TRUSTED_POINTER_TABLE,
                        delegate,
                    ));
                    let isolate = self.heap.isolate();
                    isolate.trusted_pointer_table().sweep(self.heap.trusted_pointer_space(), isolate.counters());
                    if isolate.owns_shareable_data() {
                        isolate
                            .shared_trusted_pointer_table()
                            .sweep(isolate.shared_trusted_pointer_space(), isolate.counters());
                    }
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"SweepTrustedPointerTable".p(), t.p()));
            t_2.depends_on(process_old_code_candidates_item, true).enqueue(parallel_clearing_job.p());
        }
        {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_15 = rt::scoped(GCTracerScope::new(
                        self.heap.tracer(),
                        ScopeId::MC_CLEAR_SWEEP_WASM_CODE_POINTER_TABLE,
                        delegate,
                    ));
                    get_process_wide_wasm_code_pointer_table().sweep_segments(
                        2 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT,
                    );
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"SweepWasmCodePointerTable".p(), t.p()));
            t_2.enqueue(parallel_clearing_job.p());
        }
        {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_16 = rt::scoped(GCTracerScope::new(
                        self.heap.tracer(),
                        ScopeId::MC_CLEAR_WEAK_COLLECTIONS,
                        delegate,
                    ));
                    self.clear_weak_collections();
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"ClearWeakCollections".p(), t.p()));
            t_2.enqueue(parallel_clearing_job.p());
        }
        // Both tasks access the dirty_js_finalization_registries_list.
        // process_all_weak_references() iterates/updates it and process_js_weak_refs()
        // loads it for posting the cleanup task.
        {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_17 = rt::scoped(GCTracerScope::new(
                        self.heap.tracer(),
                        ScopeId::MC_CLEAR_JS_WEAK_REFERENCES,
                        delegate,
                    ));
                    self.process_js_weak_refs(delegate);
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"ProcessJSWeakRefs".p(), t.p()));
            t_2.depends_on(process_all_weak_references, true).enqueue(parallel_clearing_job.p());
        }
        if V8_FLAGS.print_gc_clearing_dependency_graph.to_value() {
            parallel_clearing_job.dump_graph();
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_CLEAR_JOIN_JOB);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_CLEAR_JOIN_JOB);
            let _gc_tracer_scope_18 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_CLEAR_JOIN_JOB,
                ThreadKind::Main,
            ));
            rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, job = V8::get_current_platform().create_job(TaskPriority::UserBlocking, unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(parallel_clearing_job.p()), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_176_VALUE.p() })));
            job.join();
        }
        // Finish clearing the string table after all parallel jobs have completed.
        if isolate.owns_string_tables() {
            let removed = string_table_removed_count.load(MEMORY_ORDER_RELAXED);
            if removed > 0 {
                isolate.string_table().notify_elements_removed(removed);
            }
        }
        self.heap.isolate().logger().weak_code_clear_event();
        if FlagValues::STICKY_MARK_BITS.to_value() {
            // TODO(333906585): Consider adjusting the dchecks that happen on clearing
            // and move this phase into MarkingBarrier::deactivate_all.
            self.heap_mut().deactivate_major_gc_in_progress_flag();
        }
        // DCHECK(weak_objects.transition_arrays.is_empty());
        // DCHECK(weak_objects.weak_references_trivial.is_empty());
        // DCHECK(weak_objects.weak_references_non_trivial.is_empty());
        // DCHECK(weak_objects.weak_references_non_trivial_unmarked.is_empty());
        // DCHECK(weak_objects.weak_objects_in_code.is_empty());
        // DCHECK(weak_objects.weak_dispatch_handles_in_code.is_empty());
        // DCHECK(weak_objects.js_weak_refs.is_empty());
        // DCHECK(weak_objects.weak_cells.is_empty());
        // DCHECK(weak_objects.code_flushing_candidates.is_empty());
        // DCHECK(weak_objects.flushed_js_functions.is_empty());
    }

    pub unsafe fn mark_dependent_code_for_deoptimization(&self) {
        let mark_for_deoptimization = move |code: Tagged<Code>| {
            if code.embedded_objects_cleared() {
                // If embedded objects have been cleared then the code is already
                // marked for deoptimizations.
                return;
            }
            if !code.marked_for_deoptimization() {
                code.set_marked_for_deoptimization_isolate(self.heap.isolate(), LazyDeoptimizeReason::WeakObjects);
                self.m().have_code_to_deoptimize = true;
            }
            code.clear_embedded_objects_and_js_dispatch_handles(self.heap);
            // DCHECK(code->embedded_objects_cleared());
        };
        let mut weak_object_in_code = HeapObjectAndCode::new();
        while self.local_weak_objects().weak_objects_in_code_local.pop(weak_object_in_code.p()) {
            if MarkingHelper::is_unmarked_and_not_always_live_non_atomic_marking_state(
                self.heap,
                self.non_atomic_marking_state,
                weak_object_in_code.heap_object,
            ) {
                mark_for_deoptimization(weak_object_in_code.code);
            }
        }
        let jdt = self.heap.isolate().js_dispatch_table();
        let mut dispatch_handle_in_code = DispatchHandleAndCode::new();
        while self.local_weak_objects().weak_dispatch_handles_in_code_local.pop(dispatch_handle_in_code.p()) {
            if !jdt.is_marked(dispatch_handle_in_code.dispatch_handle) {
                mark_for_deoptimization(dispatch_handle_in_code.code);
            }
        }
    }

    /// Checks if the given weak cell is a simple transition from the parent map
    /// of the given dead target. If so it clears the transition and trims
    /// the descriptor array of the parent if needed.
    pub unsafe fn clear_potential_simple_map_transition(&self, dead_target: Tagged<Map>) {
        // DCHECK(non_atomic_marking_state->is_unmarked(dead_target));
        let potential_parent = dead_target.constructor_or_back_pointer();
        if is_map(potential_parent) {
            let parent = cast::<Map, Object, _, Tagged<Map>>(potential_parent);
            if MarkingHelper::is_marked_or_always_live_non_atomic_marking_state(
                self.heap,
                self.non_atomic_marking_state,
                parent.base,
            ) && Ptr::to(&mut TransitionsAccessor::new(self.heap.isolate(), parent, false))
                .has_simple_transition_to(dead_target)
            {
                self.clear_potential_simple_map_transition_with_dead_target(parent, dead_target);
            }
        }
    }

    pub unsafe fn clear_potential_simple_map_transition_with_dead_target(
        &self,
        map: Tagged<Map>,
        dead_target: Tagged<Map>,
    ) {
        // DCHECK(!map->is_prototype_map());
        // DCHECK(!dead_target->is_prototype_map());
        // DCHECK_EQ(map->raw_transitions(), MakeWeak(dead_target));
        // Take ownership of the descriptor array.
        let number_of_own_descriptors = map.number_of_own_descriptors();
        let descriptors = map.instance_descriptors();
        if descriptors.base.base.eq(dead_target.instance_descriptors().base.base) && number_of_own_descriptors > 0 {
            self.trim_descriptor_array(map, descriptors);
            // DCHECK(descriptors->number_of_descriptors() == number_of_own_descriptors);
        }
    }

    /// Special handling for clearing map slots.
    /// Returns true if the slot was cleared.
    pub unsafe fn special_clear_map_slot(
        &self,
        host: TaggedHeapObject,
        map: Tagged<Map>,
        slot: CompressedHeapObjectSlot,
    ) -> bool {
        self.clear_potential_simple_map_transition(map);
        // Special handling for clearing field type entries, identified by their host
        // being a descriptor array.
        // TODO(olivf): This whole special handling of field-type clearing
        // could be replaced by eagerly triggering field type dependencies and
        // generalizing field types, as soon as a field-type map becomes
        // unstable.
        if is_descriptor_array_heap_object(host) {
            // We want to distinguish two cases:
            // 1. There are no instances of the descriptor owner's map left.
            // 2. The field type is not up to date because the stored object
            //    migrated away to a different map.
            // In case (1) it makes sense to clear the field type such that we
            // can learn a new one should we ever start creating instances
            // again.
            // In case (2) we must not re-learn a new field type. Doing so could
            // lead us to learning a field type that is not consistent with
            // still existing object's contents. To conservatively identify case
            // (1) we check the stability of the dead map.
            let location = CompressedMaybeObjectSlot::from_slot_base(slot.base);
            if map.is_stable() && FieldType::FIELD_TYPES_CAN_BE_CLEARED_ON_GC {
                location.store(TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_field_type(FieldType::none()));
            } else {
                location.store(TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_field_type(FieldType::any()));
            }
            return true;
        }
        false
    }

    /// Flushes a weakly held bytecode array from a shared function info.
    pub unsafe fn flush_bytecode_from_sfi(&self, shared_info: Tagged<SharedFunctionInfo>) {
        // DCHECK(shared_info->has_bytecode_array());
        // Retain objects required for uncompiled data.
        let inferred_name = shared_info.inferred_name();
        let start_position = shared_info.start_position();
        let end_position = shared_info.end_position();
        shared_info.discard_compiled_metadata(
            self.heap.isolate(),
            Ptr::to(
                &mut rt::scoped::<function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>>(
                    rt::function!(|object: *mut TaggedHeapObject,
                                   slot: *mut CompressedObjectSlot,
                                   target: *mut TaggedHeapObject| {
                        let object = *object;
                        let slot = *slot;
                        let target = *target;
                        Self::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(object, slot, target);
                    }),
                )
                .0,
            ),
        );
        // The size of the bytecode array should always be larger than an
        // UncompiledData object.
        const {
            assert!(
                (((BytecodeArray::HEADER_SIZE + 0) as isize + OBJECT_ALIGNMENT_MASK) & !OBJECT_ALIGNMENT_MASK) as i32
                    as usize
                    >= size_of::<UncompiledDataWithoutPreparseData>()
            )
        };
        // Replace the bytecode with an uncompiled data object.
        let bytecode_array = shared_info.get_bytecode_array_for_gc(self.heap.isolate());
        // With in-sandbox corruption, the SFI::trusted_function_data handle could be
        // swapped before getting flushed. The SBXCHECK ensures that we haven't marked
        // this bytecode as live, so we don't flush out functions that are currently
        // executing on the stack.
        sbxcheck!(
            !MarkingHelper::is_marked_or_always_live_non_atomic_marking_state(
                self.heap,
                self.non_atomic_marking_state,
                bytecode_array.base
            ),
            c"!MarkingHelper::IsMarkedOrAlwaysLive( heap_, non_atomic_marking_state_, bytecode_array)"
        );
        rt::dcheck!(!HeapLayout::in_writable_shared_space(shared_info.base));
        // Make the old handle unusable. We don't zap it eagerly since other SFI might
        // point to the same bytecode array.
        bytecode_array.unpublish(IsolateForSandbox::from_isolate(self.heap.isolate()));
        let compiled_data = bytecode_array.base;
        let compiled_data_start = compiled_data.address();
        let compiled_data_size = compiled_data.size();
        let chunk = MutablePage::from_address(self.heap.isolate(), compiled_data_start);
        // Clear any recorded slots for the compiled data as being invalid.
        RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::remove_range(
            chunk,
            compiled_data_start,
            compiled_data_start.wrapping_add(compiled_data_size as usize),
            EmptyBucketMode::FREE_EMPTY_BUCKETS,
        );
        RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::remove_range(
            chunk,
            compiled_data_start,
            compiled_data_start.wrapping_add(compiled_data_size as usize),
            EmptyBucketMode::FREE_EMPTY_BUCKETS,
        );
        RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::remove_range(
            chunk,
            compiled_data_start,
            compiled_data_start.wrapping_add(compiled_data_size as usize),
            EmptyBucketMode::FREE_EMPTY_BUCKETS,
        );
        RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::remove_range(
            chunk,
            compiled_data_start,
            compiled_data_start.wrapping_add(compiled_data_size as usize),
            EmptyBucketMode::FREE_EMPTY_BUCKETS,
        );
        RememberedSet::<{ RememberedSetType::TRUSTED_TO_TRUSTED as u32 }>::remove_range(
            chunk,
            compiled_data_start,
            compiled_data_start.wrapping_add(compiled_data_size as usize),
            EmptyBucketMode::FREE_EMPTY_BUCKETS,
        );
        // Swap the map, using set_map_after_allocation to avoid verify heap checks
        // which are not necessary since we are doing this during the GC atomic pause.
        compiled_data.set_map_after_allocation(
            self.heap.isolate(),
            Tagged::from_tagged_read_only(
                ReadOnlyRoots::from_heap(self.heap).uncompiled_data_without_preparse_data_map(),
            ),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        // Create a filler object for any left over space in the bytecode array.
        if !HeapLayout::in_any_large_space(compiled_data) {
            let aligned_filler_offset = size_of::<UncompiledDataWithoutPreparseData>() as i32;
            self.heap.create_filler_object_at(
                compiled_data.address().wrapping_add(aligned_filler_offset as usize),
                compiled_data_size.wrapping_sub(aligned_filler_offset),
                ClearFreedMemoryMode::new(false),
                optional_2::new(),
            );
        }
        // Initialize the uncompiled data.
        let uncompiled_data = trusted_cast::<UncompiledData, HeapObject, _, Tagged<UncompiledData>>(compiled_data);
        // We allocate the new handle here.
        uncompiled_data.init_after_bytecode_flush(
            self.heap.isolate(),
            inferred_name,
            start_position,
            end_position,
            Ptr::to(
                &mut rt::scoped::<function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>>(
                    rt::function!(|object: *mut TaggedHeapObject,
                                   slot: *mut CompressedObjectSlot,
                                   target: *mut TaggedHeapObject| {
                        let object = *object;
                        let slot = *slot;
                        let target = *target;
                        Self::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(object, slot, target);
                    }),
                )
                .0,
            ),
        );
        // Mark the uncompiled data as black, and ensure all fields have already been
        // marked.
        rt::dcheck!(MarkingHelper::is_marked_or_always_live_marking_state(
            self.heap,
            self.marking_state,
            inferred_name.base
        ));
        if matches!(MarkingHelper::get_liveness_mode(self.heap, uncompiled_data.base), LivenessMode::Markbit) {
            self.marking_state.try_mark_and_account_live_bytes(uncompiled_data.base);
        }
        // Mark the new entry in the trusted pointer table as alive.
        let table = self.heap.isolate().trusted_pointer_table();
        let space = self.heap.trusted_pointer_space();
        table.mark(space, uncompiled_data.self_trusted_pointer_handle());
        shared_info.set_uncompiled_data(uncompiled_data, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // DCHECK(!shared_info->is_compiled());
    }

    /// Clears bytecode arrays / baseline code that have not been executed for
    /// multiple collections.
    pub unsafe fn process_old_code_candidates(&self) {
        // DCHECK(v8_flags.flush_bytecode || v8_flags.flush_baseline_code ||
        //     weak_objects.code_flushing_candidates.is_empty());
        let mut flushing_candidate = <Tagged<SharedFunctionInfo>>::new();
        let mut number_of_flushed_sfis: i32 = 0;
        let isolate = self.heap.isolate();
        while self.local_weak_objects().code_flushing_candidates_local.pop(flushing_candidate.p()) {
            // If the data is unpublished, it means another SFI sharing the same
            // BytecodeArray has already flushed it and unpublished the handle.
            //
            // Before flushing:
            // +------+      +------------+      +---------------+
            // | SFI1 | ---> | old_handle | <--> | BytecodeArray |
            // +------+      +------------+      +---------------+
            //                     ^
            // +------+            |
            // | SFI2 | -----------+
            // +------+
            //
            // After flushing SFI1:
            // +------+      +------------+      +----------------+
            // | SFI1 | ---> | new_handle | <--> | UncompiledData |
            // +------+      +------------+      +----------------+
            //                                           ^
            // +------+      +------------+              |
            // | SFI2 | ---> | old_handle | -------------+
            // +------+      +------------+ (unpublished)
            //
            // In that case, we must not try to resolve the handle normally but instead
            // manually update to the new canonical handle.
            let is_unpublished =
                flushing_candidate.has_unpublished_trusted_data(IsolateForSandbox::from_isolate(isolate));
            if is_unpublished {
                let handle =
                    flushing_candidate.relaxed_read_field(offset_of!(SharedFunctionInfo, trusted_function_data));
                // Read the object from the table. It is now an UncompiledData.
                let obj_addr = isolate
                    .trusted_pointer_table()
                    .get_maybe_unpublished(handle, CppHeapPointerTagRange::new(BYTECODE_ARRAY_TRUSTED_POINTER_TAG));
                let trusted_obj = unchecked_cast::<Tagged<TrustedObject>>(TaggedObject::with_usize(obj_addr));
                let uncompiled_data = sbx_cast::<UncompiledData, _, CastTraitsUncompiledData>(trusted_obj);
                // Update the SFI UncompiledData. This effectively updates us from
                // old_handle to new_handle.
                flushing_candidate.set_uncompiled_data(uncompiled_data, WriteBarrierMode::UPDATE_WRITE_BARRIER);
                // We want to continue here on purpose to trigger discard_compiled_metadata
                // eventually.
            }
            let is_bytecode_live: bool =
                if V8_FLAGS.flush_baseline_code.to_value() && flushing_candidate.has_baseline_code() {
                    self.process_old_baseline_sfi(flushing_candidate)
                } else {
                    self.process_old_bytecode_sfi(flushing_candidate)
                };
            if !is_bytecode_live {
                number_of_flushed_sfis = number_of_flushed_sfis.wrapping_add(1);
            }
        }
        if V8_FLAGS.trace_flush_code.to_value() {
            print_isolate(isolate.cast(), c"%d flushed SharedFunctionInfo(s)\n".p(), rt::va!(number_of_flushed_sfis));
        }
    }

    pub unsafe fn process_old_bytecode_sfi(&self, flushing_candidate: Tagged<SharedFunctionInfo>) -> bool {
        // During flushing a BytecodeArray is transformed into an UncompiledData
        // in place. Seeing an UncompiledData here implies that another
        // SharedFunctionInfo had a reference to the same BytecodeArray and
        // flushed it before processing this candidate. This can happen when using
        // clone_shared_function_info().
        let isolate = self.heap.isolate();
        let bytecode_already_decompiled =
            flushing_candidate.has_uncompiled_data(IsolateForSandbox::from_isolate(isolate));
        if !bytecode_already_decompiled {
            // Check if the bytecode is still live.
            let bytecode = flushing_candidate.get_bytecode_array_for_gc(isolate);
            if MarkingHelper::is_marked_or_always_live_non_atomic_marking_state(
                self.heap,
                self.non_atomic_marking_state,
                bytecode.base,
            ) {
                return true;
            }
        }
        self.flush_sfi(flushing_candidate, bytecode_already_decompiled);
        false
    }

    pub unsafe fn process_old_baseline_sfi(&self, flushing_candidate: Tagged<SharedFunctionInfo>) -> bool {
        let baseline_code = flushing_candidate.baseline_code(ACQUIRE_LOAD);
        // Safe to do a relaxed load here since the Code was acquire-loaded.
        let baseline_istream = baseline_code.instruction_stream_with_tag(RELAXED_LOAD);
        let baseline_bytecode_or_interpreter_data = baseline_code.bytecode_or_interpreter_data().base;
        // During flushing a BytecodeArray is transformed into an UncompiledData
        // in place. Seeing an UncompiledData here implies that another
        // SharedFunctionInfo had a reference to the same BytecodeArray and
        // flushed it before processing this candidate. This can happen when using
        // clone_shared_function_info().
        let bytecode_already_decompiled = is_uncompiled_data_heap_object(baseline_bytecode_or_interpreter_data);
        let mut is_bytecode_live = false;
        if !bytecode_already_decompiled {
            let bytecode = flushing_candidate.get_bytecode_array_for_gc(self.heap.isolate());
            is_bytecode_live = MarkingHelper::is_marked_or_always_live_non_atomic_marking_state(
                self.heap,
                self.non_atomic_marking_state,
                bytecode.base,
            );
        }
        if MarkingHelper::is_marked_or_always_live_non_atomic_marking_state(
            self.heap,
            self.non_atomic_marking_state,
            baseline_istream.base,
        ) {
            // Currently baseline code holds bytecode array strongly and it is
            // always ensured that bytecode is live if baseline code is live. Hence
            // baseline code can safely load bytecode array without any additional
            // checks. In future if this changes we need to update these checks to
            // flush code if the bytecode is not live and also update baseline code
            // to bailout if there is no bytecode.
            rt::dcheck!(is_bytecode_live);
            // Regardless of whether the Code is a Code or
            // the InstructionStream itself, if the InstructionStream is live then
            // the Code has to be live and will have been marked via
            // the owning JSFunction.
            rt::dcheck!(MarkingHelper::is_marked_or_always_live_non_atomic_marking_state(
                self.heap,
                self.non_atomic_marking_state,
                baseline_code.base
            ));
        } else if is_bytecode_live || bytecode_already_decompiled {
            // Reset the function_data field to the BytecodeArray, InterpreterData,
            // or UncompiledData found on the baseline code. We can skip this step
            // if the BytecodeArray is not live and not already decompiled, because
            // flush_bytecode_from_sfi below will set the function_data field.
            flushing_candidate.flush_baseline_code();
        }
        if !is_bytecode_live {
            self.flush_sfi(flushing_candidate, bytecode_already_decompiled);
        }
        is_bytecode_live
    }

    pub unsafe fn flush_sfi(&self, sfi: Tagged<SharedFunctionInfo>, bytecode_already_decompiled: bool) {
        // If baseline code flushing is disabled we should only flush bytecode
        // from functions that don't have baseline data.
        // DCHECK(v8_flags.flush_baseline_code || !sfi->has_baseline_code());
        if bytecode_already_decompiled {
            sfi.discard_compiled_metadata(
                self.heap.isolate(),
                Ptr::to(
                    &mut rt::scoped::<
                        function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>,
                    >(rt::function!(
                        |object: *mut TaggedHeapObject,
                         slot: *mut CompressedObjectSlot,
                         target: *mut TaggedHeapObject| {
                            let object = *object;
                            let slot = *slot;
                            let target = *target;
                            Self::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(object, slot, target);
                        }
                    ))
                    .0,
                ),
            );
        } else {
            // If the BytecodeArray is dead, flush it, which will replace the field
            // with an uncompiled data object.
            self.flush_bytecode_from_sfi(sfi);
        }
    }

    /// Resets any JSFunctions which have had their bytecode flushed.
    pub unsafe fn clear_flushed_js_functions(&self) {
        // DCHECK(v8_flags.flush_bytecode || weak_objects.flushed_js_functions.is_empty());
        let mut flushed_js_function = <Tagged<JSFunction>>::new();
        while self.local_weak_objects().flushed_js_functions_local.pop(flushed_js_function.p()) {
            let mut gc_notify_updated_slot = ClearFlushedJsFunctionsClosure { _empty: 0 };
            rt::temp!(t, OptionalFnFunction_4);
            flushed_js_function.reset_if_code_flushed(self.heap.isolate(), {
                t.p().construct_from_value_clear_flushed_js_functions_closure(gc_notify_updated_slot.p());
                t.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearFlushedJsFunctionsClosure {
    pub _empty: u8,
}

impl ClearFlushedJsFunctionsClosure {
    #[inline]
    pub unsafe fn call(&self, object: TaggedHeapObject, slot: CompressedObjectSlot, target: TaggedObject) {
        MarkCompactCollector::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(
            object,
            slot,
            cast::<HeapObject, Object, _, _>(target),
        );
    }
}

impl MarkCompactCollector {
    /// Compact every array in the global list of transition arrays and
    /// trim the corresponding descriptor array if a transition target is non-live.
    pub unsafe fn clear_full_map_transitions(&self) {
        let mut array = <Tagged<TransitionArray>>::new();
        let isolate = self.heap.isolate();
        while self.local_weak_objects().transition_arrays_local.pop(array.p()) {
            let num_transitions = array.number_of_transitions();
            if num_transitions > 0 {
                let mut map = <Tagged<Map>>::new();
                // The array might contain "undefined" elements because it's not yet
                // filled. Allow it.
                if array.get_target_if_exists(0, isolate, map.p()) {
                    rt::dcheck!(!map.base.is_null()); // Weak pointers aren't cleared yet.
                    let constructor_or_back_pointer = map.constructor_or_back_pointer();
                    if is_smi_object(constructor_or_back_pointer) {
                        // This map is still being deserialized. Skip transition clearing to
                        // prevent premature descriptor array trimming during
                        // deserialization.
                        rt::dcheck!(isolate.has_active_deserializer());
                        // DCHECK_EQ(constructor_or_back_pointer, Smi::uninitialized_deserialization_value());
                        continue;
                    }
                    let parent = cast::<Map, Object, _, Tagged<Map>>(map.constructor_or_back_pointer());
                    let parent_is_alive = MarkingHelper::is_marked_or_always_live_non_atomic_marking_state(
                        self.heap,
                        self.non_atomic_marking_state,
                        parent.base,
                    );
                    let descriptors: Tagged<DescriptorArray> =
                        if parent_is_alive { parent.instance_descriptors() } else { <Tagged<DescriptorArray>>::new() };
                    let descriptors_owner_died = self.compact_transition_array(parent, array, descriptors);
                    if descriptors_owner_died {
                        self.trim_descriptor_array(parent, descriptors);
                    }
                }
            }
        }
    }

    /// Returns false if no maps have died, or if the transition array is
    /// still being deserialized.
    pub unsafe fn transition_array_needs_compaction(
        &self,
        transitions: Tagged<TransitionArray>,
        num_transitions: i32,
    ) -> bool {
        for i in 0..num_transitions {
            let raw_target = transitions.get_raw_target(i);
            if raw_target.is_smi() {
                // This target is still being deserialized. Abort compaction to prevent
                // premature descriptor array trimming during deserialization.
                rt::dcheck!(self.heap.isolate().has_active_deserializer());
                // DCHECK_EQ(raw_target.to_smi(), Smi::uninitialized_deserialization_value());
                return false;
            } else if MarkingHelper::is_unmarked_and_not_always_live_non_atomic_marking_state(
                self.heap,
                self.non_atomic_marking_state,
                TransitionsAccessor::get_target_from_raw(raw_target).base,
            ) {
                return true;
            }
        }
        false
    }

    pub unsafe fn compact_transition_array(
        &self,
        map: Tagged<Map>,
        transitions: Tagged<TransitionArray>,
        descriptors: Tagged<DescriptorArray>,
    ) -> bool {
        // DCHECK(!map->is_prototype_map());
        let num_transitions = transitions.number_of_transitions();
        if !self.transition_array_needs_compaction(transitions, num_transitions) {
            return false;
        }
        let mut descriptors_owner_died = false;
        let mut transition_index: i32 = 0;
        // Compact all live transitions to the left.
        for i in 0..num_transitions {
            let target = transitions.get_target(i);
            // DCHECK_EQ(target->constructor_or_back_pointer(), map);
            if MarkingHelper::is_unmarked_and_not_always_live_non_atomic_marking_state(
                self.heap,
                self.non_atomic_marking_state,
                target.base,
            ) {
                if !descriptors.base.is_null() && target.instance_descriptors().base.base.eq(descriptors.base.base) {
                    // DCHECK(!target->is_prototype_map());
                    descriptors_owner_died = true;
                }
                continue;
            }
            if i != transition_index {
                let key = transitions.get_key(i);
                transitions.set_key(transition_index, key);
                let key_slot = transitions.get_key_slot(transition_index);
                Self::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(transitions.base, key_slot, key.base);
                let raw_target = transitions.get_raw_target(i);
                transitions.set_raw_target(transition_index, raw_target);
                let target_slot = transitions.get_target_slot(transition_index);
                Self::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(
                    transitions.base,
                    target_slot,
                    raw_target.get_heap_object_weak(),
                );
            }
            transition_index = transition_index.wrapping_add(1);
        }
        // If there are no transitions to be cleared, return.
        if transition_index == num_transitions {
            rt::dcheck!(!descriptors_owner_died);
            return false;
        }
        // Note that we never eliminate a transition array, though we might right-trim
        // such that number_of_transitions() == 0. If this assumption changes,
        // TransitionArray::Insert() will need to deal with the case that a transition
        // array disappeared during GC.
        let old_capacity_in_entries = transitions.capacity();
        if transition_index < old_capacity_in_entries {
            let old_capacity = *Ptr::to(&mut transitions.ulength()).value_move();
            const { assert!(TransitionArray::ENTRY_KEY_INDEX == 0) };
            rt::dcheck!(TransitionArray::to_key_index(old_capacity_in_entries) as u32 == old_capacity);
            let new_capacity = TransitionArray::to_key_index(transition_index) as u32;
            self.heap.right_trim_array::<_, WeakFixedArray, MaybeObject, FixedArrayBase>(
                transitions,
                new_capacity,
                old_capacity,
            );
            transitions.set_number_of_transitions(transition_index);
        }
        descriptors_owner_died
    }
}

pub unsafe fn right_trim_descriptor_array(heap: Ptr<Heap>, array: Tagged<DescriptorArray>, descriptors_to_trim: i32) {
    rt::dcheck!(0 < descriptors_to_trim);
    let old_nof_all_descriptors = array.number_of_all_descriptors() as i32;
    let new_nof_all_descriptors = old_nof_all_descriptors.wrapping_sub(descriptors_to_trim);
    rt::dcheck!(0 <= new_nof_all_descriptors);
    let start = array.get_descriptor_slot(new_nof_all_descriptors).address();
    let end = array.get_descriptor_slot(old_nof_all_descriptors).address();
    let chunk = MutablePage::from_heap_object(heap.isolate(), array.base);
    RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::remove_range(
        chunk,
        start,
        end,
        EmptyBucketMode::KEEP_EMPTY_BUCKETS,
    );
    RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::remove_range(
        chunk,
        start,
        end,
        EmptyBucketMode::KEEP_EMPTY_BUCKETS,
    );
    RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::remove_range(
        chunk,
        start,
        end,
        EmptyBucketMode::KEEP_EMPTY_BUCKETS,
    );
    RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::remove_range(
        chunk,
        start,
        end,
        EmptyBucketMode::KEEP_EMPTY_BUCKETS,
    );
    let aligned_start = start;
    let aligned_end = end;
    if aligned_start < aligned_end {
        heap.create_filler_object_at(
            aligned_start,
            aligned_end.wrapping_sub(aligned_start) as i32,
            ClearFreedMemoryMode::new(false),
            optional_2::new(),
        );
    }
    if should_zap_garbage() {
        zap_block(start, aligned_start.wrapping_sub(start), ZAP_VALUE);
    }
    array.set_number_of_all_descriptors(new_nof_all_descriptors as i16, RELEASE_STORE);
}

pub unsafe fn trim_enum_cache(heap: Ptr<Heap>, map: Tagged<Map>, descriptors: Tagged<DescriptorArray>) {
    let mut live_enum = map.enum_length();
    if live_enum == INVALID_ENUM_CACHE_SENTINEL {
        live_enum = map.number_of_enumerable_properties();
    }
    if live_enum == 0 {
        descriptors.clear_enum_cache();
        return;
    }
    let enum_cache = descriptors.enum_cache();
    rt::dcheck!(live_enum >= 0);
    let keys = enum_cache.keys();
    let keys_length = *Ptr::to(&mut keys.ulength()).value_move();
    if live_enum as u32 >= keys_length {
        return;
    }
    heap.right_trim_array::<_, FixedArray, Object, FixedArrayBase>(keys, live_enum as u32, keys_length);
    let indices = enum_cache.indices();
    let indices_length = *Ptr::to(&mut indices.ulength()).value_move();
    if live_enum as u32 >= indices_length {
        return;
    }
    heap.right_trim_array::<_, FixedArray, Object, FixedArrayBase>(indices, live_enum as u32, indices_length);
}

impl MarkCompactCollector {
    pub unsafe fn trim_descriptor_array(&self, map: Tagged<Map>, descriptors: Tagged<DescriptorArray>) {
        let number_of_own_descriptors = map.number_of_own_descriptors();
        if number_of_own_descriptors == 0 {
            // DCHECK_EQ(descriptors, ReadOnlyRoots(heap).empty_descriptor_array());
            return;
        }
        let can_trim = !self.heap.is_gc_with_stack()
            && (self.heap.should_reduce_memory() || V8_FLAGS.stress_descriptor_array_trimming.to_value());
        let to_trim = (descriptors.number_of_all_descriptors() as i32).wrapping_sub(number_of_own_descriptors);
        // DCHECK_IMPLIES(to_trim == 0, descriptors->number_of_all_descriptors() == number_of_own_descriptors);
        if to_trim > 0 {
            descriptors.set_number_of_descriptors(number_of_own_descriptors as i16);
            if can_trim {
                right_trim_descriptor_array(self.heap, descriptors, to_trim);
            } else {
                memset_tagged_slot_base(
                    descriptors.get_descriptor_slot(number_of_own_descriptors).base,
                    TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_heap(self.heap).undefined_value()),
                    to_trim.wrapping_mul(DescriptorArray::ENTRY_SIZE) as usize,
                );
            }
            trim_enum_cache(self.heap, map, descriptors);
            descriptors.sort();
        }
        // DCHECK_IMPLIES(can_trim, descriptors->number_of_all_descriptors() == number_of_own_descriptors);
        map.set_owns_descriptors(true);
    }

    /// After all reachable objects have been marked those weak map entries
    /// with an unreachable key are removed from all encountered weak maps.
    /// The linked list of all encountered weak maps is destroyed.
    pub unsafe fn clear_weak_collections(&self) {
        let mut table = <Tagged<EphemeronHashTable>>::new();
        while self.local_weak_objects().ephemeron_hash_tables_local.pop(table.p()) {
            let range = table.iterate_entries();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let i = begin.deref();
                let key = cast::<HeapObject, Object, _, TaggedHeapObject>(
                    table.key_at::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(i),
                );
                if MarkingHelper::is_unmarked_and_not_always_live_non_atomic_marking_state(
                    self.heap,
                    self.non_atomic_marking_state,
                    key,
                ) {
                    table.remove_entry(i);
                }
                begin.inc();
            }
        }
    }

    /// Common implementation of the above two.
    pub unsafe fn clear_weak_references_heap_object_and_slot(
        &self,
        worklist: Ptr<WorklistLocal<HeapObjectAndSlot, 64>>,
        cleared_weak_ref: TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        let mut slot = HeapObjectAndSlot::new();
        while worklist.pop(slot.p()) {
            let mut value = TaggedHeapObject::new();
            // The slot could have been overwritten, so we have to treat it
            // as [Protected]MaybeObjectSlot.
            let location = CompressedMaybeObjectSlot::from_slot_base(slot.slot.base);
            if location.load().get_heap_object_if_weak_weak(value.p()) {
                // DCHECK(!is_weak_cell(value));
                // Values in RO space have already been filtered, but a non-RO value may
                // have been overwritten by a RO value since marking.
                if MarkingHelper::is_marked_or_always_live_non_atomic_marking_state(
                    self.heap,
                    self.non_atomic_marking_state,
                    value,
                ) {
                    // The value of the weak reference is alive.
                    Self::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(slot.heap_object, slot.slot, value);
                } else {
                    // DCHECK(MainMarkingVisitor::is_trivial_weak_reference_value(slot.heap_object, value));
                    // The value of the weak reference is non-live.
                    // This is a non-atomic store, which is fine as long as we only have a
                    // single clearing job.
                    location.store(TaggedUnion::from_tagged_union_2::<HeapObjectReference>(cleared_weak_ref));
                }
            }
        }
    }

    pub unsafe fn clear_weak_references_trusted_object_and_slot(
        &self,
        worklist: Ptr<WorklistLocal<TrustedObjectAndSlot, 64>>,
        cleared_weak_ref: TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        let mut slot = TrustedObjectAndSlot::new();
        while worklist.pop(slot.p()) {
            let mut value = TaggedHeapObject::new();
            // The slot could have been overwritten, so we have to treat it
            // as [Protected]MaybeObjectSlot.
            let location = slot.slot;
            if location.load().get_heap_object_if_weak_weak(value.p()) {
                // DCHECK(!is_weak_cell(value));
                // Values in RO space have already been filtered, but a non-RO value may
                // have been overwritten by a RO value since marking.
                if MarkingHelper::is_marked_or_always_live_non_atomic_marking_state(
                    self.heap,
                    self.non_atomic_marking_state,
                    value,
                ) {
                    // The value of the weak reference is alive.
                    Self::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(slot.heap_object, slot.slot, value);
                } else {
                    // DCHECK(MainMarkingVisitor::is_trivial_weak_reference_value(slot.heap_object, value));
                    // The value of the weak reference is non-live.
                    // This is a non-atomic store, which is fine as long as we only have a
                    // single clearing job.
                    location.store(TaggedUnion::from_tagged_union_2::<HeapObjectReference>(cleared_weak_ref));
                }
            }
        }
    }

    /// Goes through the list of encountered trivial weak references and clears
    /// those with dead values. This is performed in a parallel job. In short, a
    /// weak reference is considered trivial if its value does not require special
    /// weakness clearing.
    pub unsafe fn clear_trivial_weak_references(&self) {
        let cleared_weak_ref = TaggedUnion::<
            HeapObjectReference,
            TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
        >::from_tagged_cleared_weak_value(cleared_value());
        self.clear_weak_references_heap_object_and_slot(
            self.local_weak_objects().weak_references_trivial_local.p(),
            cleared_weak_ref,
        );
    }

    /// Same, but for trusted space.
    pub unsafe fn clear_trusted_weak_references(&self) {
        let cleared_weak_ref = TaggedUnion::<
            HeapObjectReference,
            TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
        >::from_tagged_cleared_weak_value(cleared_trusted_value());
        self.clear_weak_references_trusted_object_and_slot(
            self.local_weak_objects().weak_references_trusted_local.p(),
            cleared_weak_ref,
        );
    }

    /// Goes through the list of encountered non-trivial weak references with
    /// dead values. If the value is a dead map and the parent map transitions to
    /// the dead map via weak cell, then this function also clears the map
    /// transition.
    pub unsafe fn clear_non_trivial_weak_references(&self) {
        let mut slot = HeapObjectAndSlot::new();
        let cleared_weak_ref = TaggedUnion::<
            HeapObjectReference,
            TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
        >::from_tagged_cleared_weak_value(cleared_value());
        while self.local_weak_objects().weak_references_non_trivial_local.pop(slot.p()) {
            let mut value = TaggedHeapObject::new();
            // The slot could have been overwritten, so we have to treat it
            // as MaybeObjectSlot.
            let location = CompressedMaybeObjectSlot::from_slot_base(slot.slot.base);
            if location.deref().get_heap_object_if_weak_weak(value.p()) {
                rt::dcheck!(!is_weak_cell(value));
                // DCHECK(!MainMarkingVisitor::is_trivial_weak_reference_value(slot.heap_object, value));
                rt::dcheck!(!HeapLayout::in_read_only_space(value));
                // Values in RO space have already been filtered, but a non-RO value may
                // have been overwritten by a RO value since marking.
                if MarkingHelper::is_marked_or_always_live_non_atomic_marking_state(
                    self.heap,
                    self.non_atomic_marking_state,
                    value,
                ) {
                    // The value of the weak reference is alive.
                    Self::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(
                        slot.heap_object,
                        CompressedHeapObjectSlot::with_slot(location.base),
                        value,
                    );
                } else if !self.special_clear_map_slot(
                    slot.heap_object,
                    cast::<Map, HeapObject, _, _>(value),
                    slot.slot,
                ) {
                    slot.slot.store(cleared_weak_ref);
                }
            }
        }
    }

    /// Goes through the list of encountered JSWeakRefs and WeakCells and clears
    /// those with dead values.
    pub unsafe fn process_js_weak_refs(&self, delegate: Ptr<JobDelegate>) {
        let mut weak_ref = <Tagged<JSWeakRef>>::new();
        let isolate = self.heap.isolate();
        while self.local_weak_objects().js_weak_refs_local.pop(weak_ref.p()) {
            let target =
                cast::<HeapObject, Union3<Symbol, JSReceiver, Undefined>, _, TaggedHeapObject>(weak_ref.target());
            if MarkingHelper::is_unmarked_and_not_always_live_non_atomic_marking_state(
                self.heap,
                self.non_atomic_marking_state,
                target,
            ) {
                weak_ref.set_target(
                    TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
            } else {
                // The value of the JSWeakRef is alive.
                let slot = CompressedObjectSlot::from_tagged_impl(weak_ref.target.p().cast());
                Self::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(weak_ref.base, slot, target);
            }
        }
        let mut weak_cell = <Tagged<WeakCell>>::new();
        while self.local_weak_objects().weak_cells_local.pop(weak_cell.p()) {
            let gc_notify_updated_slot = ProcessJSWeakRefsClosure { _empty: 0 };
            let target =
                cast::<HeapObject, Union3<Symbol, JSReceiver, Undefined>, _, TaggedHeapObject>(weak_cell.target());
            if MarkingHelper::is_unmarked_and_not_always_live_non_atomic_marking_state(
                self.heap,
                self.non_atomic_marking_state,
                target,
            ) {
                rt::dcheck!(Object::can_be_held_weakly(TaggedObject::from_tagged_impl(target.base)));
                // The value of the WeakCell is dead.
                let finalization_registry =
                    cast::<JSFinalizationRegistry, JSFinalizationRegistry, _, Tagged<JSFinalizationRegistry>>(
                        weak_cell.finalization_registry(),
                    );
                if !finalization_registry.scheduled_for_cleanup() {
                    rt::temp!(t, function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>);
                    self.heap.enqueue_dirty_js_finalization_registry(
                        finalization_registry,
                        {
                            t.p().construct(gc_notify_updated_slot);
                            t.live()
                        },
                        WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC,
                    );
                }
                // We're modifying the pointers in WeakCell and JSFinalizationRegistry
                // during GC; thus we need to record the slots it writes. The normal write
                // barrier is not enough, since it's disabled before GC.
                weak_cell.nullify_process_js_weak_refs_closure(isolate, gc_notify_updated_slot);
            // DCHECK(finalization_registry->needs_cleanup());
            // DCHECK(finalization_registry->scheduled_for_cleanup());
            } else {
                // The value of the WeakCell is alive.
                let slot = CompressedObjectSlot::from_tagged_impl(weak_cell.target.p().cast());
                Self::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(
                    weak_cell.base,
                    slot,
                    cast::<HeapObject, Object, _, _>(slot.deref()),
                );
            }
            let unregister_token = weak_cell.unregister_token().base;
            if MarkingHelper::is_unmarked_and_not_always_live_non_atomic_marking_state(
                self.heap,
                self.non_atomic_marking_state,
                unregister_token,
            ) {
                rt::dcheck!(Object::can_be_held_weakly(TaggedObject::from_tagged_impl(unregister_token.base)));
                // The unregister token is dead. Remove any corresponding entries in the
                // key map. Multiple WeakCell with the same token will have all their
                // unregister_token field set to undefined when processing the first
                // WeakCell. Like above, we're modifying pointers during GC, so record the
                // slots.
                let finalization_registry =
                    cast::<JSFinalizationRegistry, JSFinalizationRegistry, _, Tagged<JSFinalizationRegistry>>(
                        weak_cell.finalization_registry(),
                    );
                finalization_registry.remove_unregister_token_process_js_weak_refs_closure(
                    unregister_token,
                    isolate,
                    RemoveUnregisterTokenMode::KeepMatchedCellsInRegistry,
                    gc_notify_updated_slot,
                    WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC,
                );
            } else {
                // The unregister_token is alive.
                let slot = CompressedObjectSlot::from_tagged_impl(weak_cell.unregister_token.p().cast());
                Self::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(
                    weak_cell.base,
                    slot,
                    cast::<HeapObject, Object, _, _>(slot.deref()),
                );
            }
        }
        self.heap.post_finalization_registry_cleanup_task_if_needed();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessJSWeakRefsClosure {
    pub _empty: u8,
}

impl ProcessJSWeakRefsClosure {
    #[inline]
    pub unsafe fn call(&self, object: TaggedHeapObject, slot: CompressedObjectSlot, target: TaggedHeapObject) {
        // Callers of `gc_notify_updated_slot` skip write barriers so this method
        // needs to cover old-to-new as well.
        MarkCompactCollector::record_slot::<_, { RecordYoungSlot::Yes as u8 }, true>(object, slot, target);
    }
}

impl MarkCompactCollector {
    pub unsafe fn should_record_reloc_slot(
        host: Tagged<InstructionStream>,
        rinfo: Ptr<RelocInfo>,
        target: TaggedHeapObject,
    ) -> bool {
        let source_chunk = MemoryChunk::from_heap_object(host);
        let target_chunk = MemoryChunk::from_heap_object_heap_object(target);
        target_chunk.is_evacuation_candidate() && !source_chunk.should_skip_evacuation_slot_recording()
    }

    pub unsafe fn process_reloc_info(
        host: Tagged<InstructionStream>,
        rinfo: Ptr<RelocInfo>,
        target: TaggedHeapObject,
    ) -> RecordRelocSlotInfo {
        let mut result = rt::room!(RecordRelocSlotInfo);
        let rmode = rinfo.rmode();
        let mut slot_type = SlotType::EmbeddedObjectFull;
        let addr: usize;
        if rinfo.is_in_constant_pool() {
            addr = rinfo.constant_pool_entry_address();
            if RelocInfo::is_code_target_mode(rmode) {
                slot_type = SlotType::ConstPoolCodeEntry;
            } else if RelocInfo::is_compressed_embedded_object(rmode) {
                slot_type = SlotType::ConstPoolEmbeddedObjectCompressed;
            } else {
                rt::dcheck!(RelocInfo::is_full_embedded_object(rmode));
                slot_type = SlotType::ConstPoolEmbeddedObjectFull;
            }
        } else {
            addr = rinfo.pc();
            if RelocInfo::is_code_target_mode(rmode) {
                slot_type = SlotType::CodeEntry;
            } else if RelocInfo::is_full_embedded_object(rmode) {
                slot_type = SlotType::EmbeddedObjectFull;
            } else {
                rt::dcheck!(RelocInfo::is_compressed_embedded_object(rmode));
                slot_type = SlotType::EmbeddedObjectCompressed;
            }
        }
        let source_chunk = MemoryChunk::from_heap_object(host);
        let source_page_metadata = sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(source_chunk.metadata());
        let offset = (*source_chunk).offset(addr);
        rt::dcheck!(offset < TypedSlots::MAX_OFFSET as usize);
        result.page_metadata = source_page_metadata;
        result.slot_type = slot_type;
        result.offset = offset as u32;
        result
    }

    pub unsafe fn record_reloc_slot(host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>, target: TaggedHeapObject) {
        if !Self::should_record_reloc_slot(host, rinfo, target) {
            return;
        }
        let info = Self::process_reloc_info(host, rinfo, target);
        // Access to TypeSlots need to be protected, since LocalHeaps might
        // publish code in the background thread.
        rt::scoped!(OptionalMutexGuard, opt_guard = OptionalMutexGuard::new());
        if V8_FLAGS.concurrent_sparkplug.to_value() {
            opt_guard.emplace(info.page_metadata.mutex());
        }
        RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::insert_typed(
            info.page_metadata,
            info.slot_type,
            info.offset,
        );
    }
}

/// MakeSlotValue for slots that cannot be weak.
/// Only STRONG reference type is accepted. Attempts to use WEAK reference type
/// will fail to compile due to missing template instantiation.
pub unsafe fn make_slot_value(heap_object: TaggedHeapObject) -> TaggedObject {
    TaggedObject::from_tagged_impl(heap_object.base)
}

/// MakeSlotValue for slots that can be weak.
pub unsafe fn make_slot_value_2(
    heap_object: TaggedHeapObject,
) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
    TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object(
        heap_object,
    )
}

pub unsafe fn make_slot_value_weak(
    heap_object: TaggedHeapObject,
) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
    TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object_weak(make_weak_heap_object(heap_object))
}

impl<T: Copy> MakeSlotValue<T, { HeapObjectReferenceType::STRONG as i32 }> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn make_slot_value(
        heap_object: Self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        make_slot_value_2(heap_object)
    }
}

impl<T: Copy> MakeSlotValue<T, { HeapObjectReferenceType::WEAK as i32 }> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn make_slot_value(
        heap_object: Self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        make_slot_value_weak(heap_object)
    }
}

pub trait MakeSlotValue<TSlot, const REFERENCE_TYPE: i32>: Sized {
    unsafe fn make_slot_value(
        heap_object: TaggedHeapObject,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;
}

#[inline]
pub unsafe fn update_slot_with_heap_obj<const REFERENCE_TYPE: i32>(
    cage_base: PtrComprCageBase,
    slot: CompressedMaybeObjectSlot,
    heap_obj: TaggedHeapObject,
) where
    TaggedHeapObject: MakeSlotValue<CompressedMaybeObjectSlot, REFERENCE_TYPE>,
{
    if HeapLayout::in_read_only_space(heap_obj) {
        return;
    }
    let map_word = heap_obj.map_word(RELAXED_LOAD);
    if !map_word.is_forwarding_address() {
        return;
    }
    // DCHECK_IMPLIES((!v8_flags.minor_ms && !Heap::in_from_page(heap_obj)),
    //     MarkCompactCollector::is_on_evacuation_candidate(heap_obj) || MemoryChunk::from_heap_object(heap_obj)
    //     ->metadata() ->evacuation_was_aborted());
    let target = <TaggedHeapObject as MakeSlotValue<CompressedMaybeObjectSlot, REFERENCE_TYPE>>::make_slot_value(
        map_word.to_forwarding_address(heap_obj),
    );
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.relaxed_store(target);
    // DCHECK_IMPLIES(!v8_flags.sticky_mark_bits, !Heap::in_from_page(target));
    // DCHECK(!MarkCompactCollector::is_on_evacuation_candidate(target));
}

#[inline]
pub unsafe fn update_slot_with_heap_obj_compressed_object_slot(
    cage_base: PtrComprCageBase,
    slot: CompressedObjectSlot,
    heap_obj: TaggedHeapObject,
) {
    if HeapLayout::in_read_only_space(heap_obj) {
        return;
    }
    let map_word = heap_obj.map_word(RELAXED_LOAD);
    if !map_word.is_forwarding_address() {
        return;
    }
    // DCHECK_IMPLIES((!v8_flags.minor_ms && !Heap::in_from_page(heap_obj)),
    //     MarkCompactCollector::is_on_evacuation_candidate(heap_obj) || MemoryChunk::from_heap_object(heap_obj)
    //     ->metadata() ->evacuation_was_aborted());
    let target = make_slot_value(map_word.to_forwarding_address(heap_obj));
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.relaxed_store(target);
    // DCHECK_IMPLIES(!v8_flags.sticky_mark_bits, !Heap::in_from_page(target));
    // DCHECK(!MarkCompactCollector::is_on_evacuation_candidate(target));
}

#[inline]
pub unsafe fn update_slot_with_heap_obj_full_maybe_object_slot<const REFERENCE_TYPE: i32>(
    cage_base: PtrComprCageBase,
    slot: FullMaybeObjectSlot,
    heap_obj: TaggedHeapObject,
) where
    TaggedHeapObject: MakeSlotValue<FullMaybeObjectSlot, REFERENCE_TYPE>,
{
    if HeapLayout::in_read_only_space(heap_obj) {
        return;
    }
    let map_word = heap_obj.map_word(RELAXED_LOAD);
    if !map_word.is_forwarding_address() {
        return;
    }
    // DCHECK_IMPLIES((!v8_flags.minor_ms && !Heap::in_from_page(heap_obj)),
    //     MarkCompactCollector::is_on_evacuation_candidate(heap_obj) || MemoryChunk::from_heap_object(heap_obj)
    //     ->metadata() ->evacuation_was_aborted());
    let target = <TaggedHeapObject as MakeSlotValue<FullMaybeObjectSlot, REFERENCE_TYPE>>::make_slot_value(
        map_word.to_forwarding_address(heap_obj),
    );
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.relaxed_store(target);
    // DCHECK_IMPLIES(!v8_flags.sticky_mark_bits, !Heap::in_from_page(target));
    // DCHECK(!MarkCompactCollector::is_on_evacuation_candidate(target));
}

#[inline]
pub unsafe fn update_slot_with_heap_obj_full_object_slot(
    cage_base: PtrComprCageBase,
    slot: FullObjectSlot,
    heap_obj: TaggedHeapObject,
) {
    if HeapLayout::in_read_only_space(heap_obj) {
        return;
    }
    let map_word = heap_obj.map_word(RELAXED_LOAD);
    if !map_word.is_forwarding_address() {
        return;
    }
    // DCHECK_IMPLIES((!v8_flags.minor_ms && !Heap::in_from_page(heap_obj)),
    //     MarkCompactCollector::is_on_evacuation_candidate(heap_obj) || MemoryChunk::from_heap_object(heap_obj)
    //     ->metadata() ->evacuation_was_aborted());
    let target = make_slot_value(map_word.to_forwarding_address(heap_obj));
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.relaxed_store(target);
    // DCHECK_IMPLIES(!v8_flags.sticky_mark_bits, !Heap::in_from_page(target));
    // DCHECK(!MarkCompactCollector::is_on_evacuation_candidate(target));
}

#[inline]
pub unsafe fn update_slot_with_heap_obj_protected_maybe_object_slot<const REFERENCE_TYPE: i32>(
    cage_base: PtrComprCageBase,
    slot: ProtectedMaybeObjectSlot,
    heap_obj: TaggedHeapObject,
) where
    TaggedHeapObject: MakeSlotValue<ProtectedMaybeObjectSlot, REFERENCE_TYPE>,
{
    if HeapLayout::in_read_only_space(heap_obj) {
        return;
    }
    let map_word = heap_obj.map_word(RELAXED_LOAD);
    if !map_word.is_forwarding_address() {
        return;
    }
    // DCHECK_IMPLIES((!v8_flags.minor_ms && !Heap::in_from_page(heap_obj)),
    //     MarkCompactCollector::is_on_evacuation_candidate(heap_obj) || MemoryChunk::from_heap_object(heap_obj)
    //     ->metadata() ->evacuation_was_aborted());
    let target = <TaggedHeapObject as MakeSlotValue<ProtectedMaybeObjectSlot, REFERENCE_TYPE>>::make_slot_value(
        map_word.to_forwarding_address(heap_obj),
    );
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.relaxed_store(target);
    // DCHECK_IMPLIES(!v8_flags.sticky_mark_bits, !Heap::in_from_page(target));
    // DCHECK(!MarkCompactCollector::is_on_evacuation_candidate(target));
}

#[inline]
pub unsafe fn update_slot_with_heap_obj_off_heap_compressed_object_slot<T: Copy>(
    cage_base: PtrComprCageBase,
    slot: OffHeapCompressedObjectSlot<T>,
    heap_obj: TaggedHeapObject,
) where
    T: CompressObject,
{
    if HeapLayout::in_read_only_space(heap_obj) {
        return;
    }
    let map_word = heap_obj.map_word(RELAXED_LOAD);
    if !map_word.is_forwarding_address() {
        return;
    }
    // DCHECK_IMPLIES((!v8_flags.minor_ms && !Heap::in_from_page(heap_obj)),
    //     MarkCompactCollector::is_on_evacuation_candidate(heap_obj) || MemoryChunk::from_heap_object(heap_obj)
    //     ->metadata() ->evacuation_was_aborted());
    let target = make_slot_value(map_word.to_forwarding_address(heap_obj));
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.relaxed_store(target);
    // DCHECK_IMPLIES(!v8_flags.sticky_mark_bits, !Heap::in_from_page(target));
    // DCHECK(!MarkCompactCollector::is_on_evacuation_candidate(target));
}

#[inline]
pub unsafe fn update_slot_with_heap_obj_write_protected_slot<T: Copy>(
    cage_base: PtrComprCageBase,
    slot: WriteProtectedSlot<T>,
    heap_obj: TaggedHeapObject,
) where
    WriteProtectedSlot<T>: RelaxedStore,
{
    if HeapLayout::in_read_only_space(heap_obj) {
        return;
    }
    let map_word = heap_obj.map_word(RELAXED_LOAD);
    if !map_word.is_forwarding_address() {
        return;
    }
    // DCHECK_IMPLIES((!v8_flags.minor_ms && !Heap::in_from_page(heap_obj)),
    //     MarkCompactCollector::is_on_evacuation_candidate(heap_obj) || MemoryChunk::from_heap_object(heap_obj)
    //     ->metadata() ->evacuation_was_aborted());
    let target = make_slot_value(map_word.to_forwarding_address(heap_obj));
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    <WriteProtectedSlot<T> as RelaxedStore>::relaxed_store(&slot, target);
    // DCHECK_IMPLIES(!v8_flags.sticky_mark_bits, !Heap::in_from_page(target));
    // DCHECK(!MarkCompactCollector::is_on_evacuation_candidate(target));
}

pub trait RelaxedStore: Sized {
    unsafe fn relaxed_store(&self, value: TaggedObject);
}

#[inline]
pub unsafe fn update_slot_compressed_maybe_object_slot(cage_base: PtrComprCageBase, slot: CompressedMaybeObjectSlot) {
    let obj = slot.relaxed_load(cage_base);
    let mut heap_obj = TaggedHeapObject::new();
    if obj.get_heap_object_if_weak_weak(heap_obj.p()) {
        update_slot_with_heap_obj::<{ HeapObjectReferenceType::WEAK as i32 }>(cage_base, slot, heap_obj);
        return;
    }
    if obj.get_heap_object_if_strong_weak(heap_obj.p()) {
        update_slot_with_heap_obj::<{ HeapObjectReferenceType::STRONG as i32 }>(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn update_slot_full_maybe_object_slot(cage_base: PtrComprCageBase, slot: FullMaybeObjectSlot) {
    let obj = slot.relaxed_load_with_cage_base(cage_base);
    let mut heap_obj = TaggedHeapObject::new();
    if obj.get_heap_object_if_weak_weak(heap_obj.p()) {
        update_slot_with_heap_obj_full_maybe_object_slot::<{ HeapObjectReferenceType::WEAK as i32 }>(
            cage_base, slot, heap_obj,
        );
        return;
    }
    if obj.get_heap_object_if_strong_weak(heap_obj.p()) {
        update_slot_with_heap_obj_full_maybe_object_slot::<{ HeapObjectReferenceType::STRONG as i32 }>(
            cage_base, slot, heap_obj,
        );
    }
}

#[inline]
pub unsafe fn update_slot_protected_maybe_object_slot(cage_base: PtrComprCageBase, slot: ProtectedMaybeObjectSlot) {
    let obj = slot.relaxed_load_with_cage_base(cage_base);
    let mut heap_obj = TaggedHeapObject::new();
    if obj.get_heap_object_if_weak_weak(heap_obj.p()) {
        update_slot_with_heap_obj_protected_maybe_object_slot::<{ HeapObjectReferenceType::WEAK as i32 }>(
            cage_base, slot, heap_obj,
        );
        return;
    }
    if obj.get_heap_object_if_strong_weak(heap_obj.p()) {
        update_slot_with_heap_obj_protected_maybe_object_slot::<{ HeapObjectReferenceType::STRONG as i32 }>(
            cage_base, slot, heap_obj,
        );
    }
}

#[inline]
pub unsafe fn update_slot_compressed_object_slot(
    cage_base: PtrComprCageBase,
    slot: WriteProtectedSlot<CompressedObjectSlot>,
) {
    let obj = slot.relaxed_load(cage_base);
    let mut heap_obj = TaggedHeapObject::new();
    if obj.get_heap_object_if_strong_strong(heap_obj.p()) {
        update_slot_with_heap_obj_write_protected_slot(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn update_old_to_shared_slot_compressed_maybe_object_slot(
    cage_base: PtrComprCageBase,
    slot: CompressedMaybeObjectSlot,
) -> SlotCallbackResult {
    let obj = slot.relaxed_load(cage_base);
    let mut heap_obj = TaggedHeapObject::new();
    if obj.get_heap_object_if_weak_weak(heap_obj.p()) {
        update_slot_with_heap_obj::<{ HeapObjectReferenceType::WEAK as i32 }>(cage_base, slot, heap_obj);
        return if HeapLayout::in_writable_shared_space(heap_obj) {
            SlotCallbackResult::KEEP_SLOT
        } else {
            SlotCallbackResult::REMOVE_SLOT
        };
    }
    if obj.get_heap_object_if_strong_weak(heap_obj.p()) {
        update_slot_with_heap_obj::<{ HeapObjectReferenceType::STRONG as i32 }>(cage_base, slot, heap_obj);
        return if HeapLayout::in_writable_shared_space(heap_obj) {
            SlotCallbackResult::KEEP_SLOT
        } else {
            SlotCallbackResult::REMOVE_SLOT
        };
    }
    SlotCallbackResult::REMOVE_SLOT
}

#[inline]
pub unsafe fn update_old_to_shared_slot_protected_pointer_slot(
    cage_base: PtrComprCageBase,
    slot: ProtectedPointerSlot,
) -> SlotCallbackResult {
    let obj = slot.base.relaxed_load_with_cage_base(cage_base);
    let mut heap_obj = TaggedHeapObject::new();
    if obj.get_heap_object_if_strong_strong(heap_obj.p()) {
        update_slot_with_heap_obj_off_heap_compressed_object_slot(cage_base, slot, heap_obj);
        return if HeapLayout::in_writable_shared_space(heap_obj) {
            SlotCallbackResult::KEEP_SLOT
        } else {
            SlotCallbackResult::REMOVE_SLOT
        };
    }
    SlotCallbackResult::REMOVE_SLOT
}

#[inline]
pub unsafe fn update_strong_slot_compressed_object_slot(cage_base: PtrComprCageBase, slot: CompressedObjectSlot) {
    let obj = slot.relaxed_load_with_cage_base(cage_base);
    // DCHECK(!HAS_WEAK_HEAP_OBJECT_TAG(obj.ptr()));
    let mut heap_obj = TaggedHeapObject::new();
    if obj.get_heap_object_with_result_strong(heap_obj.p()) {
        update_slot_with_heap_obj_compressed_object_slot(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn update_strong_slot_full_maybe_object_slot(cage_base: PtrComprCageBase, slot: FullMaybeObjectSlot) {
    let obj = slot.relaxed_load_with_cage_base(cage_base);
    // DCHECK(!HAS_WEAK_HEAP_OBJECT_TAG(obj.ptr()));
    let mut heap_obj = TaggedHeapObject::new();
    if obj.get_heap_object_with_result_weak(heap_obj.p()) {
        update_slot_with_heap_obj_full_maybe_object_slot::<{ HeapObjectReferenceType::STRONG as i32 }>(
            cage_base, slot, heap_obj,
        );
    }
}

#[inline]
pub unsafe fn update_strong_slot_full_object_slot(cage_base: PtrComprCageBase, slot: FullObjectSlot) {
    let obj = slot.relaxed_load_with_cage_base(cage_base);
    // DCHECK(!HAS_WEAK_HEAP_OBJECT_TAG(obj.ptr()));
    let mut heap_obj = TaggedHeapObject::new();
    if obj.get_heap_object_with_result_strong(heap_obj.p()) {
        update_slot_with_heap_obj_full_object_slot(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn update_strong_slot_off_heap_object_slot(cage_base: PtrComprCageBase, slot: OffHeapObjectSlot) {
    let obj = slot.base.relaxed_load_with_cage_base(cage_base);
    // DCHECK(!HAS_WEAK_HEAP_OBJECT_TAG(obj.ptr()));
    let mut heap_obj = TaggedHeapObject::new();
    if obj.get_heap_object_with_result_strong(heap_obj.p()) {
        update_slot_with_heap_obj_off_heap_compressed_object_slot(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn update_strong_slot_protected_pointer_slot(
    cage_base: PtrComprCageBase,
    slot: WriteProtectedSlot<ProtectedPointerSlot>,
) {
    let obj = slot.relaxed_load(cage_base);
    // DCHECK(!HAS_WEAK_HEAP_OBJECT_TAG(obj.ptr()));
    let mut heap_obj = TaggedHeapObject::new();
    if obj.get_heap_object_with_result_strong(heap_obj.p()) {
        update_slot_with_heap_obj_write_protected_slot(cage_base, slot, heap_obj);
    }
}

rt::forward!(PtrComprCageBase as UpdateStrongSlot<FullObjectSlot>: update_strong_slot(cage_base: Self, slot: FullObjectSlot) = update_strong_slot_full_object_slot);
rt::forward!(PtrComprCageBase as UpdateStrongSlot<OffHeapObjectSlot>: update_strong_slot(cage_base: Self, slot: OffHeapObjectSlot) = update_strong_slot_off_heap_object_slot);

#[inline]
pub unsafe fn update_strong_old_to_shared_slot(
    cage_base: PtrComprCageBase,
    slot: FullMaybeObjectSlot,
) -> SlotCallbackResult {
    let obj = slot.relaxed_load_with_cage_base(cage_base);
    // DCHECK(!HAS_WEAK_HEAP_OBJECT_TAG(obj.ptr()));
    let mut heap_obj = TaggedHeapObject::new();
    if obj.get_heap_object_with_result_weak(heap_obj.p()) {
        update_slot_with_heap_obj_full_maybe_object_slot::<{ HeapObjectReferenceType::STRONG as i32 }>(
            cage_base, slot, heap_obj,
        );
        return if HeapLayout::in_writable_shared_space(heap_obj) {
            SlotCallbackResult::KEEP_SLOT
        } else {
            SlotCallbackResult::REMOVE_SLOT
        };
    }
    SlotCallbackResult::REMOVE_SLOT
}

#[inline]
pub unsafe fn update_strong_code_slot(
    isolate: IsolateForSandbox,
    cage_base: PtrComprCageBase,
    code_cage_base: PtrComprCageBase,
    slot: InstructionStreamSlot,
) {
    let obj = slot.base.relaxed_load_with_cage_base(code_cage_base);
    // DCHECK(!HAS_WEAK_HEAP_OBJECT_TAG(obj.ptr()));
    let mut heap_obj = TaggedHeapObject::new();
    if obj.get_heap_object_with_result_strong(heap_obj.p()) {
        update_slot_with_heap_obj_off_heap_compressed_object_slot(cage_base, slot, heap_obj);
        let code = trusted_cast::<Code, HeapObject, _, Tagged<Code>>(HeapObject::from_address(
            slot.base.base.address().wrapping_sub(Code::INSTRUCTION_STREAM_OFFSET as usize),
        ));
        let instruction_stream = code.instruction_stream();
        code.update_instruction_start(isolate, instruction_stream);
    }
}

/// Visitor for updating root pointers and to-space pointers.
/// It does not expect to encounter pointers to dead objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointersUpdatingVisitor {
    pub base_object_visitor_with_cage_bases: ObjectVisitorWithCageBases,
    pub base_root_visitor: RootVisitor,
    pub isolate: IsolateForSandbox,
}

rt::derives!(PointersUpdatingVisitor, base_object_visitor_with_cage_bases: ObjectVisitorWithCageBases);

impl PointersUpdatingVisitor {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.base_root_visitor.destroy();
        ObjectVisitorWithCageBases::destroy(self);
    }

    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>) -> Self {
        let mut this = Self {
            base_object_visitor_with_cage_bases: ObjectVisitorWithCageBases::from_heap(heap),
            base_root_visitor: RootVisitor::new(),
            isolate: IsolateForSandbox::from_isolate(heap.isolate()),
        };
        this.vptr = Ptr::new(rt::table!(POINTERS_UPDATING_VISITOR_VTABLE));
        this.base_root_visitor.vptr = Ptr::new(rt::table!(POINTERS_UPDATING_VISITOR_VTABLE, 1));
        this
    }

    #[inline]
    pub unsafe fn visit_pointer(&self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        Self::update_strong_slot_internal(self.cage_base(), p);
    }

    #[inline]
    pub unsafe fn visit_pointer_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        Self::update_slot_internal(self.cage_base(), p);
    }

    #[inline]
    pub unsafe fn visit_pointers(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let p = start;
        while p.lt(end.base) {
            Self::update_strong_slot_internal(self.cage_base(), p);
            p.inc::<{ SLOT_DATA_SIZE_U32 }>();
        }
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let p = start;
        while p.lt(end.base) {
            Self::update_slot_internal(self.cage_base(), p);
            p.inc::<{ SLOT_DATA_SIZE_U32 }>();
        }
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(&self, host: Tagged<Code>, slot: InstructionStreamSlot) {
        update_strong_code_slot(self.isolate, self.cage_base(), self.code_cage_base(), slot);
    }

    #[inline]
    pub unsafe fn visit_root_pointer(&self, root: Root, description: Ptr<i8>, p: FullObjectSlot) {
        // DCHECK(!MapWord::IsPacked(p.relaxed_load().ptr()));
        self.update_root_slot_internal(self.cage_base(), p);
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let p = start;
        while p.lt(end.base) {
            self.update_root_slot_internal(self.cage_base(), p);
            p.inc::<{ SLOT_DATA_SIZE_USIZE }>();
        }
    }

    #[inline]
    pub unsafe fn visit_compressed_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        let p = start;
        while p.base.base.lt(end.base.base) {
            self.update_root_slot_internal(self.cage_base(), p);
            SlotBase::<OffHeapObjectSlot, u32, 4>::inc::<{ SLOT_DATA_SIZE_U32 }>(&p);
        }
    }

    #[inline]
    pub unsafe fn visit_code_target(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        // This visitor nevers visits code objects.
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_embedded_pointer(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        // This visitor nevers visits code objects.
        unreachable!()
    }

    #[inline]
    pub unsafe fn update_root_slot_internal<TSlot: Copy>(&self, cage_base: PtrComprCageBase, slot: TSlot)
    where
        PtrComprCageBase: UpdateStrongSlot<TSlot>,
    {
        <PtrComprCageBase as UpdateStrongSlot<TSlot>>::update_strong_slot(cage_base, slot);
    }

    #[inline]
    pub unsafe fn update_strong_slot_internal(cage_base: PtrComprCageBase, slot: CompressedObjectSlot) {
        update_strong_slot_compressed_object_slot(cage_base, slot);
    }

    #[inline]
    pub unsafe fn update_slot_internal(cage_base: PtrComprCageBase, slot: CompressedMaybeObjectSlot) {
        update_slot_compressed_maybe_object_slot(cage_base, slot);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointersUpdatingVisitorVtable {
    pub destroy: unsafe fn(*mut PointersUpdatingVisitor),
    pub delete: unsafe fn(*mut PointersUpdatingVisitor),
    pub visit_pointers: unsafe fn(*mut PointersUpdatingVisitor, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut PointersUpdatingVisitor, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut PointersUpdatingVisitor, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut PointersUpdatingVisitor, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut PointersUpdatingVisitor, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut PointersUpdatingVisitor, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut PointersUpdatingVisitor, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut PointersUpdatingVisitor, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut PointersUpdatingVisitor, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut PointersUpdatingVisitor, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut PointersUpdatingVisitor, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut PointersUpdatingVisitor, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut PointersUpdatingVisitor, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut PointersUpdatingVisitor, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut PointersUpdatingVisitor, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut PointersUpdatingVisitor, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut PointersUpdatingVisitor, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut PointersUpdatingVisitor, usize, usize),
    pub visit_trusted_pointer_table_entry: unsafe fn(*mut PointersUpdatingVisitor, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut PointersUpdatingVisitor, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut PointersUpdatingVisitor, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut PointersUpdatingVisitor, usize),
    pub visit_root_pointer: unsafe fn(*mut PointersUpdatingVisitor, i32, *const i8, usize),
    pub visit_root_pointers: unsafe fn(*mut PointersUpdatingVisitor, i32, *const i8, usize, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut PointersUpdatingVisitor, i32, *const i8, usize, usize),
}

pub static POINTERS_UPDATING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<PointersUpdatingVisitorVtable>,
    rt::VTable<RootVisitorVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PointersUpdatingVisitorVtable {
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
                (*p0).visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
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
            visit_code_target: |p0, p1, p2| unsafe { (*p0).visit_code_target(rt::same_bytes(p1), Ptr::new(p2)) },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                (*p0).visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2))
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
                Ptr::new(p0 as *mut ObjectVisitor).visit_external_pointer(rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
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
                Ptr::new(p0 as *mut ObjectVisitor).visit_map_pointer(rt::same_bytes(p1))
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                (*p0).visit_root_pointer(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3))
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                (*p0).visit_root_pointers(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3), rt::same_bytes(p4))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                (*p0).visit_compressed_root_pointers(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(PointersUpdatingVisitor, base_root_visitor) as isize),
        type_info: ptr::null(),
        slots: RootVisitorVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(PointersUpdatingVisitor, base_root_visitor))
                    .cast::<PointersUpdatingVisitor>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(PointersUpdatingVisitor, base_root_visitor))
                    .cast::<PointersUpdatingVisitor>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(PointersUpdatingVisitor, base_root_visitor))
                        .cast::<rt::c_void>(),
                );
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(PointersUpdatingVisitor, base_root_visitor))
                    .cast::<PointersUpdatingVisitor>()
                    .visit_root_pointers(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3), rt::same_bytes(p4))
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(PointersUpdatingVisitor, base_root_visitor))
                    .cast::<PointersUpdatingVisitor>()
                    .visit_root_pointer(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(PointersUpdatingVisitor, base_root_visitor))
                    .cast::<PointersUpdatingVisitor>()
                    .visit_compressed_root_pointers(
                        Root::from_raw(p1),
                        Ptr::new(p2),
                        rt::same_bytes(p3),
                        rt::same_bytes(p4),
                    )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                (*p0).visit_running_code(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { (*p0).synchronize(SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { (*p0).collector() as i32 },
        },
    },
));

pub trait UpdateStrongSlot<TSlot>: Sized {
    unsafe fn update_strong_slot(cage_base: PtrComprCageBase, slot: TSlot);
}

pub unsafe fn update_reference_in_external_string_table_entry(heap: Ptr<Heap>, p: FullObjectSlot) -> Tagged<String> {
    let old_string = cast::<HeapObject, Object, _, TaggedHeapObject>(p.deref());
    let map_word = old_string.map_word(RELAXED_LOAD);
    if map_word.is_forwarding_address() {
        let new_string = cast::<String, HeapObject, _, Tagged<String>>(map_word.to_forwarding_address(old_string));
        return new_string;
    }
    cast::<String, Object, _, _>(p.deref())
}

pub unsafe fn update_reference_in_external_string_table_entry_plain(p0: *mut Heap, p1: usize) -> Tagged<String> {
    update_reference_in_external_string_table_entry(Ptr::new(p0), rt::same_bytes(p1))
}

impl MarkCompactCollector {
    pub unsafe fn evacuate_prologue(&self) {
        // New space.
        let new_space = self.heap.new_space();
        if !new_space.is_null() {
            // DCHECK(new_space_evacuation_pages.empty());
            copy_if(
                new_space.begin(),
                new_space.end(),
                back_inserter(self.new_space_evacuation_pages.p()),
                |p: Ptr<NormalPage>| p.live_bytes() > 0,
            );
            if !V8_FLAGS.minor_ms.to_value() {
                SemiSpaceNewSpace::from(new_space).swap_semi_spaces();
            }
        }
        // Large new space.
        let new_lo_space = self.heap.new_lo_space();
        if !new_lo_space.is_null() {
            new_lo_space.flip();
        }
        // Old space.
        // DCHECK(old_space_evacuation_pages.empty());
        self.old_space_evacuation_pages.assign_move(self.evacuation_candidates.p());
        self.evacuation_candidates.clear();
        // DCHECK(evacuation_candidates.empty());
    }

    pub unsafe fn evacuate_epilogue(&self) {
        self.aborted_evacuation_candidates_due_to_oom.clear();
        self.aborted_evacuation_candidates_due_to_flags.clear();
        raw_hash_set_2::<FlatHashSetPolicy<Ptr<NormalPage>>>::clear::<true, 8, 8>(
            &self.aborted_evacuation_candidates_due_to_running_code,
        );
        // New space.
        // DCHECK_EQ(0, heap->new_space()->Size());
        if !self.heap.new_space().is_null() {}
        for p in
            rt::values(self.new_space_evacuation_pages.begin_mut().__i, self.new_space_evacuation_pages.end_mut().__i)
        {
            if p.evacuation_was_aborted() {
                // Page evacuation was aborted. Promote the page in-place to old space and
                // sweep it.
                // DCHECK(v8_flags.page_promotion_on_evacuation_failure);
                rt::dcheck!(!BasePage::will_be_promoted(&*p));
                rt::dcheck!(matches!(BasePage::owner_identity(&*p), AllocationSpace::NEW_SPACE));
                EvacuateNewToOldSpacePageVisitor::move_(p);
                // Move() sets will_be_promoted(), so we will enter the branch below to
                // clear the flag and add the page to the sweeper.
                rt::dcheck!(BasePage::will_be_promoted(&*p));
                self.heap.old_space().decrease_allocated_bytes(p.allocated_bytes(), p);
                self.heap.increment_promoted_objects_size(p.live_bytes());
                self.heap.increment_young_survivors_counter(p.live_bytes());
            }
            if p.will_be_promoted() {
                p.set_will_be_promoted(false);
                rt::dcheck!(matches!(BasePage::owner_identity(&*p), AllocationSpace::OLD_SPACE));
                self.sweeper.add_page(AllocationSpace::OLD_SPACE, p);
            } else if V8_FLAGS.minor_ms.to_value() {
                // Sweep non-promoted pages to add them back to the free list.
                rt::dcheck!(matches!(BasePage::owner_identity(&*p), AllocationSpace::NEW_SPACE));
                rt::dcheck!(0 == MutablePage::live_bytes(&*p));
                rt::dcheck!(MutablePage::sweeping_done(&*p));
                let space = self.heap.paged_new_space();
                if space.should_release_empty_page() {
                    self.release_page(space.paged_space_mut().cast(), p);
                } else {
                    self.sweeper.sweep_empty_new_space_page(p);
                }
            }
        }
        self.new_space_evacuation_pages.clear();
        for p in rt::values(self.promoted_large_pages.begin_mut().__i, self.promoted_large_pages.end_mut().__i) {
            rt::dcheck!(BasePage::will_be_promoted(&*p));
            p.set_will_be_promoted(false);
            let object = p.get_object();
            if !FlagValues::STICKY_MARK_BITS.to_value() {
                Ptr::to(&mut MarkBit::from(self.heap.isolate(), object)).clear();
                p.set_live_bytes(0);
            }
            p.marking_progress_tracker().reset_if_enabled();
        }
        self.promoted_large_pages.clear();
        // Release evacuation candidates that were successfully processed and re-add
        // aborted pages to the sweeper.
        for page in
            rt::values(self.old_space_evacuation_pages.begin_mut().__i, self.old_space_evacuation_pages.end_mut().__i)
        {
            rt::dcheck!(BasePage::is_evacuation_candidate(&*page));
            if page.evacuation_was_aborted() {
                // Fix up page flags and re-add aborted pages back to the sweeper.
                page.clear_evacuation_candidate();
                self.sweeper.add_page(page.owner_identity(), page);
            } else {
                // No need to fix up the flags as the page will be released here.
                page.set_live_bytes(0);
                check!(page.sweeping_done(), c"page->SweepingDone()");
                self.release_page(page.owner().cast(), page);
            }
        }
        self.old_space_evacuation_pages.clear();
        self.m().compacting = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Evacuator {
    pub heap: Ptr<Heap>,
    /// Locally cached collector data.
    pub local_allocator: EvacuationAllocator,
    pub record_visitor: RecordMigratedSlotVisitor,
    /// Visitors for the corresponding spaces.
    pub new_space_visitor: EvacuateNewSpaceVisitor,
    pub new_to_old_page_visitor: EvacuateNewToOldSpacePageVisitor,
    pub old_space_visitor: EvacuateOldSpaceVisitor,
    /// Book keeping info.
    pub duration: f64,
    pub bytes_compacted: isize,
}

impl Evacuator {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.old_space_visitor.destroy();
        self.new_to_old_page_visitor.destroy();
        self.new_space_visitor.destroy();
        self.record_visitor.destroy();
        self.local_allocator.destroy();
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EvacuationMode {
    ObjectsNewToOld,
    PageNewToOld,
    ObjectsOldToOld,
}

impl Evacuator {
    #[inline]
    pub unsafe fn compute_evacuation_mode(metadata: Ptr<MutablePage>) -> EvacuationMode {
        // Note: The order of checks is important in this function.
        if metadata.will_be_promoted() {
            return EvacuationMode::PageNewToOld;
        }
        if matches!(metadata.owner_identity(), AllocationSpace::NEW_SPACE) {
            return EvacuationMode::ObjectsNewToOld;
        }
        rt::dcheck!(BasePage::is_evacuation_candidate(&*metadata));
        EvacuationMode::ObjectsOldToOld
    }

    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        self.m().heap = heap;
        self.local_allocator.construct(self.heap, CompactionSpaceKind::CompactionSpaceForMarkCompact);
        self.m().record_visitor = RecordMigratedSlotVisitor::new(self.heap);
        self.new_space_visitor.construct(self.heap, self.local_allocator.p(), self.record_visitor.p());
        self.m().new_to_old_page_visitor = EvacuateNewToOldSpacePageVisitor::new(self.heap, self.record_visitor.p());
        self.m().old_space_visitor =
            EvacuateOldSpaceVisitor::new(self.heap, self.local_allocator.p(), self.record_visitor.p());
        self.m().duration = 0.0;
        self.m().bytes_compacted = 0;
    }

    #[inline]
    pub unsafe fn add_observer(&self, observer: Ptr<MigrationObserver>) {
        self.new_space_visitor.add_observer(observer);
        self.old_space_visitor.add_observer(observer);
    }

    #[inline]
    pub unsafe fn report_compaction_progress(&self, duration: f64, bytes_compacted: isize) {
        self.m().duration += duration;
        self.m().bytes_compacted = self.bytes_compacted.wrapping_add(bytes_compacted);
    }

    pub unsafe fn evacuate_page(&self, page: Ptr<MutablePage>) {
        rt::dcheck!(page.sweeping_done());
        let saved_live_bytes = page.live_bytes() as isize;
        let mut evacuation_time: f64 = 0.0;
        let success: bool = {
            let _timed_scope = rt::scoped(TimedScope::new(evacuation_time.p()));
            self.raw_evacuate_page(page)
        };
        self.report_compaction_progress(evacuation_time, saved_live_bytes);
        if V8_FLAGS.trace_evacuation.to_value() {
            let chunk = page.chunk_mut();
            print_isolate(self.heap.isolate().cast(), c"evacuation[%p]: page=%p new_space=%d page_evacuation=%d executable=%d can_promote=%d live_bytes=%ld time=%f success=%d\n".p(), rt::va!(self.p().cast::<rt::c_void>(), page.cast::<rt::c_void>(), chunk.in_new_space() as i32, page.will_be_promoted() as i32, page.is_executable() as i32, if !self.heap.new_space().is_null() && chunk.in_new_space() { self.heap.new_space().is_promotion_candidate(page) } else { false } as i32, saved_live_bytes, evacuation_time, success as i32));
        }
    }

    /// Merge back locally cached info sequentially. Note that this method needs
    /// to be called from the main thread.
    pub unsafe fn finalize(&self) {
        self.local_allocator.finalize();
        self.heap.tracer().add_compaction_event(self.duration, self.bytes_compacted as usize);
        self.heap.increment_promoted_objects_size(
            self.new_space_visitor.promoted_size().wrapping_add(self.new_to_old_page_visitor.moved_bytes()) as usize,
        );
        self.heap.increment_young_survivors_counter(
            self.new_space_visitor.promoted_size().wrapping_add(self.new_to_old_page_visitor.moved_bytes()) as usize,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveObjectVisitor {
    pub _empty: u8,
}

impl LiveObjectVisitor {
    /// Visits marked objects using `bool Visitor::Visit(HeapObject object, size_t
    /// size)` as long as the return value is true.
    ///
    /// Returns whether all objects were successfully visited. Upon returning
    /// false, also sets `failed_object` to the object for which the visitor
    /// returned false.
    pub unsafe fn visit_marked_objects_evacuate_new_space_visitor(
        page: Ptr<NormalPage>,
        visitor: Ptr<EvacuateNewSpaceVisitor>,
        failed_object: Ptr<TaggedHeapObject>,
    ) -> bool {
        let range = LiveObjectRange::<{ ConcurrencyMode::Synchronous as u8 }>::new(page);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pair { first: object, second: size } = begin.deref();
            if !visitor.visit(object, size) {
                *failed_object.m() = object;
                return false;
            }
            begin.inc();
        }
        true
    }

    pub unsafe fn visit_marked_objects_evacuate_old_space_visitor(
        page: Ptr<NormalPage>,
        visitor: Ptr<EvacuateOldSpaceVisitor>,
        failed_object: Ptr<TaggedHeapObject>,
    ) -> bool {
        let range = LiveObjectRange::<{ ConcurrencyMode::Synchronous as u8 }>::new(page);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pair { first: object, second: size } = begin.deref();
            if !visitor.visit(object, size) {
                *failed_object.m() = object;
                return false;
            }
            begin.inc();
        }
        true
    }

    /// Visits marked objects using `bool Visitor::Visit(HeapObject object, size_t
    /// size)` as long as the return value is true. Assumes that the return value
    /// is always true (success).
    pub unsafe fn visit_marked_objects_no_fail_evacuate_new_to_old_space_page_visitor(
        page: Ptr<NormalPage>,
        visitor: Ptr<EvacuateNewToOldSpacePageVisitor>,
    ) {
        let range = LiveObjectRange::<{ ConcurrencyMode::Synchronous as u8 }>::new(page);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pair { first: object, second: size } = begin.deref();
            visitor.visit(object, size);
            // DCHECK(success);
            begin.inc();
        }
    }

    pub unsafe fn visit_marked_objects_no_fail_evacuate_record_only_visitor(
        page: Ptr<NormalPage>,
        visitor: Ptr<EvacuateRecordOnlyVisitor>,
    ) {
        let range = LiveObjectRange::<{ ConcurrencyMode::Synchronous as u8 }>::new(page);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pair { first: object, second: size } = begin.deref();
            visitor.visit(object, size);
            // DCHECK(success);
            begin.inc();
        }
    }
}

impl Evacuator {
    /// |saved_live_bytes| returns the live bytes of the page that was processed.
    pub unsafe fn raw_evacuate_page(&self, page: Ptr<MutablePage>) -> bool {
        let evacuation_mode = Self::compute_evacuation_mode(page);
        match evacuation_mode {
            EvacuationMode::ObjectsNewToOld => {
                let mut failed_object = TaggedHeapObject::new();
                if LiveObjectVisitor::visit_marked_objects_evacuate_new_space_visitor(
                    sbx_cast_ptr::<NormalPage, _, CastTraitsNormalPage>(page),
                    self.new_space_visitor.p(),
                    failed_object.p(),
                ) {
                    page.clear_liveness();
                } else {
                    // Aborted compaction page. Actual processing happens on the main
                    // thread for simplicity reasons.
                    self.heap.mark_compact_collector().report_aborted_evacuation_candidate_due_to_oom(
                        failed_object.address(),
                        sbx_cast_ptr::<NormalPage, _, CastTraitsNormalPage>(page),
                    );
                    return false;
                }
            }
            EvacuationMode::PageNewToOld => {
                if page.is_large() {
                    let object = sbx_cast_ptr::<LargePage, _, CastTraitsLargePage>(page).get_object();
                    self.new_to_old_page_visitor.visit(object, SafeHeapObjectSize::new(object.size() as u32));
                // DCHECK(success);
                } else {
                    LiveObjectVisitor::visit_marked_objects_no_fail_evacuate_new_to_old_space_page_visitor(
                        sbx_cast_ptr::<NormalPage, _, CastTraitsNormalPage>(page),
                        self.new_to_old_page_visitor.p(),
                    );
                }
                self.new_to_old_page_visitor.account_moved_bytes(page.live_bytes() as isize);
            }
            EvacuationMode::ObjectsOldToOld => {
                let mut failed_object = TaggedHeapObject::new();
                if LiveObjectVisitor::visit_marked_objects_evacuate_old_space_visitor(
                    sbx_cast_ptr::<NormalPage, _, CastTraitsNormalPage>(page),
                    self.old_space_visitor.p(),
                    failed_object.p(),
                ) {
                    page.clear_liveness();
                } else {
                    // Aborted compaction page. Actual processing happens on the main
                    // thread for simplicity reasons.
                    self.heap
                        .mark_compact_collector()
                        .report_aborted_evacuation_candidate_due_to_oom(failed_object.address(), page.cast());
                    return false;
                }
            }
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageEvacuationJob {
    pub base: JobTask,
    pub collector: Ptr<MarkCompactCollector>,
    pub evacuators: Ptr<VectorEvacuator>,
    pub evacuation_items: VectorParallelWorkItem,
    pub remaining_evacuation_items: atomic<usize, __atomic_base<usize>>,
    pub generator: IndexGenerator,
    pub tracer: Ptr<GCTracer>,
    pub trace_id: usize,
}

rt::derives!(PageEvacuationJob, base: JobTask);

impl PageEvacuationJob {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PageEvacuationJobVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PAGE_EVACUATION_JOB_VTABLE));
        self.generator.destroy();
        self.evacuation_items.destroy();
        JobTask::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        collector: Ptr<MarkCompactCollector>,
        evacuators: Ptr<VectorEvacuator>,
        evacuation_items: Ptr<VectorParallelWorkItem>,
    ) {
        *self.p().cast::<JobTask>().m() = JobTask::new();
        self.m().vptr = Ptr::new(rt::table!(PAGE_EVACUATION_JOB_VTABLE));
        self.m().collector = collector;
        self.m().evacuators = evacuators;
        self.m().evacuation_items = VectorParallelWorkItem::new_move(evacuation_items);
        self.m().remaining_evacuation_items =
            atomic::<usize, __atomic_base<usize>>::from_value(self.evacuation_items.size());
        self.generator.construct(self.evacuation_items.size());
        self.m().tracer = isolate.heap_mut().tracer();
        self.m().trace_id = self.p().raw() as usize ^ self.tracer.current_epoch() as usize;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.collector.heap_mut().isolate()));
        let evacuator = self.evacuators.index_mut(delegate.get_task_id() as usize).get();
        if delegate.is_joining_thread() {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_COPY_PARALLEL);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_COPY_PARALLEL);
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.tracer,
                ScopeId::MC_EVACUATE_COPY_PARALLEL,
                ThreadKind::Main,
            ));
            self.process_items(delegate, evacuator);
        } else {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                self.tracer,
                ScopeId::MC_BACKGROUND_EVACUATE_COPY,
                ThreadKind::Background,
            ));
            self.process_items(delegate, evacuator);
        }
    }

    #[inline]
    pub unsafe fn process_items(&self, delegate: Ptr<JobDelegate>, evacuator: Ptr<Evacuator>) {
        while self.remaining_evacuation_items.load(MEMORY_ORDER_RELAXED) > 0 {
            let index = self.generator.get_next();
            if !index.to_bool() {
                return;
            }
            let mut i = *index.deref_mut();
            while i < self.evacuation_items.size() {
                let work_item = self.evacuation_items.index_mut(i);
                if !work_item.first.try_acquire() {
                    break;
                }
                evacuator.evacuate_page(work_item.second);
                if self.remaining_evacuation_items.fetch_sub(1, MEMORY_ORDER_RELAXED) <= 1 {
                    return;
                }
                i += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, worker_count: usize) -> usize {
        let items_per_worker: usize = 4;
        // Ceiling division to ensure enough workers for all
        // |remaining_evacuation_items|
        let mut wanted_num_workers =
            self.remaining_evacuation_items.load(MEMORY_ORDER_RELAXED).wrapping_add(items_per_worker).wrapping_sub(1)
                / items_per_worker;
        wanted_num_workers = wanted_num_workers.min(self.evacuators.size());
        if !self.collector.use_background_threads_in_cycle() {
            return wanted_num_workers.min(1);
        }
        wanted_num_workers
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageEvacuationJobVtable {
    pub destroy: unsafe fn(*mut PageEvacuationJob),
    pub delete: unsafe fn(*mut PageEvacuationJob),
    pub run: unsafe fn(*mut PageEvacuationJob, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const PageEvacuationJob, usize) -> usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static PAGE_EVACUATION_JOB_VTABLE: rt::Const<(rt::VTable<PageEvacuationJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PageEvacuationJobVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
            get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn create_and_execute_evacuation_tasks(
    mut heap: Ptr<Heap>,
    collector: Ptr<MarkCompactCollector>,
    evacuation_items: Ptr<VectorParallelWorkItem>,
) -> usize {
    rt::scoped!(OptionalProfilingMigrationObserver, profiling_observer = OptionalProfilingMigrationObserver::new());
    if heap.isolate().log_object_relocation() {
        profiling_observer.emplace_with_arg_2::<Ptr<Ptr<Heap>>, Ptr<Heap>>(heap.p());
    }
    rt::scoped!(VectorEvacuator, evacuators = VectorEvacuator::new());
    let wanted_num_tasks = number_of_parallel_compaction_tasks(heap);
    for _ in 0..wanted_num_tasks {
        rt::scoped!(unique_ptr<Evacuator, default_delete<Evacuator>>, evacuator = make_unique_evacuator(heap));
        if profiling_observer.to_bool() {
            evacuator.add_observer(profiling_observer.value_mut().cast());
        }
        evacuators.push_back(evacuator.p());
    }
    rt::scoped!(unique_ptr<PageEvacuationJob, default_delete<PageEvacuationJob>>, page_evacuation_job = make_unique_with_args_page_evacuation_job(heap.isolate(), collector, evacuators.p(), evacuation_items));
    rt::scoped(V8::get_current_platform().create_job(
        TaskPriority::UserBlocking,
        unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(page_evacuation_job.p()),
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_55_VALUE.p() }),
    ))
    .0
    .join();
    for evacuator in rt::each(evacuators.begin_mut().__i, evacuators.end_mut().__i) {
        evacuator.finalize();
    }
    wanted_num_tasks as usize
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MemoryReductionMode {
    None,
    ShouldReduceMemory,
}

/// NewSpacePages with more live bytes than this threshold qualify for fast
/// evacuation.
pub unsafe fn new_space_page_evacuation_threshold() -> isize {
    ((V8_FLAGS.page_promotion_threshold.to_value() as usize)
        .wrapping_mul(MemoryChunkLayout::allocatable_memory_in_data_page())
        / 100) as isize
}

pub unsafe fn should_move_page(
    p: Ptr<NormalPage>,
    live_bytes: isize,
    memory_reduction_mode: MemoryReductionMode,
) -> bool {
    let heap = p.heap();
    rt::dcheck!(!BasePage::never_evacuate(&*p));
    let should_move_page = (V8_FLAGS.page_promotion.to_value()
        && matches!(memory_reduction_mode, MemoryReductionMode::None)
        && live_bytes > new_space_page_evacuation_threshold()
        && heap.can_expand_old_generation(live_bytes as usize))
        || p.is_quarantined();
    if V8_FLAGS.trace_page_promotions.to_value() {
        print_isolate(heap.isolate().cast(), c"[Page Promotion] %p: collector=mc, move: %d, live bytes = %zu, promotion threshold = %zu, allocated labs size = %zu, quarantined=%d\n".p(), rt::va!(p, should_move_page as i32, live_bytes, new_space_page_evacuation_threshold(), p.allocated_lab_size(), p.is_quarantined() as i32));
    }
    should_move_page
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn trace_evacuation(
    isolate: Ptr<Isolate>,
    pages_count: usize,
    wanted_num_tasks: usize,
    live_bytes: usize,
    aborted_pages: usize,
) {
    // DCHECK(v8_flags.trace_evacuation);
    print_isolate(isolate.cast(), c"%8.0f ms: evacuation-summary: parallel=%s pages=%zu wanted_tasks=%zu cores=%d live_bytes=%ld compaction_speed=%.f aborted=%zu\n".p(), rt::va!(isolate.time_millis_since_init(), if V8_FLAGS.parallel_compaction.to_value() { c"yes".p() } else { c"no".p() }, pages_count, wanted_num_tasks, V8::get_current_platform().number_of_worker_threads().wrapping_add(1), live_bytes, Ptr::to(&mut isolate.heap_mut().tracer().compaction_speed_in_bytes_per_millisecond()).value_or_move_i32(Ptr::to(&mut 0)), aborted_pages));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrecisePagePinningVisitor {
    pub base: RootVisitor,
    pub collector: Ptr<MarkCompactCollector>,
    pub should_pin_in_shared_space: bool,
}

rt::derives!(PrecisePagePinningVisitor, base: RootVisitor);

impl PrecisePagePinningVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { RootVisitor::destroy(self); }

    #[inline]
    pub unsafe fn new(collector: Ptr<MarkCompactCollector>) -> Self {
        let mut this = Self {
            base: RootVisitor::new(),
            collector,
            should_pin_in_shared_space: collector.heap_mut().isolate().is_shared_space_isolate(),
        };
        this.vptr = Ptr::new(rt::table!(PRECISE_PAGE_PINNING_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_root_pointer(&self, root: Root, description: Ptr<i8>, p: FullObjectSlot) {
        self.handle_pointer(p);
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let p = start;
        while p.lt(end.base) {
            self.handle_pointer(p);
            p.inc::<{ SLOT_DATA_SIZE_USIZE }>();
        }
    }

    #[inline]
    pub unsafe fn handle_pointer(&self, p: FullObjectSlot) {
        let object = p.deref();
        if !object.is_heap_object_strong() {
            return;
        }
        let chunk = MemoryChunk::from_heap_object_heap_object(cast::<HeapObject, Object, _, _>(object));
        // Large objects and read only objects are not evacuated and thus don't
        // need to be pinned.
        if chunk.in_read_only_space() {
            return;
        }
        let page = sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(chunk.metadata());
        if page.is_large() {
            // Large objects and read only objects are not evacuated and thus don't
            // need to be pinned.
            return;
        }
        if !self.should_pin_in_shared_space && page.is_writable_shared() {
            return;
        }
        if matches!(page.owner_identity(), AllocationSpace::NEW_SPACE) {
            // Young gen pages are not considered evacuation candidates. Pinning is
            // done by marking them as quarantined and promoting the page as is.
            // DCHECK(v8_flags.minor_ms ? chunk->IsToPage() : chunk->IsFromPage());
            if page.is_quarantined() {
                return;
            }
            page.set_is_quarantined(true);
            return;
        }
        if !page.is_evacuation_candidate() {
            return;
        }
        self.collector.report_aborted_evacuation_candidate_due_to_flags(sbx_cast_ptr::<
            NormalPage,
            _,
            CastTraitsNormalPage,
        >(page));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrecisePagePinningVisitorVtable {
    pub destroy: unsafe fn(*mut PrecisePagePinningVisitor),
    pub delete: unsafe fn(*mut PrecisePagePinningVisitor),
    pub visit_root_pointers: unsafe fn(*mut PrecisePagePinningVisitor, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut PrecisePagePinningVisitor, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut PrecisePagePinningVisitor, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut PrecisePagePinningVisitor, usize, usize),
    pub synchronize: unsafe fn(*mut PrecisePagePinningVisitor, u32),
    pub collector: unsafe fn(*const PrecisePagePinningVisitor) -> i32,
}

pub static PRECISE_PAGE_PINNING_VISITOR_VTABLE: rt::Const<(rt::VTable<PrecisePagePinningVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PrecisePagePinningVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                (*p0).visit_root_pointers(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3), rt::same_bytes(p4))
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                (*p0).visit_root_pointer(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_compressed_root_pointers(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_running_code(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { Ptr::new(p0 as *mut RootVisitor).synchronize(SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
        },
    },));

impl MarkCompactCollector {
    pub unsafe fn pin_precise_roots_if_needed(&self) {
        if !self.heap.should_use_precise_pinning_for_major_gc() {
            return;
        }
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_PIN_PAGES);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_PIN_PAGES);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.heap.tracer(),
            ScopeId::MC_EVACUATE_PIN_PAGES,
            ThreadKind::Main,
        ));
        let isolate = self.heap.isolate();
        let mut root_visitor = PrecisePagePinningVisitor::new(self.p());
        // Mark the heap roots including global variables, stack variables,
        // etc., and all objects reachable from them.
        self.heap.iterate_roots_for_precise_pinning(root_visitor.p().cast());
        if isolate.is_shared_space_isolate() {
            let mut client_root_visitor = ClientRootVisitor::new(root_visitor.p().cast());
            isolate.global_safepoint().iterate_client_isolates({
                let client_root_visitor = client_root_visitor.p();
                move |client: Ptr<Isolate>| {
                    client.heap_mut().iterate_roots_for_precise_pinning(client_root_visitor.cast());
                }
            });
        }
    }

    pub unsafe fn evacuate_pages_in_parallel(&self) {
        rt::scoped!(VectorParallelWorkItem, evacuation_items = VectorParallelWorkItem::new());
        let mut live_bytes: isize = 0;
        self.pin_precise_roots_if_needed();
        let force_page_promotion = self.heap.is_gc_with_stack() && !V8_FLAGS.compact_with_stack.to_value();
        for page in
            rt::values(self.new_space_evacuation_pages.begin_mut().__i, self.new_space_evacuation_pages.end_mut().__i)
        {
            let live_bytes_on_page = page.live_bytes() as isize;
            rt::dcheck!(0 < live_bytes_on_page);
            let memory_reduction_mode: MemoryReductionMode = if self.heap.should_reduce_memory() {
                MemoryReductionMode::ShouldReduceMemory
            } else {
                MemoryReductionMode::None
            };
            if should_move_page(page, live_bytes_on_page, memory_reduction_mode) || force_page_promotion {
                EvacuateNewToOldSpacePageVisitor::move_(page);
                rt::dcheck!(self.heap.old_space().cast() == MutablePage::owner(&*page));
                // The move added page->allocated_bytes to the old space, but we are
                // going to sweep the page and add page->live_byte_count.
                self.heap.old_space().decrease_allocated_bytes(page.allocated_bytes(), page);
            }
        }
        let begin = raw_hash_set_2::<FlatHashSetPolicy<Ptr<NormalPage>>>::begin_mut::<Ptr<NormalPage>>(
            &self.aborted_evacuation_candidates_due_to_running_code,
        );
        let end = raw_hash_set_2::<FlatHashSetPolicy<Ptr<NormalPage>>>::end_mut::<Ptr<NormalPage>>(
            &self.aborted_evacuation_candidates_due_to_running_code,
        );
        while ne_2(begin.p(), end.p()) {
            let page = *begin.deref::<Ptr<NormalPage>>();
            self.report_aborted_evacuation_candidate_due_to_flags(page);
            begin.inc();
        }
        if self.heap.is_gc_with_stack() && !V8_FLAGS.compact_with_stack.to_value() {
            for page in rt::values(
                self.old_space_evacuation_pages.begin_mut().__i,
                self.old_space_evacuation_pages.end_mut().__i,
            ) {
                self.report_aborted_evacuation_candidate_due_to_flags(page);
            }
        }
        if V8_FLAGS.stress_compaction.to_value() || V8_FLAGS.stress_compaction_random.to_value() {
            // Stress aborting of evacuation by aborting ~5% of evacuation candidates
            // when stress testing.
            let maybe_abort_page = move |page: Ptr<NormalPage>| {
                let fraction: f64 = 0.05;
                if self.heap.isolate().fuzzer_rng().next_double() < fraction {
                    self.report_aborted_evacuation_candidate_due_to_flags(page);
                }
            };
            for page in rt::values(
                self.old_space_evacuation_pages.begin_mut().__i,
                self.old_space_evacuation_pages.end_mut().__i,
            ) {
                maybe_abort_page(page);
            }
            if V8_FLAGS.page_promotion_on_evacuation_failure.to_value() {
                for page in rt::values(
                    self.new_space_evacuation_pages.begin_mut().__i,
                    self.new_space_evacuation_pages.end_mut().__i,
                ) {
                    if !page.will_be_promoted() {
                        maybe_abort_page(page);
                    }
                }
            }
        }
        for page in
            rt::values(self.new_space_evacuation_pages.begin_mut().__i, self.new_space_evacuation_pages.end_mut().__i)
        {
            if page.evacuation_was_aborted() {
                continue;
            }
            live_bytes = live_bytes.wrapping_add(page.live_bytes() as isize);
            evacuation_items.emplace_back_with_2_args::<ParallelWorkItem, Ptr<Ptr<NormalPage>>, _, _>(
                ParallelWorkItem::new(),
                page,
            );
        }
        for page in
            rt::values(self.old_space_evacuation_pages.begin_mut().__i, self.old_space_evacuation_pages.end_mut().__i)
        {
            if page.evacuation_was_aborted() {
                continue;
            }
            live_bytes = live_bytes.wrapping_add(page.live_bytes() as isize);
            evacuation_items.emplace_back_with_2_args::<ParallelWorkItem, Ptr<Ptr<NormalPage>>, _, _>(
                ParallelWorkItem::new(),
                page,
            );
        }
        // Promote young generation large objects.
        let new_lo_space = self.heap.new_lo_space();
        if !new_lo_space.is_null() {
            let it = new_lo_space.begin_mut();
            while it.ne(new_lo_space.end_mut()) {
                let current = (*Ptr::to(&mut it.post_inc(0))).deref();
                let object = current.get_object();
                // The black-allocated flag was already cleared in sweep_large_space().
                // DCHECK_IMPLIES(v8_flags.black_allocated_pages, !TrustedHeapLayout::in_black_allocated_page(object));
                if self.marking_state.is_marked(object) {
                    self.heap.lo_space().promote_new_large_object(current);
                    current.set_will_be_promoted(true);
                    self.promoted_large_pages.push_back_copy(current);
                    evacuation_items.emplace_back_with_2_args::<ParallelWorkItem, Ptr<Ptr<LargePage>>, _, _>(
                        ParallelWorkItem::new(),
                        current,
                    );
                }
            }
            new_lo_space.set_objects_size(0);
        }
        let pages_count = evacuation_items.size();
        let mut wanted_num_tasks: usize = 0;
        if !evacuation_items.empty() {
            wanted_num_tasks = create_and_execute_evacuation_tasks(
                self.heap,
                self.p(),
                Ptr::to(&mut rt::scoped(VectorParallelWorkItem::new_move(evacuation_items.p())).0),
            );
        }
        let aborted_pages = self.post_process_aborted_evacuation_candidates();
        if V8_FLAGS.trace_evacuation.to_value() {
            trace_evacuation(self.heap.isolate(), pages_count, wanted_num_tasks, live_bytes as usize, aborted_pages);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuationWeakObjectRetainer {
    pub base: WeakObjectRetainer,
}

rt::derives!(EvacuationWeakObjectRetainer, base: WeakObjectRetainer);

impl EvacuationWeakObjectRetainer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: WeakObjectRetainer::new() };
        this.vptr = Ptr::new(rt::table!(EVACUATION_WEAK_OBJECT_RETAINER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { WeakObjectRetainer::destroy(self); }

    #[inline]
    pub unsafe fn retain_as(&self, object: TaggedObject) -> TaggedObject {
        if object.is_heap_object_strong() {
            let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(object);
            let map_word = heap_object.map_word(RELAXED_LOAD);
            if map_word.is_forwarding_address() {
                return TaggedObject::from_tagged_impl(map_word.to_forwarding_address(heap_object).base);
            }
        }
        object
    }

    #[inline]
    pub unsafe fn should_record_slots(&self) -> bool {
        // We are already in evacuation. All slots should already be recorded.
        false
    }

    #[inline]
    pub unsafe fn record_slot(&self, host: TaggedHeapObject, slot: CompressedObjectSlot, object: TaggedHeapObject) {
        unreachable!()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuationWeakObjectRetainerVtable {
    pub destroy: unsafe fn(*mut EvacuationWeakObjectRetainer),
    pub delete: unsafe fn(*mut EvacuationWeakObjectRetainer),
    pub retain_as: unsafe fn(*mut EvacuationWeakObjectRetainer, usize) -> TaggedObject,
    pub should_record_slots: unsafe fn(*const EvacuationWeakObjectRetainer) -> bool,
    pub record_slot: unsafe fn(*mut EvacuationWeakObjectRetainer, usize, usize, usize),
}

pub static EVACUATION_WEAK_OBJECT_RETAINER_VTABLE: rt::Const<(rt::VTable<EvacuationWeakObjectRetainerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EvacuationWeakObjectRetainerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            retain_as: |p0, p1| unsafe { (*p0).retain_as(rt::same_bytes(p1)) },
            should_record_slots: |p0| unsafe { (*p0).should_record_slots() },
            record_slot: |p0, p1, p2, p3| unsafe {
                (*p0).record_slot(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
        },
    },));

impl MarkCompactCollector {
    pub unsafe fn evacuate(&self) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE);
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(self.heap.tracer(), ScopeId::MC_EVACUATE, ThreadKind::Main));
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_PROLOGUE);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_PROLOGUE);
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_EVACUATE_PROLOGUE,
                ThreadKind::Main,
            ));
            self.evacuate_prologue();
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_COPY);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_COPY);
            let _gc_tracer_scope_3 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_EVACUATE_COPY,
                ThreadKind::Main,
            ));
            self.evacuate_pages_in_parallel();
        }
        self.update_pointers_after_evacuation();
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_EPILOGUE);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_EPILOGUE);
        let _gc_tracer_scope_4 = rt::scoped(GCTracerScope::with_thread_kind(
            self.heap.tracer(),
            ScopeId::MC_EVACUATE_EPILOGUE,
            ThreadKind::Main,
        ));
        self.evacuate_epilogue();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdatingItem {
    pub vptr: Ptr<rt::Table>,
    pub base: ParallelWorkItem,
}

rt::derives!(UpdatingItem, base: ParallelWorkItem);

impl UpdatingItem {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(UPDATING_ITEM_VTABLE)), base: ParallelWorkItem::new() }
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<UpdatingItemVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdatingItemVtable {
    pub destroy: unsafe fn(*mut UpdatingItem),
    pub delete: unsafe fn(*mut UpdatingItem),
    pub process: unsafe fn(*mut UpdatingItem),
}

pub static UPDATING_ITEM_VTABLE: rt::Const<(rt::VTable<UpdatingItemVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UpdatingItemVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        process: |p0| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointersUpdatingJob {
    pub base: JobTask,
    pub collector: Ptr<MarkCompactCollector>,
    pub updating_items: VectorUpdatingItem,
    pub remaining_updating_items: atomic<usize, __atomic_base<usize>>,
    pub generator: IndexGenerator,
    pub tracer: Ptr<GCTracer>,
    pub trace_id: usize,
}

rt::derives!(PointersUpdatingJob, base: JobTask);

impl PointersUpdatingJob {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PointersUpdatingJobVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(POINTERS_UPDATING_JOB_VTABLE));
        self.generator.destroy();
        self.updating_items.destroy_2();
        JobTask::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        collector: Ptr<MarkCompactCollector>,
        updating_items: Ptr<VectorUpdatingItem>,
    ) {
        *self.p().cast::<JobTask>().m() = JobTask::new();
        self.m().vptr = Ptr::new(rt::table!(POINTERS_UPDATING_JOB_VTABLE));
        self.m().collector = collector;
        self.m().updating_items = VectorUpdatingItem::new_move(updating_items);
        self.m().remaining_updating_items =
            atomic::<usize, __atomic_base<usize>>::from_value(self.updating_items.size());
        self.generator.construct(self.updating_items.size());
        self.m().tracer = isolate.heap_mut().tracer();
        self.m().trace_id = self.p().raw() as usize ^ self.tracer.current_epoch() as usize;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.collector.heap_mut().isolate()));
        if delegate.is_joining_thread() {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_UPDATE_POINTERS_PARALLEL);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_UPDATE_POINTERS_PARALLEL);
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.tracer,
                ScopeId::MC_EVACUATE_UPDATE_POINTERS_PARALLEL,
                ThreadKind::Main,
            ));
            self.update_pointers(delegate);
        } else {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                self.tracer,
                ScopeId::MC_BACKGROUND_EVACUATE_UPDATE_POINTERS,
                ThreadKind::Background,
            ));
            self.update_pointers(delegate);
        }
    }

    #[inline]
    pub unsafe fn update_pointers(&self, delegate: Ptr<JobDelegate>) {
        while self.remaining_updating_items.load(MEMORY_ORDER_RELAXED) > 0 {
            let index = self.generator.get_next();
            if !index.to_bool() {
                return;
            }
            let mut i = *index.deref_mut();
            while i < self.updating_items.size() {
                let work_item = self.updating_items.index_mut(i);
                if !work_item.try_acquire() {
                    break;
                }
                work_item.arrow().cast::<RememberedSetUpdatingItem>().process();
                if self.remaining_updating_items.fetch_sub(1, MEMORY_ORDER_RELAXED) <= 1 {
                    return;
                }
                i += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, worker_count: usize) -> usize {
        let items = self.remaining_updating_items.load(MEMORY_ORDER_RELAXED);
        if !V8_FLAGS.parallel_pointer_update.to_value() || !self.collector.use_background_threads_in_cycle() {
            return items.min(1);
        }
        let max_pointer_update_tasks: usize = 8;
        let max_concurrency = max_pointer_update_tasks.min(items);
        rt::dcheck!(!(items > 0) || max_concurrency > 0);
        max_concurrency
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointersUpdatingJobVtable {
    pub destroy: unsafe fn(*mut PointersUpdatingJob),
    pub delete: unsafe fn(*mut PointersUpdatingJob),
    pub run: unsafe fn(*mut PointersUpdatingJob, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const PointersUpdatingJob, usize) -> usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static POINTERS_UPDATING_JOB_VTABLE: rt::Const<(rt::VTable<PointersUpdatingJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PointersUpdatingJobVtable {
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
pub struct RememberedSetUpdatingItem {
    pub base: UpdatingItem,
    pub heap: Ptr<Heap>,
    pub marking_state: Ptr<NonAtomicMarkingState>,
    pub page: Ptr<MutablePage>,
    pub record_old_to_shared_slots: bool,
}

rt::derives!(RememberedSetUpdatingItem, base: UpdatingItem);

impl RememberedSetUpdatingItem {
    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>, page: Ptr<MutablePage>) -> Self {
        let mut this = Self {
            base: UpdatingItem::new(),
            heap,
            marking_state: Ptr::null(),
            page: Ptr::null(),
            record_old_to_shared_slots: false,
        };
        this.vptr = Ptr::new(rt::table!(REMEMBERED_SET_UPDATING_ITEM_VTABLE));
        this.marking_state = this.heap.non_atomic_marking_state();
        this.page = page;
        this.record_old_to_shared_slots = heap.isolate().has_shared_space() && !page.is_writable_shared();
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<RememberedSetUpdatingItemVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { UpdatingItem::destroy(self); }

    #[inline]
    pub unsafe fn process(&self) {
        self.update_untyped_pointers();
        self.update_typed_pointers();
    }

    #[inline]
    pub unsafe fn check_slot_for_old_to_shared_untyped(
        &self,
        cage_base: PtrComprCageBase,
        page: Ptr<MutablePage>,
        slot: CompressedMaybeObjectSlot,
    ) {
        let mut heap_object = TaggedHeapObject::new();
        if !slot.load_with_cage_base(cage_base).get_heap_object_with_result_weak(heap_object.p()) {
            return;
        }
        if HeapLayout::in_writable_shared_space(heap_object) {
            RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
                { AccessMode::NON_ATOMIC as i32 },
                { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                0,
            >(page, (*page).offset(slot.address()));
        }
    }

    #[inline]
    pub unsafe fn check_slot_for_old_to_shared_typed(
        &self,
        page: Ptr<MutablePage>,
        slot_type: SlotType,
        addr: usize,
        jit_allocation: Ptr<WritableJitAllocation>,
    ) {
        let heap_object = UpdateTypedSlotHelper::get_target_object(page.heap(), slot_type, addr);
        if HeapLayout::in_writable_shared_space(heap_object) {
            let offset = (*page).offset(addr);
            rt::dcheck!(offset < TypedSlots::MAX_OFFSET as usize);
            RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert_typed(page, slot_type, offset as u32);
        }
    }

    #[inline]
    pub unsafe fn check_and_update_old_to_new_slot_compressed_maybe_object_slot(
        &self,
        slot: CompressedMaybeObjectSlot,
        cage_base: PtrComprCageBase,
    ) {
        let mut heap_object = TaggedHeapObject::new();
        if !slot.deref().get_heap_object_with_result_weak(heap_object.p()) {
            return;
        }
        if !HeapLayout::in_young_generation_heap_object(heap_object) {
            return;
        }
        // DCHECK_IMPLIES(v8_flags.minor_ms && !HeapLayout::in_any_large_space(heap_object), Heap::in_to_page(heap_object));
        // DCHECK_IMPLIES(!v8_flags.minor_ms || HeapLayout::in_any_large_space(heap_object),
        //     Heap::in_from_page(heap_object));
        if !FlagValues::STICKY_MARK_BITS.to_value() {}
        // OLD_TO_NEW slots are recorded in dead memory, so they might point to
        // dead objects. They can also point to live objects on new space pages
        // where evacuation was aborted.
        // DCHECK_IMPLIES(!heap_object->map_word(RELAXED_LOAD).is_forwarding_address(),
        //     !marking_state->is_marked(heap_object) || MemoryChunk::from_heap_object(heap_object) ->metadata()
        //     ->evacuation_was_aborted());
        update_slot_compressed_maybe_object_slot(cage_base, slot);
    }

    #[inline]
    pub unsafe fn check_and_update_old_to_new_slot_full_maybe_object_slot(
        &self,
        slot: FullMaybeObjectSlot,
        cage_base: PtrComprCageBase,
    ) {
        let mut heap_object = TaggedHeapObject::new();
        if !slot.deref().get_heap_object_with_result_weak(heap_object.p()) {
            return;
        }
        if !HeapLayout::in_young_generation_heap_object(heap_object) {
            return;
        }
        // DCHECK_IMPLIES(v8_flags.minor_ms && !HeapLayout::in_any_large_space(heap_object), Heap::in_to_page(heap_object));
        // DCHECK_IMPLIES(!v8_flags.minor_ms || HeapLayout::in_any_large_space(heap_object),
        //     Heap::in_from_page(heap_object));
        if !FlagValues::STICKY_MARK_BITS.to_value() {}
        // OLD_TO_NEW slots are recorded in dead memory, so they might point to
        // dead objects. They can also point to live objects on new space pages
        // where evacuation was aborted.
        // DCHECK_IMPLIES(!heap_object->map_word(RELAXED_LOAD).is_forwarding_address(),
        //     !marking_state->is_marked(heap_object) || MemoryChunk::from_heap_object(heap_object) ->metadata()
        //     ->evacuation_was_aborted());
        update_slot_full_maybe_object_slot(cage_base, slot);
    }

    #[inline]
    pub unsafe fn update_untyped_pointers(&self) {
        self.update_untyped_old_to_new_pointers::<{ RememberedSetType::OLD_TO_NEW as u32 }>();
        self.update_untyped_old_to_new_pointers::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>();
        self.update_untyped_old_to_old_pointers();
        self.update_untyped_trusted_to_code_pointers();
        self.update_untyped_trusted_to_trusted_pointers();
    }

    #[inline]
    pub unsafe fn update_untyped_old_to_new_pointers<const OLD_TO_NEW_TYPE: u32>(&self) {
        if self.page.slot_set_non_atomic::<OLD_TO_NEW_TYPE>().is_null() {
            return;
        }
        let cage_base = PtrComprCageBase::from_isolate(self.heap.isolate());
        // Marking bits are cleared already when the page is already swept. This
        // is fine since in that case the sweeper has already removed dead invalid
        // objects as well.
        RememberedSet::<OLD_TO_NEW_TYPE>::iterate(
            self.page,
            move |slot: CompressedMaybeObjectSlot| -> SlotCallbackResult {
                self.check_and_update_old_to_new_slot_compressed_maybe_object_slot(slot, cage_base);
                // A new space string might have been promoted into the shared heap
                // during GC.
                if self.record_old_to_shared_slots {
                    self.check_slot_for_old_to_shared_untyped(cage_base, self.page, slot);
                }
                // Always keep slot since all slots are dropped at once after
                // iteration.
                SlotCallbackResult::KEEP_SLOT
            },
            EmptyBucketMode::KEEP_EMPTY_BUCKETS,
        );
        // Full GCs will empty new space, so [old_to_new_type] is empty.
        self.page.release_slot_set(RememberedSetType::from_raw(OLD_TO_NEW_TYPE));
    }

    #[inline]
    pub unsafe fn update_untyped_old_to_old_pointers(&self) {
        if self.page.slot_set_non_atomic::<{ RememberedSetType::OLD_TO_OLD as u32 }>().is_null() {
            return;
        }
        let cage_base = PtrComprCageBase::from_isolate(self.heap.isolate());
        if self.page.is_executable() {
            // When updating pointer in an InstructionStream (in particular, the
            // pointer to relocation info), we need to use WriteProtectedSlots that
            // ensure that the code page is unlocked.
            rt::object!(jit_page = WritableJitPage::construct(self.page.area_start(), self.page.area_size()));
            RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::iterate(
                self.page,
                move |slot: CompressedMaybeObjectSlot| -> SlotCallbackResult {
                    rt::object!(WritableJitAllocation, mut jit_allocation = jit_page.lookup_allocation_containing(slot.address()));
                    update_slot_compressed_object_slot(
                        cage_base,
                        WriteProtectedSlot::new(jit_allocation.p(), slot.address()),
                    );
                    // Always keep slot since all slots are dropped at once after
                    // iteration.
                    SlotCallbackResult::KEEP_SLOT
                },
                EmptyBucketMode::KEEP_EMPTY_BUCKETS,
            );
        } else {
            RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::iterate(
                self.page,
                move |slot: CompressedMaybeObjectSlot| -> SlotCallbackResult {
                    update_slot_compressed_maybe_object_slot(cage_base, slot);
                    // A string might have been promoted into the shared heap during
                    // GC.
                    if self.record_old_to_shared_slots {
                        self.check_slot_for_old_to_shared_untyped(cage_base, self.page, slot);
                    }
                    // Always keep slot since all slots are dropped at once after
                    // iteration.
                    SlotCallbackResult::KEEP_SLOT
                },
                EmptyBucketMode::KEEP_EMPTY_BUCKETS,
            );
        }
        self.page.release_slot_set(RememberedSetType::OLD_TO_OLD);
    }

    #[inline]
    pub unsafe fn update_untyped_trusted_to_code_pointers(&self) {
        if self.page.slot_set_non_atomic::<{ RememberedSetType::TRUSTED_TO_CODE as u32 }>().is_null() {
            return;
        }
        // When the sandbox is enabled, we must not process the TRUSTED_TO_CODE
        // remembered set on any chunk that is located inside the sandbox (in which
        // case the set should be unused). This is because an attacker could either
        // directly modify the TRUSTED_TO_CODE set on such a chunk, or trick the GC
        // into populating it with invalid pointers, both of which may lead to
        // memory corruption inside the (trusted) code space here.
        sbxcheck!(outside_sandbox(self.page.chunk_address()), c"OutsideSandbox(page_->ChunkAddress())");
        let cage_base = PtrComprCageBase::from_isolate(self.heap.isolate());
        let code_cage_base = PtrComprCageBase::new(self.heap.isolate().code_cage_base());
        RememberedSet::<{ RememberedSetType::TRUSTED_TO_CODE as u32 }>::iterate(
            self.page,
            {
                let isolate = IsolateForSandbox::from_isolate(self.heap.isolate());
                move |slot: CompressedMaybeObjectSlot| -> SlotCallbackResult {
                    // DCHECK(IsCode(HeapObject::FromAddress(slot.address() - Code::INSTRUCTION_STREAM_OFFSET)));
                    update_strong_code_slot(
                        isolate,
                        cage_base,
                        code_cage_base,
                        InstructionStreamSlot::new(slot.address()),
                    );
                    // Always keep slot since all slots are dropped at once after
                    // iteration.
                    SlotCallbackResult::KEEP_SLOT
                }
            },
            EmptyBucketMode::FREE_EMPTY_BUCKETS,
        );
        self.page.release_slot_set(RememberedSetType::TRUSTED_TO_CODE);
    }

    #[inline]
    pub unsafe fn update_untyped_trusted_to_trusted_pointers(&self) {
        if self.page.slot_set_non_atomic::<{ RememberedSetType::TRUSTED_TO_TRUSTED as u32 }>().is_null() {
            return;
        }
        // When the sandbox is enabled, we must not process the TRUSTED_TO_TRUSTED
        // remembered set on any chunk that is located inside the sandbox (in which
        // case the set should be unused). This is because an attacker could either
        // directly modify the TRUSTED_TO_TRUSTED set on such a chunk, or trick the
        // GC into populating it with invalid pointers, both of which may lead to
        // memory corruption inside the trusted space here.
        sbxcheck!(outside_sandbox(self.page.chunk_address()), c"OutsideSandbox(page_->ChunkAddress())");
        // TODO(saelo) we can probably drop all the cage_bases here once we no
        // longer need to pass them into our slot implementations.
        let unused_cage_base = PtrComprCageBase::new(NULL_ADDRESS);
        if self.page.is_executable() {
            // When updating the InstructionStream -> Code pointer, we need to use
            // WriteProtectedSlots that ensure that the code page is unlocked.
            rt::object!(jit_page = WritableJitPage::construct(self.page.area_start(), self.page.area_size()));
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_TRUSTED as u32 }>::iterate(
                self.page,
                move |slot: CompressedMaybeObjectSlot| -> SlotCallbackResult {
                    rt::object!(WritableJitAllocation, mut jit_allocation = jit_page.lookup_allocation_containing(slot.address()));
                    update_strong_slot_protected_pointer_slot(
                        unused_cage_base,
                        WriteProtectedSlot::new(jit_allocation.p(), slot.address()),
                    );
                    // Always keep slot since all slots are dropped at once after
                    // iteration.
                    SlotCallbackResult::KEEP_SLOT
                },
                EmptyBucketMode::FREE_EMPTY_BUCKETS,
            );
        } else {
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_TRUSTED as u32 }>::iterate(
                self.page,
                move |slot: CompressedMaybeObjectSlot| -> SlotCallbackResult {
                    update_slot_protected_maybe_object_slot(
                        unused_cage_base,
                        ProtectedMaybeObjectSlot::with_ptr(slot.address()),
                    );
                    // Always keep slot since all slots are dropped at once after
                    // iteration.
                    SlotCallbackResult::KEEP_SLOT
                },
                EmptyBucketMode::FREE_EMPTY_BUCKETS,
            );
        }
        self.page.release_slot_set(RememberedSetType::TRUSTED_TO_TRUSTED);
    }

    #[inline]
    pub unsafe fn update_typed_pointers(&self) {
        if !self.page.is_executable() {
            // DCHECK_NULL((page->typed_slot_set<OLD_TO_NEW>()));
            // DCHECK_NULL((page->typed_slot_set<OLD_TO_OLD>()));
            return;
        }
        rt::object!(
            WritableJitPage,
            jit_page = ThreadIsolation::lookup_writable_jit_page(self.page.area_start(), self.page.area_size())
        );
        self.update_typed_old_to_new_pointers(jit_page);
        self.update_typed_old_to_old_pointers(jit_page);
    }

    #[inline]
    pub unsafe fn update_typed_old_to_new_pointers(&self, jit_page: Ptr<WritableJitPage>) {
        if self.page.typed_slot_set_non_atomic::<{ RememberedSetType::OLD_TO_NEW as u32 }>().is_null() {
            return;
        }
        let cage_base = PtrComprCageBase::from_isolate(self.heap.isolate());
        let check_and_update_old_to_new_slot_fn = move |slot: FullMaybeObjectSlot| -> SlotCallbackResult {
            self.check_and_update_old_to_new_slot_full_maybe_object_slot(slot, cage_base);
            SlotCallbackResult::KEEP_SLOT
        };
        RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::iterate_typed(
            self.page,
            move |slot_type: SlotType, slot: usize| -> SlotCallbackResult {
                rt::object!(WritableJitAllocation, mut jit_allocation = jit_page.lookup_allocation_containing(slot));
                UpdateTypedSlotHelper::update_typed_slot(
                    jit_allocation.p(),
                    self.heap,
                    slot_type,
                    slot,
                    check_and_update_old_to_new_slot_fn,
                );
                // A new space string might have been promoted into the shared heap
                // during GC.
                if self.record_old_to_shared_slots {
                    self.check_slot_for_old_to_shared_typed(self.page, slot_type, slot, jit_allocation.p());
                }
                // Always keep slot since all slots are dropped at once after
                // iteration.
                SlotCallbackResult::KEEP_SLOT
            },
        );
        // Full GCs will empty new space, so OLD_TO_NEW is empty.
        self.page.release_typed_slot_set(RememberedSetType::OLD_TO_NEW);
        // OLD_TO_NEW_BACKGROUND typed slots set should always be empty.
        // DCHECK_NULL(page->typed_slot_set<OLD_TO_NEW_BACKGROUND>());
    }

    #[inline]
    pub unsafe fn update_typed_old_to_old_pointers(&self, jit_page: Ptr<WritableJitPage>) {
        if self.page.typed_slot_set_non_atomic::<{ RememberedSetType::OLD_TO_OLD as u32 }>().is_null() {
            return;
        }
        let cage_base = PtrComprCageBase::from_isolate(self.heap.isolate());
        RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::iterate_typed(
            self.page,
            move |slot_type: SlotType, slot: usize| -> SlotCallbackResult {
                // Using UpdateStrongSlot is OK here, because there are no weak
                // typed slots.
                rt::object!(WritableJitAllocation, mut jit_allocation = jit_page.lookup_allocation_containing(slot));
                let result = UpdateTypedSlotHelper::update_typed_slot(
                    jit_allocation.p(),
                    self.heap,
                    slot_type,
                    slot,
                    move |slot: FullMaybeObjectSlot| -> SlotCallbackResult {
                        update_strong_slot_full_maybe_object_slot(cage_base, slot);
                        // Always keep slot since all slots are dropped at once after
                        // iteration.
                        SlotCallbackResult::KEEP_SLOT
                    },
                );
                // A string might have been promoted into the shared heap during GC.
                if self.record_old_to_shared_slots {
                    self.check_slot_for_old_to_shared_typed(self.page, slot_type, slot, jit_allocation.p());
                }
                result
            },
        );
        self.page.release_typed_slot_set(RememberedSetType::OLD_TO_OLD);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSetUpdatingItemVtable {
    pub destroy: unsafe fn(*mut RememberedSetUpdatingItem),
    pub delete: unsafe fn(*mut RememberedSetUpdatingItem),
    pub process: unsafe fn(*mut RememberedSetUpdatingItem),
}

pub static REMEMBERED_SET_UPDATING_ITEM_VTABLE: rt::Const<(rt::VTable<RememberedSetUpdatingItemVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RememberedSetUpdatingItemVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            process: |p0| unsafe { (*p0).process() },
        },
    },));

pub unsafe fn collect_remembered_set_updating_items<IterateableSpace: Copy>(
    items: Ptr<VectorUpdatingItem>,
    space: Ptr<IterateableSpace>,
) {
    let begin = space.cast::<LargeObjectSpace>().begin_mut();
    let end = space.cast::<LargeObjectSpace>().end_mut();
    while begin.ne(end) {
        'next: {
            let page = begin.deref().cast::<MutablePage>();
            // No need to update pointers on evacuation candidates. Evacuated pages will
            // be released after this phase.
            if page.is_evacuation_candidate() && !page.evacuation_was_aborted() {
                break 'next;
            }
            if page.contains_any_slots() {
                items.emplace_back_with_arg::<unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>, Ptr<unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>>>(Ptr::to(&mut rt::scoped(make_unique::<_, unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>>(RememberedSetUpdatingItem::new(space.cast::<BaseSpace>().heap(), page))).0));
            }
        }
        begin.inc_large_page();
    }
}

pub unsafe fn collect_remembered_set_updating_items_2<IterateableSpace: Copy>(
    items: Ptr<VectorUpdatingItem>,
    space: Ptr<IterateableSpace>,
) {
    let begin = space.cast::<PagedSpaceBase>().begin_mut();
    let end = space.cast::<PagedSpaceBase>().end_mut();
    while begin.ne(end) {
        'next: {
            let page = begin.deref().cast::<MutablePage>();
            // No need to update pointers on evacuation candidates. Evacuated pages will
            // be released after this phase.
            if page.is_evacuation_candidate() && !page.evacuation_was_aborted() {
                break 'next;
            }
            if page.contains_any_slots() {
                items.emplace_back_with_arg::<unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>, Ptr<unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>>>(Ptr::to(&mut rt::scoped(make_unique::<_, unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>>(RememberedSetUpdatingItem::new(space.cast::<BaseSpace>().heap(), page))).0));
            }
        }
        begin.inc_normal_page();
    }
}

impl MarkCompactCollector {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn update_pointers_after_evacuation(&self) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_UPDATE_POINTERS);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_UPDATE_POINTERS);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.heap.tracer(),
            ScopeId::MC_EVACUATE_UPDATE_POINTERS,
            ThreadKind::Main,
        ));
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_UPDATE_POINTERS_TO_NEW_ROOTS);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_UPDATE_POINTERS_TO_NEW_ROOTS);
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_EVACUATE_UPDATE_POINTERS_TO_NEW_ROOTS,
                ThreadKind::Main,
            ));
            // The external string table is updated at the end.
            let mut updating_visitor = PointersUpdatingVisitor::new(self.heap);
            self.heap.iterate_roots_including_clients(
                updating_visitor.base_root_visitor.p(),
                EnumSet::<SkipRoot, i32> { bits: 769, _of: PhantomData },
            );
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_UPDATE_POINTERS_CLIENT_HEAPS);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_UPDATE_POINTERS_CLIENT_HEAPS);
            let _gc_tracer_scope_3 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_EVACUATE_UPDATE_POINTERS_CLIENT_HEAPS,
                ThreadKind::Main,
            ));
            self.update_pointers_in_client_heaps();
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_UPDATE_POINTERS_SLOTS_MAIN);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_UPDATE_POINTERS_SLOTS_MAIN);
            let _gc_tracer_scope_4 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_EVACUATE_UPDATE_POINTERS_SLOTS_MAIN,
                ThreadKind::Main,
            ));
            rt::scoped!(VectorUpdatingItem, updating_items = VectorUpdatingItem::new());
            collect_remembered_set_updating_items_2(updating_items.p(), self.heap.old_space());
            collect_remembered_set_updating_items_2(updating_items.p(), self.heap.code_space());
            if !self.heap.shared_space().is_null() {
                collect_remembered_set_updating_items_2(updating_items.p(), self.heap.shared_space());
            }
            collect_remembered_set_updating_items(updating_items.p(), self.heap.lo_space());
            collect_remembered_set_updating_items(updating_items.p(), self.heap.code_lo_space());
            if !self.heap.shared_lo_space().is_null() {
                collect_remembered_set_updating_items(updating_items.p(), self.heap.shared_lo_space());
            }
            collect_remembered_set_updating_items_2(updating_items.p(), self.heap.trusted_space());
            collect_remembered_set_updating_items(updating_items.p(), self.heap.trusted_lo_space());
            if !self.heap.shared_trusted_space().is_null() {
                collect_remembered_set_updating_items_2(updating_items.p(), self.heap.shared_trusted_space());
            }
            if !self.heap.shared_trusted_lo_space().is_null() {
                collect_remembered_set_updating_items(updating_items.p(), self.heap.shared_trusted_lo_space());
            }
            for page in rt::values(
                self.new_space_evacuation_pages.begin_mut().__i,
                self.new_space_evacuation_pages.end_mut().__i,
            ) {
                if page.evacuation_was_aborted() && page.contains_any_slots() {
                    updating_items.emplace_back_with_arg::<unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>, Ptr<unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>>>(Ptr::to(&mut rt::scoped(make_unique::<_, unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>>(RememberedSetUpdatingItem::new(self.heap, page.cast()))).0));
                }
            }
            // Iterating to space may require a valid body descriptor for e.g.
            // WasmStruct which races with updating a slot in Map. Since to space is
            // empty after a full GC, such races can't happen.
            rt::dcheck!(self.heap.new_space().is_null() || self.heap.new_space().cast::<BaseSpace>().size() == 0);
            rt::scoped!(unique_ptr<PointersUpdatingJob, default_delete<PointersUpdatingJob>>, pointers_updating_job = make_unique_with_args_pointers_updating_job(self.heap.isolate(), self.p(), updating_items.p()));
            rt::scoped(V8::get_current_platform().create_job(
                TaskPriority::UserBlocking,
                unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(pointers_updating_job.p()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_291_VALUE.p() }),
            ))
            .0
            .join();
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_UPDATE_POINTERS_WEAK);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_UPDATE_POINTERS_WEAK);
            let _gc_tracer_scope_5 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_EVACUATE_UPDATE_POINTERS_WEAK,
                ThreadKind::Main,
            ));
            // Update pointers from external string table.
            self.heap
                .external_string_table
                .update_references(Some(update_reference_in_external_string_table_entry_plain));
            let mut evacuation_object_retainer = EvacuationWeakObjectRetainer::new();
            self.heap.process_weak_list_roots(evacuation_object_retainer.p().cast());
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_UPDATE_POINTERS_POINTER_TABLES);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_UPDATE_POINTERS_POINTER_TABLES);
            let _gc_tracer_scope_6 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_EVACUATE_UPDATE_POINTERS_POINTER_TABLES,
                ThreadKind::Main,
            ));
            self.update_pointers_in_pointer_tables();
        }
        // Flush the inner_pointer_to_code_cache which may now have stale contents.
        self.heap.isolate().inner_pointer_to_code_cache().flush();
    }

    /// Updates pointers to shared objects from client heaps.
    pub unsafe fn update_pointers_in_client_heaps(&self) {
        let isolate = self.heap.isolate();
        if !isolate.is_shared_space_isolate() {
            return;
        }
        isolate.global_safepoint().iterate_client_isolates(move |client: Ptr<Isolate>| {
            self.update_pointers_in_client_heap(client);
        });
    }

    pub unsafe fn update_pointers_in_client_heap(&self, client: Ptr<Isolate>) {
        let cage_base = PtrComprCageBase::from_isolate(client);
        rt::object!(chunk_iterator = MemoryChunkIterator::construct(client.heap_mut()));
        while chunk_iterator.has_next() {
            let page = chunk_iterator.next();
            let slot_count = RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::iterate(
                page,
                move |slot: CompressedMaybeObjectSlot| {
                    update_old_to_shared_slot_compressed_maybe_object_slot(cage_base, slot)
                },
                EmptyBucketMode::FREE_EMPTY_BUCKETS,
            );
            let owner = page.owner_identity();
            if slot_count == 0 || matches!(owner, AllocationSpace::NEW_SPACE | AllocationSpace::NEW_LO_SPACE) {
                page.release_slot_set(RememberedSetType::OLD_TO_SHARED);
            }
            let unused_cage_base = PtrComprCageBase::new(NULL_ADDRESS);
            let protected_slot_count =
                RememberedSet::<{ RememberedSetType::TRUSTED_TO_SHARED_TRUSTED as u32 }>::iterate(
                    page,
                    move |slot: CompressedMaybeObjectSlot| -> SlotCallbackResult {
                        let protected_slot = ProtectedPointerSlot::new(slot.address());
                        update_old_to_shared_slot_protected_pointer_slot(unused_cage_base, protected_slot)
                    },
                    EmptyBucketMode::FREE_EMPTY_BUCKETS,
                );
            if protected_slot_count == 0 {
                page.release_slot_set(RememberedSetType::TRUSTED_TO_SHARED_TRUSTED);
            }
            if !page.is_executable() {
                // DCHECK_NULL(page->typed_slot_set<OLD_TO_SHARED>());
                continue;
            }
            rt::object!(
                WritableJitPage,
                jit_page = ThreadIsolation::lookup_writable_jit_page(page.area_start(), page.area_size())
            );
            let typed_slot_count = RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::iterate_typed(
                page,
                move |slot_type: SlotType, slot: usize| -> SlotCallbackResult {
                    // Using UpdateStrongSlot is OK here, because there are no weak
                    // typed slots.
                    let cage_base = PtrComprCageBase::from_isolate(self.heap.isolate());
                    rt::object!(WritableJitAllocation, mut jit_allocation = jit_page.lookup_allocation_containing(slot));
                    UpdateTypedSlotHelper::update_typed_slot(
                        jit_allocation.p(),
                        self.heap,
                        slot_type,
                        slot,
                        move |slot: FullMaybeObjectSlot| update_strong_old_to_shared_slot(cage_base, slot),
                    )
                },
            );
            rt::dcheck!(!matches!(owner, AllocationSpace::NEW_SPACE));
            rt::dcheck!(!matches!(owner, AllocationSpace::NEW_LO_SPACE));
            if typed_slot_count == 0 {
                page.release_typed_slot_set(RememberedSetType::OLD_TO_SHARED);
            }
        }
    }

    /// Update pointers in sandbox-related pointer tables.
    pub unsafe fn update_pointers_in_pointer_tables(&self) {
        // Process an entry of a pointer table, returning either the relocated object
        // or a null pointer if the object wasn't relocated.
        let process_entry = |content: usize| -> Tagged<ExposedTrustedObject> {
            let heap_obj = cast::<HeapObject, Object, _, TaggedHeapObject>(TaggedObject::with_usize(content));
            let map_word = heap_obj.map_word(RELAXED_LOAD);
            if !map_word.is_forwarding_address() {
                return <Tagged<ExposedTrustedObject>>::new();
            }
            let relocated_object = map_word.to_forwarding_address(heap_obj);
            trusted_cast::<ExposedTrustedObject, HeapObject, _, Tagged<ExposedTrustedObject>>(relocated_object)
        };
        let process_table =
            move |table: Ptr<TrustedPointerTable>,
                  space: Ptr<ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>>| {
                table.iterate_active_entries_in(space, move |handle: u32, content: usize| {
                    let relocated_object: Tagged<ExposedTrustedObject> = process_entry(content);
                    if relocated_object.base.is_null() {
                        return;
                    }
                    // DCHECK_EQ(handle, relocated_object->self_trusted_pointer_handle());
                    table.update(handle, relocated_object.base.base.ptr());
                });
            };
        process_table(self.heap.isolate().trusted_pointer_table(), self.heap.trusted_pointer_space());
        process_table(
            self.heap.isolate().shared_trusted_pointer_table(),
            self.heap.isolate().shared_trusted_pointer_space(),
        );
        let jdt = self.heap.isolate().js_dispatch_table();
        let embedded_data = EmbeddedData::from_blob_with_isolate(self.heap.isolate());
        jdt.iterate_active_entries_in(self.heap.js_dispatch_table_space(), move |handle: JSDispatchHandle| {
            let code_address = jdt.get_code_address(handle);
            let entrypoint_address = jdt.get_entrypoint(handle);
            let relocated_code =
                <Tagged<TrustedObject>>::from_tagged::<ExposedTrustedObject>(process_entry(code_address));
            let code_object_was_relocated = !relocated_code.base.is_null();
            let code = trusted_cast::<Code, Object, TaggedObject, Tagged<Code>>(if code_object_was_relocated {
                TaggedObject::from_tagged_impl(relocated_code.base.base)
            } else {
                TaggedObject::with_usize(code_address)
            });
            let instruction_stream_was_relocated = code.instruction_start() != entrypoint_address;
            if code_object_was_relocated || instruction_stream_was_relocated {
                let old_entrypoint = jdt.get_entrypoint(handle);
                // Ensure tiering trampolines are not overwritten here.
                let new_entrypoint: usize = 'at_once: {
                    if old_entrypoint == embedded_data.instruction_start_of(builtin::StartMaglevOptimizeJob) {
                        break 'at_once old_entrypoint;
                    }
                    if old_entrypoint == embedded_data.instruction_start_of(builtin::OptimizeMaglevEager) {
                        break 'at_once old_entrypoint;
                    }
                    if old_entrypoint == embedded_data.instruction_start_of(builtin::StartTurbofanOptimizeJob) {
                        break 'at_once old_entrypoint;
                    }
                    if old_entrypoint == embedded_data.instruction_start_of(builtin::OptimizeTurbofanEager) {
                        break 'at_once old_entrypoint;
                    }
                    if old_entrypoint == embedded_data.instruction_start_of(builtin::FunctionLogNextExecution) {
                        break 'at_once old_entrypoint;
                    }
                    if old_entrypoint == embedded_data.instruction_start_of(builtin::MarkReoptimizeLazyDeoptimized) {
                        break 'at_once old_entrypoint;
                    }
                    if old_entrypoint == embedded_data.instruction_start_of(builtin::MarkLazyDeoptimized) {
                        break 'at_once old_entrypoint;
                    }
                    if old_entrypoint == embedded_data.instruction_start_of(builtin::MarkFlushed) {
                        break 'at_once old_entrypoint;
                    }
                    code.instruction_start()
                };
                jdt.set_code_and_entrypoint_no_write_barrier(handle, code, new_entrypoint, self.heap.isolate());
                check_implies!(
                    jdt.is_tiering_requested(handle),
                    old_entrypoint == new_entrypoint,
                    c"jdt.IsTieringRequested(handle) implies old_entrypoint == new_entrypoint"
                );
            }
        });
    }

    pub unsafe fn report_aborted_evacuation_candidate_due_to_oom(&self, failed_start: usize, page: Ptr<NormalPage>) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.aborted_evacuation_candidates_due_to_oom.push_back_move(make_pair::<
            Ptr<usize>,
            Ptr<Ptr<NormalPage>>,
            _,
            _,
            usize,
            Ptr<NormalPage>,
        >(failed_start, page));
    }

    pub unsafe fn report_aborted_evacuation_candidate_due_to_flags(&self, page: Ptr<NormalPage>) {
        if page.evacuation_was_aborted() {
            // There could be multiple references leading to pages that should be
            // aborted.
            return;
        }
        page.abort_evacuation();
        self.aborted_evacuation_candidates_due_to_flags.push_back_copy(page);
    }

    pub unsafe fn report_aborted_evacuation_candidate_due_to_running_code(&self, page: Ptr<NormalPage>) {
        raw_hash_set_2::<FlatHashSetPolicy<Ptr<NormalPage>>>::insert::<Ptr<NormalPage>, Ptr<NormalPage>, ()>(
            &self.aborted_evacuation_candidates_due_to_running_code,
            page,
        );
    }
}

pub unsafe fn re_record_page(heap: Ptr<Heap>, failed_start: usize, page: Ptr<NormalPage>) {
    rt::dcheck!(BasePage::evacuation_was_aborted(&*page));
    // Aborted compaction page. We have to record slots here, since we
    // might not have recorded them in first place.

    // Remove mark bits in evacuated area.
    page.marking_bitmap_mut().clear_range::<{ AccessMode::NON_ATOMIC as i32 }>(
        MarkingBitmap::address_to_index(page.area_start()),
        MarkingBitmap::limit_address_to_index(failed_start),
    );
    // Remove outdated slots.
    RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::remove_range(
        page.cast(),
        page.area_start(),
        failed_start,
        EmptyBucketMode::FREE_EMPTY_BUCKETS,
    );
    RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::remove_range_typed(
        page.cast(),
        page.area_start(),
        failed_start,
    );
    RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::remove_range(
        page.cast(),
        page.area_start(),
        failed_start,
        EmptyBucketMode::FREE_EMPTY_BUCKETS,
    );
    // DCHECK_NULL(page->typed_slot_set<OLD_TO_NEW_BACKGROUND>());
    RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::remove_range(
        page.cast(),
        page.area_start(),
        failed_start,
        EmptyBucketMode::FREE_EMPTY_BUCKETS,
    );
    RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::remove_range_typed(
        page.cast(),
        page.area_start(),
        failed_start,
    );
    // Re-record slots and recompute live bytes.
    let mut visitor = EvacuateRecordOnlyVisitor::new(heap);
    LiveObjectVisitor::visit_marked_objects_no_fail_evacuate_record_only_visitor(page, visitor.p());
    page.set_live_bytes(visitor.live_object_size());
    // Array buffers will be processed during pointer updating.
}

impl MarkCompactCollector {
    /// Returns number of aborted pages.
    pub unsafe fn post_process_aborted_evacuation_candidates(&self) -> usize {
        // Actually abort evacuation on pages that ran into OOM during parallel
        // compaction.
        for start_and_page in rt::values(
            self.aborted_evacuation_candidates_due_to_oom.begin_mut().__i,
            self.aborted_evacuation_candidates_due_to_oom.end_mut().__i,
        ) {
            let page = start_and_page.second;
            rt::dcheck!(!BasePage::evacuation_was_aborted(&*page));
            page.abort_evacuation();
        }
        // Re-record slots on aborted pages. Note that pages that were aborted due to
        // OOM have half of their objects copied away while the other half stays in
        // place. In order to be able to re-record slots these pages must be marked as
        // evacuation candidate as there could be multiple such pages that have inter
        // aborted-page references.
        for start_and_page in rt::values(
            self.aborted_evacuation_candidates_due_to_oom.begin_mut().__i,
            self.aborted_evacuation_candidates_due_to_oom.end_mut().__i,
        ) {
            re_record_page(self.heap, start_and_page.first, start_and_page.second);
        }
        for page in rt::values(
            self.aborted_evacuation_candidates_due_to_flags.begin_mut().__i,
            self.aborted_evacuation_candidates_due_to_flags.end_mut().__i,
        ) {
            re_record_page(self.heap, page.area_start(), page);
        }
        let aborted_pages = self
            .aborted_evacuation_candidates_due_to_oom
            .size()
            .wrapping_add(self.aborted_evacuation_candidates_due_to_flags.size());
        let mut aborted_pages_verified: usize = 0;
        for page in
            rt::values(self.old_space_evacuation_pages.begin_mut().__i, self.old_space_evacuation_pages.end_mut().__i)
        {
            rt::dcheck!(BasePage::is_evacuation_candidate(&*page));
            if page.evacuation_was_aborted() {
                // Pages are handled later when the non-aborted ones are released.
                aborted_pages_verified = aborted_pages_verified.wrapping_add(1);
            } else {
                // There's no need to fix flags for successful evacuation candidates as
                // such pages will be released momentarily.
                rt::dcheck!(MutablePage::sweeping_done(&*page));
            }
        }
        for page in
            rt::values(self.new_space_evacuation_pages.begin_mut().__i, self.new_space_evacuation_pages.end_mut().__i)
        {
            if page.evacuation_was_aborted() {
                aborted_pages_verified = aborted_pages_verified.wrapping_add(1);
            }
        }
        check_eq!(aborted_pages_verified, aborted_pages, c"aborted_pages_verified == aborted_pages");
        aborted_pages
    }

    pub unsafe fn release_page(&self, space: Ptr<PagedSpaceBase>, page: Ptr<NormalPage>) {
        space.dyn_remove_page_from_space(page);
        match space.identity() {
            AllocationSpace::SHARED_SPACE => {
                // Old-to-new slots in old objects may be overwritten with references to
                // shared objects. Postpone releasing empty pages so that updating
                // old-to-new slots in dead old objects may access the dead shared
                // objects.
                self.heap_mut().memory_allocator_mut().free(MemoryAllocatorFreeMode::DelayThenRelease, page.cast());
            }
            AllocationSpace::OLD_SPACE | AllocationSpace::NEW_SPACE => {
                self.heap_mut().memory_allocator_mut().free(MemoryAllocatorFreeMode::DelayThenPool, page.cast());
            }
            _ => {
                self.heap_mut().memory_allocator_mut().free(MemoryAllocatorFreeMode::Immediately, page.cast());
            }
        }
    }

    pub unsafe fn start_sweep_new_space(&self) {
        let paged_space = self.heap.paged_new_space().paged_space_mut();
        paged_space.clear_allocator_state();
        self.heap.start_resize_new_space();
        // DCHECK(empty_new_space_pages_to_be_swept.empty());
        let it = paged_space.begin_mut();
        while it.ne(paged_space.end_mut()) {
            let p = (*Ptr::to(&mut it.post_inc_normal_page(0))).deref();
            rt::dcheck!(MutablePage::sweeping_done(&*p));
            rt::dcheck!(!BasePage::is_black_allocated(&*p));
            if p.live_bytes() > 0 {
                // Non-empty pages will be evacuated/promoted.
                continue;
            }
            if paged_space.should_release_empty_page() {
                self.release_page(paged_space.cast(), p);
            } else {
                self.empty_new_space_pages_to_be_swept.push_back_copy(p);
            }
        }
    }

    pub unsafe fn reset_and_relink_black_allocated_page(&self, space: Ptr<PagedSpace>, page: Ptr<NormalPage>) {
        rt::dcheck!(BasePage::is_black_allocated(&*page));
        rt::dcheck!(MutablePage::live_bytes(&*page) == 0);
        rt::dcheck!(BasePage::allocated_bytes(&*page) >= 0);
        rt::dcheck!(MutablePage::marking_bitmap_mut(&*page).is_clean());
        rt::scoped!(OptionalRwxMemoryWriteScope, scope = OptionalRwxMemoryWriteScope::new());
        if page.is_executable() {
            scope.emplace_with_arg::<Ptr<[i8; 19]>, [i8; 19], ()>(Ptr::new(rt::literal(b"For writing flags.\0")));
        }
        page.clear_black_allocation();
        space.increase_allocated_bytes(page.allocated_bytes(), page);
        space.relink_free_list_categories(page);
    }

    pub unsafe fn start_sweep_space(&self, space: Ptr<PagedSpace>) {
        rt::dcheck!(!matches!(BaseSpace::identity(&*space), AllocationSpace::NEW_SPACE));
        space.clear_allocator_state();
        let mut unused_page_present = false;
        let sweeper = self.heap.sweeper();
        // Loop needs to support deletion if live bytes == 0 for a page.
        let it = space.begin_mut();
        while it.ne(space.end_mut()) {
            let p = (*Ptr::to(&mut it.post_inc_normal_page(0))).deref();
            rt::dcheck!(MutablePage::sweeping_done(&*p));
            if p.is_evacuation_candidate() {
                rt::dcheck!(!BasePage::is_black_allocated(&*p));
                rt::dcheck!(!matches!(BaseSpace::identity(&*space), AllocationSpace::NEW_SPACE));
                // Will be processed in Evacuate.
                continue;
            }
            // If the page is black, just reset the flag and don't add the page to the
            // sweeper.
            if p.is_black_allocated() {
                self.reset_and_relink_black_allocated_page(space, p);
                continue;
            }
            // One unused page is kept, all further are released before sweeping them.
            if p.live_bytes() == 0 {
                if unused_page_present {
                    self.release_page(space.cast(), p);
                    continue;
                }
                unused_page_present = true;
            }
            sweeper.add_page(space.identity(), p);
        }
        if FlagValues::STICKY_MARK_BITS.to_value() && matches!(space.identity(), AllocationSpace::OLD_SPACE) {
            space.cast::<StickySpace>().set_old_objects_size(space.size());
        }
    }
}

pub unsafe fn should_delay_freeing_empty_pages(space: Ptr<LargeObjectSpace>) -> bool {
    // Delay releasing dead old large object pages until after pointer updating is
    // done because dead old space objects may have old-to-new slots (which
    // were possibly later overriden with old-to-old references) that are
    // pointing to these pages and will need to be updated.
    if matches!(space.identity(), AllocationSpace::LO_SPACE) {
        return true;
    }
    // Old-to-new slots may also point to shared spaces. Delay releasing so that
    // updating slots in dead old objects can access the dead shared objects.
    if matches!(space.identity(), AllocationSpace::SHARED_LO_SPACE) {
        return true;
    }
    false
}

impl MarkCompactCollector {
    pub unsafe fn sweep_large_space(&self, space: Ptr<LargeObjectSpace>) {
        let mut surviving_object_size: usize = 0;
        let delay_freeing = should_delay_freeing_empty_pages(space);
        let add_to_pool =
            V8_FLAGS.large_page_pool.to_value() && matches!(space.identity(), AllocationSpace::NEW_LO_SPACE);
        let mut free_mode = MemoryAllocatorFreeMode::Immediately;
        if add_to_pool {
            // We don't need to delay freeing for pages that we can pool. The allocator
            // doesn't support `kPool` for large pages, so we choose `DelayThenPool`.
            rt::dcheck!(!add_to_pool || !delay_freeing);
            free_mode = MemoryAllocatorFreeMode::DelayThenPool;
        } else if delay_freeing {
            free_mode = MemoryAllocatorFreeMode::DelayThenRelease;
        } else {
            free_mode = MemoryAllocatorFreeMode::Immediately;
        }
        let it = space.begin_mut();
        while it.ne(space.end_mut()) {
            let current = (*Ptr::to(&mut it.post_inc(0))).deref();
            rt::dcheck!(!BasePage::is_black_allocated(&*current));
            let object = current.get_object();
            if !self.marking_state.is_marked(object) {
                // Object is dead and page can be released.
                space.dyn_remove_page(current);
                self.heap.memory_allocator_mut().free(free_mode, current.cast());
                continue;
            }
            if !FlagValues::STICKY_MARK_BITS.to_value() {
                Ptr::to(&mut MarkBit::from(self.heap.isolate(), object)).clear();
                current.set_live_bytes(0);
            }
            current.marking_progress_tracker().reset_if_enabled();
            surviving_object_size = surviving_object_size.wrapping_add(object.size() as usize);
        }
        space.set_objects_size(surviving_object_size);
    }

    /// Starts sweeping of spaces by contributing on the main thread and setting
    /// up other pages for sweeping. Does not start sweeper tasks.
    pub unsafe fn sweep(&self) {
        rt::dcheck!(!self.sweeper.sweeping_in_progress());
        self.sweeper.initialize_major_sweeping();
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(self.heap.tracer(), ScopeId::MC_SWEEP, ThreadKind::Main));
        {
            let _sweep_scope =
                rt::scoped(GCTracerScope::with_thread_kind(self.heap.tracer(), ScopeId::MC_SWEEP_LO, ThreadKind::Main));
            self.sweep_large_space(self.heap.lo_space().cast());
        }
        {
            let _sweep_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_SWEEP_CODE_LO,
                ThreadKind::Main,
            ));
            self.sweep_large_space(self.heap.code_lo_space().cast());
        }
        if !self.heap.shared_space().is_null() {
            let _sweep_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_SWEEP_SHARED_LO,
                ThreadKind::Main,
            ));
            self.sweep_large_space(self.heap.shared_lo_space().cast());
        }
        {
            let _sweep_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_SWEEP_OLD,
                ThreadKind::Main,
            ));
            self.start_sweep_space(self.heap.old_space().cast());
        }
        {
            let _sweep_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_SWEEP_CODE,
                ThreadKind::Main,
            ));
            self.start_sweep_space(self.heap.code_space().cast());
        }
        if !self.heap.shared_space().is_null() {
            let _sweep_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_SWEEP_SHARED,
                ThreadKind::Main,
            ));
            self.start_sweep_space(self.heap.shared_space().cast());
        }
        {
            let _sweep_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_SWEEP_TRUSTED,
                ThreadKind::Main,
            ));
            self.start_sweep_space(self.heap.trusted_space().cast());
        }
        if !self.heap.shared_trusted_space().is_null() {
            let _sweep_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_SWEEP_SHARED,
                ThreadKind::Main,
            ));
            self.start_sweep_space(self.heap.shared_trusted_space().cast());
        }
        {
            let _sweep_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_SWEEP_TRUSTED_LO,
                ThreadKind::Main,
            ));
            self.sweep_large_space(self.heap.trusted_lo_space().cast());
        }
        if V8_FLAGS.minor_ms.to_value() && !self.heap.new_space().is_null() {
            let _sweep_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_SWEEP_NEW,
                ThreadKind::Main,
            ));
            self.start_sweep_new_space();
        }
        self.sweeper.start_major_sweeping();
    }
}

impl RootMarkingVisitor {
    pub unsafe fn construct(&self, collector: Ptr<MarkCompactCollector>) {
        *self.p().cast::<RootVisitor>().m() = RootVisitor::new();
        self.m().vptr = Ptr::new(rt::table!(ROOT_MARKING_VISITOR_VTABLE));
        self.m().collector = collector;
    }

    pub unsafe fn destroy(&self) { RootVisitor::destroy(self); }

    /// Keep this synced with `RootsReferencesExtractor::visit_running_code()`.
    pub unsafe fn visit_running_code(&self, code_slot: FullObjectSlot, istream_or_smi_zero_slot: FullObjectSlot) {
        let istream_or_smi_zero = istream_or_smi_zero_slot.deref();
        // DCHECK(istream_or_smi_zero == Smi::zero() || IsInstructionStream(istream_or_smi_zero));
        let code = trusted_cast::<Code, Object, _, Tagged<Code>>(code_slot.deref());
        // DCHECK_EQ(code->raw_instruction_stream(), istream_or_smi_zero);
        // We must not remove deoptimization literals which may be needed in
        // order to successfully deoptimize.
        code.iterate_deoptimization_literals(self.p().cast());
        if istream_or_smi_zero.ne(Smi::zero().base) {
            let istream = trusted_cast::<InstructionStream, Object, _, Tagged<InstructionStream>>(istream_or_smi_zero);
            let page = BasePage::from_heap_object_isolate(self.collector.heap_mut().isolate(), istream.base);
            if page.is_evacuation_candidate() {
                self.collector.report_aborted_evacuation_candidate_due_to_running_code(sbx_cast_ptr::<
                    NormalPage,
                    _,
                    CastTraitsNormalPage,
                >(page));
            }
            self.visit_root_pointer(Root::StackRoots, Ptr::null(), istream_or_smi_zero_slot);
        }
        self.visit_root_pointer(Root::StackRoots, Ptr::null(), code_slot);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/mark_compact.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
