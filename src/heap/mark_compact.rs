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
use crate::include::v8_maybe::{Dtor, NewWithZone};
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, Platform, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::{__unwrap_iter_impl, copy_if, sort_with_comp_2};
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::compare::{CmpUnspecifiedParam, gt_strong_ordering_2};
use crate::lib::functional::{__policy_storage, function_5, function_7};
use crate::lib::iterator::{__wrap_iter, back_inserter};
use crate::lib::memory::{
    ConstructWithHeap, Delete, Destroy, allocator, default_delete, make_unique, make_unique_heap,
    make_unique_with_args_unique_ptr, shared_ptr, unique_ptr,
};
use crate::lib::optional::{
    OptionalFnFunction_4, OptionalMutexGuard, OptionalProfilingMigrationObserver, OptionalRwxMemoryWriteScope, optional,
};
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_140_VALUE, SOURCE_LOCATION_IMPL_592_VALUE, SOURCE_LOCATION_IMPL_630_VALUE, source_location,
};
use crate::lib::sstream::stringstream;
use crate::lib::unordered_map::UnorderedMapI32FlatHashSet;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::{
    VectorEvacuator, VectorNativeContext, VectorParallelItem, VectorParallelWorkItem, VectorUpdatingItem,
    VectorUsizePairNormalPage, VectorWeakArrayList, vector,
};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq_3, check_implies, check_null, unreachable};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::small_vector::{ParallelItemList, SmallVector};
use crate::src::base::strong_alias::{ClearFreedMemoryMode, JSDispatchHandle, SafeHeapObjectSize, eq_2};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::baseline::baseline_compiler::Call;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::assert_scope::AllowDeoptimization;
use crate::src::common::code_memory_access::{ThreadIsolation, WritableJitAllocation, WritableJitPage};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AccessMode, AllocationSpace, AllocationType, CodeFlushMode, CompactionSpaceKind, ConcurrencyMode,
    GarbageCollector, HeapObjectReferenceType, NULL_JS_DISPATCH_HANDLE, OBJECT_ALIGNMENT_MASK, PtrComprCageBase,
    RELAXED_LOAD, RELAXED_STORE, RELEASE_STORE, RecordYoungSlot, ThreadKind, TrustedPointerMode, ZAP_VALUE, to_string,
};
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::copies::lib::memory::{
    make_unique_main_marking_visitor, make_unique_page_evacuation_job, make_unique_parallel_clearing_job,
    make_unique_parallel_item, make_unique_pointers_updating_job, make_unique_weak_objects_local,
};
use crate::src::deoptimizer::deoptimize_reason::LazyDeoptimizeReason;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::frames::{InnerPointerToCodeCache, StackFrame, StackFrameIterator, StackFrameIteratorBase};
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::HandleScope;
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::marking_visitor;
use crate::src::heap::allocation_result::AllocationResult;
use crate::src::heap::array_buffer_sweeper::{ArrayBufferSweeper, ArrayBufferSweeperSweepingType, TreatAllYoungAsPromoted};
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, BasicSlotSetAccessMode, EmptyBucketMode, SlotCallbackResult};
use crate::src::heap::base::incremental_marking_schedule::IncrementalMarkingSchedule;
use crate::src::heap::base::worklist::{Worklist, WorklistLocal};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::concurrent_marking::ConcurrentMarking;
use crate::src::heap::cppgc_internal::heap_config::CollectionType;
use crate::src::heap::cppgc_js::cpp_heap::{CppHeap, GarbageCollectionFlagValues};
use crate::src::heap::ephemeron_remembered_set::EphemeronRememberedSet;
use crate::src::heap::evacuation_allocator::EvacuationAllocator;
use crate::src::heap::free_list::FreeMode;
use crate::src::heap::gc_tracer::{GCTracer, GCTracerScope, ScopeId};
use crate::src::heap::heap::{
    Begin, End, ExternalStringTable, Heap, IterateRootsMode, SkipRoot, StackScanMode, WeakObjectRetainer,
};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::{HeapVisitor, UsePrecomputedObjectSize, VisitMapPointer};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::index_generator::IndexGenerator;
use crate::src::heap::large_page::{CastTraitsLargePage, LargePage};
use crate::src::heap::large_spaces::{LargeObjectSpace, NewLargeObjectSpace, OldLargeObjectSpace};
use crate::src::heap::live_object_range::{LiveObjectRange, LiveObjectRangeIterator};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::mark_sweep_utilities::{ExternalStringTableCleanerVisitor, is_cpp_heap_marking_finished};
use crate::src::heap::marking::{LivenessMode, MarkBit, MarkingBitmap, MarkingHelper, WorklistTarget};
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::marking_progress_tracker::MarkingProgressTracker;
use crate::src::heap::marking_state::{MarkingState, MarkingStateBase, NonAtomicMarkingState};
use crate::src::heap::marking_visitor::{FullMarkingVisitorBase, MarkingVisitorBase, RecordRelocSlot};
use crate::src::heap::marking_worklist::{MarkingWorklists, MarkingWorklistsLocal};
use crate::src::heap::memory_allocator::{MemoryAllocator, MemoryAllocatorFreeMode};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::memory_measurement::{MemoryMeasurement, NativeContextInferrer, NativeContextStats};
use crate::src::heap::mutable_page::{CastTraitsMutablePage, MutablePage, RememberedSetType};
use crate::src::heap::new_spaces::{NewSpace, PagedNewSpace, PagedSpaceForNewSpace, SemiSpaceNewSpace};
use crate::src::heap::normal_page::{CastTraitsNormalPage, NormalPage};
use crate::src::heap::object_stats::{ObjectStats, ObjectStatsCollector};
use crate::src::heap::paged_spaces::{
    HeapObjectRange, HeapObjectRangeIterator, OldGenerationMemoryChunkIterator, PagedSpace, PagedSpaceBase, StickySpace,
};
use crate::src::heap::parallel_work_item::ParallelWorkItem;
use crate::src::heap::remembered_set::{RememberedSet, UpdateTypedSlotHelper};
use crate::src::heap::safepoint::GlobalSafepoint;
use crate::src::heap::slot_set::SlotType;
use crate::src::heap::spaces::{
    LargePageIterator, MemoryChunkIterator, NextPage, ObjectIterator, PageIterator, PageIteratorImpl, Space,
};
use crate::src::heap::sweeper::Sweeper;
use crate::src::heap::weak_object_worklists::{
    DispatchHandleAndCode, Ephemeron, HeapObjectAndCode, HeapObjectAndSlot, TrustedObjectAndSlot, WeakObjects,
    WeakObjectsLocal,
};
use crate::src::heap::zapping::{should_zap_garbage, zap_block};
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::init::v8::V8;
use crate::src::logging::code_events::Logger;
use crate::src::logging::tracing_flags::{GC_STATS, TracingFlags};
use crate::src::objects::js_weak_refs;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    CastTraitsImpl, cast, is, sbx_cast, sbx_cast_ptr, sbx_cast_ptr_const, trusted_cast, unchecked_cast,
};
use crate::src::objects::code::{Code, GcSafeCode};
use crate::src::objects::compressed_slots::{
    CompressObject, CompressedHeapObjectSlot, CompressedMaybeObjectSlot, CompressedObjectSlot, InstructionStreamSlot,
    OffHeapCompressedObjectSlot, OffHeapObjectSlot, ProtectedMaybeObjectSlot, ProtectedPointerSlot,
};
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{ELEMENT_SIZE, FixedArray, TaggedArrayBase, WeakArrayList, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{
    ELEMENTS_START_INDEX, ENTRY_SIZE, EphemeronHashTable, EphemeronHashTableShape, HashTable, HashTableBase,
    ObjectHashTableBase,
};
use crate::src::objects::heap_object::{
    HeapObject, is_descriptor_array_heap_object, is_external_string_heap_object, is_free_space_or_filler, is_map,
    is_uncompiled_data_heap_object,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, JSWeakRef, RemoveUnregisterTokenMode, WeakCell};
use crate::src::objects::map::{Map, VisitorId};
use crate::src::objects::map_word::MapWord;
use crate::src::objects::maybe_object::{cleared_trusted_value, cleared_value};
use crate::src::objects::name::Symbol;
use crate::src::objects::object_predicates::{is_heap_object, is_smi_object};
use crate::src::objects::objects::{CastTraitsBytecodeArray, CastTraitsUncompiledData, Object, WriteBarrierMode};
use crate::src::objects::objects_body_descriptors::{
    InstructionStreamBodyDescriptor, VisitEphemeron, VisitPointer, VisitPointerCompressedMaybeObjectSlot,
    VisitPointers, VisitPointersCompressedMaybeObjectSlot, VisitProtectedPointerProtectedMaybeObjectSlot_2,
    VisitProtectedPointer_2,
};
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
use crate::src::sandbox::compactible_external_entity_table::CompactibleExternalEntityTableSpace;
use crate::src::sandbox::cppheap_pointer_table::{CppHeapPointerTable, CppHeapPointerTableEntry};
use crate::src::sandbox::external_entity_table::{ExternalEntityTable, ExternalEntityTableSpace};
use crate::src::sandbox::external_pointer_table::{
    ExternalPointerTable, ExternalPointerTableEntry, ExternalPointerTableSpace,
};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::{JSDispatchEntry, JSDispatchTable};
use crate::src::sandbox::sandbox::outside_sandbox;
use crate::src::sandbox::segmented_table::SegmentedTable;
use crate::src::sandbox::trusted_pointer_table::{TrustedPointerTable, TrustedPointerTableEntry};
use crate::src::sandbox::trusted_pointer_tag::BYTECODE_ARRAY_TRUSTED_POINTER_TAG;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::tracing::tracing_category_observer::TracingCategoryObserver;
use crate::src::utils::utils::{TimedScope, print_isolate, printf};
use crate::src::wasm::wasm_code_pointer_table::{
    WasmCodePointerTable, WasmCodePointerTableEntry, get_process_wide_wasm_code_pointer_table,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapHeapObject;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetNormalPage, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetHeapObject, RawHashSetIteratorHeapObject, ne, ne_4, raw_hash_set_2, raw_hash_set_iterator,
};
use rt::offset_of;
#[cfg(feature = "dchecks")]
use crate::{
    include::v8_internal::is_shared_external_pointer_type, src::heap::heap_allocator::HeapAllocator,
    src::heap::heap_layout::TrustedHeapLayout, src::heap::main_allocator::MainAllocator,
    src::heap::read_only_heap::ReadOnlyHeap, src::heap::slot_set::TypedSlots,
    src::objects::heap_object::is_ephemeron_hash_table,
    src::objects::heap_object::is_js_finalization_registry_heap_object, src::objects::heap_object::is_thin_string,
    src::objects::heap_object::is_weak_cell,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootMarkingVisitor {
    pub base: RootVisitor,
    pub collector: *mut MarkCompactCollector,
}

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
    unsafe fn destroy(this: *mut RootMarkingVisitor) { RootMarkingVisitor::destroy(this) }
}

pub static ROOT_MARKING_VISITOR_VTABLE: rt::Const<(rt::VTable<RootMarkingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RootMarkingVisitorVtable {
            destroy: RootMarkingVisitor::destroy,
            delete: |p0| unsafe {
                RootMarkingVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootMarkingVisitor::visit_root_pointers(
                    p0,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                RootMarkingVisitor::visit_root_pointer(p0, Root::from_raw(p1), p2, rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::visit_compressed_root_pointers(
                    p0 as *mut RootVisitor,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                RootMarkingVisitor::visit_running_code(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0 as *mut RootVisitor, SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        },
    },));

/// Collector for young and old generation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector {
    pub heap: *mut Heap,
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
    pub evacuation_candidates: vector<*mut NormalPage, allocator<*mut NormalPage>>,
    /// Pages that are actually processed during evacuation.
    pub old_space_evacuation_pages: vector<*mut NormalPage, allocator<*mut NormalPage>>,
    pub new_space_evacuation_pages: vector<*mut NormalPage, allocator<*mut NormalPage>>,
    pub aborted_evacuation_candidates_due_to_oom: VectorUsizePairNormalPage,
    pub aborted_evacuation_candidates_due_to_flags: vector<*mut NormalPage, allocator<*mut NormalPage>>,
    pub promoted_large_pages: vector<*mut LargePage, allocator<*mut LargePage>>,
    pub aborted_evacuation_candidates_due_to_running_code: FlatHashSetNormalPage,
    /// Map which stores ephemeron pairs for the linear-time algorithm.
    pub key_to_values: FlatHashMapHeapObject,
    pub marking_state: *mut MarkingState,
    pub non_atomic_marking_state: *mut NonAtomicMarkingState,
    pub sweeper: *mut Sweeper,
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
    pub empty_new_space_pages_to_be_swept: vector<*mut NormalPage, allocator<*mut NormalPage>>,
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
    pub page_metadata: *mut MutablePage,
    pub slot_type: SlotType,
    pub offset: u32,
}

impl MarkCompactCollector {
    #[inline]
    pub unsafe fn epoch(this: *const Self) -> u32 { (*this).epoch }

    #[inline]
    pub unsafe fn code_flush_mode(this: *const Self) -> EnumSet<CodeFlushMode> { (*this).code_flush_mode }

    #[inline]
    pub unsafe fn marking_worklists(this: *mut Self) -> *mut MarkingWorklists { &raw mut (*this).marking_worklists }

    #[inline]
    pub unsafe fn local_marking_worklists(this: *const Self) -> *mut MarkingWorklistsLocal {
        (*this).local_marking_worklists.get()
    }

    #[inline]
    pub unsafe fn weak_objects(this: *mut Self) -> *mut WeakObjects { &raw mut (*this).weak_objects }

    #[inline]
    pub unsafe fn local_weak_objects(this: *mut Self) -> *mut WeakObjectsLocal { (*this).local_weak_objects.get() }

    #[inline]
    pub unsafe fn use_background_threads_in_cycle(this: *const Self) -> bool { (*this).use_background_threads_in_cycle }

    #[inline]
    pub unsafe fn heap_mut(this: *mut Self) -> *mut Heap { (*this).heap }

    #[inline]
    pub unsafe fn heap(this: *const Self) -> *const Heap { (*this).heap }

    // Include the non-inl header before the rest of the headers.

    /// Marks the object and adds it to the worklist.
    #[inline(always)]
    pub unsafe fn mark_object(this: *mut Self, obj: TaggedHeapObject, target_worklist: WorklistTarget) {
        rt::dcheck!(ReadOnlyHeap::contains_heap_object(obj) || Heap::contains((*this).heap, obj));
        MarkingHelper::try_mark_and_push(
            (*this).heap,
            (*this).local_marking_worklists.get(),
            (*this).marking_state,
            target_worklist,
            obj,
        );
    }

    /// Marks the root object and adds it to the worklist.
    #[inline(always)]
    pub unsafe fn mark_root_object(
        this: *mut Self,
        root: Root,
        obj: TaggedHeapObject,
        target_worklist: WorklistTarget,
    ) {
        rt::dcheck!(ReadOnlyHeap::contains_heap_object(obj) || Heap::contains((*this).heap, obj));
        MarkingHelper::try_mark_and_push(
            (*this).heap,
            (*this).local_marking_worklists.get(),
            (*this).marking_state,
            target_worklist,
            obj,
        );
        if (*this).in_conservative_stack_scanning {
            rt::dcheck!(matches!(root, Root::StackRoots));
            let chunk = MemoryChunk::from_heap_object_heap_object(obj);
            let page = sbx_cast_ptr::<MutablePage, BasePage, CastTraitsMutablePage>(MemoryChunk::metadata(chunk));
            if BasePage::is_evacuation_candidate(page as *const BasePage) {
                rt::dcheck!(!(*chunk).in_young_generation());
                Self::report_aborted_evacuation_candidate_due_to_flags(
                    this,
                    sbx_cast_ptr::<NormalPage, MutablePage, CastTraitsNormalPage>(page),
                );
            } else if matches!(BasePage::owner_identity(page as *const BasePage), AllocationSpace::NEW_SPACE) {
                rt::dcheck!(!BasePage::is_large(page as *const BasePage));
                rt::dcheck!(MemoryChunk::is_to_page(chunk));
                if !BasePage::is_quarantined(page as *const BasePage) {
                    BasePage::set_is_quarantined(page as *mut BasePage, true);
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
        if (*host_chunk).should_skip_evacuation_slot_recording() {
            return;
        }
        <Self as RecordSlot<THeapObjectSlot, RECORD_YOUNG, N>>::record_slot(host_chunk, slot, value);
    }

    #[inline(always)]
    pub unsafe fn record_slot_memory_chunk<const N: bool>(
        host_chunk: *mut MemoryChunk,
        slot: CompressedHeapObjectSlot,
        value: TaggedHeapObject,
    ) {
        let value_chunk = MemoryChunk::from_heap_object_heap_object(value) as *const MemoryChunk;
        if !MemoryChunk::is_evacuation_candidate(value_chunk)
            && (matches!(RecordYoungSlot::from_raw(N as u8), RecordYoungSlot::No)
                || !HeapLayout::in_young_generation_memory_chunk(value_chunk, value))
        {
            return;
        }
        let isolate = Isolate::Current() as *const Isolate;
        let host_page = sbx_cast_ptr::<MutablePage, BasePage, CastTraitsMutablePage>(
            MemoryChunk::metadata_with_isolate_mut(host_chunk, isolate),
        );
        let value_page = sbx_cast_ptr_const::<MutablePage, CastTraitsMutablePage>(MemoryChunk::metadata_with_isolate(
            value_chunk,
            isolate,
        ));
        if !matches!(RecordYoungSlot::from_raw(N as u8), RecordYoungSlot::No)
            && HeapLayout::in_young_generation_memory_chunk(value_chunk, value)
        {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, MemoryChunk::offset(host_chunk, slot.base.address()));
        } else if BasePage::is_executable(value_page as *const BasePage) {
            // DCHECK(outside_sandbox(value_chunk->address()));
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_CODE as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, MemoryChunk::offset(host_chunk, slot.base.address()));
        } else if BasePage::is_trusted(host_page as *const BasePage)
            && BasePage::is_trusted(value_page as *const BasePage)
        {
            // DCHECK(outside_sandbox(value_chunk->address()));
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_TRUSTED as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, MemoryChunk::offset(host_chunk, slot.base.address()));
        } else if !BasePage::is_writable_shared(value_page as *const BasePage)
            || Isolate::is_shared_space_isolate(Heap::isolate(BasePage::heap(host_page as *const BasePage)))
        {
            // DCHECK_EQ(host_page->heap(), value_page->heap());
            RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, MemoryChunk::offset(host_chunk, slot.base.address()));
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
        host_chunk: *mut MemoryChunk,
        slot: CompressedObjectSlot,
        value: TaggedHeapObject,
    ) {
        let value_chunk = MemoryChunk::from_heap_object_heap_object(value) as *const MemoryChunk;
        if !MemoryChunk::is_evacuation_candidate(value_chunk)
            && (matches!(RecordYoungSlot::from_raw(N as u8), RecordYoungSlot::No)
                || !HeapLayout::in_young_generation_memory_chunk(value_chunk, value))
        {
            return;
        }
        let isolate = Isolate::Current() as *const Isolate;
        let host_page = sbx_cast_ptr::<MutablePage, BasePage, CastTraitsMutablePage>(
            MemoryChunk::metadata_with_isolate_mut(host_chunk, isolate),
        );
        let value_page = sbx_cast_ptr_const::<MutablePage, CastTraitsMutablePage>(MemoryChunk::metadata_with_isolate(
            value_chunk,
            isolate,
        ));
        if !matches!(RecordYoungSlot::from_raw(N as u8), RecordYoungSlot::No)
            && HeapLayout::in_young_generation_memory_chunk(value_chunk, value)
        {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, MemoryChunk::offset(host_chunk, slot.base.address()));
        } else if BasePage::is_executable(value_page as *const BasePage) {
            // DCHECK(outside_sandbox(value_chunk->address()));
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_CODE as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, MemoryChunk::offset(host_chunk, slot.base.address()));
        } else if BasePage::is_trusted(host_page as *const BasePage)
            && BasePage::is_trusted(value_page as *const BasePage)
        {
            // DCHECK(outside_sandbox(value_chunk->address()));
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_TRUSTED as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, MemoryChunk::offset(host_chunk, slot.base.address()));
        } else if !BasePage::is_writable_shared(value_page as *const BasePage)
            || Isolate::is_shared_space_isolate(Heap::isolate(BasePage::heap(host_page as *const BasePage)))
        {
            // DCHECK_EQ(host_page->heap(), value_page->heap());
            RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, MemoryChunk::offset(host_chunk, slot.base.address()));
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
        host_chunk: *mut MemoryChunk,
        slot: OffHeapCompressedObjectSlot<T>,
        value: TaggedHeapObject,
    ) {
        let value_chunk = MemoryChunk::from_heap_object_heap_object(value) as *const MemoryChunk;
        if !MemoryChunk::is_evacuation_candidate(value_chunk)
            && (matches!(RecordYoungSlot::from_raw(false as u8), RecordYoungSlot::No)
                || !HeapLayout::in_young_generation_memory_chunk(value_chunk, value))
        {
            return;
        }
        let isolate = Isolate::Current() as *const Isolate;
        let host_page = sbx_cast_ptr::<MutablePage, BasePage, CastTraitsMutablePage>(
            MemoryChunk::metadata_with_isolate_mut(host_chunk, isolate),
        );
        let value_page = sbx_cast_ptr_const::<MutablePage, CastTraitsMutablePage>(MemoryChunk::metadata_with_isolate(
            value_chunk,
            isolate,
        ));
        if !matches!(RecordYoungSlot::from_raw(false as u8), RecordYoungSlot::No)
            && HeapLayout::in_young_generation_memory_chunk(value_chunk, value)
        {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, MemoryChunk::offset(host_chunk, slot.base.base.address()));
        } else if BasePage::is_executable(value_page as *const BasePage) {
            // DCHECK(outside_sandbox(value_chunk->address()));
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_CODE as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, MemoryChunk::offset(host_chunk, slot.base.base.address()));
        } else if BasePage::is_trusted(host_page as *const BasePage)
            && BasePage::is_trusted(value_page as *const BasePage)
        {
            // DCHECK(outside_sandbox(value_chunk->address()));
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_TRUSTED as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, MemoryChunk::offset(host_chunk, slot.base.base.address()));
        } else if !BasePage::is_writable_shared(value_page as *const BasePage)
            || Isolate::is_shared_space_isolate(Heap::isolate(BasePage::heap(host_page as *const BasePage)))
        {
            // DCHECK_EQ(host_page->heap(), value_page->heap());
            RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, MemoryChunk::offset(host_chunk, slot.base.base.address()));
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
    unsafe fn record_slot(host_chunk: *mut MemoryChunk, slot: THeapObjectSlot, value: TaggedHeapObject);
}

impl MarkCompactCollector {
    #[inline(always)]
    pub unsafe fn record_slot_memory_chunk_protected_maybe_object_slot(
        host_chunk: *mut MemoryChunk,
        slot: ProtectedMaybeObjectSlot,
        value: TaggedHeapObject,
    ) {
        let value_chunk = MemoryChunk::from_heap_object_heap_object(value) as *const MemoryChunk;
        if !MemoryChunk::is_evacuation_candidate(value_chunk)
            && (matches!(RecordYoungSlot::from_raw(false as u8), RecordYoungSlot::No)
                || !HeapLayout::in_young_generation_memory_chunk(value_chunk, value))
        {
            return;
        }
        let isolate = Isolate::Current() as *const Isolate;
        let host_page = sbx_cast_ptr::<MutablePage, BasePage, CastTraitsMutablePage>(
            MemoryChunk::metadata_with_isolate_mut(host_chunk, isolate),
        );
        let value_page = sbx_cast_ptr_const::<MutablePage, CastTraitsMutablePage>(MemoryChunk::metadata_with_isolate(
            value_chunk,
            isolate,
        ));
        if !matches!(RecordYoungSlot::from_raw(false as u8), RecordYoungSlot::No)
            && HeapLayout::in_young_generation_memory_chunk(value_chunk, value)
        {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, MemoryChunk::offset(host_chunk, slot.base.base.address()));
        } else if BasePage::is_executable(value_page as *const BasePage) {
            // DCHECK(outside_sandbox(value_chunk->address()));
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_CODE as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, MemoryChunk::offset(host_chunk, slot.base.base.address()));
        } else if BasePage::is_trusted(host_page as *const BasePage)
            && BasePage::is_trusted(value_page as *const BasePage)
        {
            // DCHECK(outside_sandbox(value_chunk->address()));
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_TRUSTED as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, MemoryChunk::offset(host_chunk, slot.base.base.address()));
        } else if !BasePage::is_writable_shared(value_page as *const BasePage)
            || Isolate::is_shared_space_isolate(Heap::isolate(BasePage::heap(host_page as *const BasePage)))
        {
            // DCHECK_EQ(host_page->heap(), value_page->heap());
            RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, MemoryChunk::offset(host_chunk, slot.base.base.address()));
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
    unsafe fn record_slot(host_chunk: *mut MemoryChunk, slot: CompressedHeapObjectSlot, value: TaggedHeapObject) {
        MarkCompactCollector::record_slot_memory_chunk::<N_2>(host_chunk, slot, value)
    }
}

impl<const N: u8, const N_2: bool> RecordSlot<CompressedObjectSlot, N, N_2> for MarkCompactCollector {
    #[inline(always)]
    unsafe fn record_slot(host_chunk: *mut MemoryChunk, slot: CompressedObjectSlot, value: TaggedHeapObject) {
        MarkCompactCollector::record_slot_memory_chunk_compressed_object_slot::<N_2>(host_chunk, slot, value)
    }
}

rt::forward!(MarkCompactCollector as RecordSlot<ProtectedMaybeObjectSlot, { RecordYoungSlot::No as u8 }, false>: record_slot(host_chunk: *mut MemoryChunk, slot: ProtectedMaybeObjectSlot, value: TaggedHeapObject) = Self::record_slot_memory_chunk_protected_maybe_object_slot);

impl<T: Copy> RecordSlot<OffHeapCompressedObjectSlot<T>, { RecordYoungSlot::No as u8 }, false>
    for MarkCompactCollector
{
    #[inline(always)]
    unsafe fn record_slot(host_chunk: *mut MemoryChunk, slot: OffHeapCompressedObjectSlot<T>, value: TaggedHeapObject) {
        MarkCompactCollector::record_slot_memory_chunk_off_heap_compressed_object_slot::<T>(host_chunk, slot, value)
    }
}

impl MarkCompactCollector {
    #[inline(always)]
    pub unsafe fn add_transition_array(this: *mut Self, array: Tagged<TransitionArray>) {
        WorklistLocal::push(&raw mut (*Self::local_weak_objects(this)).transition_arrays_local, array);
    }

    #[inline]
    pub unsafe fn is_on_evacuation_candidate(
        obj: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        MemoryChunk::is_evacuation_candidate(MemoryChunk::from_address(obj.base.ptr()))
    }
}

impl RootMarkingVisitor {
    #[inline(always)]
    pub unsafe fn visit_root_pointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        // DCHECK(!MapWord::IsPacked(p.relaxed_load().ptr()));
        Self::mark_object_by_pointer(this, root, p);
    }

    #[inline(always)]
    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.base.lt(end.base) {
            Self::mark_object_by_pointer(this, root, p);
            SlotBase::inc::<{ SLOT_DATA_SIZE_USIZE }>(&raw mut p.base);
        }
    }

    #[inline(always)]
    pub unsafe fn mark_object_by_pointer(this: *mut Self, root: Root, p: FullObjectSlot) {
        let object = p.deref();
        if !is_heap_object(object) {
            return;
        }
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(object);
        let target_worklist =
            MarkingHelper::should_mark_object(MarkCompactCollector::heap_mut((*this).collector), heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        MarkCompactCollector::mark_root_object(
            (*this).collector,
            root,
            heap_object,
            *optional::value(&raw const target_worklist),
        );
    }
}

// ==================================================================
// MarkCompactCollector
// ==================================================================

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn number_of_available_cores() -> i32 {
    if NUM_CORES_GUARD.begin() {
        *NUM_CORES.p() = Platform::number_of_worker_threads(V8::get_current_platform()).wrapping_add(1);
        NUM_CORES_GUARD.end();
    }
    // This number of cores should be greater than zero and never change.
    rt::dcheck!(*NUM_CORES.p() >= 1);
    rt::dcheck!(*NUM_CORES.p() == Platform::number_of_worker_threads(V8::get_current_platform()).wrapping_add(1));
    *NUM_CORES.p()
}

pub static NUM_CORES: rt::Global<i32> = rt::Global::zeroed();

pub static NUM_CORES_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn number_of_parallel_compaction_tasks(heap: *mut Heap) -> i32 {
    let mut tasks: i32 = if V8_FLAGS.parallel_compaction.to_value() { number_of_available_cores() } else { 1 };
    if !Heap::can_promote_young_and_expand_old_generation(heap, tasks.wrapping_mul(NormalPage::PAGE_SIZE) as usize) {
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

impl MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MainMarkingVisitorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FullMarkingVisitorBase::<Self>::destroy(this as *mut FullMarkingVisitorBase<Self>);
    }
}

rt::forward!(MainMarkingVisitor as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl MainMarkingVisitor {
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
    ) {
        FullMarkingVisitorBase::<Self>::construct(
            this as *mut FullMarkingVisitorBase<Self>,
            local_marking_worklists,
            local_weak_objects,
            heap,
            mark_compact_epoch,
            code_flush_mode,
            should_keep_ages_unchanged,
            code_flushing_increase,
        );
        *(this as *mut *const rt::Table) = rt::table!(MAIN_MARKING_VISITOR_VTABLE);
    }

    // Functions required by MarkingVisitorBase.

    #[inline]
    pub unsafe fn record_slot<TSlot: Copy, const RECORD_YOUNG: u8, const N: bool>(
        this: *mut Self,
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
        this: *mut Self,
        host: Tagged<InstructionStream>,
        rinfo: *mut RelocInfo,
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
            destroy: MainMarkingVisitor::destroy,
            delete: |p0| unsafe {
                MainMarkingVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::visit_pointers(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::visit_pointers_compressed_maybe_object_slot(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase::visit_instruction_stream_pointer(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::visit_custom_weak_pointers(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase::visit_pointer(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                MarkingVisitorBase::visit_pointer_compressed_maybe_object_slot(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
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
                MarkingVisitorBase::visit_code_target(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase::visit_embedded_pointer(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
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
                MarkingVisitorBase::visit_external_pointer(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase::visit_cpp_heap_pointer(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::visit_trusted_pointer(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::from_raw(p3),
                )
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase::visit_protected_pointer(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                MarkingVisitorBase::visit_protected_pointer_protected_maybe_object_slot(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                MarkingVisitorBase::visit_trusted_pointer_table_entry(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                MarkingVisitorBase::visit_js_dispatch_table_entry(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                MarkingVisitorBase::visit_js_dispatch_table_entry_instruction_stream(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_map_pointer: |p0, p1| unsafe {
                MarkingVisitorBase::visit_map_pointer(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                    rt::same_bytes(p1),
                )
            },
        },
    },));

impl<TSlot: Copy, const RECORD_YOUNG: u8, const N: bool> marking_visitor::RecordSlot<TSlot, RECORD_YOUNG, N>
    for MainMarkingVisitor
where
    MarkCompactCollector: RecordSlot<TSlot, RECORD_YOUNG, N>,
{
    #[inline(always)]
    unsafe fn record_slot(this: *mut Self, object: TaggedHeapObject, slot: TSlot, target: TaggedHeapObject) {
        MainMarkingVisitor::record_slot::<TSlot, RECORD_YOUNG, N>(this, object, slot, target)
    }
}

rt::forward!(MainMarkingVisitor as RecordRelocSlot: record_reloc_slot(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo, target: TaggedHeapObject) = Self::record_reloc_slot);

impl MarkCompactCollector {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        (*this).heap = heap;
        Mutex::construct(&raw mut (*this).mutex);
        Semaphore::construct(&raw mut (*this).page_parallel_job_semaphore, 0);
        (*this).uses_shared_heap = Isolate::has_shared_space(Heap::isolate((*this).heap));
        (*this).is_shared_space_isolate = Isolate::is_shared_space_isolate(Heap::isolate((*this).heap));
        (*this).compacting = false;
        (*this).black_allocation = false;
        (*this).have_code_to_deoptimize = false;
        (*this).parallel_marking = false;
        MarkingWorklists::construct(&raw mut (*this).marking_worklists);
        (*this).local_marking_worklists = unique_ptr::new();
        WeakObjects::construct(&raw mut (*this).weak_objects);
        (*this).marking_visitor = unique_ptr::new();
        (*this).local_weak_objects = unique_ptr::new();
        (*this).native_context_stats = NativeContextStats::new();
        (*this).evacuation_candidates = vector::new();
        (*this).old_space_evacuation_pages = vector::new();
        (*this).new_space_evacuation_pages = vector::new();
        (*this).aborted_evacuation_candidates_due_to_oom = VectorUsizePairNormalPage::new();
        (*this).aborted_evacuation_candidates_due_to_flags = vector::new();
        (*this).promoted_large_pages = vector::new();
        (*this).aborted_evacuation_candidates_due_to_running_code = FlatHashSetNormalPage::new();
        (*this).key_to_values = FlatHashMapHeapObject::new();
        (*this).marking_state = Heap::marking_state((*this).heap);
        (*this).non_atomic_marking_state = Heap::non_atomic_marking_state((*this).heap);
        (*this).sweeper = Heap::sweeper((*this).heap);
        (*this).epoch = 0;
        (*this).code_flush_mode = <EnumSet<CodeFlushMode>>::new();
        (*this).empty_new_space_pages_to_be_swept = vector::new();
        (*this).use_background_threads_in_cycle = false;
        (*this).in_conservative_stack_scanning = false;
    }

    pub unsafe fn destroy(this: *mut Self) {
        vector::destroy(&raw mut (*this).empty_new_space_pages_to_be_swept);
        FlatHashMapHeapObject::destroy::<0>(&raw mut (*this).key_to_values);
        FlatHashSetNormalPage::destroy(&raw mut (*this).aborted_evacuation_candidates_due_to_running_code);
        vector::destroy(&raw mut (*this).promoted_large_pages);
        vector::destroy(&raw mut (*this).aborted_evacuation_candidates_due_to_flags);
        VectorUsizePairNormalPage::destroy(&raw mut (*this).aborted_evacuation_candidates_due_to_oom);
        vector::destroy(&raw mut (*this).new_space_evacuation_pages);
        vector::destroy(&raw mut (*this).old_space_evacuation_pages);
        vector::destroy(&raw mut (*this).evacuation_candidates);
        NativeContextStats::destroy(&raw mut (*this).native_context_stats);
        unique_ptr::<WeakObjectsLocal, default_delete<WeakObjectsLocal>>::destroy_2::<()>(
            &raw mut (*this).local_weak_objects,
        );
        unique_ptr::destroy::<(), (), ()>(&raw mut (*this).marking_visitor);
        WeakObjects::destroy(&raw mut (*this).weak_objects);
        unique_ptr::<MarkingWorklistsLocal, default_delete<MarkingWorklistsLocal>>::destroy_2::<()>(
            &raw mut (*this).local_marking_worklists,
        );
        MarkingWorklists::destroy(&raw mut (*this).marking_worklists);
        Semaphore::destroy(&raw mut (*this).page_parallel_job_semaphore);
        Mutex::destroy(&raw mut (*this).mutex);
    }
}

rt::forward!(MarkCompactCollector as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl MarkCompactCollector {
    pub unsafe fn tear_down(this: *mut Self) {
        if IncrementalMarking::is_major_marking(Heap::incremental_marking((*this).heap)) {
            MarkingWorklistsLocal::publish((*this).local_marking_worklists.arrow());
            MarkingBarrier::publish_if_needed(LocalHeap::marking_barrier((*(*this).heap).main_thread_local_heap));
            // Marking barriers of LocalHeaps will be published in their destructors.
            MarkingWorklists::clear(&raw mut (*this).marking_worklists);
            WeakObjectsLocal::publish(Self::local_weak_objects(this));
            WeakObjects::clear(Self::weak_objects(this));
        }
    }

    pub unsafe fn add_evacuation_candidate(this: *mut Self, p: *mut NormalPage) {
        rt::dcheck!(!BasePage::never_evacuate(p as *const BasePage));
        rt::dcheck!(!BasePage::is_black_allocated(p as *const BasePage));
        if V8_FLAGS.trace_evacuation_candidates.to_value() {
            print_isolate(
                Heap::isolate((*this).heap) as *mut rt::c_void,
                c"Evacuation candidate: Free bytes: %6zu. Free Lists length: %4d.\n".as_ptr(),
                rt::va!(
                    BasePage::area_size(p as *const BasePage)
                        .wrapping_sub(BasePage::allocated_bytes(p as *const BasePage)),
                    MutablePage::compute_free_lists_length(p as *mut MutablePage)
                ),
            );
        }
        NormalPage::mark_evacuation_candidate(p);
        vector::push_back_copy(&raw mut (*this).evacuation_candidates, p);
    }
}

pub unsafe fn trace_fragmentation(space: *mut PagedSpace) {
    let number_of_pages = PagedSpaceBase::count_total_pages(space as *const PagedSpaceBase);
    let reserved = number_of_pages.wrapping_mul(PagedSpaceBase::area_size(space as *const PagedSpaceBase)) as isize;
    let free = reserved.wrapping_sub(Space::size_of_objects(space as *const Space) as isize);
    printf(
        c"[%s]: %d pages, %d (%.1f%%) free\n".as_ptr(),
        rt::va!(
            to_string(BaseSpace::identity(space as *const BaseSpace)),
            number_of_pages,
            free as i32,
            free as f64 * 1e02 / reserved as f64
        ),
    );
}

impl MarkCompactCollector {
    /// Returns whether compaction is running.
    pub unsafe fn start_compaction(this: *mut Self, mode: StartCompactionMode) -> bool {
        rt::dcheck!(!(*this).compacting);
        // DCHECK(evacuation_candidates.empty());
        // Bailouts for completely disabled compaction.
        if !V8_FLAGS.compact.to_value() || Isolate::serializer_enabled(Heap::isolate((*this).heap)) {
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
            && !Heap::should_reduce_memory((*this).heap)
            && !Heap::should_optimize_for_memory_usage((*this).heap)
        {
            return false;
        }
        // For --no-compact-with-stack we can bail out for atomic GCs with a stack
        // present. For non-atomic GCs the final atomic pause could still be triggered
        // from a task.
        if !V8_FLAGS.compact_with_stack.to_value()
            && matches!(mode, StartCompactionMode::Atomic)
            && Heap::is_gc_with_stack((*this).heap)
        {
            return false;
        }
        Self::collect_evacuation_candidates(this, Heap::old_space((*this).heap) as *mut PagedSpace);
        // Don't compact shared space when CSS is enabled, since there may be
        // DirectHandles on stacks of client isolates.
        if !matches!(Heap::conservative_stack_scanning_mode_for_major_gc((*this).heap), StackScanMode::Full)
            && !Heap::shared_space((*this).heap).is_null()
        {
            Self::collect_evacuation_candidates(this, Heap::shared_space((*this).heap) as *mut PagedSpace);
        }
        Self::collect_evacuation_candidates(this, Heap::trusted_space((*this).heap) as *mut PagedSpace);
        if Isolate::allows_code_compaction(Heap::isolate((*this).heap)) {
            Self::collect_evacuation_candidates(this, Heap::code_space((*this).heap) as *mut PagedSpace);
        } else if V8_FLAGS.trace_fragmentation.to_value() {
            trace_fragmentation(Heap::code_space((*this).heap) as *mut PagedSpace);
        }
        (*this).compacting = !vector::empty(&raw const (*this).evacuation_candidates);
        (*this).compacting
    }
}

/// Helper function to get the bytecode flushing mode based on the flags. This
/// is required because it is not safe to access flags in concurrent marker.
pub unsafe fn get_code_flush_mode(isolate: *mut Isolate) -> EnumSet<CodeFlushMode> {
    if Isolate::disable_bytecode_flushing(isolate) {
        return <EnumSet<CodeFlushMode>>::new();
    }
    let mut code_flush_mode = <EnumSet<CodeFlushMode>>::new();
    if V8_FLAGS.flush_bytecode.to_value() {
        <EnumSet<CodeFlushMode>>::add(&raw mut code_flush_mode, CodeFlushMode::FlushBytecode);
    }
    if V8_FLAGS.flush_baseline_code.to_value() {
        <EnumSet<CodeFlushMode>>::add(&raw mut code_flush_mode, CodeFlushMode::FlushBaselineCode);
    }
    if V8_FLAGS.stress_flush_code.to_value() {
        // This is to check tests accidentally don't miss out on adding either flush
        // bytecode or flush code along with stress flush code. stress_flush_code
        // doesn't do anything if either one of them isn't enabled.
        // DCHECK(v8_flags.fuzzing || v8_flags.flush_baseline_code || v8_flags.flush_bytecode);
        <EnumSet<CodeFlushMode>>::add(&raw mut code_flush_mode, CodeFlushMode::ForceFlush);
    }
    if Heap::is_last_resort_gc(Isolate::heap_mut(isolate)) {
        <EnumSet<CodeFlushMode>>::add(&raw mut code_flush_mode, CodeFlushMode::ForceFlush);
    }
    code_flush_mode
}

impl MarkCompactCollector {
    pub unsafe fn start_marking(this: *mut Self, mut schedule: shared_ptr<IncrementalMarkingSchedule>) {
        let _schedule = rt::guard(&raw mut schedule);
        // The state for background thread is saved here and maintained for the whole
        // GC cycle. Both CppHeap and regular V8 heap will refer to this flag.
        (*this).use_background_threads_in_cycle = Heap::should_use_background_threads((*this).heap);
        if FlagValues::STICKY_MARK_BITS.to_value() {
            Heap::unmark(Self::heap_mut(this));
        }
        // We can clear this remembered set once we start incremental marking. During
        // incremental marking the markers will record ephemeron keys in OLD_TO_NEW
        // instead.
        UnorderedMapI32FlatHashSet::clear(EphemeronRememberedSet::tables(Heap::ephemeron_remembered_set((*this).heap)));
        CompactibleExternalEntityTableSpace::start_compacting_if_needed::<
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRY_SIZE },
            { SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
        >(Heap::young_external_pointer_space((*this).heap)
            as *mut CompactibleExternalEntityTableSpace<ExternalPointerTableEntry>);
        CompactibleExternalEntityTableSpace::start_compacting_if_needed::<
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRY_SIZE },
            { SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
        >(Heap::old_external_pointer_space((*this).heap)
            as *mut CompactibleExternalEntityTableSpace<ExternalPointerTableEntry>);
        CompactibleExternalEntityTableSpace::start_compacting_if_needed::<
            { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
            { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::ENTRY_SIZE },
            { SegmentedTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
        >(Heap::cpp_heap_pointer_space((*this).heap)
            as *mut CompactibleExternalEntityTableSpace<CppHeapPointerTableEntry>);
        if Isolate::owns_shareable_data(Heap::isolate((*this).heap)) {
            CompactibleExternalEntityTableSpace::start_compacting_if_needed::<
                { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
                { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRY_SIZE },
                { SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
            >(Isolate::shared_external_pointer_space(Heap::isolate((*this).heap))
                as *mut CompactibleExternalEntityTableSpace<ExternalPointerTableEntry>);
        }
        // CppHeap's marker must be initialized before the V8 marker to allow
        // exchanging of worklists.
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_EMBEDDER_PROLOGUE);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_EMBEDDER_PROLOGUE);
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer(Self::heap_mut(this)),
                ScopeId::MC_MARK_EMBEDDER_PROLOGUE,
                ThreadKind::Main,
            ));
            CppHeap::initialize_marking(
                CppHeap::from(Heap::cpp_heap((*this).heap)),
                CollectionType::Major,
                shared_ptr::new_copy(schedule),
                <Flags<GarbageCollectionFlagValues, u8>>::from_flag_garbage_collection_flag_values(
                    GarbageCollectionFlagValues::NoFlags,
                ),
            );
        }
        rt::object!(vector<usize, allocator<usize>>, contexts = MemoryMeasurement::start_processing(Heap::memory_measurement((*this).heap)));
        if V8_FLAGS.stress_per_context_marking_worklist.to_value() {
            vector::clear(contexts);
            let _handle_scope = rt::scoped(HandleScope::new(Heap::isolate((*this).heap)));
            {
                rt::object!(VectorNativeContext, range = Heap::find_all_native_contexts((*this).heap));
                for context in
                    rt::values(VectorNativeContext::begin_mut(range).__i, VectorNativeContext::end_mut(range).__i)
                {
                    vector::<usize, allocator<usize>>::push_back_usize(
                        contexts,
                        HeapObject::ptr(context.arrow().arrow() as *const HeapObject),
                    );
                }
            }
        }
        GCTracer::notify_marking_start(Heap::tracer((*this).heap));
        (*this).code_flush_mode = get_code_flush_mode(Heap::isolate((*this).heap));
        MarkingWorklists::create_context_worklists(&raw mut (*this).marking_worklists, contexts);
        unique_ptr::assign_move_unique_ptr(
            &raw mut (*this).local_marking_worklists,
            &mut rt::scoped(make_unique_with_args_unique_ptr::<MarkingWorklistsLocal, _, _>(
                &raw mut (*this).marking_worklists,
                &mut rt::scoped(CppHeap::create_cpp_marking_state_for_mutator_thread(CppHeap::from(
                    (*(*this).heap).cpp_heap,
                )))
                .0,
            ))
            .0,
        );
        unique_ptr::assign_move_unique_ptr(
            &raw mut (*this).local_weak_objects,
            &mut rt::scoped(make_unique_weak_objects_local(Self::weak_objects(this))).0,
        );
        unique_ptr::assign_move::<(), (), ()>(
            &raw mut (*this).marking_visitor,
            &mut rt::scoped(make_unique_main_marking_visitor(
                (*this).local_marking_worklists.get(),
                (*this).local_weak_objects.get(),
                (*this).heap,
                Self::epoch(this),
                Self::code_flush_mode(this),
                Heap::should_current_gc_keep_ages_unchanged((*this).heap),
                GCTracer::code_flushing_increase(Heap::tracer((*this).heap)),
            ))
            .0,
        );
        // This method evicts SFIs with flushed bytecode from the cache before
        // iterating the compilation cache as part of the root set. SFIs that get
        // flushed in this GC cycle will get evicted out of the cache in the next GC
        // cycle. The SFI will remain in the cache until then and may remain in the
        // cache even longer in case the SFI is re-compiled.
        CompilationCache::mark_compact_prologue(Isolate::compilation_cache(Heap::isolate((*this).heap)));
    }

    pub unsafe fn maybe_enable_background_threads_in_cycle(this: *mut Self, origin: MarkCompactCollectorCallOrigin) {
        if V8_FLAGS.concurrent_marking.to_value() && !(*this).use_background_threads_in_cycle {
            // With --parallel_pause_for_gc_in_background we force background threads in
            // the atomic pause.
            let force_background_threads = V8_FLAGS.parallel_pause_for_gc_in_background.to_value()
                && matches!(origin, MarkCompactCollectorCallOrigin::AtomicGC);
            (*this).use_background_threads_in_cycle =
                force_background_threads || Heap::should_use_background_threads(Self::heap_mut(this));
            if (*this).use_background_threads_in_cycle {
                ConcurrentMarking::reschedule_job_if_needed(
                    Heap::concurrent_marking((*this).heap),
                    GarbageCollector::MARK_COMPACTOR,
                    TaskPriority::UserVisible,
                );
                CppHeap::re_enable_concurrent_marking(CppHeap::from((*(*this).heap).cpp_heap));
            }
        }
    }

    /// Performs a global garbage collection.
    pub unsafe fn collect_garbage(this: *mut Self) {
        // Make sure that prepare() has been called. The individual steps below will
        // update the state as they proceed.
        // DCHECK(state == PREPARE_GC);
        Self::maybe_enable_background_threads_in_cycle(this, MarkCompactCollectorCallOrigin::AtomicGC);
        Self::mark_live_objects(this);
        CppHeap::process_cross_thread_weakness(CppHeap::from((*(*this).heap).cpp_heap));
        // This will walk dead object graphs and so requires that all references are
        // still intact.
        Self::record_object_stats(this);
        Self::clear_non_live_references(this);
        Self::verify_marking(this);
        CppHeap::finish_marking_and_process_weakness(CppHeap::from((*(*this).heap).cpp_heap));
        MemoryMeasurement::finish_processing(
            Heap::memory_measurement((*this).heap),
            &raw const (*this).native_context_stats,
        );
        Self::sweep(this);
        Self::evacuate(this);
        Self::finish(this);
    }

    pub unsafe fn compute_evacuation_heuristics(
        this: *mut Self,
        area_size: usize,
        target_fragmentation_percent: *mut i32,
        max_evacuated_bytes: *mut usize,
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
        if Heap::should_reduce_memory((*this).heap) {
            *target_fragmentation_percent = target_fragmentation_percent_for_reduce_memory;
            *max_evacuated_bytes = max_evacuated_bytes_for_reduce_memory;
        } else if Heap::should_optimize_for_memory_usage((*this).heap) {
            *target_fragmentation_percent = target_fragmentation_percent_for_optimize_memory;
            *max_evacuated_bytes = max_evacuated_bytes_for_optimize_memory;
        } else {
            let estimated_compaction_speed =
                GCTracer::compaction_speed_in_bytes_per_millisecond(Heap::tracer((*this).heap));
            if estimated_compaction_speed.base.base.base.base.base.has_value() {
                // Estimate the target fragmentation based on traced compaction speed
                // and a goal for a single page.
                let estimated_ms_per_area: f64 =
                    1.0 + area_size as f64 / *optional::deref(&raw const estimated_compaction_speed);
                *target_fragmentation_percent =
                    rt::f64_to_i32(1e02 - (1e02 * target_ms_per_area) as f64 / estimated_ms_per_area);
                if *target_fragmentation_percent < target_fragmentation_percent_for_reduce_memory {
                    *target_fragmentation_percent = target_fragmentation_percent_for_reduce_memory;
                }
            } else {
                *target_fragmentation_percent = target_fragmentation_percent_2;
            }
            *max_evacuated_bytes = max_evacuated_bytes_2;
        }
    }

    pub unsafe fn collect_evacuation_candidates(this: *mut Self, space: *mut PagedSpace) {
        rt::dcheck!(
            matches!(BaseSpace::identity(space as *const BaseSpace), AllocationSpace::OLD_SPACE)
                || matches!(BaseSpace::identity(space as *const BaseSpace), AllocationSpace::CODE_SPACE)
                || matches!(BaseSpace::identity(space as *const BaseSpace), AllocationSpace::SHARED_SPACE)
                || matches!(BaseSpace::identity(space as *const BaseSpace), AllocationSpace::TRUSTED_SPACE)
        );
        let number_of_pages = PagedSpaceBase::count_total_pages(space as *const PagedSpaceBase);
        let area_size = PagedSpaceBase::area_size(space as *const PagedSpaceBase) as usize;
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
            Self::compute_evacuation_heuristics(
                this,
                area_size,
                &raw mut target_fragmentation_percent,
                &raw mut max_evacuated_bytes,
            );
            free_bytes_threshold = (target_fragmentation_percent as usize).wrapping_mul(area_size / 100);
        }
        // Pairs of (live_bytes_in_page, page).
        rt::scoped!(VectorUsizePairNormalPage, pages = VectorUsizePairNormalPage::new());
        VectorUsizePairNormalPage::reserve(&raw mut pages, number_of_pages as usize);
        rt::dcheck!(!Sweeper::sweeping_in_progress((*this).sweeper));
        let mut begin = PagedSpaceBase::begin_mut(space as *mut PagedSpaceBase);
        let end = PagedSpaceBase::end_mut(space as *mut PagedSpaceBase);
        while begin.ne(end) {
            'next: {
                let p = PageIterator::deref(&raw mut begin);
                if BasePage::never_evacuate(p as *const BasePage)
                    || !BasePage::can_allocate_on_chunk(p as *const BasePage)
                {
                    break 'next;
                }
                if BasePage::is_pinned_for_testing(p as *const BasePage) {
                    break 'next;
                }
                // Invariant: Evacuation candidates are just created when marking is
                // started. This means that sweeping has finished. Furthermore, at the end
                // of a GC all evacuation candidates are cleared and their slot buffers are
                // released.
                check!(!BasePage::is_evacuation_candidate(p as *const BasePage), c"!p->is_evacuation_candidate()");
                check_null!(
                    MutablePage::slot_set::<{ RememberedSetType::OLD_TO_OLD as u32 }>(p as *mut MutablePage),
                    c"(p->slot_set<OLD_TO_OLD>()) == nullptr"
                );
                check_null!(
                    MutablePage::typed_slot_set::<{ RememberedSetType::OLD_TO_OLD as u32 }>(p as *mut MutablePage),
                    c"(p->typed_slot_set<OLD_TO_OLD>()) == nullptr"
                );
                check!(MutablePage::sweeping_done(p as *const MutablePage), c"p->SweepingDone()");
                rt::dcheck!(BasePage::area_size(p as *const BasePage) == area_size);
                if in_standard_path {
                    // Only the pages with at more than |free_bytes_threshold| free bytes are
                    // considered for evacuation.
                    if area_size.wrapping_sub(BasePage::allocated_bytes(p as *const BasePage)) >= free_bytes_threshold {
                        VectorUsizePairNormalPage::push_back(
                            &raw mut pages,
                            make_pair(BasePage::allocated_bytes(p as *const BasePage), p),
                        );
                    }
                } else {
                    VectorUsizePairNormalPage::push_back(
                        &raw mut pages,
                        make_pair(BasePage::allocated_bytes(p as *const BasePage), p),
                    );
                }
            }
            PageIterator::inc(&raw mut begin);
        }
        let mut candidate_count: i32 = 0;
        let mut total_live_bytes: usize = 0;
        let reduce_memory = Heap::should_reduce_memory((*this).heap);
        if V8_FLAGS.manual_evacuation_candidates_selection.to_value() {
            let mut i: usize = 0;
            while i < VectorUsizePairNormalPage::size(&raw const pages) {
                let p = (*VectorUsizePairNormalPage::index_mut(&raw mut pages, i)).second;
                if BasePage::is_forced_evacuation_candidate_for_testing(p as *const BasePage) {
                    candidate_count = candidate_count.wrapping_add(1);
                    total_live_bytes =
                        total_live_bytes.wrapping_add((*VectorUsizePairNormalPage::index_mut(&raw mut pages, i)).first);
                    BasePage::set_forced_evacuation_candidate_for_testing(p as *mut BasePage, false);
                    Self::add_evacuation_candidate(this, p);
                }
                i += 1;
            }
        } else if V8_FLAGS.stress_compaction_random.to_value() {
            let fraction = RandomNumberGenerator::next_double(Isolate::fuzzer_rng(Heap::isolate((*this).heap)));
            let pages_to_mark_count: usize =
                rt::f64_to_usize(fraction * VectorUsizePairNormalPage::size(&raw const pages).wrapping_add(1) as f64);
            {
                rt::object!(vector<usize, allocator<usize>>, range = RandomNumberGenerator::next_sample(Isolate::fuzzer_rng(Heap::isolate((*this).heap)), VectorUsizePairNormalPage::size(&raw const pages), pages_to_mark_count));
                for i in rt::values(vector::begin_mut(range).__i, vector::end_mut(range).__i) {
                    candidate_count = candidate_count.wrapping_add(1);
                    total_live_bytes =
                        total_live_bytes.wrapping_add((*VectorUsizePairNormalPage::index_mut(&raw mut pages, i)).first);
                    Self::add_evacuation_candidate(
                        this,
                        (*VectorUsizePairNormalPage::index_mut(&raw mut pages, i)).second,
                    );
                }
            }
        } else if V8_FLAGS.stress_compaction.to_value() {
            let mut i: usize = 0;
            while i < VectorUsizePairNormalPage::size(&raw const pages) {
                let p = (*VectorUsizePairNormalPage::index_mut(&raw mut pages, i)).second;
                candidate_count = candidate_count.wrapping_add(1);
                total_live_bytes =
                    total_live_bytes.wrapping_add((*VectorUsizePairNormalPage::index_mut(&raw mut pages, i)).first);
                Self::add_evacuation_candidate(this, p);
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
                pair<usize, *mut NormalPage>,
                *mut pair<usize, *mut NormalPage>,
                __unwrap_iter_impl<__wrap_iter<*mut pair<usize, *mut NormalPage>>>,
            >(
                VectorUsizePairNormalPage::begin_mut(&raw mut pages),
                VectorUsizePairNormalPage::end_mut(&raw mut pages),
                |a: pair<usize, *mut NormalPage>, b: pair<usize, *mut NormalPage>| a.first < b.first,
            );
            let mut i: usize = 0;
            while i < VectorUsizePairNormalPage::size(&raw const pages) {
                let live_bytes = (*VectorUsizePairNormalPage::index_mut(&raw mut pages, i)).first;
                rt::dcheck!(area_size >= live_bytes);
                if V8_FLAGS.compact_on_every_full_gc.to_value()
                    || total_live_bytes.wrapping_add(live_bytes) <= max_evacuated_bytes
                {
                    candidate_count = candidate_count.wrapping_add(1);
                    total_live_bytes = total_live_bytes.wrapping_add(live_bytes);
                }
                if V8_FLAGS.trace_fragmentation_verbose.to_value() {
                    print_isolate(Heap::isolate((*this).heap) as *mut rt::c_void, c"compaction-selection-page: space=%s free_bytes_page=%zu fragmentation_limit_kb=%zu fragmentation_limit_percent=%d sum_compaction_kb=%zu compaction_limit_kb=%zu\n".as_ptr(), rt::va!(to_string(BaseSpace::identity(space as *const BaseSpace)), area_size.wrapping_sub(live_bytes) / KB as usize, free_bytes_threshold / KB as usize, target_fragmentation_percent, total_live_bytes / KB as usize, max_evacuated_bytes / KB as usize));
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
                Self::add_evacuation_candidate(
                    this,
                    (*VectorUsizePairNormalPage::index_mut(&raw mut pages, i as usize)).second,
                );
            }
        }
        if V8_FLAGS.trace_fragmentation.to_value() {
            print_isolate(
                Heap::isolate((*this).heap) as *mut rt::c_void,
                c"compaction-selection: space=%s reduce_memory=%d pages=%d total_live_bytes=%zu\n".as_ptr(),
                rt::va!(
                    to_string(BaseSpace::identity(space as *const BaseSpace)),
                    reduce_memory as i32,
                    candidate_count,
                    total_live_bytes / KB as usize
                ),
            );
        }
    }

    /// Prepares for GC by resetting relocation info in old and map spaces and
    /// choosing spaces to compact.
    pub unsafe fn prepare(this: *mut Self) {
        rt::dcheck!(!Sweeper::sweeping_in_progress((*this).sweeper));
        rt::dcheck!(
            !IncrementalMarking::is_marking(Heap::incremental_marking((*this).heap))
                || IncrementalMarking::is_major_marking(Heap::incremental_marking((*this).heap))
        );
        if !IncrementalMarking::is_marking(Heap::incremental_marking((*this).heap)) {
            Self::start_compaction(this, StartCompactionMode::Atomic);
            Self::start_marking(this, <shared_ptr<IncrementalMarkingSchedule>>::new());
            {
                rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_EMBEDDER_PROLOGUE);
                rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_EMBEDDER_PROLOGUE);
                let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                    Heap::tracer((*this).heap),
                    ScopeId::MC_MARK_EMBEDDER_PROLOGUE,
                    ThreadKind::Main,
                ));
                // `start_marking()` immediately starts marking which requires V8 worklists
                // to be set up.
                CppHeap::start_marking(CppHeap::from((*(*this).heap).cpp_heap));
            }
        }
        let new_space = Heap::new_space((*this).heap);
        if !new_space.is_null() {
            NewSpace::dyn_garbage_collection_prologue(new_space);
        }
    }

    /// Stop concurrent marking (either by preempting it right away or waiting for
    /// it to complete as requested by |stop_request|).
    pub unsafe fn finish_concurrent_marking(this: *mut Self) {
        // finish_concurrent_marking is called for both, concurrent and parallel,
        // marking. It is safe to call this function when tasks are already finished.
        // DCHECK_EQ(heap->concurrent_marking()->garbage_collector(), GarbageCollector::MARK_COMPACTOR);
        if V8_FLAGS.parallel_marking.to_value() || V8_FLAGS.concurrent_marking.to_value() {
            ConcurrentMarking::join(Heap::concurrent_marking((*this).heap));
            ConcurrentMarking::flush_memory_chunk_data(Heap::concurrent_marking((*this).heap));
            ConcurrentMarking::flush_native_contexts(
                Heap::concurrent_marking((*this).heap),
                &raw mut (*this).native_context_stats,
            );
        }
        CppHeap::finish_concurrent_marking_if_needed(CppHeap::from((*(*this).heap).cpp_heap));
    }

    pub unsafe fn verify_marking(this: *mut Self) {
        check!(
            MarkingWorklistsLocal::is_empty((*this).local_marking_worklists.arrow()),
            c"local_marking_worklists_->IsEmpty()"
        );
        rt::dcheck!(IncrementalMarking::is_stopped(Heap::incremental_marking((*this).heap)));
    }
}

pub unsafe fn shrink_pages_to_object_sizes(heap: *mut Heap, space: *mut OldLargeObjectSpace) {
    let mut surviving_object_size: usize = 0;
    let mut it = LargeObjectSpace::begin_mut(space as *mut LargeObjectSpace);
    while it.ne(LargeObjectSpace::end_mut(space as *mut LargeObjectSpace)) {
        let current = LargePageIterator::deref(&mut LargePageIterator::post_inc(&raw mut it, 0));
        let object = LargePage::get_object(current);
        let object_size = HeapObject::size(object.arrow()) as usize;
        LargeObjectSpace::shrink_page_to_object_size(space as *mut LargeObjectSpace, current, object, object_size);
        surviving_object_size = surviving_object_size.wrapping_add(object_size);
    }
    LargeObjectSpace::set_objects_size(space as *mut LargeObjectSpace, surviving_object_size);
}

impl MarkCompactCollector {
    /// Finishes GC, performs heap verification if enabled.
    pub unsafe fn finish(this: *mut Self) {
        {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_SWEEP,
                ThreadKind::Main,
            ));
            // Delay releasing empty new space pages and dead new large object pages
            // until after pointer updating is done because dead old space objects may
            // have slots pointing to these pages and will need to be updated.
            // DCHECK_IMPLIES(!v8_flags.minor_ms, empty_new_space_pages_to_be_swept.empty());
            if !vector::empty(&raw const (*this).empty_new_space_pages_to_be_swept) {
                let _sweep_scope = rt::scoped(GCTracerScope::with_thread_kind(
                    Heap::tracer((*this).heap),
                    ScopeId::MC_SWEEP_NEW,
                    ThreadKind::Main,
                ));
                for p in rt::values(
                    vector::begin_mut(&raw mut (*this).empty_new_space_pages_to_be_swept).__i,
                    vector::end_mut(&raw mut (*this).empty_new_space_pages_to_be_swept).__i,
                ) {
                    // Sweeping empty pages already relinks them to the freelist.
                    Sweeper::sweep_empty_new_space_page((*this).sweeper, p);
                }
                vector::clear(&raw mut (*this).empty_new_space_pages_to_be_swept);
            }
            if !Heap::new_lo_space((*this).heap).is_null() {
                rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_SWEEP_NEW_LO);
                rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_SWEEP_NEW_LO);
                let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                    Heap::tracer((*this).heap),
                    ScopeId::MC_SWEEP_NEW_LO,
                    ThreadKind::Main,
                ));
                Self::sweep_large_space(this, Heap::new_lo_space((*this).heap) as *mut LargeObjectSpace);
            }
        }
        if !Heap::new_space((*this).heap).is_null() {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE);
            let _gc_tracer_scope_3 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_EVACUATE,
                ThreadKind::Main,
            ));
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_REBALANCE);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_REBALANCE);
            let _gc_tracer_scope_4 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_EVACUATE_REBALANCE,
                ThreadKind::Main,
            ));
            Heap::resize_new_space((*this).heap);
        }
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_FINISH);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_FINISH);
        let _gc_tracer_scope_5 = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::MC_FINISH,
            ThreadKind::Main,
        ));
        if !Heap::new_space((*this).heap).is_null() {
            rt::dcheck!(!MainAllocator::is_lab_valid(HeapAllocator::new_space_allocator(Heap::allocator(
                (*this).heap
            ))));
            NewSpace::garbage_collection_epilogue(Heap::new_space((*this).heap));
        }
        let isolate = Heap::isolate((*this).heap);
        GlobalHandles::clear_list_of_young_nodes(Isolate::global_handles(isolate));
        Self::sweep_array_buffer_extensions(this);
        unique_ptr::<MainMarkingVisitor, default_delete<MainMarkingVisitor>>::reset_ptr::<(), (), ()>(
            &raw mut (*this).marking_visitor,
            ptr::null_mut(),
        );
        unique_ptr::<MarkingWorklistsLocal, default_delete<MarkingWorklistsLocal>>::reset::<()>(
            &raw mut (*this).local_marking_worklists,
            ptr::null_mut(),
        );
        MarkingWorklists::release_context_worklists(&raw mut (*this).marking_worklists);
        NativeContextStats::clear(&raw mut (*this).native_context_stats);
        RawHashSetHeapObject::clear::<false, 40>(&raw mut (*this).key_to_values.base.base);
        check!(
            Worklist::is_empty(&raw const (*this).weak_objects.current_ephemerons),
            c"weak_objects_.current_ephemerons.IsEmpty()"
        );
        WorklistLocal::publish(&raw mut (*(*this).local_weak_objects.arrow()).next_ephemerons_local);
        unique_ptr::<WeakObjectsLocal, default_delete<WeakObjectsLocal>>::reset::<()>(
            &raw mut (*this).local_weak_objects,
            ptr::null_mut(),
        );
        Worklist::clear(&raw mut (*this).weak_objects.next_ephemerons);
        Sweeper::start_major_sweeper_tasks((*this).sweeper);
        // Release delayed pages now that the pointer-update phase is done.
        MemoryAllocator::release_delayed_pages(Heap::memory_allocator_mut((*this).heap));
        // Shrink pages if possible after processing and filtering slots.
        shrink_pages_to_object_sizes((*this).heap, Heap::lo_space((*this).heap));
        // Ensure that the GC and the incremental marking phase keep this remembered
        // set empty.
        // DCHECK(heap->ephemeron_remembered_set()->tables()->empty());
        if (*this).have_code_to_deoptimize {
            // Some code objects were marked for deoptimization during the GC.
            Deoptimizer::deoptimize_marked_code(isolate);
            (*this).have_code_to_deoptimize = false;
        }
    }

    /// Free unmarked ArrayBufferExtensions.
    pub unsafe fn sweep_array_buffer_extensions(this: *mut Self) {
        rt::dcheck!(
            Heap::new_space((*this).heap).is_null()
                || BaseSpace::size(Heap::new_space((*this).heap) as *const BaseSpace) == 0
        );
        rt::dcheck!(
            Heap::new_lo_space((*this).heap).is_null()
                || LargeObjectSpace::size(Heap::new_lo_space((*this).heap) as *const LargeObjectSpace) == 0
        );
        ArrayBufferSweeper::request_sweep(
            Heap::array_buffer_sweeper((*this).heap),
            ArrayBufferSweeperSweepingType::Full,
            TreatAllYoungAsPromoted::Yes,
        );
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
    pub collector: *mut MarkCompactCollector,
}

impl CustomRootBodyMarkingVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ObjectVisitorWithCageBases::destroy(this as *mut ObjectVisitorWithCageBases);
    }

    #[inline]
    pub unsafe fn new(collector: *mut MarkCompactCollector) -> Self {
        let mut this = Self { base: ObjectVisitorWithCageBases::new(Heap::isolate((*collector).heap)), collector };
        this.base.base.vptr = rt::table!(CUSTOM_ROOT_BODY_MARKING_VISITOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        Self::mark_object(
            this,
            p.load_with_cage_base(ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases)),
        );
    }

    #[inline]
    pub unsafe fn visit_map_pointer(this: *mut Self, host: TaggedHeapObject) {
        Self::mark_object(this, TaggedObject::from_tagged_impl(HeapObject::map(host.arrow()).base.base));
    }

    #[inline]
    pub unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut p = start;
        while p.base.lt(end.base) {
            // The map slot should be handled in VisitMapPointer.
            // DCHECK_NE(host->map_slot(), p);
            // DCHECK(!HasWeakHeapObjectTag(p.load(cage_base())));
            Self::mark_object(
                this,
                p.load_with_cage_base(ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases)),
            );
            SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(this: *mut Self, host: Tagged<Code>, slot: InstructionStreamSlot) {
        Self::mark_object(
            this,
            slot.base.load_with_cage_base(ObjectVisitorWithCageBases::code_cage_base(
                this as *const ObjectVisitorWithCageBases,
            )),
        );
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        // At the moment, custom roots cannot contain weak pointers.
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_code_target(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        let target = InstructionStream::from_target_address(RelocInfo::target_address(rinfo));
        Self::mark_object(this, TaggedObject::from_tagged_impl(target.base.base));
    }

    #[inline]
    pub unsafe fn visit_embedded_pointer(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        Self::mark_object(this, TaggedObject::from_tagged_impl(RelocInfo::target_object(rinfo).base));
    }

    #[inline]
    pub unsafe fn visit_js_dispatch_table_entry(this: *mut Self, host: TaggedHeapObject, handle: JSDispatchHandle) {
        let jdt = Isolate::js_dispatch_table(Heap::isolate(MarkCompactCollector::heap_mut((*this).collector)));
        JSDispatchTable::mark(jdt, handle);
        if !eq_2(handle, NULL_JS_DISPATCH_HANDLE) {
            Self::mark_object(this, TaggedObject::from_tagged_impl(JSDispatchTable::get_code(jdt, handle).base.base));
        } else {
            // The only case we are allowed to see a zero handle installed here is if
            // the code is already marked deoptimized for cleared weak references.
            // DCHECK(CheckedCast<InstructionStream>(host) ->code(ACQUIRE_LOAD) ->marked_for_deoptimization());
        }
    }

    #[inline(always)]
    pub unsafe fn mark_object(this: *mut Self, object: TaggedObject) {
        if !is_heap_object(object) {
            return;
        }
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(object);
        let target_worklist =
            MarkingHelper::should_mark_object(MarkCompactCollector::heap_mut((*this).collector), heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        MarkCompactCollector::mark_object((*this).collector, heap_object, *optional::value(&raw const target_worklist));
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
            destroy: CustomRootBodyMarkingVisitor::destroy,
            delete: |p0| unsafe {
                CustomRootBodyMarkingVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                CustomRootBodyMarkingVisitor::visit_pointers(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                CustomRootBodyMarkingVisitor::visit_pointers_compressed_maybe_object_slot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                CustomRootBodyMarkingVisitor::visit_instruction_stream_pointer(
                    p0,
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
                CustomRootBodyMarkingVisitor::visit_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_pointer_compressed_maybe_object_slot(
                    p0 as *mut ObjectVisitor,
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
                CustomRootBodyMarkingVisitor::visit_code_target(p0, rt::same_bytes(p1), p2)
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                CustomRootBodyMarkingVisitor::visit_embedded_pointer(p0, rt::same_bytes(p1), p2)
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
                ObjectVisitor::visit_external_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_cpp_heap_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::visit_trusted_pointer(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::from_raw(p3),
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
                CustomRootBodyMarkingVisitor::visit_js_dispatch_table_entry(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_js_dispatch_table_entry_instruction_stream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_map_pointer: |p0, p1| unsafe {
                CustomRootBodyMarkingVisitor::visit_map_pointer(p0, rt::same_bytes(p1))
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapObjectVisitor {
    pub base: HeapVisitor<SharedHeapObjectVisitor>,
    pub collector: *mut MarkCompactCollector,
}

impl SharedHeapObjectVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        HeapVisitor::<Self>::destroy_shared_heap_object_visitor(this as *mut HeapVisitor<Self>);
    }

    #[inline]
    pub unsafe fn new(collector: *mut MarkCompactCollector) -> Self {
        let mut this = Self {
            base: HeapVisitor::<Self>::from_isolate_shared_heap_object_visitor(Heap::isolate((*collector).heap)),
            collector,
        };
        *(&raw mut this as *mut *const rt::Table) = rt::table!(SHARED_HEAP_OBJECT_VISITOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        Self::check_for_shared_object(
            this,
            host,
            p,
            p.load_with_cage_base(ObjectVisitorWithCageBases::cage_base(&raw const (*this).base.base)),
        );
    }

    #[inline]
    pub unsafe fn visit_pointer_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        let object = p.load_with_cage_base(ObjectVisitorWithCageBases::cage_base(&raw const (*this).base.base));
        let mut heap_object = TaggedHeapObject::new();
        if object.base.get_heap_object_with_result_weak(&raw mut heap_object) {
            Self::check_for_shared_object(
                this,
                host,
                CompressedObjectSlot::from_slot_base(p.base),
                TaggedObject::from_tagged_impl(heap_object.base),
            );
        }
    }

    #[inline]
    pub unsafe fn visit_map_pointer(this: *mut Self, host: TaggedHeapObject) {
        Self::check_for_shared_object(
            this,
            host,
            HeapObject::map_slot(host.arrow()),
            TaggedObject::from_tagged_impl(HeapObject::map(host.arrow()).base.base),
        );
    }

    #[inline]
    pub unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut p = start;
        while p.base.lt(end.base) {
            // The map slot should be handled in VisitMapPointer.
            // DCHECK_NE(host->map_slot(), p);
            // DCHECK(!HasWeakHeapObjectTag(p.load(cage_base())));
            Self::check_for_shared_object(
                this,
                host,
                p,
                p.load_with_cage_base(ObjectVisitorWithCageBases::cage_base(&raw const (*this).base.base)),
            );
            SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(this: *mut Self, host: Tagged<Code>, slot: InstructionStreamSlot) {
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut p = start;
        while p.base.lt(end.base) {
            // The map slot should be handled in VisitMapPointer.
            // DCHECK_NE(host->map_slot(), ObjectSlot(p));
            Self::visit_pointer_compressed_maybe_object_slot(this, host, p);
            SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn visit_code_target(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_embedded_pointer(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn check_for_shared_object(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: CompressedObjectSlot,
        object: TaggedObject,
    ) {
        rt::dcheck!(!HeapLayout::in_any_shared_space(host));
        let mut heap_object = TaggedHeapObject::new();
        if !object.base.get_heap_object_with_result_strong(&raw mut heap_object) {
            return;
        }
        if !HeapLayout::in_writable_shared_space(heap_object) {
            return;
        }
        rt::dcheck!(HeapLayout::in_writable_shared_space(heap_object));
        let host_chunk = MemoryChunk::from_heap_object_heap_object(host);
        let host_page = sbx_cast_ptr::<MutablePage, BasePage, CastTraitsMutablePage>(MemoryChunk::metadata(host_chunk));
        rt::dcheck!(HeapLayout::in_young_generation_heap_object(host));
        // Temporarily record new-to-shared slots in the old-to-shared remembered
        // set so we don't need to iterate the page again later for updating the
        // references.
        RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
            { AccessMode::NON_ATOMIC as i32 },
            { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
            0,
        >(host_page, MemoryChunk::offset(host_chunk, slot.base.address()));
        if MarkingHelper::should_mark_object(MarkCompactCollector::heap_mut((*this).collector), heap_object).to_bool() {
            MarkCompactCollector::mark_root_object(
                (*this).collector,
                Root::ClientHeap,
                heap_object,
                WorklistTarget::Regular,
            );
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
            destroy: SharedHeapObjectVisitor::destroy,
            delete: |p0| unsafe {
                SharedHeapObjectVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                SharedHeapObjectVisitor::visit_pointers(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                SharedHeapObjectVisitor::visit_pointers_compressed_maybe_object_slot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                SharedHeapObjectVisitor::visit_instruction_stream_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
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
                SharedHeapObjectVisitor::visit_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                SharedHeapObjectVisitor::visit_pointer_compressed_maybe_object_slot(
                    p0,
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
                SharedHeapObjectVisitor::visit_code_target(p0, rt::same_bytes(p1), p2)
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                SharedHeapObjectVisitor::visit_embedded_pointer(p0, rt::same_bytes(p1), p2)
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
                ObjectVisitor::visit_external_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_cpp_heap_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::visit_trusted_pointer(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::from_raw(p3),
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
            visit_map_pointer: |p0, p1| unsafe { SharedHeapObjectVisitor::visit_map_pointer(p0, rt::same_bytes(p1)) },
        },
    },));

rt::forward!(SharedHeapObjectVisitor as VisitPointer: visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot) = Self::visit_pointer);
rt::forward!(SharedHeapObjectVisitor as VisitPointerCompressedMaybeObjectSlot: visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedMaybeObjectSlot) = Self::visit_pointer_compressed_maybe_object_slot);
rt::forward!(SharedHeapObjectVisitor as VisitMapPointer: visit_map_pointer(this: *mut Self, host: TaggedHeapObject) = Self::visit_map_pointer);
rt::forward!(SharedHeapObjectVisitor as VisitPointers: visit_pointers(this: *mut Self, host: TaggedHeapObject, start: CompressedObjectSlot, end: CompressedObjectSlot) = Self::visit_pointers);
rt::forward!(SharedHeapObjectVisitor as VisitPointersCompressedMaybeObjectSlot: visit_pointers(this: *mut Self, host: TaggedHeapObject, start: CompressedMaybeObjectSlot, end: CompressedMaybeObjectSlot) = Self::visit_pointers_compressed_maybe_object_slot);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalizedStringTableCleaner {
    pub base: RootVisitor,
    pub heap: *mut Heap,
    pub pointers_removed: i32,
}

impl InternalizedStringTableCleaner {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RootVisitor::destroy(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        let mut this = Self { base: RootVisitor::new(), heap, pointers_removed: 0 };
        this.base.vptr = rt::table!(INTERNALIZED_STRING_TABLE_CLEANER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_compressed_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        rt::dcheck!(matches!(root, Root::StringTable));
        // Visit all HeapObject pointers in [start, end).
        let isolate = Heap::isolate((*this).heap);
        let mut p = start;
        while p.base.base.lt(end.base.base) {
            let o = p.base.load_with_cage_base(PtrComprCageBase::from_isolate(isolate));
            if is_heap_object(o) {
                let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(o);
                rt::dcheck!(!HeapLayout::in_young_generation_heap_object(heap_object));
                if MarkingHelper::is_unmarked_and_not_always_live_marking_state(
                    (*this).heap,
                    Heap::marking_state((*this).heap),
                    heap_object,
                ) {
                    (*this).pointers_removed = (*this).pointers_removed.wrapping_add(1);
                    p.base.store(TaggedObject::from_tagged_impl(StringTable::deleted_element().base));
                }
            }
            SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut p.base.base);
        }
    }

    #[inline]
    pub unsafe fn pointers_removed(this: *const Self) -> i32 { (*this).pointers_removed }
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
            destroy: InternalizedStringTableCleaner::destroy,
            delete: |p0| unsafe {
                InternalizedStringTableCleaner::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                InternalizedStringTableCleaner::visit_root_pointers(
                    p0,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::visit_root_pointer(p0 as *mut RootVisitor, Root::from_raw(p1), p2, rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                InternalizedStringTableCleaner::visit_compressed_root_pointers(
                    p0,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0 as *mut RootVisitor, SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkExternalPointerFromExternalStringTable {
    pub base: RootVisitor,
    pub visitor: MarkExternalPointerTableVisitor,
}

impl MarkExternalPointerFromExternalStringTable {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MarkExternalPointerTableVisitor::destroy(&raw mut (*this).visitor);
        RootVisitor::destroy(this as *mut RootVisitor);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkExternalPointerTableVisitor {
    pub base: ObjectVisitor,
    pub table: *mut ExternalPointerTable,
    pub space: *mut ExternalPointerTableSpace,
}

impl MarkExternalPointerTableVisitor {
    #[inline]
    pub unsafe fn new(table: *mut ExternalPointerTable, space: *mut ExternalPointerTableSpace) -> Self {
        let mut this = Self { base: ObjectVisitor::new(), table, space };
        this.base.vptr = rt::table!(MARK_EXTERNAL_POINTER_TABLE_VISITOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        // DCHECK(!slot.tag_range().IsEmpty());
        rt::dcheck!(is_shared_external_pointer_type(slot.tag_range()));
        let handle = slot.relaxed_load_handle();
        ExternalPointerTable::mark((*this).table, (*this).space, handle, slot.base.address(), slot.tag_range());
    }

    #[inline]
    pub unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(this: *mut Self, host: Tagged<Code>, slot: InstructionStreamSlot) {
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_code_target(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_embedded_pointer(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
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
    pub unsafe fn new(shared_table: *mut ExternalPointerTable, space: *mut ExternalPointerTableSpace) -> Self {
        let mut this =
            Self { base: RootVisitor::new(), visitor: MarkExternalPointerTableVisitor::new(shared_table, space) };
        this.base.vptr = rt::table!(MARK_EXTERNAL_POINTER_FROM_EXTERNAL_STRING_TABLE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        // Visit all HeapObject pointers in [start, end).
        let mut p = start;
        while p.base.lt(end.base) {
            let o = p.deref();
            if is_heap_object(o) {
                let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(o);
                if is_external_string_heap_object(heap_object) {
                    let string = cast::<ExternalString, HeapObject, _, Tagged<ExternalString>>(heap_object);
                    ExternalString::visit_external_pointers(
                        string.arrow(),
                        &raw mut (*this).visitor as *mut ObjectVisitor,
                    );
                } else {
                    // The original external string may have been internalized.
                    rt::dcheck!(is_thin_string(o));
                }
            }
            SlotBase::inc::<{ SLOT_DATA_SIZE_USIZE }>(&raw mut p.base);
        }
    }
}

impl MarkExternalPointerTableVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectVisitor::destroy(this as *mut ObjectVisitor); }
}

pub static MARK_EXTERNAL_POINTER_TABLE_VISITOR_VTABLE: rt::Const<(rt::VTable<MarkExternalPointerTableVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MarkExternalPointerTableVisitorVtable {
            destroy: MarkExternalPointerTableVisitor::destroy,
            delete: |p0| unsafe {
                MarkExternalPointerTableVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                MarkExternalPointerTableVisitor::visit_pointers(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                MarkExternalPointerTableVisitor::visit_pointers_compressed_maybe_object_slot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                MarkExternalPointerTableVisitor::visit_instruction_stream_pointer(
                    p0,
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
                ObjectVisitor::visit_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_pointer_compressed_maybe_object_slot(
                    p0 as *mut ObjectVisitor,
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
                MarkExternalPointerTableVisitor::visit_code_target(p0, rt::same_bytes(p1), p2)
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                MarkExternalPointerTableVisitor::visit_embedded_pointer(p0, rt::same_bytes(p1), p2)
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
                MarkExternalPointerTableVisitor::visit_external_pointer(p0, rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_cpp_heap_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::visit_trusted_pointer(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::from_raw(p3),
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
                ObjectVisitor::visit_map_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1))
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
        destroy: MarkExternalPointerFromExternalStringTable::destroy,
        delete: |p0| unsafe {
            MarkExternalPointerFromExternalStringTable::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            MarkExternalPointerFromExternalStringTable::visit_root_pointers(
                p0,
                Root::from_raw(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_root_pointer: |p0, p1, p2, p3| unsafe {
            RootVisitor::visit_root_pointer(p0 as *mut RootVisitor, Root::from_raw(p1), p2, rt::same_bytes(p3))
        },
        visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            RootVisitor::visit_compressed_root_pointers(
                p0 as *mut RootVisitor,
                Root::from_raw(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_running_code: |p0, p1, p2| unsafe {
            RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0 as *mut RootVisitor, SyncTag::from_raw(p1)) },
        collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
    },
},));

/// Implementation of WeakObjectRetainer for mark compact GCs. All marked objects
/// are retained.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactWeakObjectRetainer {
    pub base: WeakObjectRetainer,
    pub mark_compact_collector: *const MarkCompactCollector,
    pub heap: *const Heap,
    pub marking_state: *mut MarkingState,
}

impl MarkCompactWeakObjectRetainer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WeakObjectRetainer::destroy(this as *mut WeakObjectRetainer); }

    #[inline]
    pub unsafe fn new(mark_compact_collector: *mut MarkCompactCollector, marking_state: *mut MarkingState) -> Self {
        let mut this = Self {
            base: WeakObjectRetainer::new(),
            mark_compact_collector: mark_compact_collector,
            heap: ptr::null(),
            marking_state: ptr::null_mut(),
        };
        this.base.vptr = rt::table!(MARK_COMPACT_WEAK_OBJECT_RETAINER_VTABLE);
        this.heap = MarkCompactCollector::heap(this.mark_compact_collector);
        this.marking_state = marking_state;
        this
    }

    #[inline]
    pub unsafe fn retain_as(this: *mut Self, object: TaggedObject) -> TaggedObject {
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(object);
        if MarkingHelper::is_marked_or_always_live_marking_state((*this).heap, (*this).marking_state, heap_object) {
            object
        } else {
            TaggedObject::from_tagged_impl(Smi::zero().base)
        }
    }

    #[inline]
    pub unsafe fn should_record_slots(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn record_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: CompressedObjectSlot,
        object: TaggedHeapObject,
    ) {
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
            destroy: MarkCompactWeakObjectRetainer::destroy,
            delete: |p0| unsafe {
                MarkCompactWeakObjectRetainer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            retain_as: |p0, p1| unsafe { MarkCompactWeakObjectRetainer::retain_as(p0, rt::same_bytes(p1)) },
            should_record_slots: MarkCompactWeakObjectRetainer::should_record_slots,
            record_slot: |p0, p1, p2, p3| unsafe {
                MarkCompactWeakObjectRetainer::record_slot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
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
    pub heap: *mut Heap,
}

impl RecordMigratedSlotVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        HeapVisitor::<Self>::destroy_record_migrated_slot_visitor(this as *mut HeapVisitor<Self>);
    }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        let mut this =
            Self { base: HeapVisitor::<Self>::from_isolate_record_migrated_slot_visitor(Heap::isolate(heap)), heap };
        *(&raw mut this as *mut *const rt::Table) = rt::table!(RECORD_MIGRATED_SLOT_VISITOR_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn use_precomputed_object_size() -> bool { true }

    #[inline]
    pub unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        // DCHECK(!HasWeakHeapObjectTag(p.load(cage_base())));
        Self::record_migrated_slot(
            this,
            host,
            TaggedUnion::from_tagged_object(
                p.load_with_cage_base(ObjectVisitorWithCageBases::cage_base(&raw const (*this).base.base)),
            ),
            p.base.address(),
        );
    }

    #[inline]
    pub unsafe fn visit_map_pointer(this: *mut Self, host: TaggedHeapObject) {
        Self::visit_pointer(this, host, HeapObject::map_slot(host.arrow()));
    }

    #[inline]
    pub unsafe fn visit_pointer_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        // DCHECK(!MapWord::IsPacked(p.relaxed_load(cage_base()).ptr()));
        Self::record_migrated_slot(
            this,
            host,
            p.load_with_cage_base(ObjectVisitorWithCageBases::cage_base(&raw const (*this).base.base)),
            p.base.address(),
        );
    }

    #[inline]
    pub unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        mut start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        while start.base.lt(end.base) {
            Self::visit_pointer(this, host, start);
            SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut start.base);
        }
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        mut start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        while start.base.lt(end.base) {
            Self::visit_pointer_compressed_maybe_object_slot(this, host, start);
            SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut start.base);
        }
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(this: *mut Self, host: Tagged<Code>, slot: InstructionStreamSlot) {
        // This code is similar to the implementation of VisitPointer() modulo
        // new kind of slot.
        // DCHECK(!HasWeakHeapObjectTag(slot.load(code_cage_base())));
        let code =
            slot.base.load_with_cage_base(ObjectVisitorWithCageBases::code_cage_base(&raw const (*this).base.base));
        Self::record_migrated_slot(this, host.base, TaggedUnion::from_tagged_object(code), slot.base.base.address());
    }

    #[inline]
    pub unsafe fn visit_ephemeron(
        this: *mut Self,
        host: TaggedHeapObject,
        index: i32,
        key: CompressedObjectSlot,
        value: CompressedObjectSlot,
    ) {
        rt::dcheck!(is_ephemeron_hash_table(host));
        rt::dcheck!(
            !HeapLayout::in_young_generation_heap_object(host)
                || BasePage::evacuation_was_aborted(MemoryChunk::metadata(MemoryChunk::from_heap_object_heap_object(
                    host
                )))
        );
        // Simply record ephemeron keys in OLD_TO_NEW if it points into the young
        // generation instead of recording it in ephemeron_remembered_set here for
        // migrated objects. OLD_TO_NEW is per page and we can therefore easily
        // record in OLD_TO_NEW on different pages in parallel without merging. Both
        // sets are anyways guaranteed to be empty after a full GC.
        Self::visit_pointer(this, host, key);
        Self::visit_pointer(this, host, value);
    }

    #[inline]
    pub unsafe fn visit_code_target(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        rt::dcheck!(RelocInfo::is_code_target_mode(RelocInfo::rmode(rinfo)));
        let target = InstructionStream::from_target_address(RelocInfo::target_address(rinfo));
        // The target is always in old space, we don't have to record the slot in
        // the old-to-new remembered set.
        rt::dcheck!(!HeapLayout::in_young_generation_heap_object(target.base));
        rt::dcheck!(!HeapLayout::in_writable_shared_space(target.base));
        Self::record_reloc_slot(this, host, rinfo, target.base);
    }

    #[inline]
    pub unsafe fn visit_embedded_pointer(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        rt::dcheck!(RelocInfo::is_embedded_object_mode(RelocInfo::rmode(rinfo)));
        let object = RelocInfo::target_object(rinfo);
        WriteBarrier::generational_for_reloc_info(host, rinfo, object);
        WriteBarrier::shared_for_reloc_info(host, rinfo, object);
        Self::record_reloc_slot(this, host, rinfo, object);
    }

    /// Entries that are skipped for recording.
    #[inline]
    pub unsafe fn visit_external_reference(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {}

    #[inline]
    pub unsafe fn visit_internal_reference(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {}

    #[inline]
    pub unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) {}

    #[inline]
    pub unsafe fn visit_trusted_pointer(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
    }

    #[inline]
    pub unsafe fn visit_trusted_pointer_table_entry(this: *mut Self, host: TaggedHeapObject, slot: TrustedPointerSlot) {
    }

    #[inline]
    pub unsafe fn visit_protected_pointer(this: *mut Self, host: Tagged<TrustedObject>, slot: ProtectedPointerSlot) {
        Self::record_migrated_slot(
            this,
            host.base,
            TaggedUnion::from_tagged_object(slot.base.load()),
            slot.base.base.address(),
        );
    }

    #[inline]
    pub unsafe fn visit_protected_pointer_protected_maybe_object_slot(
        this: *mut Self,
        host: Tagged<TrustedObject>,
        slot: ProtectedMaybeObjectSlot,
    ) {
        // DCHECK(!MapWord::IsPacked(slot.relaxed_load().ptr()));
        Self::record_migrated_slot(this, host.base, slot.base.load(), slot.base.base.address());
    }

    #[inline]
    pub unsafe fn record_reloc_slot(
        this: *mut Self,
        host: Tagged<InstructionStream>,
        rinfo: *mut RelocInfo,
        value: TaggedHeapObject,
    ) {
        let value_chunk = MemoryChunk::from_heap_object_heap_object(value);
        if !MemoryChunk::is_evacuation_candidate(value_chunk) {
            return;
        }
        let info = MarkCompactCollector::process_reloc_info(host, rinfo, value);
        // Access to TypeSlots need to be protected, since LocalHeaps might
        // publish code in the background thread.
        rt::scoped!(OptionalMutexGuard, opt_guard = OptionalMutexGuard::new());
        if V8_FLAGS.concurrent_sparkplug.to_value() {
            OptionalMutexGuard::emplace_mutex(&raw mut opt_guard, MutablePage::mutex(info.page_metadata));
        }
        RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::insert_typed(
            info.page_metadata,
            info.slot_type,
            info.offset,
        );
    }

    #[inline]
    pub unsafe fn record_migrated_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        slot: usize,
    ) {
        if !value.base.is_strong_or_weak() {
            return;
        }
        let host_chunk = MemoryChunk::from_heap_object_heap_object(host);
        let value_chunk = MemoryChunk::from_address(value.base.ptr());
        if HeapLayout::in_young_generation_maybe_object(value) {
            let host_page =
                sbx_cast_ptr::<MutablePage, BasePage, CastTraitsMutablePage>(MemoryChunk::metadata(host_chunk));
            // DCHECK_IMPLIES(value_chunk->is_to_page(), v8_flags.minor_ms || value_chunk->metadata()->is_large());
            rt::dcheck!(MutablePage::sweeping_done(host_page));
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::insert::<
                { AccessMode::NON_ATOMIC as i32 },
                { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                0,
            >(host_page, MemoryChunk::offset(host_chunk, slot));
            return;
        }
        if MemoryChunk::is_evacuation_candidate(value_chunk) {
            let host_page = sbx_cast_ptr::<MutablePage, BasePage, CastTraitsMutablePage>(
                MemoryChunk::metadata_with_isolate_mut(host_chunk, Heap::isolate((*this).heap)),
            );
            let value_page = sbx_cast_ptr::<MutablePage, BasePage, CastTraitsMutablePage>(
                MemoryChunk::metadata_with_isolate_mut(value_chunk, Heap::isolate((*this).heap)),
            ) as *const MutablePage;
            if BasePage::is_executable(value_page as *const BasePage) {
                rt::dcheck!(outside_sandbox(MemoryChunk::address(value_chunk)));
                RememberedSet::<{ RememberedSetType::TRUSTED_TO_CODE as u32 }>::insert::<
                    { AccessMode::NON_ATOMIC as i32 },
                    { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                    0,
                >(host_page, MemoryChunk::offset(host_chunk, slot));
            } else if BasePage::is_trusted(value_page as *const BasePage)
                && BasePage::is_trusted(host_page as *const BasePage)
            {
                // When the sandbox is disabled, we use plain tagged pointers to
                // reference trusted objects from untrusted ones. However, for these
                // references we want to use the OLD_TO_OLD remembered set, so here
                // we need to check that both the value chunk and the host chunk are
                // trusted space chunks.
                rt::dcheck!(outside_sandbox(MemoryChunk::address(value_chunk)));
                if BasePage::is_writable_shared(value_page as *const BasePage) {
                    RememberedSet::<{ RememberedSetType::TRUSTED_TO_SHARED_TRUSTED as u32 }>::insert::<
                        { AccessMode::NON_ATOMIC as i32 },
                        { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                        0,
                    >(host_page, MemoryChunk::offset(host_chunk, slot));
                } else {
                    RememberedSet::<{ RememberedSetType::TRUSTED_TO_TRUSTED as u32 }>::insert::<
                        { AccessMode::NON_ATOMIC as i32 },
                        { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                        0,
                    >(host_page, MemoryChunk::offset(host_chunk, slot));
                }
            } else {
                RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::insert::<
                    { AccessMode::NON_ATOMIC as i32 },
                    { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                    0,
                >(host_page, MemoryChunk::offset(host_chunk, slot));
            }
            return;
        }
        let host_page = MemoryChunk::metadata_with_isolate_mut(host_chunk, Heap::isolate((*this).heap));
        let value_page =
            MemoryChunk::metadata_with_isolate_mut(value_chunk, Heap::isolate((*this).heap)) as *const BasePage;
        if BasePage::is_writable_shared(value_page) && !BasePage::is_writable_shared(host_page) {
            if BasePage::is_trusted(value_page) && BasePage::is_trusted(host_page) {
                RememberedSet::<{ RememberedSetType::TRUSTED_TO_SHARED_TRUSTED as u32 }>::insert::<
                    { AccessMode::NON_ATOMIC as i32 },
                    { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                    0,
                >(
                    sbx_cast_ptr::<MutablePage, BasePage, CastTraitsMutablePage>(host_page),
                    MemoryChunk::offset(host_chunk, slot),
                );
            } else {
                RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
                    { AccessMode::NON_ATOMIC as i32 },
                    { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                    0,
                >(
                    sbx_cast_ptr::<MutablePage, BasePage, CastTraitsMutablePage>(host_page),
                    MemoryChunk::offset(host_chunk, slot),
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
            destroy: RecordMigratedSlotVisitor::destroy,
            delete: |p0| unsafe {
                RecordMigratedSlotVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                RecordMigratedSlotVisitor::visit_pointers(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                RecordMigratedSlotVisitor::visit_pointers_compressed_maybe_object_slot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                RecordMigratedSlotVisitor::visit_instruction_stream_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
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
                RecordMigratedSlotVisitor::visit_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                RecordMigratedSlotVisitor::visit_pointer_compressed_maybe_object_slot(
                    p0,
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
                RecordMigratedSlotVisitor::visit_ephemeron(
                    p0,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_code_target: |p0, p1, p2| unsafe {
                RecordMigratedSlotVisitor::visit_code_target(p0, rt::same_bytes(p1), p2)
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                RecordMigratedSlotVisitor::visit_embedded_pointer(p0, rt::same_bytes(p1), p2)
            },
            visit_external_reference: |p0, p1, p2| unsafe {
                RecordMigratedSlotVisitor::visit_external_reference(p0, rt::same_bytes(p1), p2)
            },
            visit_internal_reference: |p0, p1, p2| unsafe {
                RecordMigratedSlotVisitor::visit_internal_reference(p0, rt::same_bytes(p1), p2)
            },
            visit_off_heap_target: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_off_heap_target(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_external_pointer: |p0, p1, p2| unsafe {
                RecordMigratedSlotVisitor::visit_external_pointer(p0, rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_cpp_heap_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                RecordMigratedSlotVisitor::visit_trusted_pointer(
                    p0,
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::from_raw(p3),
                )
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                RecordMigratedSlotVisitor::visit_protected_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                RecordMigratedSlotVisitor::visit_protected_pointer_protected_maybe_object_slot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                RecordMigratedSlotVisitor::visit_trusted_pointer_table_entry(p0, rt::same_bytes(p1), p2)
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
            visit_map_pointer: |p0, p1| unsafe { RecordMigratedSlotVisitor::visit_map_pointer(p0, rt::same_bytes(p1)) },
        },
    },));

rt::forward!(RecordMigratedSlotVisitor as UsePrecomputedObjectSize: use_precomputed_object_size() -> bool = Self::use_precomputed_object_size);
rt::forward!(RecordMigratedSlotVisitor as VisitPointer: visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot) = Self::visit_pointer);
rt::forward!(RecordMigratedSlotVisitor as VisitMapPointer: visit_map_pointer(this: *mut Self, host: TaggedHeapObject) = Self::visit_map_pointer);
rt::forward!(RecordMigratedSlotVisitor as VisitPointerCompressedMaybeObjectSlot: visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedMaybeObjectSlot) = Self::visit_pointer_compressed_maybe_object_slot);
rt::forward!(RecordMigratedSlotVisitor as VisitPointers: visit_pointers(this: *mut Self, host: TaggedHeapObject, start: CompressedObjectSlot, end: CompressedObjectSlot) = Self::visit_pointers);
rt::forward!(RecordMigratedSlotVisitor as VisitPointersCompressedMaybeObjectSlot: visit_pointers(this: *mut Self, host: TaggedHeapObject, start: CompressedMaybeObjectSlot, end: CompressedMaybeObjectSlot) = Self::visit_pointers_compressed_maybe_object_slot);
rt::forward!(RecordMigratedSlotVisitor as VisitEphemeron: visit_ephemeron(this: *mut Self, host: TaggedHeapObject, index: i32, key: CompressedObjectSlot, value: CompressedObjectSlot) = Self::visit_ephemeron);
rt::forward!(RecordMigratedSlotVisitor as VisitProtectedPointer_2: visit_protected_pointer(this: *mut Self, host: Tagged<TrustedObject>, slot: ProtectedPointerSlot) = Self::visit_protected_pointer);
rt::forward!(RecordMigratedSlotVisitor as VisitProtectedPointerProtectedMaybeObjectSlot_2: visit_protected_pointer(this: *mut Self, host: Tagged<TrustedObject>, slot: ProtectedMaybeObjectSlot) = Self::visit_protected_pointer_protected_maybe_object_slot);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MigrationObserver {
    pub vptr: *const rt::Table,
    pub heap: *mut Heap,
}

impl MigrationObserver {
    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self { Self { vptr: rt::table!(MIGRATION_OBSERVER_VTABLE), heap } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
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
            destroy: MigrationObserver::destroy,
            delete: |p0| unsafe {
                MigrationObserver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            move_: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilingMigrationObserver {
    pub base: MigrationObserver,
}

impl ProfilingMigrationObserver {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MigrationObserver::destroy(this as *mut MigrationObserver); }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        let mut this = Self { base: MigrationObserver::new(heap) };
        this.base.vptr = rt::table!(PROFILING_MIGRATION_OBSERVER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn move_(
        this: *mut Self,
        dest: AllocationSpace,
        src: TaggedHeapObject,
        dst: TaggedHeapObject,
        size: i32,
    ) {
        // Note this method is called in a concurrent setting. The current object
        // (src and dst) is somewhat safe to access without precautions, but other
        // objects may be subject to concurrent modification.
        if matches!(dest, AllocationSpace::CODE_SPACE) {
            Logger::code_move_event(
                Isolate::logger(Heap::isolate((*this).base.heap)),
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
                false,
                (),
                CastTraitsBytecodeArray,
                (),
                _,
                _,
                _,
                _,
                _,
            >(dst)
            {
                let bytecode_array = trusted_cast::<BytecodeArray, HeapObject, _, Tagged<BytecodeArray>>(dst);
                // TODO(saelo): remove `dest == OLD_SPACE` once BytecodeArrays are
                // allocated in trusted space.
                Logger::bytecode_move_event(
                    Isolate::logger(Heap::isolate((*this).base.heap)),
                    trusted_cast::<BytecodeArray, HeapObject, _, Tagged<BytecodeArray>>(src),
                    bytecode_array,
                );
            }
        }
        Heap::on_move_event((*this).base.heap, src, dst, size);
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
            destroy: ProfilingMigrationObserver::destroy,
            delete: |p0| unsafe {
                ProfilingMigrationObserver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            move_: |p0, p1, p2, p3, p4| unsafe {
                ProfilingMigrationObserver::move_(
                    p0,
                    AllocationSpace::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                )
            },
        },
    },));

rt::forward!(ProfilingMigrationObserver as NewWithZone<*mut Heap, (), false, (), (), false>: new(heap: *mut Heap) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectVisitor {
    pub vptr: *const rt::Table,
}

impl HeapObjectVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(HEAP_OBJECT_VISITOR_VTABLE) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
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
            destroy: HeapObjectVisitor::destroy,
            delete: |p0| unsafe {
                HeapObjectVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateVisitorBase {
    pub base: HeapObjectVisitor,
    pub heap: *mut Heap,
    pub local_allocator: *mut EvacuationAllocator,
    pub record_visitor: *mut RecordMigratedSlotVisitor,
    pub observers: vector<*mut MigrationObserver, allocator<*mut MigrationObserver>>,
    pub migration_function: Option<unsafe fn(*mut EvacuateVisitorBase, usize, usize, u32, u32)>,
    pub shared_string_table: bool,
    pub rng: optional<RandomNumberGenerator>,
}

impl EvacuateVisitorBase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(EVACUATE_VISITOR_BASE_VTABLE);
        vector::destroy(&raw mut (*this).observers);
        HeapObjectVisitor::destroy(this as *mut HeapObjectVisitor);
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
    pub unsafe fn add_observer(this: *mut Self, observer: *mut MigrationObserver) {
        (*this).migration_function = Some(Self::raw_migrate_object_plain_observed);
        vector::push_back_copy(&raw mut (*this).observers, observer);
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
        base: *mut Self,
        dst: TaggedHeapObject,
        src: TaggedHeapObject,
        mut object_size: SafeHeapObjectSize,
        dest: AllocationSpace,
    ) {
        let size = *SafeHeapObjectSize::value_mut(&raw mut object_size);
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
                Self::execute_migration_observers(base, dest, src, dst, size as i32);
            }
            // In case the object's map gets relocated during GC we load the old map
            // here. This is fine since they store the same content.
            HeapVisitor::<RecordMigratedSlotVisitor>::visit_map_with_object_size(
                (*base).record_visitor as *mut HeapVisitor<RecordMigratedSlotVisitor>,
                HeapObject::map(dst.arrow()),
                dst,
                size as i32,
            );
            HeapObject::set_map_word_forwarded(src.arrow(), dst, RELAXED_STORE);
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
                WritableJitAllocation::copy_data(
                    writable_allocation,
                    0,
                    src_addr as *mut u8,
                    InstructionStream::HEADER_SIZE as usize,
                );
                WritableJitAllocation::copy_code(
                    writable_allocation,
                    InstructionStream::HEADER_SIZE as usize,
                    src_addr.wrapping_add(InstructionStream::HEADER_SIZE as usize) as *mut u8,
                    size.wrapping_sub(InstructionStream::HEADER_SIZE) as usize,
                );
                let istream = trusted_cast::<InstructionStream, HeapObject, _, Tagged<InstructionStream>>(dst);
                InstructionStream::relocate(
                    istream.arrow(),
                    writable_allocation,
                    dst_addr.wrapping_sub(src_addr) as isize,
                );
            }
            if MODE != MigrationMode::Fast as u32 {
                Self::execute_migration_observers(base, dest, src, dst, size as i32);
            }
            // In case the object's map gets relocated during GC we load the old map
            // here. This is fine since they store the same content.
            HeapVisitor::<RecordMigratedSlotVisitor>::visit_map_with_object_size(
                (*base).record_visitor as *mut HeapVisitor<RecordMigratedSlotVisitor>,
                HeapObject::map(dst.arrow()),
                dst,
                size as i32,
            );
            rt::object!(
                jit_allocation = WritableJitAllocation::for_instruction_stream(trusted_cast::<
                    InstructionStream,
                    HeapObject,
                    _,
                    Tagged<InstructionStream>,
                >(src))
            );
            WritableJitAllocation::write_header_slot_map_word(
                jit_allocation,
                MapWord::from_forwarding_address(src, dst),
            );
        }
    }

    pub unsafe fn raw_migrate_object_plain_fast(p0: *mut Self, p1: usize, p2: usize, p3: u32, p4: u32) {
        Self::raw_migrate_object::<{ MigrationMode::Fast as u32 }>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            AllocationSpace::from_raw(p4),
        )
    }

    pub unsafe fn raw_migrate_object_plain_observed(p0: *mut Self, p1: usize, p2: usize, p3: u32, p4: u32) {
        Self::raw_migrate_object::<{ MigrationMode::Observed as u32 }>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            AllocationSpace::from_raw(p4),
        )
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        local_allocator: *mut EvacuationAllocator,
        record_visitor: *mut RecordMigratedSlotVisitor,
    ) {
        *(this as *mut HeapObjectVisitor) = HeapObjectVisitor::new();
        (*this).base.vptr = rt::table!(EVACUATE_VISITOR_BASE_VTABLE);
        (*this).heap = heap;
        (*this).local_allocator = local_allocator;
        (*this).record_visitor = record_visitor;
        (*this).observers = vector::new();
        (*this).shared_string_table =
            FlagValues::SHARED_STRING_TABLE.to_value() && Isolate::has_shared_space(Heap::isolate(heap));
        (*this).rng = optional::new();
        (*this).migration_function = Some(Self::raw_migrate_object_plain_fast);
    }

    #[inline]
    pub unsafe fn try_evacuate_object(
        this: *mut Self,
        target_space: AllocationSpace,
        object: TaggedHeapObject,
        size: SafeHeapObjectSize,
        target_object: *mut TaggedHeapObject,
    ) -> bool {
        // GCMole suppression: try_evacuate_object runs inside GC compaction and
        // cannot trigger re-entrant GC.
        let map = HeapObject::map(object.arrow());
        let allocation: AllocationResult =
            if matches!(target_space, AllocationSpace::OLD_SPACE) && Self::should_promote_into_shared_heap(this, map) {
                let alignment = HeapObject::required_alignment(AllocationSpace::SHARED_SPACE, map);
                EvacuationAllocator::allocate((*this).local_allocator, AllocationSpace::SHARED_SPACE, size, alignment)
            } else {
                let alignment = HeapObject::required_alignment(target_space, map);
                EvacuationAllocator::allocate((*this).local_allocator, target_space, size, alignment)
            };
        if allocation.to::<HeapObject, _>(target_object) {
            Self::migrate_object(this, *target_object, object, size, target_space);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn should_promote_into_shared_heap(this: *mut Self, map: Tagged<Map>) -> bool {
        if (*this).shared_string_table {
            return String::is_in_place_internalizable_excluding_external(Map::instance_type(map.arrow()));
        }
        false
    }

    #[inline]
    pub unsafe fn execute_migration_observers(
        this: *mut Self,
        dest: AllocationSpace,
        src: TaggedHeapObject,
        dst: TaggedHeapObject,
        size: i32,
    ) {
        for obs in rt::values(
            vector::begin_mut(&raw mut (*this).observers).__i,
            vector::end_mut(&raw mut (*this).observers).__i,
        ) {
            ProfilingMigrationObserver::move_(obs as *mut ProfilingMigrationObserver, dest, src, dst, size);
        }
    }

    #[inline]
    pub unsafe fn migrate_object(
        this: *mut Self,
        dst: TaggedHeapObject,
        src: TaggedHeapObject,
        size: SafeHeapObjectSize,
        dest: AllocationSpace,
    ) {
        rt::known((*this).migration_function)(
            this,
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
            destroy: EvacuateVisitorBase::destroy,
            delete: |p0| unsafe {
                EvacuateVisitorBase::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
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

impl EvacuateNewSpaceVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EvacuateVisitorBase::destroy(this as *mut EvacuateVisitorBase); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        local_allocator: *mut EvacuationAllocator,
        record_visitor: *mut RecordMigratedSlotVisitor,
    ) {
        EvacuateVisitorBase::construct(this as *mut EvacuateVisitorBase, heap, local_allocator, record_visitor);
        (*this).base.base.vptr = rt::table!(EVACUATE_NEW_SPACE_VISITOR_VTABLE);
        (*this).promoted_size = 0;
        (*this).is_incremental_marking = IncrementalMarking::is_marking(Heap::incremental_marking(heap));
        (*this).shortcut_strings =
            !Heap::is_gc_with_stack((*this).base.heap) || V8_FLAGS.shortcut_strings_with_stack.to_value();
        rt::dcheck!(
            !(*this).is_incremental_marking || IncrementalMarking::is_major_marking(Heap::incremental_marking(heap))
        );
    }

    #[inline]
    pub unsafe fn visit(this: *mut Self, object: TaggedHeapObject, mut size: SafeHeapObjectSize) -> bool {
        if Self::try_evacuate_without_copy(this, object) {
            return true;
        }
        let mut target_object = TaggedHeapObject::new();
        if !EvacuateVisitorBase::try_evacuate_object(
            this as *mut EvacuateVisitorBase,
            AllocationSpace::OLD_SPACE,
            object,
            size,
            &raw mut target_object,
        ) {
            if !V8_FLAGS.page_promotion_on_evacuation_failure.to_value() {
                Heap::fatal_process_out_of_memory(
                    (*this).base.heap,
                    c"MarkCompactCollector: young object promotion failed".as_ptr(),
                );
            }
            return false;
        }
        (*this).promoted_size =
            (*this).promoted_size.wrapping_add(*SafeHeapObjectSize::value_mut(&raw mut size) as isize);
        true
    }

    #[inline]
    pub unsafe fn promoted_size(this: *mut Self) -> isize { (*this).promoted_size }

    #[inline]
    pub unsafe fn try_evacuate_without_copy(this: *mut Self, object: TaggedHeapObject) -> bool {
        rt::dcheck!(!(*this).is_incremental_marking);
        if !(*this).shortcut_strings {
            return false;
        }
        let map = HeapObject::map(object.arrow());
        // Some objects can be evacuated without creating a copy.
        if matches!(Map::visitor_id(map.arrow()), VisitorId::VisitThinString) {
            let actual =
                ThinString::unchecked_actual(cast::<ThinString, HeapObject, _, Tagged<ThinString>>(object).arrow());
            if MarkCompactCollector::is_on_evacuation_candidate(TaggedUnion::<
                MaybeObject,
                TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
            >::from_tagged_heap_object(actual))
            {
                return false;
            }
            HeapObject::set_map_word_forwarded(object.arrow(), actual, RELAXED_STORE);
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
            destroy: EvacuateNewSpaceVisitor::destroy,
            delete: |p0| unsafe {
                EvacuateNewSpaceVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit: |p0, p1, p2| unsafe { EvacuateNewSpaceVisitor::visit(p0, rt::same_bytes(p1), rt::same_bytes(p2)) },
        },
    },));

rt::forward!(EvacuateNewSpaceVisitor as Visit: visit(this: *mut Self, object: TaggedHeapObject, size: SafeHeapObjectSize) -> bool = Self::visit);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateNewToOldSpacePageVisitor {
    pub base: HeapObjectVisitor,
    pub record_visitor: *mut RecordMigratedSlotVisitor,
    pub moved_bytes: isize,
}

impl EvacuateNewToOldSpacePageVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapObjectVisitor::destroy(this as *mut HeapObjectVisitor); }

    #[inline]
    pub unsafe fn new(heap: *mut Heap, record_visitor: *mut RecordMigratedSlotVisitor) -> Self {
        let mut this = Self { base: HeapObjectVisitor::new(), record_visitor, moved_bytes: 0 };
        this.base.vptr = rt::table!(EVACUATE_NEW_TO_OLD_SPACE_PAGE_VISITOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn move_(page: *mut NormalPage) {
        BasePage::set_will_be_promoted(page as *mut BasePage, true);
        NewSpace::promote_page_to_old_space(
            Heap::new_space(BasePage::heap(page as *const BasePage)),
            page,
            if V8_FLAGS.minor_ms.to_value() { FreeMode::DoNotLinkCategory } else { FreeMode::LinkCategory },
        );
        // The flag is cleared on promoting the page but we need it to be set
        // throughout the cycle.
        BasePage::set_will_be_promoted(page as *mut BasePage, true);
    }

    #[inline]
    pub unsafe fn visit(this: *mut Self, object: TaggedHeapObject, mut size: SafeHeapObjectSize) -> bool {
        rt::dcheck!(!TrustedHeapLayout::in_code_space(object));
        HeapVisitor::<RecordMigratedSlotVisitor>::visit_map_with_object_size(
            (*this).record_visitor as *mut HeapVisitor<RecordMigratedSlotVisitor>,
            HeapObject::map(object.arrow()),
            object,
            *SafeHeapObjectSize::value_mut(&raw mut size) as i32,
        );
        true
    }

    #[inline]
    pub unsafe fn moved_bytes(this: *mut Self) -> isize { (*this).moved_bytes }

    #[inline]
    pub unsafe fn account_moved_bytes(this: *mut Self, bytes: isize) {
        (*this).moved_bytes = (*this).moved_bytes.wrapping_add(bytes);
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
        destroy: EvacuateNewToOldSpacePageVisitor::destroy,
        delete: |p0| unsafe {
            EvacuateNewToOldSpacePageVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit: |p0, p1, p2| unsafe {
            EvacuateNewToOldSpacePageVisitor::visit(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
    },
},));

rt::forward!(EvacuateNewToOldSpacePageVisitor as Visit_2: visit(this: *mut Self, object: TaggedHeapObject, size: SafeHeapObjectSize) -> bool = Self::visit);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateOldSpaceVisitor {
    pub base: EvacuateVisitorBase,
}

impl EvacuateOldSpaceVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EvacuateVisitorBase::destroy(this as *mut EvacuateVisitorBase); }

    #[inline]
    pub unsafe fn new(
        heap: *mut Heap,
        local_allocator: *mut EvacuationAllocator,
        record_visitor: *mut RecordMigratedSlotVisitor,
    ) -> Self {
        let mut this = Self { base: rt::room!(EvacuateVisitorBase) };
        EvacuateVisitorBase::construct(
            &raw mut this as *mut EvacuateVisitorBase,
            heap,
            local_allocator,
            record_visitor,
        );
        this.base.base.vptr = rt::table!(EVACUATE_OLD_SPACE_VISITOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit(this: *mut Self, object: TaggedHeapObject, size: SafeHeapObjectSize) -> bool {
        let mut target_object = TaggedHeapObject::new();
        if EvacuateVisitorBase::try_evacuate_object(
            this as *mut EvacuateVisitorBase,
            BasePage::owner_identity(NormalPage::from_heap_object(object) as *const BasePage),
            object,
            size,
            &raw mut target_object,
        ) {
            rt::dcheck!(HeapObject::map_word(object.arrow(), RELAXED_LOAD).is_forwarding_address());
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
            destroy: EvacuateOldSpaceVisitor::destroy,
            delete: |p0| unsafe {
                EvacuateOldSpaceVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit: |p0, p1, p2| unsafe { EvacuateOldSpaceVisitor::visit(p0, rt::same_bytes(p1), rt::same_bytes(p2)) },
        },
    },));

rt::forward!(EvacuateOldSpaceVisitor as Visit: visit(this: *mut Self, object: TaggedHeapObject, size: SafeHeapObjectSize) -> bool = Self::visit);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateRecordOnlyVisitor {
    pub base: HeapObjectVisitor,
    pub heap: *mut Heap,
    pub cage_base: PtrComprCageBase,
    pub live_object_size: usize,
}

impl EvacuateRecordOnlyVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapObjectVisitor::destroy(this as *mut HeapObjectVisitor); }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        let mut this = Self {
            base: HeapObjectVisitor::new(),
            heap,
            cage_base: PtrComprCageBase::from_isolate(Heap::isolate(heap)),
            live_object_size: 0,
        };
        this.base.vptr = rt::table!(EVACUATE_RECORD_ONLY_VISITOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit(this: *mut Self, object: TaggedHeapObject, mut size: SafeHeapObjectSize) -> bool {
        let mut visitor = RecordMigratedSlotVisitor::new((*this).heap);
        let map = HeapObject::map(object.arrow());
        // Instead of calling object.IterateFast(cage_base(), &visitor) here
        // we can shortcut and use the precomputed size value passed to the visitor.
        // DCHECK_EQ(object->size_from_map(map), size.value());
        (*this).live_object_size =
            (*this).live_object_size.wrapping_add(*SafeHeapObjectSize::value_mut(&raw mut size) as usize);
        HeapVisitor::<RecordMigratedSlotVisitor>::visit_map_with_object_size(
            &raw mut visitor.base,
            map,
            object,
            *SafeHeapObjectSize::value_mut(&raw mut size) as i32,
        );
        true
    }

    #[inline]
    pub unsafe fn live_object_size(this: *const Self) -> usize { (*this).live_object_size }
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
            destroy: EvacuateRecordOnlyVisitor::destroy,
            delete: |p0| unsafe {
                EvacuateRecordOnlyVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit: |p0, p1, p2| unsafe { EvacuateRecordOnlyVisitor::visit(p0, rt::same_bytes(p1), rt::same_bytes(p2)) },
        },
    },));

rt::forward!(EvacuateRecordOnlyVisitor as Visit_2: visit(this: *mut Self, object: TaggedHeapObject, size: SafeHeapObjectSize) -> bool = Self::visit);

impl MarkCompactCollector {
    /// Callback function for telling whether the object *p is an unmarked
    /// heap object.
    pub unsafe fn is_unmarked_heap_object(heap: *mut Heap, p: FullObjectSlot) -> bool {
        let o = p.deref();
        if !is_heap_object(o) {
            return false;
        }
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(o);
        MarkingHelper::is_unmarked_and_not_always_live_non_atomic_marking_state(
            heap,
            Heap::non_atomic_marking_state(heap),
            heap_object,
        )
    }

    pub unsafe fn is_unmarked_heap_object_plain(p0: *mut Heap, p1: usize) -> bool {
        Self::is_unmarked_heap_object(p0, rt::same_bytes(p1))
    }

    pub unsafe fn is_unmarked_shared_heap_object(client_heap: *mut Heap, p: FullObjectSlot) -> bool {
        let o = p.deref();
        if !is_heap_object(o) {
            return false;
        }
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(o);
        let shared_space_heap = Isolate::heap_mut(Isolate::shared_space_isolate(Heap::isolate(client_heap)));
        if !HeapLayout::in_writable_shared_space(heap_object) {
            return false;
        }
        MarkingHelper::is_unmarked_and_not_always_live_non_atomic_marking_state(
            shared_space_heap,
            Heap::non_atomic_marking_state(shared_space_heap),
            heap_object,
        )
    }

    pub unsafe fn is_unmarked_shared_heap_object_plain(p0: *mut Heap, p1: usize) -> bool {
        Self::is_unmarked_shared_heap_object(p0, rt::same_bytes(p1))
    }

    /// Mark the heap roots and all objects reachable from them.
    pub unsafe fn mark_roots(this: *mut Self, root_visitor: *mut RootVisitor) {
        let isolate = Heap::isolate((*this).heap);
        // Mark the heap roots including global variables, stack variables,
        // etc., and all objects reachable from them.
        Heap::iterate_roots(
            (*this).heap,
            root_visitor,
            EnumSet::<SkipRoot, i32> { bits: 900, _of: PhantomData },
            IterateRootsMode::MainIsolate,
        );
        // Custom marking for top optimized frame.
        let mut custom_root_body_visitor = CustomRootBodyMarkingVisitor::new(this);
        Self::process_top_optimized_frame(this, &raw mut custom_root_body_visitor.base.base, isolate);
        if Isolate::is_shared_space_isolate(isolate) {
            let mut client_root_visitor = ClientRootVisitor::new(root_visitor);
            let mut client_custom_root_body_visitor =
                ClientObjectVisitor::new(&raw mut custom_root_body_visitor as *mut ObjectVisitorWithCageBases);
            GlobalSafepoint::iterate_client_isolates(Isolate::global_safepoint(isolate), {
                let client_root_visitor = &raw mut client_root_visitor;
                let client_custom_root_body_visitor = &raw mut client_custom_root_body_visitor;
                move |client: *mut Isolate| {
                    Heap::iterate_roots(
                        Isolate::heap_mut(client),
                        client_root_visitor as *mut RootVisitor,
                        EnumSet::<SkipRoot, i32> { bits: 896, _of: PhantomData },
                        IterateRootsMode::MainIsolate,
                    );
                    Self::process_top_optimized_frame(
                        this,
                        &raw mut (*client_custom_root_body_visitor).base.base,
                        client,
                    );
                }
            });
        }
    }

    /// Mark the stack roots and all objects reachable from them.
    pub unsafe fn mark_roots_from_conservative_stack(this: *mut Self, root_visitor: *mut RootVisitor) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::CONSERVATIVE_STACK_SCANNING);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::CONSERVATIVE_STACK_SCANNING);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::CONSERVATIVE_STACK_SCANNING,
            ThreadKind::Main,
        ));
        rt::dcheck!(!(*this).in_conservative_stack_scanning);
        (*this).in_conservative_stack_scanning = true;
        Heap::iterate_conservative_stack_roots((*this).heap, root_visitor, IterateRootsMode::MainIsolate);
        let isolate = Heap::isolate((*this).heap);
        if Isolate::is_shared_space_isolate(isolate) {
            let mut client_root_visitor = ClientRootVisitor::new(root_visitor);
            // For client isolates, use the stack marker to conservatively scan the
            // stack.
            GlobalSafepoint::iterate_client_isolates(Isolate::global_safepoint(isolate), {
                let v = &raw mut client_root_visitor;
                move |client: *mut Isolate| {
                    Heap::iterate_conservative_stack_roots(
                        Isolate::heap_mut(client),
                        v as *mut RootVisitor,
                        IterateRootsMode::ClientIsolate,
                    );
                }
            });
        }
        (*this).in_conservative_stack_scanning = false;
    }

    /// Mark all objects that are directly referenced from one of the clients
    /// heaps.
    pub unsafe fn mark_objects_from_client_heaps(this: *mut Self) {
        let isolate = Heap::isolate((*this).heap);
        if !Isolate::is_shared_space_isolate(isolate) {
            return;
        }
        GlobalSafepoint::iterate_client_isolates(Isolate::global_safepoint(isolate), {
            let collector = this;
            move |client: *mut Isolate| {
                Self::mark_objects_from_client_heap(collector, client);
            }
        });
    }

    pub unsafe fn mark_objects_from_client_heap(this: *mut Self, client: *mut Isolate) {
        // There is no OLD_TO_SHARED remembered set for the young generation. We
        // therefore need to iterate each object and check whether it points into the
        // shared heap. As an optimization and to avoid a second heap iteration in the
        // "update pointers" phase, all pointers into the shared heap are recorded in
        // the OLD_TO_SHARED remembered set as well.
        let mut visitor = SharedHeapObjectVisitor::new(this);
        let cage_base = PtrComprCageBase::from_isolate(client);
        let client_heap = Isolate::heap_mut(client);
        // Finish sweeping quarantined pages for Scavenger's new space in order to
        // iterate objects in it.
        Heap::ensure_quarantined_pages_sweeping_completed(client_heap);
        // Finish sweeping for new space in order to iterate objects in it.
        Sweeper::finish_minor_jobs(Heap::sweeper(client_heap));
        // Finish sweeping for old generation in order to iterate OLD_TO_SHARED.
        Sweeper::finish_major_jobs(Heap::sweeper(client_heap));
        let new_space = Heap::new_space(client_heap);
        if !new_space.is_null() {
            rt::dcheck!(!MainAllocator::is_lab_valid(HeapAllocator::new_space_allocator(Heap::allocator(client_heap))));
            let mut begin = NewSpace::begin(new_space);
            let end = NewSpace::end(new_space);
            while begin.ne(end) {
                let mut page = PageIterator::deref(&raw mut begin);
                let mut range = HeapObjectRange::new(page);
                let mut begin_2 = HeapObjectRange::begin(&raw mut range);
                let end_2 = HeapObjectRange::end(&raw mut range);
                while HeapObjectRangeIterator::ne(&raw const begin_2, end_2) {
                    let mut obj = HeapObjectRangeIterator::deref(&raw mut begin_2);
                    HeapVisitor::<SharedHeapObjectVisitor>::visit(&raw mut visitor.base, obj);
                    HeapObjectRangeIterator::inc(&raw mut begin_2);
                }
                PageIterator::inc(&raw mut begin);
            }
        }
        if !Heap::new_lo_space(client_heap).is_null() {
            rt::scoped!(unique_ptr<ObjectIterator, default_delete<ObjectIterator>>, iterator = LargeObjectSpace::get_object_iterator(Heap::new_lo_space(client_heap) as *mut LargeObjectSpace, client_heap));
            let mut obj = ObjectIterator::next(iterator.arrow());
            while !obj.is_null() {
                HeapVisitor::<SharedHeapObjectVisitor>::visit(&raw mut visitor.base, obj);
                obj = ObjectIterator::next(iterator.arrow());
            }
        }
        // In the old generation we can simply use the OLD_TO_SHARED remembered set to
        // find all incoming pointers into the shared heap.
        let mut page_iterator = OldGenerationMemoryChunkIterator::new(client_heap);
        // Tracking OLD_TO_SHARED requires the write barrier.
        // DCHECK(!v8_flags.disable_write_barriers);
        let mut page = OldGenerationMemoryChunkIterator::next(&raw mut page_iterator);
        while !page.is_null() {
            let slot_count = RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::iterate(
                page,
                {
                    let collector = this;
                    move |slot: CompressedMaybeObjectSlot| -> SlotCallbackResult {
                        let mut obj = slot.relaxed_load(cage_base);
                        let mut heap_object = TaggedHeapObject::new();
                        if obj.base.get_heap_object_with_result_weak(&raw mut heap_object)
                            && HeapLayout::in_writable_shared_space(heap_object)
                        {
                            // If the object points to the black allocated shared page, don't
                            // mark the object, but still keep the slot.
                            if MarkingHelper::should_mark_object(Self::heap_mut(collector), heap_object).to_bool() {
                                Self::mark_root_object(
                                    collector,
                                    Root::ClientHeap,
                                    heap_object,
                                    WorklistTarget::Regular,
                                );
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
                MutablePage::release_slot_set(page, RememberedSetType::OLD_TO_SHARED);
            }
            let typed_slot_count = RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::iterate_typed(page, {
                let collector = this;
                move |slot_type: SlotType, slot: usize| -> SlotCallbackResult {
                    let mut heap_object = UpdateTypedSlotHelper::get_target_object(client_heap, slot_type, slot);
                    if HeapLayout::in_writable_shared_space(heap_object) {
                        // If the object points to the black allocated shared page, don't
                        // mark the object, but still keep the slot.
                        if MarkingHelper::should_mark_object(Self::heap_mut(collector), heap_object).to_bool() {
                            Self::mark_root_object(collector, Root::ClientHeap, heap_object, WorklistTarget::Regular);
                        }
                        SlotCallbackResult::KEEP_SLOT
                    } else {
                        SlotCallbackResult::REMOVE_SLOT
                    }
                }
            });
            if typed_slot_count == 0 {
                MutablePage::release_typed_slot_set(page, RememberedSetType::OLD_TO_SHARED);
            }
            let protected_slot_count =
                RememberedSet::<{ RememberedSetType::TRUSTED_TO_SHARED_TRUSTED as u32 }>::iterate(
                    page,
                    {
                        let collector = this;
                        move |slot: CompressedMaybeObjectSlot| -> SlotCallbackResult {
                            let protected_slot = ProtectedPointerSlot::new(slot.base.address());
                            let mut obj = TaggedUnion::<
                                MaybeObject,
                                TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
                            >::from_tagged_object(
                                protected_slot.base.relaxed_load()
                            );
                            let mut heap_object = TaggedHeapObject::new();
                            if obj.base.get_heap_object_with_result_weak(&raw mut heap_object)
                                && HeapLayout::in_writable_shared_space(heap_object)
                            {
                                // If the object points to the black allocated shared page,
                                // don't mark the object, but still keep the slot.
                                if MarkingHelper::should_mark_object(Self::heap_mut(collector), heap_object).to_bool() {
                                    Self::mark_root_object(
                                        collector,
                                        Root::ClientHeap,
                                        heap_object,
                                        WorklistTarget::Regular,
                                    );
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
                MutablePage::release_slot_set(page, RememberedSetType::TRUSTED_TO_SHARED_TRUSTED);
            }
            page = OldGenerationMemoryChunkIterator::next(&raw mut page_iterator);
        }
        // DCHECK(is_shared_external_pointer_type(EXTERNAL_STRING_RESOURCE_DATA_TAG));
        // All ExternalString resources are stored in the shared external pointer
        // table. Mark entries from client heaps.
        let shared_table = Isolate::shared_external_pointer_table(client);
        let shared_space = Isolate::shared_external_pointer_space(client);
        let mut external_string_visitor = MarkExternalPointerFromExternalStringTable::new(shared_table, shared_space);
        ExternalStringTable::iterate(
            &raw mut (*client_heap).external_string_table,
            &raw mut external_string_visitor as *mut RootVisitor,
        );
    }

    /// Drains the cppgc and V8 marking worklists in a loop until ephemeron
    /// processing reaches a fixpoint or a maximum number of iterations is reached.
    /// Returns true if the fixpoint was reached.
    /// It will also make use of parallel marking when enabled.
    pub unsafe fn mark_transitive_closure_fixpoint(this: *mut Self) -> bool {
        let mut iterations: i32 = 0;
        let iterations = &raw mut iterations;
        let process_ephemerons_to_fixpoint = move || -> bool {
            let mut another_ephemeron_iteration_main_thread = false;
            loop {
                if *iterations >= V8_FLAGS.ephemeron_fixpoint_iterations.to_value() {
                    return false;
                }
                // Move ephemerons from next_ephemerons into current_ephemerons to
                // drain them in this iteration.
                // DCHECK(local_weak_objects() ->current_ephemerons_local.is_local_and_global_empty());
                Worklist::merge(
                    &raw mut (*this).weak_objects.current_ephemerons,
                    &raw mut (*this).weak_objects.next_ephemerons,
                );
                ConcurrentMarking::set_another_ephemeron_iteration(Heap::concurrent_marking((*this).heap), false);
                another_ephemeron_iteration_main_thread = false;
                let mut ephemeron = Ephemeron::new();
                // Drain current_ephemerons and push ephemerons where key and value are
                // still unreachable into next_ephemerons.
                while WorklistLocal::pop(
                    &raw mut (*Self::local_weak_objects(this)).current_ephemerons_local,
                    &raw mut ephemeron,
                ) {
                    if Self::process_ephemeron(this, ephemeron.key, ephemeron.value) {
                        another_ephemeron_iteration_main_thread = true;
                    }
                }
                {
                    rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_WEAK_CLOSURE_EPHEMERON_MARKING);
                    rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_WEAK_CLOSURE_EPHEMERON_MARKING);
                    let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                        Heap::tracer((*this).heap),
                        ScopeId::MC_MARK_WEAK_CLOSURE_EPHEMERON_MARKING,
                        ThreadKind::Main,
                    ));
                    // In case any V8 object got marked, we need to reprocess ephemerons.
                    let did_work = Self::reach_transitive_closure_with_embedder_default(this);
                    another_ephemeron_iteration_main_thread |= did_work;
                }
                // Flush local ephemerons for main task to global pool.
                WorklistLocal::publish(&raw mut (*Self::local_weak_objects(this)).ephemeron_hash_tables_local);
                WorklistLocal::publish(&raw mut (*Self::local_weak_objects(this)).next_ephemerons_local);
                check!(
                    WorklistLocal::is_local_and_global_empty(
                        &raw const (*Self::local_weak_objects(this)).current_ephemerons_local
                    ),
                    c"local_weak_objects() ->current_ephemerons_local.IsLocalAndGlobalEmpty()"
                );
                check!(
                    WorklistLocal::is_local_empty(&raw const (*Self::local_weak_objects(this)).next_ephemerons_local),
                    c"local_weak_objects()->next_ephemerons_local.IsLocalEmpty()"
                );
                *iterations = (*iterations).wrapping_add(1);
                if !(another_ephemeron_iteration_main_thread
                    || ConcurrentMarking::another_ephemeron_iteration(Heap::concurrent_marking((*this).heap)))
                {
                    break;
                }
            }
            true
        };
        if !(*this).parallel_marking {
            return process_ephemerons_to_fixpoint();
        }
        loop {
            ConcurrentMarking::reschedule_job_if_needed(
                Heap::concurrent_marking((*this).heap),
                GarbageCollector::MARK_COMPACTOR,
                TaskPriority::UserBlocking,
            );
            // Drain marking worklist and process ephemerons in a loop until either a
            // fixpoint or the maximum number of iterations is reached.
            let reached_fixpoint: bool = process_ephemerons_to_fixpoint();
            Self::finish_concurrent_marking(this);
            if !reached_fixpoint {
                return false;
            }
            // Because cppgc concurrent marking is finished after the one for V8, we
            // can have leftover V8 objects in the worklist. Check here whether this
            // is the case and run another iteration to avoid a potentially costly
            // single-threaded marking phase.
            if !(ConcurrentMarking::another_ephemeron_iteration(Heap::concurrent_marking((*this).heap))
                || !MarkingWorklistsLocal::is_empty((*this).local_marking_worklists.arrow())
                || !is_cpp_heap_marking_finished((*this).heap, (*this).local_marking_worklists.get()))
            {
                break;
            }
        }
        true
    }

    /// Drains marking worklists for both V8 and the embedder in a loop until the
    /// transitive closure is reached. Is used by both the fixpoint and linear-time
    /// algorithms for ephemeron processing.
    pub unsafe fn reach_transitive_closure_with_embedder_default(this: *mut Self) -> bool {
        let mut total_objects_processed: usize = 0;
        loop {
            Self::process_cpp_heap_worklist(this);
            // Drain marking worklist and push discovered ephemerons into
            // next_ephemerons.
            let objects_processed = Self::process_marking_worklist_default(this, TimeDelta::max(), usize::MAX).second;
            total_objects_processed = total_objects_processed.wrapping_add(objects_processed);
            if !(!MarkingWorklistsLocal::is_empty((*this).local_marking_worklists.arrow())
                || !is_cpp_heap_marking_finished((*this).heap, (*this).local_marking_worklists.get()))
            {
                break;
            }
        }
        total_objects_processed > 0
    }

    pub unsafe fn reach_transitive_closure_with_embedder_process_remembered_ephemerons(this: *mut Self) -> bool {
        let mut total_objects_processed: usize = 0;
        loop {
            Self::process_cpp_heap_worklist(this);
            // Drain marking worklist and push discovered ephemerons into
            // next_ephemerons.
            let objects_processed =
                Self::process_marking_worklist_process_remembered_ephemerons(this, TimeDelta::max(), usize::MAX).second;
            total_objects_processed = total_objects_processed.wrapping_add(objects_processed);
            if !(!MarkingWorklistsLocal::is_empty((*this).local_marking_worklists.arrow())
                || !is_cpp_heap_marking_finished((*this).heap, (*this).local_marking_worklists.get()))
            {
                break;
            }
        }
        total_objects_processed > 0
    }

    /// Runs the linear-time ephemeron processing algorithm. It builds the
    /// key_to_values map for ephemeron pairs and uses it when draining the cppgc
    /// and V8 marking worklists. This phase doesn't support parallel marking.
    pub unsafe fn mark_transitive_closure_linear(this: *mut Self) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_WEAK_CLOSURE_EPHEMERON_LINEAR);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_WEAK_CLOSURE_EPHEMERON_LINEAR);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::MC_MARK_WEAK_CLOSURE_EPHEMERON_LINEAR,
            ThreadKind::Main,
        ));
        // This phase doesn't support parallel marking.
        rt::dcheck!(ConcurrentMarking::is_stopped(Heap::concurrent_marking((*this).heap)));
        rt::dcheck!(!(*this).parallel_marking);
        // DCHECK(key_to_values.empty());
        // DCHECK(local_weak_objects()->current_ephemerons_local.is_local_and_global_empty());
        // Update visitor to directly add new ephemerons to key_to_values.
        MarkingVisitorBase::<MainMarkingVisitor>::set_key_to_values(
            (*this).marking_visitor.arrow() as *mut MarkingVisitorBase<MainMarkingVisitor>,
            &raw mut (*this).key_to_values,
        );
        let mut ephemeron = Ephemeron::new();
        while WorklistLocal::pop(&raw mut (*Self::local_weak_objects(this)).next_ephemerons_local, &raw mut ephemeron) {
            if matches!(
                Self::apply_ephemeron_semantics(this, ephemeron.key, ephemeron.value),
                EphemeronResult::Unresolved
            ) {
                let it = raw_hash_map::try_emplace_3::<
                    _,
                    RawHashSetIteratorHeapObject,
                    SmallVector<TaggedHeapObject, 1>,
                    (),
                >(&raw mut (*this).key_to_values.base, &raw const ephemeron.key)
                .first;
                SmallVector::push_back(
                    &raw mut (*RawHashSetIteratorHeapObject::arrow(&raw const it)).second,
                    ephemeron.value,
                );
            }
        }
        Self::reach_transitive_closure_with_embedder_process_remembered_ephemerons(this);
        // Check post-conditions after reaching the final transitive closure.
        check!(
            WorklistLocal::is_local_and_global_empty(
                &raw const (*Self::local_weak_objects(this)).current_ephemerons_local
            ),
            c"local_weak_objects()->current_ephemerons_local.IsLocalAndGlobalEmpty()"
        );
        check!(
            WorklistLocal::is_local_and_global_empty(
                &raw const (*Self::local_weak_objects(this)).next_ephemerons_local
            ),
            c"local_weak_objects()->next_ephemerons_local.IsLocalAndGlobalEmpty()"
        );
        check!(
            MarkingWorklistsLocal::is_empty((*this).local_marking_worklists.arrow()),
            c"local_marking_worklists_->IsEmpty()"
        );
        // Flush local ephemerons for main task to global pool.
        WorklistLocal::publish(&raw mut (*Self::local_weak_objects(this)).ephemeron_hash_tables_local);
    }

    /// Perform wrapper tracing if in use.
    pub unsafe fn process_cpp_heap_worklist(this: *mut Self) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_EMBEDDER_TRACING);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_EMBEDDER_TRACING);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::MC_MARK_EMBEDDER_TRACING,
            ThreadKind::Main,
        ));
        CppHeap::advance_marking(
            CppHeap::from((*(*this).heap).cpp_heap),
            TimeDelta::max(),
            optional::<usize>::from_value(usize::MAX),
            EmbedderStackState::MayContainHeapPointers,
        );
    }
}

pub const DEADLINE_CHECK_INTERVAL: usize = 128;

impl MarkCompactCollector {
    pub unsafe fn process_marking_worklist_default(
        this: *mut Self,
        max_duration: TimeDelta,
        max_bytes_to_process: usize,
    ) -> pair<usize, usize> {
        let mut object = TaggedHeapObject::new();
        let mut bytes_processed: usize = 0;
        let mut objects_processed: usize = 0;
        let is_per_context_mode = MarkingWorklistsLocal::is_per_context_mode((*this).local_marking_worklists.arrow());
        let isolate = Heap::isolate((*this).heap);
        let start = TimeTicks::now();
        let cage_base = PtrComprCageBase::from_isolate(isolate);
        if (*this).parallel_marking && Self::use_background_threads_in_cycle(this) {
            ConcurrentMarking::reschedule_job_if_needed(
                Heap::concurrent_marking((*this).heap),
                GarbageCollector::MARK_COMPACTOR,
                TaskPriority::UserBlocking,
            );
        }
        while MarkingWorklistsLocal::pop((*this).local_marking_worklists.arrow(), &raw mut object)
            || MarkingWorklistsLocal::pop_on_hold((*this).local_marking_worklists.arrow(), &raw mut object)
        {
            // The marking worklist should never contain filler objects.
            check!(!is_free_space_or_filler(object), c"!IsFreeSpaceOrFiller(object)");
            // DCHECK(is_heap_object(object));
            // DCHECK(!HeapLayout::in_read_only_space(object));
            // DCHECK_EQ(HeapUtils::GetOwnerHeap(object), heap);
            // DCHECK(heap->Contains(object));
            // DCHECK(!(marking_state->is_unmarked(object)));
            let map = HeapObject::map(object.arrow());
            if is_per_context_mode {
                let mut context: usize = 0;
                if NativeContextInferrer::infer(
                    &raw mut (*this).native_context_inferrer,
                    cage_base,
                    map,
                    object,
                    &raw mut context,
                ) {
                    MarkingWorklistsLocal::switch_to_context((*this).local_marking_worklists.arrow(), context);
                }
            }
            let visited_size = HeapVisitor::<MainMarkingVisitor>::visit_map_main_marking_visitor(
                (*this).marking_visitor.arrow() as *mut HeapVisitor<MainMarkingVisitor>,
                map,
                object,
            );
            if visited_size != 0 {
                MutablePage::increment_live_bytes_atomically(
                    MutablePage::from_heap_object(Heap::isolate((*this).heap), object),
                    visited_size as isize,
                );
            }
            if is_per_context_mode {
                NativeContextStats::increment_size(
                    &raw mut (*this).native_context_stats,
                    MarkingWorklistsLocal::context((*this).local_marking_worklists.arrow()),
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
                    TimeTicks::now().base.sub(start).cmp(max_duration),
                    CmpUnspecifiedParam { _empty: 0 },
                )
            {
                break;
            }
            if bytes_processed >= max_bytes_to_process {
                break;
            }
        }
        make_pair(bytes_processed, objects_processed)
    }

    pub unsafe fn process_marking_worklist_process_remembered_ephemerons(
        this: *mut Self,
        max_duration: TimeDelta,
        max_bytes_to_process: usize,
    ) -> pair<usize, usize> {
        let mut object = TaggedHeapObject::new();
        let mut bytes_processed: usize = 0;
        let mut objects_processed: usize = 0;
        let is_per_context_mode = MarkingWorklistsLocal::is_per_context_mode((*this).local_marking_worklists.arrow());
        let isolate = Heap::isolate((*this).heap);
        let start = TimeTicks::now();
        let cage_base = PtrComprCageBase::from_isolate(isolate);
        if (*this).parallel_marking && Self::use_background_threads_in_cycle(this) {
            ConcurrentMarking::reschedule_job_if_needed(
                Heap::concurrent_marking((*this).heap),
                GarbageCollector::MARK_COMPACTOR,
                TaskPriority::UserBlocking,
            );
        }
        while MarkingWorklistsLocal::pop((*this).local_marking_worklists.arrow(), &raw mut object)
            || MarkingWorklistsLocal::pop_on_hold((*this).local_marking_worklists.arrow(), &raw mut object)
        {
            // The marking worklist should never contain filler objects.
            check!(!is_free_space_or_filler(object), c"!IsFreeSpaceOrFiller(object)");
            // DCHECK(is_heap_object(object));
            // DCHECK(!HeapLayout::in_read_only_space(object));
            // DCHECK_EQ(HeapUtils::GetOwnerHeap(object), heap);
            // DCHECK(heap->Contains(object));
            // DCHECK(!(marking_state->is_unmarked(object)));
            let it = RawHashSetHeapObject::find::<_, map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(
                &raw mut (*this).key_to_values.base.base,
                &raw const object,
            );
            if ne_4(
                &raw const it,
                &RawHashSetHeapObject::end_mut::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(
                    &raw mut (*this).key_to_values.base.base,
                ),
            ) {
                let range = &raw mut (*RawHashSetIteratorHeapObject::arrow(&raw const it)).second;
                for value in rt::values(SmallVector::begin_mut(range), SmallVector::end_mut(range)) {
                    let target_worklist = MarkingHelper::should_mark_object((*this).heap, value);
                    if target_worklist.to_bool() {
                        Self::mark_object(this, value, *optional::value(&raw const target_worklist));
                    }
                }
                RawHashSetHeapObject::erase(&raw mut (*this).key_to_values.base.base, it);
            }
            let map = HeapObject::map(object.arrow());
            if is_per_context_mode {
                let mut context: usize = 0;
                if NativeContextInferrer::infer(
                    &raw mut (*this).native_context_inferrer,
                    cage_base,
                    map,
                    object,
                    &raw mut context,
                ) {
                    MarkingWorklistsLocal::switch_to_context((*this).local_marking_worklists.arrow(), context);
                }
            }
            let visited_size = HeapVisitor::<MainMarkingVisitor>::visit_map_main_marking_visitor(
                (*this).marking_visitor.arrow() as *mut HeapVisitor<MainMarkingVisitor>,
                map,
                object,
            );
            if visited_size != 0 {
                MutablePage::increment_live_bytes_atomically(
                    MutablePage::from_heap_object(Heap::isolate((*this).heap), object),
                    visited_size as isize,
                );
            }
            if is_per_context_mode {
                NativeContextStats::increment_size(
                    &raw mut (*this).native_context_stats,
                    MarkingWorklistsLocal::context((*this).local_marking_worklists.arrow()),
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
                    TimeTicks::now().base.sub(start).cmp(max_duration),
                    CmpUnspecifiedParam { _empty: 0 },
                )
            {
                break;
            }
            if bytes_processed >= max_bytes_to_process {
                break;
            }
        }
        make_pair(bytes_processed, objects_processed)
    }

    /// Wrapper around `apply_ephemeron_semantics`. Pushes unresolved ephemerons
    /// into next_ephemerons. Returns true if the ephemeron value was warked by
    /// this method.
    pub unsafe fn process_ephemeron(this: *mut Self, key: TaggedHeapObject, value: TaggedHeapObject) -> bool {
        let result = Self::apply_ephemeron_semantics(this, key, value);
        if matches!(result, EphemeronResult::Unresolved) {
            WorklistLocal::push(
                &raw mut (*Self::local_weak_objects(this)).next_ephemerons_local,
                Ephemeron { key, value },
            );
            return true;
        }
        matches!(result, EphemeronResult::MarkedValue)
    }

    /// Implements ephemeron semantics: Marks value if key is already reachable.
    pub unsafe fn apply_ephemeron_semantics(
        this: *mut Self,
        key: TaggedHeapObject,
        value: TaggedHeapObject,
    ) -> EphemeronResult {
        // Objects in the shared heap are prohibited from being used as keys in
        // WeakMaps and WeakSets and therefore cannot be ephemeron keys, because that
        // would enable thread local -> shared heap edges.
        rt::dcheck!(!HeapLayout::in_writable_shared_space(key));
        // Usually values that should not be marked are not added to the ephemeron
        // worklist. However, minor collection during incremental marking may promote
        // strings from the younger generation into the shared heap. This
        // should_mark_object call catches those cases.
        let target_worklist = MarkingHelper::should_mark_object((*this).heap, value);
        if !target_worklist.to_bool() {
            // The value doesn't need to be marked in this GC, so no need to track
            // ephemeron further.
            return EphemeronResult::Resolved;
        }
        if MarkingHelper::is_marked_or_always_live_marking_state((*this).heap, (*this).marking_state, key) {
            if MarkingHelper::try_mark_and_push(
                (*this).heap,
                (*this).local_marking_worklists.get(),
                (*this).marking_state,
                *optional::value(&raw const target_worklist),
                value,
            ) {
                EphemeronResult::MarkedValue
            } else {
                EphemeronResult::Resolved
            }
        } else if (*(*this).marking_state).base.is_marked(value) {
            EphemeronResult::Resolved
        } else {
            EphemeronResult::Unresolved
        }
    }

    /// Verify that ephemeron marking works as expected.
    pub unsafe fn verify_ephemeron_marking(this: *mut Self) {}

    /// If the call-site of the top optimized code was not prepared for
    /// deoptimization, then treat embedded pointers in the code as strong as
    /// otherwise they can die and try to deoptimize the underlying code.
    pub unsafe fn process_top_optimized_frame(this: *mut Self, visitor: *mut ObjectVisitor, isolate: *mut Isolate) {
        {
            rt::local!(
                it = StackFrameIterator::construct_with_thread_local_top(
                    isolate,
                    Isolate::thread_local_top_mut(isolate)
                )
            );
            while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                if StackFrame::is_unoptimized_js(StackFrameIterator::frame(it)) {
                    return;
                }
                if StackFrame::is_optimized_js(StackFrameIterator::frame(it)) {
                    let lookup_result = StackFrame::gc_safe_lookup_code(StackFrameIterator::frame(it));
                    if !GcSafeCode::has_instruction_stream(lookup_result.arrow()) {
                        return;
                    }
                    if !GcSafeCode::can_deopt_at(
                        lookup_result.arrow(),
                        isolate,
                        StackFrame::maybe_unauthenticated_pc(StackFrameIterator::frame(it)),
                    ) {
                        let istream = unchecked_cast::<Tagged<InstructionStream>>(GcSafeCode::raw_instruction_stream(
                            lookup_result.arrow(),
                        ));
                        InstructionStreamBodyDescriptor::iterate_body_object_visitor(
                            HeapObject::map(istream.arrow() as *const HeapObject),
                            istream.base,
                            visitor,
                        );
                    }
                    return;
                }
                StackFrameIterator::advance(it);
            }
        }
    }

    pub unsafe fn record_object_stats(this: *mut Self) {
        if !TracingFlags::is_gc_stats_enabled() {
            return;
        }
        // Cannot run during bootstrapping due to incomplete objects.
        if Bootstrapper::is_active(Isolate::bootstrapper(Heap::isolate((*this).heap))) {
            return;
        }
        Heap::create_object_stats((*this).heap);
        let mut collector = ObjectStatsCollector::new(
            (*this).heap,
            (*(*this).heap).live_object_stats.get(),
            (*(*this).heap).dead_object_stats.get(),
        );
        ObjectStatsCollector::collect(&raw mut collector);
        if (__atomic_base::load(&raw const (*GC_STATS.p()).base.base, MEMORY_ORDER_RELAXED)
            & TracingCategoryObserver::ENABLED_BY_TRACING)
            != 0
        {
            rt::object!(live = stringstream::construct());
            rt::object!(dead = stringstream::construct());
            ObjectStats::dump((*(*this).heap).live_object_stats.arrow(), live);
            ObjectStats::dump((*(*this).heap).dead_object_stats.arrow(), dead);
        }
        if V8_FLAGS.trace_gc_object_stats.to_value() {
            ObjectStats::print_json((*(*this).heap).live_object_stats.arrow(), c"live".as_ptr());
            ObjectStats::print_json((*(*this).heap).dead_object_stats.arrow(), c"dead".as_ptr());
        }
        ObjectStats::checkpoint_object_stats((*(*this).heap).live_object_stats.arrow());
        ObjectStats::clear_object_stats((*(*this).heap).dead_object_stats.arrow(), false);
    }
}

pub unsafe fn should_retain_map(heap: *mut Heap, marking_state: *mut MarkingState, map: Tagged<Map>, age: i32) -> bool {
    if age == 0 {
        // The map has aged. Do not retain this map.
        return false;
    }
    let constructor = Map::get_constructor(map.arrow());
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
    pub unsafe fn retain_maps(this: *mut Self) {
        // Retaining maps increases the chances of reusing map transitions at some
        // memory cost, hence disable it when trying to reduce memory footprint more
        // aggressively.
        let should_retain_maps =
            !Heap::should_reduce_memory((*this).heap) && V8_FLAGS.retain_maps_for_n_gc.to_value() != 0;
        {
            rt::object!(VectorWeakArrayList, range = Heap::find_all_retained_maps((*this).heap));
            for retained_maps in
                rt::values(VectorWeakArrayList::begin_mut(range).__i, VectorWeakArrayList::end_mut(range).__i)
            {
                let retained_maps_len =
                    *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(retained_maps.arrow()));
                rt::dcheck!(0 == retained_maps_len % 2);
                let mut i: u32 = 0;
                while i < retained_maps_len {
                    'next: {
                        let value = WeakArrayList::get(retained_maps.arrow(), i);
                        let mut map_heap_object = TaggedHeapObject::new();
                        if !value.base.get_heap_object_if_weak_weak(&raw mut map_heap_object) {
                            break 'next;
                        }
                        let age = WeakArrayList::get(retained_maps.arrow(), i + 1).base.to_smi().value();
                        let map = cast::<Map, HeapObject, _, Tagged<Map>>(map_heap_object);
                        let new_age: i32 = if should_retain_maps
                            && MarkingHelper::is_unmarked_and_not_always_live_marking_state(
                                (*this).heap,
                                (*this).marking_state,
                                map.base,
                            ) {
                            if should_retain_map((*this).heap, (*this).marking_state, map, age) {
                                if MarkingHelper::should_mark_object((*this).heap, map.base).to_bool() {
                                    MarkingHelper::try_mark_and_push(
                                        (*this).heap,
                                        (*this).local_marking_worklists.get(),
                                        (*this).marking_state,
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
                            WeakArrayList::set(retained_maps.arrow(), i + 1, Smi::from_int(new_age));
                        }
                    }
                    i = i.wrapping_add(2);
                }
            }
        }
    }

    pub unsafe fn mark_live_objects(this: *mut Self) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK);
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(Heap::tracer((*this).heap), ScopeId::MC_MARK, ThreadKind::Main));
        let was_marked_incrementally = !IncrementalMarking::is_stopped(Heap::incremental_marking((*this).heap));
        if was_marked_incrementally {
            let incremental_marking = Heap::incremental_marking((*this).heap);
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_FINISH_INCREMENTAL);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_FINISH_INCREMENTAL);
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_MARK_FINISH_INCREMENTAL,
                ThreadKind::Main,
            ));
            rt::dcheck!(IncrementalMarking::is_major_marking(incremental_marking));
            IncrementalMarking::stop(incremental_marking);
            MarkingBarrier::publish_all((*this).heap);
            // Incremental marking might leave ephemerons in main task's local
            // buffer, flush it into global pool.
            WorklistLocal::publish(&raw mut (*Self::local_weak_objects(this)).next_ephemerons_local);
        }
        CppHeap::enter_final_pause(CppHeap::from((*(*this).heap).cpp_heap), (*(*this).heap).embedder_stack_state);
        rt::object!(root_visitor = RootMarkingVisitor::construct(this));
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_ROOTS);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_ROOTS);
            let _gc_tracer_scope_3 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_MARK_ROOTS,
                ThreadKind::Main,
            ));
            Self::mark_roots(this, root_visitor as *mut RootVisitor);
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_CLIENT_HEAPS);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_CLIENT_HEAPS);
            let _gc_tracer_scope_4 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_MARK_CLIENT_HEAPS,
                ThreadKind::Main,
            ));
            Self::mark_objects_from_client_heaps(this);
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_RETAIN_MAPS);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_RETAIN_MAPS);
            let _gc_tracer_scope_5 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_MARK_RETAIN_MAPS,
                ThreadKind::Main,
            ));
            Self::retain_maps(this);
        }
        if V8_FLAGS.parallel_marking.to_value() && Self::use_background_threads_in_cycle(this) {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_FULL_CLOSURE_PARALLEL);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_FULL_CLOSURE_PARALLEL);
            let _gc_tracer_scope_6 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_MARK_FULL_CLOSURE_PARALLEL,
                ThreadKind::Main,
            ));
            (*this).parallel_marking = true;
            Self::mark_transitive_closure_fixpoint(this);
            (*this).parallel_marking = false;
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_ROOTS);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_ROOTS);
            let _gc_tracer_scope_7 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_MARK_ROOTS,
                ThreadKind::Main,
            ));
            Self::mark_roots_from_conservative_stack(this, root_visitor as *mut RootVisitor);
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_FULL_CLOSURE_SERIAL);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_FULL_CLOSURE_SERIAL);
            let _gc_tracer_scope_8 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_MARK_FULL_CLOSURE_SERIAL,
                ThreadKind::Main,
            ));
            // Complete the transitive closure single-threaded to avoid races with
            // multiple threads when processing weak maps and embedder heaps.
            check!(
                ConcurrentMarking::is_stopped(Heap::concurrent_marking((*this).heap)),
                c"heap_->concurrent_marking()->IsStopped()"
            );
            // Lock the process-global mutex here and mark cross-thread roots again.
            // This is done as late as possible to keep locking durations short.
            CppHeap::enter_process_global_atomic_pause(CppHeap::from(Heap::cpp_heap((*this).heap)));
            if !Self::mark_transitive_closure_fixpoint(this) {
                Self::mark_transitive_closure_linear(this);
            }
            check!(
                MarkingWorklistsLocal::is_empty((*this).local_marking_worklists.arrow()),
                c"local_marking_worklists_->IsEmpty()"
            );
            check!(
                WorklistLocal::is_local_and_global_empty(
                    &raw const (*Self::local_weak_objects(this)).current_ephemerons_local
                ),
                c"local_weak_objects()->current_ephemerons_local.IsLocalAndGlobalEmpty()"
            );
            check!(
                is_cpp_heap_marking_finished((*this).heap, (*this).local_marking_worklists.get()),
                c"IsCppHeapMarkingFinished(heap_, local_marking_worklists_.get())"
            );
            Self::verify_ephemeron_marking(this);
        }
        if was_marked_incrementally {
            // Disable the marking barrier after concurrent/parallel marking has
            // finished as it will reset page flags that share the same bitmap as
            // the evacuation candidate bit.
            MarkingBarrier::deactivate_all((*this).heap);
            TracedHandles::set_is_marking(Isolate::traced_handles(Heap::isolate((*this).heap)), false);
        }
        (*this).epoch = (*this).epoch.wrapping_add(1);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelItem {
    pub name: *const i8,
    pub successors: ParallelItemList,
    pub predecessors: ParallelItemList,
    pub finished_predecessors: usize,
    pub trace_id: usize,
    pub action: function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
    pub is_done: bool,
}

impl ParallelItem {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function_5::destroy(&raw mut (*this).action);
        ParallelItemList::destroy(&raw mut (*this).predecessors);
        ParallelItemList::destroy(&raw mut (*this).successors);
    }
}

rt::forward!(ParallelItem as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl ParallelItem {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        name: *const i8,
        action: *mut function_5<*const __policy_storage, *mut Self, *mut JobDelegate>,
        dependencies: *mut ParallelItemList,
    ) {
        (*this).name = name;
        ParallelItemList::construct::<{ INLINE_SIZE_4 }>(&raw mut (*this).successors);
        ParallelItemList::construct_move::<{ INLINE_SIZE_4 }, 32>(&raw mut (*this).predecessors, dependencies);
        (*this).finished_predecessors = 0;
        (*this).trace_id = this as usize;
        (*this).action = function_5::new_move(action);
        (*this).is_done = false;
        for item in rt::values(
            ParallelItemList::begin_mut(&raw mut (*this).predecessors),
            ParallelItemList::end_mut(&raw mut (*this).predecessors),
        ) {
            Self::add_successor(item, this);
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        function_5::call_2(&raw const (*this).action, this, delegate);
    }

    #[inline]
    pub unsafe fn successors(this: *const Self) -> *const ParallelItemList { &raw const (*this).successors }

    #[inline]
    pub unsafe fn predecessors(this: *const Self) -> *const ParallelItemList { &raw const (*this).predecessors }

    #[inline]
    pub unsafe fn is_done(this: *const Self) -> bool { (*this).is_done }

    #[inline]
    pub unsafe fn set_done(this: *mut Self) { (*this).is_done = true; }

    #[inline]
    pub unsafe fn name(this: *mut Self) -> *const i8 { (*this).name }

    #[inline]
    pub unsafe fn add_successor(this: *mut Self, item: *mut Self) {
        ParallelItemList::push_back(&raw mut (*this).successors, item);
    }

    #[inline]
    pub unsafe fn all_predecessor_finished(this: *mut Self) -> bool {
        (*this).finished_predecessors = (*this).finished_predecessors.wrapping_add(1);
        (*this).finished_predecessors == ParallelItemList::size(&raw const (*this).predecessors)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelClearingJob {
    pub base: JobTask,
    pub collector: *mut MarkCompactCollector,
    pub ready_items_mutex: Mutex,
    pub ready_items: vector<*mut ParallelItem, allocator<*mut ParallelItem>>,
    pub all_items: VectorParallelItem,
}

impl ParallelClearingJob {
    #[inline]
    pub unsafe fn construct(this: *mut Self, collector: *mut MarkCompactCollector) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr = rt::table!(PARALLEL_CLEARING_JOB_VTABLE);
        (*this).collector = collector;
        Mutex::construct(&raw mut (*this).ready_items_mutex);
        (*this).ready_items = vector::new();
        (*this).all_items = VectorParallelItem::new();
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ParallelClearingJobVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::check_all_items_done(this);
        VectorParallelItem::destroy_5(&raw mut (*this).all_items);
        vector::destroy(&raw mut (*this).ready_items);
        Mutex::destroy(&raw mut (*this).ready_items_mutex);
        JobTask::destroy(this as *mut JobTask);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// v8::JobTask overrides.
    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        let item: *mut ParallelItem;
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).ready_items_mutex));
            if vector::empty(&raw const (*this).ready_items) {
                return;
            }
            item = *vector::back_mut(&raw mut (*this).ready_items);
            check!(!ParallelItem::is_done(item), c"!item->is_done()");
            vector::pop_back(&raw mut (*this).ready_items);
            let range = ParallelItem::predecessors(item);
            for dependency in rt::values(ParallelItemList::begin(range), ParallelItemList::end(range)) {
                check!(ParallelItem::is_done(dependency), c"dependency->is_done()");
            }
        }
        let _isolate_scope =
            rt::scoped(SetCurrentIsolateScope::new(Heap::isolate(MarkCompactCollector::heap_mut((*this).collector))));
        ParallelItem::run(item, delegate);
        let mut added_to_ready = false;
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).ready_items_mutex));
            ParallelItem::set_done(item);
            let range = ParallelItem::successors(item);
            for dependent_item in rt::values(ParallelItemList::begin(range), ParallelItemList::end(range)) {
                if ParallelItem::all_predecessor_finished(dependent_item) {
                    vector::push_back_copy(&raw mut (*this).ready_items, dependent_item);
                    added_to_ready = true;
                }
            }
        }
        if added_to_ready {
            JobDelegate::notify_concurrency_increase(delegate);
        }
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).ready_items_mutex));
        let wanted = vector::size(&raw const (*this).ready_items).wrapping_add(worker_count);
        if !V8_FLAGS.parallel_gc_clearing.to_value()
            || !MarkCompactCollector::use_background_threads_in_cycle((*this).collector)
        {
            return wanted.min(1);
        }
        wanted
    }

    #[inline]
    pub unsafe fn enqueue(
        this: *mut Self,
        mut item: unique_ptr<ParallelItem, default_delete<ParallelItem>>,
    ) -> *mut ParallelItem {
        let _item = rt::guard(&raw mut item);
        if ParallelItemList::empty(ParallelItem::predecessors(item.arrow())) {
            vector::push_back(&raw mut (*this).ready_items, item.get());
        }
        let result = item.get();
        VectorParallelItem::push_back_move(&raw mut (*this).all_items, &raw mut item);
        result
    }

    #[inline]
    pub unsafe fn check_all_items_done(this: *mut Self) {
        check!(vector::empty(&raw const (*this).ready_items), c"ready_items_.empty()");
        for item in rt::each(
            VectorParallelItem::begin_mut(&raw mut (*this).all_items).__i,
            VectorParallelItem::end_mut(&raw mut (*this).all_items).__i,
        ) {
            check!(ParallelItem::is_done((*item).arrow()), c"item->is_done()");
        }
    }

    #[inline]
    pub unsafe fn dump_graph(this: *mut Self) {
        printf(c"digraph clearing_dependency_graph {\n".as_ptr(), rt::va!());
        for item in rt::each(
            VectorParallelItem::begin_mut(&raw mut (*this).all_items).__i,
            VectorParallelItem::end_mut(&raw mut (*this).all_items).__i,
        ) {
            printf(c"  \"%p\" [label=\"%s\"];\n".as_ptr(), rt::va!((*item).get(), ParallelItem::name((*item).arrow())));
            let range = ParallelItem::successors((*item).arrow());
            for dependent in rt::each(ParallelItemList::begin(range), ParallelItemList::end(range)) {
                printf(c"  \"%p\" -> \"%p\";\n".as_ptr(), rt::va!((*item).get(), *dependent));
            }
        }
        printf(c"}\n".as_ptr(), rt::va!());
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
            destroy: ParallelClearingJob::destroy,
            delete: |p0| unsafe {
                ParallelClearingJob::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: ParallelClearingJob::run,
            get_max_concurrency: ParallelClearingJob::get_max_concurrency,
        },
    },));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(ParallelClearingJob as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelItemBuilder {
    pub name: *const i8,
    pub action: function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
    pub dependencies: ParallelItemList,
}

impl ParallelItemBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ParallelItemList::destroy(&raw mut (*this).dependencies);
        function_5::destroy(&raw mut (*this).action);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        name: *const i8,
        action: *mut function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
    ) {
        (*this).name = name;
        (*this).action = function_5::new_copy(action);
        ParallelItemList::construct::<{ INLINE_SIZE_4 }>(&raw mut (*this).dependencies);
    }

    #[inline]
    pub unsafe fn depends_on(this: *mut Self, dependency: *mut ParallelItem, enable_if: bool) -> *mut Self {
        if dependency.is_null() || !enable_if {
            return this;
        }
        ParallelItemList::push_back(&raw mut (*this).dependencies, dependency);
        this
    }

    #[inline]
    pub unsafe fn enqueue(
        this: *mut Self,
        job: *const unique_ptr<ParallelClearingJob, default_delete<ParallelClearingJob>>,
    ) -> *mut ParallelItem {
        rt::scoped!(unique_ptr<ParallelItem, default_delete<ParallelItem>>, item = make_unique_parallel_item((*this).name, &raw mut (*this).action, &raw mut (*this).dependencies));
        let ptr = item.get();
        ParallelClearingJob::enqueue((*job).arrow(), unique_ptr::new_move(&raw mut item));
        ptr
    }
}

impl rt::Destroy for ParallelItemBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParallelItemBuilder) { ParallelItemBuilder::destroy(this) }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn make_parallel_item(
    ret: *mut ParallelItemBuilder,
    name: *const i8,
    action: *mut function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
) {
    ParallelItemBuilder::construct(ret, name, &mut rt::scoped(function_5::new_copy(action)).0);
}

#[cfg(not(feature = "libv8.so"))]
impl MarkCompactCollector {
    /// Clear non-live references in weak cells, transition and descriptor arrays,
    /// and deoptimize dependent code of non-live maps.
    pub unsafe fn clear_non_live_references(this: *mut Self) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_CLEAR);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_CLEAR);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::MC_CLEAR,
            ThreadKind::Main,
        ));
        rt::scoped!(unique_ptr<ParallelClearingJob, default_delete<ParallelClearingJob>>, parallel_clearing_job = make_unique_parallel_clearing_job(this));
        let isolate = Heap::isolate((*this).heap);
        let mut string_table_removed_count = atomic::<i32, AtomicBaseTrue<i32>>::from_value(0);
        // Clear Isolate::topmost_script_having_context slot if it's not alive.
        let maybe_caller_context =
            TaggedObject::from_tagged_impl(Isolate::topmost_script_having_context(isolate).base.base);
        if maybe_caller_context.base.is_heap_object_strong()
            && MarkingHelper::is_unmarked_and_not_always_live_marking_state(
                (*this).heap,
                (*this).marking_state,
                cast::<HeapObject, Object, _, _>(maybe_caller_context),
            )
        {
            Isolate::clear_topmost_script_having_context(isolate);
        }
        // Clear the enqueue_microtask cache if the NativeContext is not alive.
        let cached_context = Isolate::current_microtask_native_context(isolate);
        if cached_context.base.is_heap_object_strong()
            && MarkingHelper::is_unmarked_and_not_always_live_marking_state(
                (*this).heap,
                (*this).marking_state,
                cast::<HeapObject, Object, _, _>(cached_context),
            )
        {
            Isolate::set_current_microtask_native_context(isolate, TaggedObject::from_tagged_impl(Smi::zero().base));
            IsolateData::set_current_microtask_queue(Isolate::isolate_data_mut(isolate), ptr::null_mut());
        }
        if Isolate::owns_string_tables(isolate) {
            let string_table = Isolate::string_table(isolate);
            StringTable::drop_old_data(string_table);
            // Splitting the string table into chunks for parallel processing. Never
            // choose more than kMaxStringTableChunks and each chunk should have at
            // least kMinStringTableChunkSize entries.
            let max_string_table_chunks: i32 = 8;
            let min_string_table_chunk_size: i32 = 1024;
            let capacity = StringTable::capacity(string_table);
            let target_chunk_count =
                capacity.wrapping_add(min_string_table_chunk_size).wrapping_sub(1) / min_string_table_chunk_size;
            let chunk_count = max_string_table_chunks.min(target_chunk_count).max(1);
            let chunk_size: i32 = rt::div(capacity.wrapping_add(chunk_count).wrapping_sub(1), chunk_count);
            for chunk in 0..chunk_count {
                let start = chunk.wrapping_mul(chunk_size);
                let end = capacity.min(start.wrapping_add(chunk_size));
                rt::dcheck!(start < end);
                {
                    rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
                    rt::temp!(t_2, ParallelItemBuilder);
                    make_parallel_item(t_2.p(), c"ClearStringTable".as_ptr(), {
                        function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct(
                            t.p(),
                            MarkCompactCollectorClearNonLiveReferencesClosure {
                                this_: this,
                                isolate,
                                start,
                                end,
                                string_table_removed_count: &raw mut string_table_removed_count,
                            },
                        );
                        t.live()
                    });
                    ParallelItemBuilder::enqueue(t_2.live(), &raw const parallel_clearing_job);
                }
            }
        }
        let clear_external_string_table: *mut ParallelItem = {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"ClearExternalStringTable".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct(
                    t.p(),
                    MarkCompactCollectorClearNonLiveReferencesClosure_2 { this_: this },
                );
                t.live()
            });
            ParallelItemBuilder::enqueue(t_2.live(), &raw const parallel_clearing_job)
        };
        let clear_weak_global_handles: *mut ParallelItem = {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"ClearWeakGlobalHandles".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct(
                    t.p(),
                    MarkCompactCollectorClearNonLiveReferencesClosure_16 { this_: this, isolate },
                );
                t.live()
            });
            ParallelItemBuilder::enqueue(t_2.live(), &raw const parallel_clearing_job)
        };
        // We depend on `iterate_weak_roots_for_phantom_handles()` being called
        // before `process_old_code_candidates()` in order to identify flushed
        // bytecode in the CPU profiler.
        let process_old_code_candidates_item: *mut ParallelItem = {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"ProcessOldCodeCandidates".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct(
                    t.p(),
                    MarkCompactCollectorClearNonLiveReferencesClosure_3 { this_: this },
                );
                t.live()
            });
            ParallelItemBuilder::enqueue(
                ParallelItemBuilder::depends_on(t_2.live(), clear_weak_global_handles, true),
                &raw const parallel_clearing_job,
            )
        };
        let mark_dependent_code_for_deopt: *mut ParallelItem = {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"MarkDependentCodeForDeoptimization".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct(
                    t.p(),
                    MarkCompactCollectorClearNonLiveReferencesClosure_4 { this_: this },
                );
                t.live()
            });
            ParallelItemBuilder::enqueue(t_2.live(), &raw const parallel_clearing_job)
        };
        // mark_dependent_code_for_deoptimization updates dispatch table entries.
        {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"SweepJSDispatchTable".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct(
                    t.p(),
                    MarkCompactCollectorClearNonLiveReferencesClosure_17 { this_: this, isolate },
                );
                t.live()
            });
            ParallelItemBuilder::enqueue(
                ParallelItemBuilder::depends_on(t_2.live(), mark_dependent_code_for_deopt, true),
                &raw const parallel_clearing_job,
            );
        }
        // TODO(olivf, 42204201): If we make the bytecode accessible from the dispatch
        // table this could also be implemented during JSDispatchTable::sweep.
        {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"ClearFlushedJsFunctions".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct(
                    t.p(),
                    MarkCompactCollectorClearNonLiveReferencesClosure_5 { this_: this },
                );
                t.live()
            });
            ParallelItemBuilder::enqueue(t_2.live(), &raw const parallel_clearing_job);
        }
        let process_all_weak_references: *mut ParallelItem = {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"ProcessAllWeakReferences".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct(
                    t.p(),
                    MarkCompactCollectorClearNonLiveReferencesClosure_6 { this_: this },
                );
                t.live()
            });
            ParallelItemBuilder::enqueue(t_2.live(), &raw const parallel_clearing_job)
        };
        let clear_maps_items: *mut ParallelItem = {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"ClearMaps".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct(
                    t.p(),
                    MarkCompactCollectorClearNonLiveReferencesClosure_7 { this_: this },
                );
                t.live()
            });
            ParallelItemBuilder::enqueue(t_2.live(), &raw const parallel_clearing_job)
        };
        // Do not run before these items finished, these may change
        // the value of weak references.
        {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"ClearTrivialWeakRefs".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct(
                    t.p(),
                    MarkCompactCollectorClearNonLiveReferencesClosure_8 { this_: this },
                );
                t.live()
            });
            ParallelItemBuilder::enqueue(
                ParallelItemBuilder::depends_on(
                    ParallelItemBuilder::depends_on(
                        ParallelItemBuilder::depends_on(t_2.live(), process_old_code_candidates_item, true),
                        process_all_weak_references,
                        true,
                    ),
                    clear_maps_items,
                    true,
                ),
                &raw const parallel_clearing_job,
            );
        }
        // Do not run before these items finished, these may change
        // the value of weak references.
        {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"ClearTrustedWeakRefs".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct(
                    t.p(),
                    MarkCompactCollectorClearNonLiveReferencesClosure_9 { this_: this },
                );
                t.live()
            });
            ParallelItemBuilder::enqueue(
                ParallelItemBuilder::depends_on(
                    ParallelItemBuilder::depends_on(
                        ParallelItemBuilder::depends_on(t_2.live(), process_old_code_candidates_item, true),
                        process_all_weak_references,
                        true,
                    ),
                    clear_maps_items,
                    true,
                ),
                &raw const parallel_clearing_job,
            );
        }
        // Do not run before these items finished, these may change
        // the value of weak references.
        {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"ClearNonTrivialWeakRefs".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct(
                    t.p(),
                    MarkCompactCollectorClearNonLiveReferencesClosure_10 { this_: this },
                );
                t.live()
            });
            ParallelItemBuilder::enqueue(
                ParallelItemBuilder::depends_on(
                    ParallelItemBuilder::depends_on(
                        ParallelItemBuilder::depends_on(t_2.live(), process_old_code_candidates_item, true),
                        process_all_weak_references,
                        true,
                    ),
                    clear_maps_items,
                    true,
                ),
                &raw const parallel_clearing_job,
            );
        }
        // The external string table needs to be processed first. Dropping
        // external strings also updates their entries in the external pointer
        // table.
        // collect_phantom_callback_data() accesses the external pointer table for
        // embedder fields.
        {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"SweepExternalPointerTable".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct(
                    t.p(),
                    MarkCompactCollectorClearNonLiveReferencesClosure_11 { this_: this },
                );
                t.live()
            });
            ParallelItemBuilder::enqueue(
                ParallelItemBuilder::depends_on(
                    ParallelItemBuilder::depends_on(t_2.live(), clear_external_string_table, true),
                    clear_weak_global_handles,
                    true,
                ),
                &raw const parallel_clearing_job,
            );
        }
        // Flushing old SFIs modifies trusted pointer table.
        {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"SweepTrustedPointerTable".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct(
                    t.p(),
                    MarkCompactCollectorClearNonLiveReferencesClosure_12 { this_: this },
                );
                t.live()
            });
            ParallelItemBuilder::enqueue(
                ParallelItemBuilder::depends_on(t_2.live(), process_old_code_candidates_item, true),
                &raw const parallel_clearing_job,
            );
        }
        {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"SweepWasmCodePointerTable".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct(
                    t.p(),
                    MarkCompactCollectorClearNonLiveReferencesClosure_13 { this_: this },
                );
                t.live()
            });
            ParallelItemBuilder::enqueue(t_2.live(), &raw const parallel_clearing_job);
        }
        {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"ClearWeakCollections".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct(
                    t.p(),
                    MarkCompactCollectorClearNonLiveReferencesClosure_14 { this_: this },
                );
                t.live()
            });
            ParallelItemBuilder::enqueue(t_2.live(), &raw const parallel_clearing_job);
        }
        // Both tasks access the dirty_js_finalization_registries_list.
        // process_all_weak_references() iterates/updates it and process_js_weak_refs()
        // loads it for posting the cleanup task.
        {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"ProcessJSWeakRefs".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct(
                    t.p(),
                    MarkCompactCollectorClearNonLiveReferencesClosure_15 { this_: this },
                );
                t.live()
            });
            ParallelItemBuilder::enqueue(
                ParallelItemBuilder::depends_on(t_2.live(), process_all_weak_references, true),
                &raw const parallel_clearing_job,
            );
        }
        if V8_FLAGS.print_gc_clearing_dependency_graph.to_value() {
            ParallelClearingJob::dump_graph(parallel_clearing_job.arrow());
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_CLEAR_JOIN_JOB);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_CLEAR_JOIN_JOB);
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_CLEAR_JOIN_JOB,
                ThreadKind::Main,
            ));
            rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, job = Platform::create_job(V8::get_current_platform(), TaskPriority::UserBlocking, unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(&raw mut parallel_clearing_job), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_592_VALUE.p() })));
            JobHandle::join(job.arrow());
        }
        // Finish clearing the string table after all parallel jobs have completed.
        if Isolate::owns_string_tables(isolate) {
            let removed = __atomic_base::load(&raw const string_table_removed_count.base.base, MEMORY_ORDER_RELAXED);
            if removed > 0 {
                StringTable::notify_elements_removed(Isolate::string_table(isolate), removed);
            }
        }
        Logger::weak_code_clear_event(Isolate::logger(Heap::isolate((*this).heap)));
        if FlagValues::STICKY_MARK_BITS.to_value() {
            // TODO(333906585): Consider adjusting the dchecks that happen on clearing
            // and move this phase into MarkingBarrier::deactivate_all.
            Heap::deactivate_major_gc_in_progress_flag(Self::heap_mut(this));
        }
        // DCHECK(weak_objects.transition_arrays.IsEmpty());
        // DCHECK(weak_objects.weak_references_trivial.IsEmpty());
        // DCHECK(weak_objects.weak_references_non_trivial.IsEmpty());
        // DCHECK(weak_objects.weak_references_non_trivial_unmarked.IsEmpty());
        // DCHECK(weak_objects.weak_objects_in_code.IsEmpty());
        // DCHECK(weak_objects.weak_dispatch_handles_in_code.IsEmpty());
        // DCHECK(weak_objects.js_weak_refs.IsEmpty());
        // DCHECK(weak_objects.weak_cells.IsEmpty());
        // DCHECK(weak_objects.code_flushing_candidates.IsEmpty());
        // DCHECK(weak_objects.flushed_js_functions.IsEmpty());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollectorClearNonLiveReferencesClosure {
    pub this_: *mut MarkCompactCollector,
    pub isolate: *mut Isolate,
    pub start: i32,
    pub end: i32,
    pub string_table_removed_count: *mut atomic<i32, AtomicBaseTrue<i32>>,
}

impl MarkCompactCollectorClearNonLiveReferencesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, item: *mut ParallelItem, delegate: *mut JobDelegate) {
        rt::dcheck!(Isolate::owns_string_tables((*this).isolate));
        let _gc_tracer_scope = rt::scoped(GCTracerScope::new(
            Heap::tracer(MarkCompactCollector::heap_mut((*this).this_)),
            ScopeId::MC_CLEAR_STRING_TABLE,
            delegate,
        ));
        // Prune the string table removing all strings only pointed to
        // by the string table.  Cannot use string_table() here because
        // the string table is marked.
        let string_table = Isolate::string_table((*this).isolate);
        let mut internalized_visitor =
            InternalizedStringTableCleaner::new(MarkCompactCollector::heap_mut((*this).this_));
        StringTable::iterate_elements_range(
            string_table,
            &raw mut internalized_visitor as *mut RootVisitor,
            (*this).start,
            (*this).end,
        );
        let removed = InternalizedStringTableCleaner::pointers_removed(&raw const internalized_visitor);
        if removed > 0 {
            AtomicBaseTrue::fetch_add(
                (*this).string_table_removed_count as *mut AtomicBaseTrue<i32>,
                removed,
                MEMORY_ORDER_RELAXED,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollectorClearNonLiveReferencesClosure_2 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollectorClearNonLiveReferencesClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::new(
            Heap::tracer((*(*this).this_).heap),
            ScopeId::MC_CLEAR_EXTERNAL_STRING_TABLE,
            delegate,
        ));
        let mut external_visitor = ExternalStringTableCleanerVisitor::new((*(*this).this_).heap);
        ExternalStringTable::iterate(
            &raw mut (*(*(*this).this_).heap).external_string_table,
            &raw mut external_visitor as *mut RootVisitor,
        );
        ExternalStringTable::clean_up(&raw mut (*(*(*this).this_).heap).external_string_table);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollectorClearNonLiveReferencesClosure_16 {
    pub this_: *mut MarkCompactCollector,
    pub isolate: *mut Isolate,
}

impl MarkCompactCollectorClearNonLiveReferencesClosure_16 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::new(
            Heap::tracer((*(*this).this_).heap),
            ScopeId::MC_CLEAR_WEAK_GLOBAL_HANDLES,
            delegate,
        ));
        GlobalHandles::iterate_weak_roots_for_phantom_handles(
            Isolate::global_handles((*this).isolate),
            Some(MarkCompactCollector::is_unmarked_heap_object_plain),
        );
        TracedHandles::reset_dead_nodes(
            Isolate::traced_handles((*this).isolate),
            Some(MarkCompactCollector::is_unmarked_heap_object_plain),
        );
        if Isolate::is_shared_space_isolate((*this).isolate) {
            GlobalSafepoint::iterate_client_isolates(
                Isolate::global_safepoint((*this).isolate),
                |client: *mut Isolate| {
                    GlobalHandles::iterate_weak_roots_for_phantom_handles(
                        Isolate::global_handles(client),
                        Some(MarkCompactCollector::is_unmarked_shared_heap_object_plain),
                    );
                    // No need to reset traced handles since they are always strong.
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollectorClearNonLiveReferencesClosure_3 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollectorClearNonLiveReferencesClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::new(
            Heap::tracer((*(*this).this_).heap),
            ScopeId::MC_CLEAR_FLUSHABLE_BYTECODE,
            delegate,
        ));
        MarkCompactCollector::process_old_code_candidates((*this).this_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollectorClearNonLiveReferencesClosure_4 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollectorClearNonLiveReferencesClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        // This method may be called from within a DisallowDeoptimizations
        // scope. Temporarily allow deopts for marking code for deopt. This
        // is not doing the deopt yet and the actual deopts will be bailed
        // out on later if the current safepoint is not safe for deopts.
        // TODO(357636610): Reconsider whether the DisallowDeoptimization
        // scopes are truly needed.
        rt::object!(
            allow_deoptimization = AllowDeoptimization::construct_with_isolate(Heap::isolate((*(*this).this_).heap))
        );
        MarkCompactCollector::mark_dependent_code_for_deoptimization((*this).this_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollectorClearNonLiveReferencesClosure_17 {
    pub this_: *mut MarkCompactCollector,
    pub isolate: *mut Isolate,
}

impl MarkCompactCollectorClearNonLiveReferencesClosure_17 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::new(
            Heap::tracer((*(*this).this_).heap),
            ScopeId::MC_CLEAR_SWEEP_JS_DISPATCH_TABLE,
            delegate,
        ));
        let jdt = Isolate::js_dispatch_table((*this).isolate);
        let compile_lazy =
            Builtins::code(Isolate::builtins(Heap::isolate((*(*this).this_).heap)), builtin::CompileLazy);
        let mark_flushed =
            Builtins::code(Isolate::builtins(Heap::isolate((*(*this).this_).heap)), builtin::MarkFlushed);
        JSDispatchTable::sweep(
            jdt,
            Heap::js_dispatch_table_space((*(*this).this_).heap),
            Isolate::counters(Heap::isolate((*(*this).this_).heap)),
            move |entry: *mut JSDispatchEntry| {
                let code = JSDispatchEntry::get_code(entry);
                if MarkingHelper::is_unmarked_and_not_always_live_marking_state(
                    (*(*this).this_).heap,
                    (*(*this).this_).marking_state,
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
                    JSDispatchEntry::set_code_and_entrypoint_pointer(
                        entry,
                        compile_lazy.base.base.ptr(),
                        Code::instruction_start(mark_flushed.arrow()),
                        (*this).isolate,
                    );
                }
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollectorClearNonLiveReferencesClosure_5 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollectorClearNonLiveReferencesClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::new(
            Heap::tracer((*(*this).this_).heap),
            ScopeId::MC_CLEAR_FLUSHED_JS_FUNCTIONS,
            delegate,
        ));
        MarkCompactCollector::clear_flushed_js_functions((*this).this_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollectorClearNonLiveReferencesClosure_6 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollectorClearNonLiveReferencesClosure_6 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::new(Heap::tracer((*(*this).this_).heap), ScopeId::MC_CLEAR_WEAK_LISTS, delegate));
        // Process the weak references.
        let mut mark_compact_object_retainer =
            MarkCompactWeakObjectRetainer::new((*this).this_, (*(*this).this_).marking_state);
        Heap::process_all_weak_references(
            (*(*this).this_).heap,
            &raw mut mark_compact_object_retainer as *mut WeakObjectRetainer,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollectorClearNonLiveReferencesClosure_7 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollectorClearNonLiveReferencesClosure_7 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::new(Heap::tracer((*(*this).this_).heap), ScopeId::MC_CLEAR_MAPS, delegate));
        // clear_full_map_transitions must be called before weak references are
        // cleared.
        MarkCompactCollector::clear_full_map_transitions((*this).this_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollectorClearNonLiveReferencesClosure_8 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollectorClearNonLiveReferencesClosure_8 {
    #[inline]
    pub unsafe fn call(this: *const Self, item: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::new(
            Heap::tracer(MarkCompactCollector::heap_mut((*this).this_)),
            ScopeId::MC_CLEAR_WEAK_REFERENCES_TRIVIAL,
            delegate,
        ));
        MarkCompactCollector::clear_trivial_weak_references((*this).this_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollectorClearNonLiveReferencesClosure_9 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollectorClearNonLiveReferencesClosure_9 {
    #[inline]
    pub unsafe fn call(this: *const Self, item: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::new(
            Heap::tracer(MarkCompactCollector::heap_mut((*this).this_)),
            ScopeId::MC_CLEAR_WEAK_REFERENCES_TRUSTED,
            delegate,
        ));
        MarkCompactCollector::clear_trusted_weak_references((*this).this_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollectorClearNonLiveReferencesClosure_10 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollectorClearNonLiveReferencesClosure_10 {
    #[inline]
    pub unsafe fn call(this: *const Self, item: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::new(
            Heap::tracer(MarkCompactCollector::heap_mut((*this).this_)),
            ScopeId::MC_CLEAR_WEAK_REFERENCES_NON_TRIVIAL,
            delegate,
        ));
        MarkCompactCollector::clear_non_trivial_weak_references((*this).this_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollectorClearNonLiveReferencesClosure_11 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollectorClearNonLiveReferencesClosure_11 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::new(
            Heap::tracer((*(*this).this_).heap),
            ScopeId::MC_CLEAR_SWEEP_EXTERNAL_POINTER_TABLE,
            delegate,
        ));
        let isolate = Heap::isolate((*(*this).this_).heap);
        // External pointer table sweeping needs to happen before evacuating
        // live objects as it may perform table compaction, which requires
        // objects to still be at the same location as during marking.
        //
        // Note we explicitly do NOT run sweep_and_compact on
        // read_only_external_pointer_space since these entries are all immortal
        // by definition.
        ExternalPointerTable::evacuate_and_sweep_and_compact(
            Isolate::external_pointer_table(isolate),
            Heap::old_external_pointer_space(Isolate::heap_mut(isolate)),
            Heap::young_external_pointer_space(Isolate::heap_mut(isolate)),
            Isolate::counters(isolate),
        );
        ExternalPointerTableSpace::assert_empty(Heap::young_external_pointer_space(Isolate::heap_mut(isolate)));
        if Isolate::owns_shareable_data(isolate) {
            ExternalPointerTable::sweep_and_compact(
                Isolate::shared_external_pointer_table(isolate),
                Isolate::shared_external_pointer_space(isolate),
                Isolate::counters(isolate),
            );
        }
        CppHeapPointerTable::sweep_and_compact(
            Isolate::cpp_heap_pointer_table(isolate),
            Heap::cpp_heap_pointer_space(Isolate::heap_mut(isolate)),
            Isolate::counters(isolate),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollectorClearNonLiveReferencesClosure_12 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollectorClearNonLiveReferencesClosure_12 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::new(
            Heap::tracer((*(*this).this_).heap),
            ScopeId::MC_CLEAR_SWEEP_TRUSTED_POINTER_TABLE,
            delegate,
        ));
        let isolate = Heap::isolate((*(*this).this_).heap);
        TrustedPointerTable::sweep(
            Isolate::trusted_pointer_table(isolate),
            Heap::trusted_pointer_space((*(*this).this_).heap),
            Isolate::counters(isolate),
        );
        if Isolate::owns_shareable_data(isolate) {
            TrustedPointerTable::sweep(
                Isolate::shared_trusted_pointer_table(isolate),
                Isolate::shared_trusted_pointer_space(isolate),
                Isolate::counters(isolate),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollectorClearNonLiveReferencesClosure_13 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollectorClearNonLiveReferencesClosure_13 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::new(
            Heap::tracer((*(*this).this_).heap),
            ScopeId::MC_CLEAR_SWEEP_WASM_CODE_POINTER_TABLE,
            delegate,
        ));
        WasmCodePointerTable::sweep_segments(
            get_process_wide_wasm_code_pointer_table(),
            2 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollectorClearNonLiveReferencesClosure_14 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollectorClearNonLiveReferencesClosure_14 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::new(
            Heap::tracer((*(*this).this_).heap),
            ScopeId::MC_CLEAR_WEAK_COLLECTIONS,
            delegate,
        ));
        MarkCompactCollector::clear_weak_collections((*this).this_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollectorClearNonLiveReferencesClosure_15 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollectorClearNonLiveReferencesClosure_15 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::new(
            Heap::tracer((*(*this).this_).heap),
            ScopeId::MC_CLEAR_JS_WEAK_REFERENCES,
            delegate,
        ));
        MarkCompactCollector::process_js_weak_refs((*this).this_, delegate);
    }
}

rt::forward!(MarkCompactCollectorClearNonLiveReferencesClosure as Call<*mut ParallelItem, *mut JobDelegate>: call(this: *const Self, item: *mut ParallelItem, delegate: *mut JobDelegate) = Self::call);
rt::forward!(MarkCompactCollectorClearNonLiveReferencesClosure_2 as Call<*mut ParallelItem, *mut JobDelegate>: call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) = Self::call);
rt::forward!(MarkCompactCollectorClearNonLiveReferencesClosure_16 as Call<*mut ParallelItem, *mut JobDelegate>: call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) = Self::call);
rt::forward!(MarkCompactCollectorClearNonLiveReferencesClosure_3 as Call<*mut ParallelItem, *mut JobDelegate>: call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) = Self::call);
rt::forward!(MarkCompactCollectorClearNonLiveReferencesClosure_4 as Call<*mut ParallelItem, *mut JobDelegate>: call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) = Self::call);
rt::forward!(MarkCompactCollectorClearNonLiveReferencesClosure_17 as Call<*mut ParallelItem, *mut JobDelegate>: call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) = Self::call);
rt::forward!(MarkCompactCollectorClearNonLiveReferencesClosure_5 as Call<*mut ParallelItem, *mut JobDelegate>: call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) = Self::call);
rt::forward!(MarkCompactCollectorClearNonLiveReferencesClosure_6 as Call<*mut ParallelItem, *mut JobDelegate>: call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) = Self::call);
rt::forward!(MarkCompactCollectorClearNonLiveReferencesClosure_7 as Call<*mut ParallelItem, *mut JobDelegate>: call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) = Self::call);
rt::forward!(MarkCompactCollectorClearNonLiveReferencesClosure_8 as Call<*mut ParallelItem, *mut JobDelegate>: call(this: *const Self, item: *mut ParallelItem, delegate: *mut JobDelegate) = Self::call);
rt::forward!(MarkCompactCollectorClearNonLiveReferencesClosure_9 as Call<*mut ParallelItem, *mut JobDelegate>: call(this: *const Self, item: *mut ParallelItem, delegate: *mut JobDelegate) = Self::call);
rt::forward!(MarkCompactCollectorClearNonLiveReferencesClosure_10 as Call<*mut ParallelItem, *mut JobDelegate>: call(this: *const Self, item: *mut ParallelItem, delegate: *mut JobDelegate) = Self::call);
rt::forward!(MarkCompactCollectorClearNonLiveReferencesClosure_11 as Call<*mut ParallelItem, *mut JobDelegate>: call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) = Self::call);
rt::forward!(MarkCompactCollectorClearNonLiveReferencesClosure_12 as Call<*mut ParallelItem, *mut JobDelegate>: call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) = Self::call);
rt::forward!(MarkCompactCollectorClearNonLiveReferencesClosure_13 as Call<*mut ParallelItem, *mut JobDelegate>: call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) = Self::call);
rt::forward!(MarkCompactCollectorClearNonLiveReferencesClosure_14 as Call<*mut ParallelItem, *mut JobDelegate>: call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) = Self::call);
rt::forward!(MarkCompactCollectorClearNonLiveReferencesClosure_15 as Call<*mut ParallelItem, *mut JobDelegate>: call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) = Self::call);

impl MarkCompactCollector {
    pub unsafe fn mark_dependent_code_for_deoptimization(this: *mut Self) {
        let mark_for_deoptimization = move |code: Tagged<Code>| {
            if Code::embedded_objects_cleared(code.arrow()) {
                // If embedded objects have been cleared then the code is already
                // marked for deoptimizations.
                return;
            }
            if !Code::marked_for_deoptimization(code.arrow()) {
                Code::set_marked_for_deoptimization_isolate(
                    code.arrow(),
                    Heap::isolate((*this).heap),
                    LazyDeoptimizeReason::WeakObjects,
                );
                (*this).have_code_to_deoptimize = true;
            }
            Code::clear_embedded_objects_and_js_dispatch_handles(code.arrow(), (*this).heap);
            // DCHECK(code->embedded_objects_cleared());
        };
        let mut weak_object_in_code = HeapObjectAndCode::new();
        while WorklistLocal::pop(
            &raw mut (*Self::local_weak_objects(this)).weak_objects_in_code_local,
            &raw mut weak_object_in_code,
        ) {
            if MarkingHelper::is_unmarked_and_not_always_live_non_atomic_marking_state(
                (*this).heap,
                (*this).non_atomic_marking_state,
                weak_object_in_code.heap_object,
            ) {
                mark_for_deoptimization(weak_object_in_code.code);
            }
        }
        let jdt = Isolate::js_dispatch_table(Heap::isolate((*this).heap));
        let mut dispatch_handle_in_code = DispatchHandleAndCode::new();
        while WorklistLocal::pop(
            &raw mut (*Self::local_weak_objects(this)).weak_dispatch_handles_in_code_local,
            &raw mut dispatch_handle_in_code,
        ) {
            if !JSDispatchTable::is_marked(jdt, dispatch_handle_in_code.dispatch_handle) {
                mark_for_deoptimization(dispatch_handle_in_code.code);
            }
        }
    }

    /// Checks if the given weak cell is a simple transition from the parent map
    /// of the given dead target. If so it clears the transition and trims
    /// the descriptor array of the parent if needed.
    pub unsafe fn clear_potential_simple_map_transition(this: *mut Self, dead_target: Tagged<Map>) {
        // DCHECK(non_atomic_marking_state->is_unmarked(dead_target));
        let potential_parent = Map::constructor_or_back_pointer(dead_target.arrow());
        if is_map(potential_parent) {
            let parent = cast::<Map, Object, _, Tagged<Map>>(potential_parent);
            if MarkingHelper::is_marked_or_always_live_non_atomic_marking_state(
                (*this).heap,
                (*this).non_atomic_marking_state,
                parent.base,
            ) && TransitionsAccessor::has_simple_transition_to(
                &mut TransitionsAccessor::new(Heap::isolate((*this).heap), parent, false),
                dead_target,
            ) {
                Self::clear_potential_simple_map_transition_with_dead_target(this, parent, dead_target);
            }
        }
    }

    pub unsafe fn clear_potential_simple_map_transition_with_dead_target(
        this: *mut Self,
        map: Tagged<Map>,
        dead_target: Tagged<Map>,
    ) {
        // DCHECK(!map->is_prototype_map());
        // DCHECK(!dead_target->is_prototype_map());
        // DCHECK_EQ(map->raw_transitions(), MakeWeak(dead_target));
        // Take ownership of the descriptor array.
        let number_of_own_descriptors = Map::number_of_own_descriptors(map.arrow());
        let descriptors = Map::instance_descriptors(map.arrow());
        if descriptors.base.base.eq(Map::instance_descriptors(dead_target.arrow()).base.base)
            && number_of_own_descriptors > 0
        {
            Self::trim_descriptor_array(this, map, descriptors);
            // DCHECK(descriptors->number_of_descriptors() == number_of_own_descriptors);
        }
    }

    /// Special handling for clearing map slots.
    /// Returns true if the slot was cleared.
    pub unsafe fn special_clear_map_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        map: Tagged<Map>,
        slot: CompressedHeapObjectSlot,
    ) -> bool {
        Self::clear_potential_simple_map_transition(this, map);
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
            if Map::is_stable(map.arrow()) && FieldType::FIELD_TYPES_CAN_BE_CLEARED_ON_GC {
                location.store(TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_field_type(FieldType::none()));
            } else {
                location.store(TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_field_type(FieldType::any()));
            }
            return true;
        }
        false
    }

    /// Flushes a weakly held bytecode array from a shared function info.
    pub unsafe fn flush_bytecode_from_sfi(this: *mut Self, shared_info: Tagged<SharedFunctionInfo>) {
        // DCHECK(shared_info->has_bytecode_array());
        // Retain objects required for uncompiled data.
        let inferred_name = SharedFunctionInfo::inferred_name(shared_info.arrow());
        let start_position = SharedFunctionInfo::start_position(shared_info.arrow());
        let end_position = SharedFunctionInfo::end_position(shared_info.arrow());
        {
            rt::temp!(t, function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>);
            SharedFunctionInfo::discard_compiled_metadata(shared_info.arrow(), Heap::isolate((*this).heap), {
                function_7::<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>::construct(
                    t.p(),
                    MarkCompactCollectorFlushBytecodeFromSFIClosure { _empty: 0 },
                );
                t.live()
            });
        }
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
        let bytecode_array =
            SharedFunctionInfo::get_bytecode_array_for_gc(shared_info.arrow(), Heap::isolate((*this).heap));
        // With in-sandbox corruption, the SFI::trusted_function_data handle could be
        // swapped before getting flushed. The SBXCHECK ensures that we haven't marked
        // this bytecode as live, so we don't flush out functions that are currently
        // executing on the stack.
        sbxcheck!(
            !MarkingHelper::is_marked_or_always_live_non_atomic_marking_state(
                (*this).heap,
                (*this).non_atomic_marking_state,
                bytecode_array.base
            ),
            c"!MarkingHelper::IsMarkedOrAlwaysLive( heap_, non_atomic_marking_state_, bytecode_array)"
        );
        rt::dcheck!(!HeapLayout::in_writable_shared_space(shared_info.base));
        // Make the old handle unusable. We don't zap it eagerly since other SFI might
        // point to the same bytecode array.
        ExposedTrustedObject::unpublish(
            bytecode_array.arrow() as *mut ExposedTrustedObject,
            IsolateForSandbox::new(Heap::isolate((*this).heap)),
        );
        let compiled_data = bytecode_array.base;
        let compiled_data_start = compiled_data.address();
        let compiled_data_size = HeapObject::size(compiled_data.arrow());
        let chunk = MutablePage::from_address(Heap::isolate((*this).heap), compiled_data_start);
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
        HeapObject::set_map_after_allocation(
            compiled_data.arrow(),
            Heap::isolate((*this).heap),
            Tagged::from_tagged_read_only(
                ReadOnlyRoots::from_heap((*this).heap).uncompiled_data_without_preparse_data_map(),
            ),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        // Create a filler object for any left over space in the bytecode array.
        if !HeapLayout::in_any_large_space(compiled_data) {
            let aligned_filler_offset = size_of::<UncompiledDataWithoutPreparseData>() as i32;
            Heap::create_filler_object_at(
                (*this).heap,
                compiled_data.address().wrapping_add(aligned_filler_offset as usize),
                compiled_data_size.wrapping_sub(aligned_filler_offset),
                ClearFreedMemoryMode::new(false),
                optional::<AllocationType>::new_allocation_type(),
            );
        }
        // Initialize the uncompiled data.
        let uncompiled_data = trusted_cast::<UncompiledData, HeapObject, _, Tagged<UncompiledData>>(compiled_data);
        // We allocate the new handle here.
        {
            rt::temp!(t, function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>);
            UncompiledData::init_after_bytecode_flush(
                uncompiled_data.arrow(),
                Heap::isolate((*this).heap),
                inferred_name,
                start_position,
                end_position,
                {
                    function_7::<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>::construct(
                        t.p(),
                        MarkCompactCollectorFlushBytecodeFromSFIClosure_2 { _empty: 0 },
                    );
                    t.live()
                },
            );
        }
        // Mark the uncompiled data as black, and ensure all fields have already been
        // marked.
        rt::dcheck!(MarkingHelper::is_marked_or_always_live_marking_state(
            (*this).heap,
            (*this).marking_state,
            inferred_name.base
        ));
        if matches!(MarkingHelper::get_liveness_mode((*this).heap, uncompiled_data.base), LivenessMode::Markbit) {
            MarkingStateBase::<MarkingState, { AccessMode::ATOMIC as i32 }>::try_mark_and_account_live_bytes(
                (*this).marking_state as *mut MarkingStateBase<MarkingState, { AccessMode::ATOMIC as i32 }>,
                uncompiled_data.base,
            );
        }
        // Mark the new entry in the trusted pointer table as alive.
        let table = Isolate::trusted_pointer_table(Heap::isolate((*this).heap));
        let space = Heap::trusted_pointer_space((*this).heap);
        TrustedPointerTable::mark(
            table,
            space,
            ExposedTrustedObject::self_trusted_pointer_handle(uncompiled_data.arrow() as *const ExposedTrustedObject),
        );
        SharedFunctionInfo::set_uncompiled_data(
            shared_info.arrow(),
            uncompiled_data,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // DCHECK(!shared_info->is_compiled());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollectorFlushBytecodeFromSFIClosure {
    pub _empty: u8,
}

impl MarkCompactCollectorFlushBytecodeFromSFIClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        object: TaggedHeapObject,
        slot: CompressedObjectSlot,
        target: TaggedHeapObject,
    ) {
        MarkCompactCollector::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(object, slot, target);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollectorFlushBytecodeFromSFIClosure_2 {
    pub _empty: u8,
}

impl MarkCompactCollectorFlushBytecodeFromSFIClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        object: TaggedHeapObject,
        slot: CompressedObjectSlot,
        target: TaggedHeapObject,
    ) {
        MarkCompactCollector::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(object, slot, target);
    }
}

rt::forward!(MarkCompactCollectorFlushBytecodeFromSFIClosure as js_weak_refs::Call<TaggedHeapObject, CompressedObjectSlot, TaggedHeapObject>: call(this: *const Self, object: TaggedHeapObject, slot: CompressedObjectSlot, target: TaggedHeapObject) = Self::call);
rt::forward!(MarkCompactCollectorFlushBytecodeFromSFIClosure_2 as js_weak_refs::Call<TaggedHeapObject, CompressedObjectSlot, TaggedHeapObject>: call(this: *const Self, object: TaggedHeapObject, slot: CompressedObjectSlot, target: TaggedHeapObject) = Self::call);

impl MarkCompactCollector {
    /// Clears bytecode arrays / baseline code that have not been executed for
    /// multiple collections.
    pub unsafe fn process_old_code_candidates(this: *mut Self) {
        // DCHECK(v8_flags.flush_bytecode || v8_flags.flush_baseline_code ||
        //     weak_objects.code_flushing_candidates.IsEmpty());
        let mut flushing_candidate = <Tagged<SharedFunctionInfo>>::new();
        let mut number_of_flushed_sfis: i32 = 0;
        let isolate = Heap::isolate((*this).heap);
        while WorklistLocal::pop(
            &raw mut (*Self::local_weak_objects(this)).code_flushing_candidates_local,
            &raw mut flushing_candidate,
        ) {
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
            let is_unpublished = SharedFunctionInfo::has_unpublished_trusted_data(
                flushing_candidate.arrow(),
                IsolateForSandbox::new(isolate),
            );
            if is_unpublished {
                let handle = HeapObject::relaxed_read_field(
                    flushing_candidate.arrow() as *const HeapObject,
                    offset_of!(SharedFunctionInfo, trusted_function_data),
                );
                // Read the object from the table. It is now an UncompiledData.
                let obj_addr = TrustedPointerTable::get_maybe_unpublished(
                    Isolate::trusted_pointer_table(isolate),
                    handle,
                    CppHeapPointerTagRange::new(BYTECODE_ARRAY_TRUSTED_POINTER_TAG),
                );
                let trusted_obj = unchecked_cast::<Tagged<TrustedObject>>(TaggedObject::with_usize(obj_addr));
                let uncompiled_data = sbx_cast::<UncompiledData, _, CastTraitsUncompiledData>(trusted_obj);
                // Update the SFI UncompiledData. This effectively updates us from
                // old_handle to new_handle.
                SharedFunctionInfo::set_uncompiled_data(
                    flushing_candidate.arrow(),
                    uncompiled_data,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                // We want to continue here on purpose to trigger discard_compiled_metadata
                // eventually.
            }
            let is_bytecode_live: bool = if V8_FLAGS.flush_baseline_code.to_value()
                && SharedFunctionInfo::has_baseline_code(flushing_candidate.arrow())
            {
                Self::process_old_baseline_sfi(this, flushing_candidate)
            } else {
                Self::process_old_bytecode_sfi(this, flushing_candidate)
            };
            if !is_bytecode_live {
                number_of_flushed_sfis = number_of_flushed_sfis.wrapping_add(1);
            }
        }
        if V8_FLAGS.trace_flush_code.to_value() {
            print_isolate(
                isolate as *mut rt::c_void,
                c"%d flushed SharedFunctionInfo(s)\n".as_ptr(),
                rt::va!(number_of_flushed_sfis),
            );
        }
    }

    pub unsafe fn process_old_bytecode_sfi(this: *mut Self, flushing_candidate: Tagged<SharedFunctionInfo>) -> bool {
        // During flushing a BytecodeArray is transformed into an UncompiledData
        // in place. Seeing an UncompiledData here implies that another
        // SharedFunctionInfo had a reference to the same BytecodeArray and
        // flushed it before processing this candidate. This can happen when using
        // clone_shared_function_info().
        let isolate = Heap::isolate((*this).heap);
        let bytecode_already_decompiled =
            SharedFunctionInfo::has_uncompiled_data(flushing_candidate.arrow(), IsolateForSandbox::new(isolate));
        if !bytecode_already_decompiled {
            // Check if the bytecode is still live.
            let bytecode = SharedFunctionInfo::get_bytecode_array_for_gc(flushing_candidate.arrow(), isolate);
            if MarkingHelper::is_marked_or_always_live_non_atomic_marking_state(
                (*this).heap,
                (*this).non_atomic_marking_state,
                bytecode.base,
            ) {
                return true;
            }
        }
        Self::flush_sfi(this, flushing_candidate, bytecode_already_decompiled);
        false
    }

    pub unsafe fn process_old_baseline_sfi(this: *mut Self, flushing_candidate: Tagged<SharedFunctionInfo>) -> bool {
        let baseline_code = SharedFunctionInfo::baseline_code(flushing_candidate.arrow(), ACQUIRE_LOAD);
        // Safe to do a relaxed load here since the Code was acquire-loaded.
        let baseline_istream = Code::instruction_stream_with_tag(baseline_code.arrow(), RELAXED_LOAD);
        let baseline_bytecode_or_interpreter_data = Code::bytecode_or_interpreter_data(baseline_code.arrow()).base;
        // During flushing a BytecodeArray is transformed into an UncompiledData
        // in place. Seeing an UncompiledData here implies that another
        // SharedFunctionInfo had a reference to the same BytecodeArray and
        // flushed it before processing this candidate. This can happen when using
        // clone_shared_function_info().
        let bytecode_already_decompiled = is_uncompiled_data_heap_object(baseline_bytecode_or_interpreter_data);
        let mut is_bytecode_live = false;
        if !bytecode_already_decompiled {
            let bytecode =
                SharedFunctionInfo::get_bytecode_array_for_gc(flushing_candidate.arrow(), Heap::isolate((*this).heap));
            is_bytecode_live = MarkingHelper::is_marked_or_always_live_non_atomic_marking_state(
                (*this).heap,
                (*this).non_atomic_marking_state,
                bytecode.base,
            );
        }
        if MarkingHelper::is_marked_or_always_live_non_atomic_marking_state(
            (*this).heap,
            (*this).non_atomic_marking_state,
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
                (*this).heap,
                (*this).non_atomic_marking_state,
                baseline_code.base
            ));
        } else if is_bytecode_live || bytecode_already_decompiled {
            // Reset the function_data field to the BytecodeArray, InterpreterData,
            // or UncompiledData found on the baseline code. We can skip this step
            // if the BytecodeArray is not live and not already decompiled, because
            // flush_bytecode_from_sfi below will set the function_data field.
            SharedFunctionInfo::flush_baseline_code(flushing_candidate.arrow());
        }
        if !is_bytecode_live {
            Self::flush_sfi(this, flushing_candidate, bytecode_already_decompiled);
        }
        is_bytecode_live
    }

    pub unsafe fn flush_sfi(this: *mut Self, sfi: Tagged<SharedFunctionInfo>, bytecode_already_decompiled: bool) {
        // If baseline code flushing is disabled we should only flush bytecode
        // from functions that don't have baseline data.
        // DCHECK(v8_flags.flush_baseline_code || !sfi->has_baseline_code());
        if bytecode_already_decompiled {
            {
                rt::temp!(t, function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>);
                SharedFunctionInfo::discard_compiled_metadata(sfi.arrow(), Heap::isolate((*this).heap), {
                    function_7::<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>::construct(
                        t.p(),
                        FlushSFIClosure { _empty: 0 },
                    );
                    t.live()
                });
            }
        } else {
            // If the BytecodeArray is dead, flush it, which will replace the field
            // with an uncompiled data object.
            Self::flush_bytecode_from_sfi(this, sfi);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlushSFIClosure {
    pub _empty: u8,
}

impl FlushSFIClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        object: TaggedHeapObject,
        slot: CompressedObjectSlot,
        target: TaggedHeapObject,
    ) {
        MarkCompactCollector::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(object, slot, target);
    }
}

rt::forward!(FlushSFIClosure as js_weak_refs::Call<TaggedHeapObject, CompressedObjectSlot, TaggedHeapObject>: call(this: *const Self, object: TaggedHeapObject, slot: CompressedObjectSlot, target: TaggedHeapObject) = Self::call);

impl MarkCompactCollector {
    /// Resets any JSFunctions which have had their bytecode flushed.
    pub unsafe fn clear_flushed_js_functions(this: *mut Self) {
        // DCHECK(v8_flags.flush_bytecode || weak_objects.flushed_js_functions.IsEmpty());
        let mut flushed_js_function = <Tagged<JSFunction>>::new();
        while WorklistLocal::pop(
            &raw mut (*Self::local_weak_objects(this)).flushed_js_functions_local,
            &raw mut flushed_js_function,
        ) {
            let mut gc_notify_updated_slot = ClearFlushedJsFunctionsClosure { _empty: 0 };
            {
                rt::temp!(t, OptionalFnFunction_4);
                JSFunction::reset_if_code_flushed(flushed_js_function.arrow(), Heap::isolate((*this).heap), {
                    OptionalFnFunction_4::construct_from_value_2(t.p(), &raw mut gc_notify_updated_slot);
                    t.live()
                });
            }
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
    pub unsafe fn call(this: *const Self, object: TaggedHeapObject, slot: CompressedObjectSlot, target: TaggedObject) {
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
    pub unsafe fn clear_full_map_transitions(this: *mut Self) {
        let mut array = <Tagged<TransitionArray>>::new();
        let isolate = Heap::isolate((*this).heap);
        while WorklistLocal::pop(&raw mut (*Self::local_weak_objects(this)).transition_arrays_local, &raw mut array) {
            let num_transitions = TransitionArray::number_of_transitions(array.arrow());
            if num_transitions > 0 {
                let mut map = <Tagged<Map>>::new();
                // The array might contain "undefined" elements because it's not yet
                // filled. Allow it.
                if TransitionArray::get_target_if_exists(array.arrow(), 0, isolate, &raw mut map) {
                    rt::dcheck!(!map.base.is_null()); // Weak pointers aren't cleared yet.
                    let constructor_or_back_pointer = Map::constructor_or_back_pointer(map.arrow());
                    if is_smi_object(constructor_or_back_pointer) {
                        // This map is still being deserialized. Skip transition clearing to
                        // prevent premature descriptor array trimming during
                        // deserialization.
                        rt::dcheck!(Isolate::has_active_deserializer(isolate));
                        // DCHECK_EQ(constructor_or_back_pointer, Smi::uninitialized_deserialization_value());
                        continue;
                    }
                    let parent = cast::<Map, Object, _, Tagged<Map>>(Map::constructor_or_back_pointer(map.arrow()));
                    let parent_is_alive = MarkingHelper::is_marked_or_always_live_non_atomic_marking_state(
                        (*this).heap,
                        (*this).non_atomic_marking_state,
                        parent.base,
                    );
                    let descriptors: Tagged<DescriptorArray> = if parent_is_alive {
                        Map::instance_descriptors(parent.arrow())
                    } else {
                        <Tagged<DescriptorArray>>::new()
                    };
                    let descriptors_owner_died = Self::compact_transition_array(this, parent, array, descriptors);
                    if descriptors_owner_died {
                        Self::trim_descriptor_array(this, parent, descriptors);
                    }
                }
            }
        }
    }

    /// Returns false if no maps have died, or if the transition array is
    /// still being deserialized.
    pub unsafe fn transition_array_needs_compaction(
        this: *mut Self,
        transitions: Tagged<TransitionArray>,
        num_transitions: i32,
    ) -> bool {
        for i in 0..num_transitions {
            let raw_target = TransitionArray::get_raw_target(transitions.arrow(), i);
            if raw_target.base.is_smi() {
                // This target is still being deserialized. Abort compaction to prevent
                // premature descriptor array trimming during deserialization.
                rt::dcheck!(Isolate::has_active_deserializer(Heap::isolate((*this).heap)));
                // DCHECK_EQ(raw_target.to_smi(), Smi::uninitialized_deserialization_value());
                return false;
            } else if MarkingHelper::is_unmarked_and_not_always_live_non_atomic_marking_state(
                (*this).heap,
                (*this).non_atomic_marking_state,
                TransitionsAccessor::get_target_from_raw(raw_target).base,
            ) {
                return true;
            }
        }
        false
    }

    pub unsafe fn compact_transition_array(
        this: *mut Self,
        map: Tagged<Map>,
        transitions: Tagged<TransitionArray>,
        descriptors: Tagged<DescriptorArray>,
    ) -> bool {
        // DCHECK(!map->is_prototype_map());
        let num_transitions = TransitionArray::number_of_transitions(transitions.arrow());
        if !Self::transition_array_needs_compaction(this, transitions, num_transitions) {
            return false;
        }
        let mut descriptors_owner_died = false;
        let mut transition_index: i32 = 0;
        // Compact all live transitions to the left.
        for i in 0..num_transitions {
            let target = TransitionArray::get_target(transitions.arrow(), i);
            // DCHECK_EQ(target->constructor_or_back_pointer(), map);
            if MarkingHelper::is_unmarked_and_not_always_live_non_atomic_marking_state(
                (*this).heap,
                (*this).non_atomic_marking_state,
                target.base,
            ) {
                if !descriptors.base.is_null()
                    && Map::instance_descriptors(target.arrow()).base.base.eq(descriptors.base.base)
                {
                    // DCHECK(!target->is_prototype_map());
                    descriptors_owner_died = true;
                }
                continue;
            }
            if i != transition_index {
                let key = TransitionArray::get_key(transitions.arrow(), i);
                TransitionArray::set_key(transitions.arrow(), transition_index, key);
                let key_slot = TransitionArray::get_key_slot(transitions.arrow(), transition_index);
                Self::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(transitions.base, key_slot, key.base);
                let raw_target = TransitionArray::get_raw_target(transitions.arrow(), i);
                TransitionArray::set_raw_target(transitions.arrow(), transition_index, raw_target);
                let target_slot = TransitionArray::get_target_slot(transitions.arrow(), transition_index);
                Self::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(
                    transitions.base,
                    target_slot,
                    raw_target.base.get_heap_object_weak(),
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
        let old_capacity_in_entries = TransitionArray::capacity(transitions.arrow());
        if transition_index < old_capacity_in_entries {
            let old_capacity = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                transitions.arrow() as *const FixedArrayBase
            ));
            const { assert!(TransitionArray::ENTRY_KEY_INDEX == 0) };
            rt::dcheck!(TransitionArray::to_key_index(old_capacity_in_entries) as u32 == old_capacity);
            let new_capacity = TransitionArray::to_key_index(transition_index) as u32;
            Heap::right_trim_array::<_, { ELEMENT_SIZE }, TaggedArrayBase<WeakFixedArray, MaybeObject>>(
                (*this).heap,
                transitions,
                new_capacity,
                old_capacity,
            );
            TransitionArray::set_number_of_transitions(transitions.arrow(), transition_index);
        }
        descriptors_owner_died
    }
}

pub unsafe fn right_trim_descriptor_array(heap: *mut Heap, array: Tagged<DescriptorArray>, descriptors_to_trim: i32) {
    rt::dcheck!(0 < descriptors_to_trim);
    let old_nof_all_descriptors = DescriptorArray::number_of_all_descriptors(array.arrow()) as i32;
    let new_nof_all_descriptors = old_nof_all_descriptors.wrapping_sub(descriptors_to_trim);
    rt::dcheck!(0 <= new_nof_all_descriptors);
    let start = DescriptorArray::get_descriptor_slot(array.arrow(), new_nof_all_descriptors).base.address();
    let end = DescriptorArray::get_descriptor_slot(array.arrow(), old_nof_all_descriptors).base.address();
    let chunk = MutablePage::from_heap_object(Heap::isolate(heap), array.base);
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
        Heap::create_filler_object_at(
            heap,
            aligned_start,
            aligned_end.wrapping_sub(aligned_start) as i32,
            ClearFreedMemoryMode::new(false),
            optional::<AllocationType>::new_allocation_type(),
        );
    }
    if should_zap_garbage() {
        zap_block(start, aligned_start.wrapping_sub(start), ZAP_VALUE);
    }
    DescriptorArray::set_number_of_all_descriptors(array.arrow(), new_nof_all_descriptors as i16, RELEASE_STORE);
}

pub unsafe fn trim_enum_cache(heap: *mut Heap, map: Tagged<Map>, descriptors: Tagged<DescriptorArray>) {
    let mut live_enum = Map::enum_length(map.arrow());
    if live_enum == INVALID_ENUM_CACHE_SENTINEL {
        live_enum = Map::number_of_enumerable_properties(map.arrow());
    }
    if live_enum == 0 {
        DescriptorArray::clear_enum_cache(descriptors.arrow());
        return;
    }
    let enum_cache = DescriptorArray::enum_cache(descriptors.arrow());
    rt::dcheck!(live_enum >= 0);
    let keys = EnumCache::keys(enum_cache.arrow());
    let keys_length =
        *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(keys.arrow() as *const FixedArrayBase));
    if live_enum as u32 >= keys_length {
        return;
    }
    Heap::right_trim_array::<_, { ELEMENT_SIZE }, TaggedArrayBase<FixedArray, Object>>(
        heap,
        keys,
        live_enum as u32,
        keys_length,
    );
    let indices = EnumCache::indices(enum_cache.arrow());
    let indices_length =
        *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(indices.arrow() as *const FixedArrayBase));
    if live_enum as u32 >= indices_length {
        return;
    }
    Heap::right_trim_array::<_, { ELEMENT_SIZE }, TaggedArrayBase<FixedArray, Object>>(
        heap,
        indices,
        live_enum as u32,
        indices_length,
    );
}

impl MarkCompactCollector {
    pub unsafe fn trim_descriptor_array(this: *mut Self, map: Tagged<Map>, descriptors: Tagged<DescriptorArray>) {
        let number_of_own_descriptors = Map::number_of_own_descriptors(map.arrow());
        if number_of_own_descriptors == 0 {
            // DCHECK_EQ(descriptors, ReadOnlyRoots(heap).empty_descriptor_array());
            return;
        }
        let can_trim = !Heap::is_gc_with_stack((*this).heap)
            && (Heap::should_reduce_memory((*this).heap) || V8_FLAGS.stress_descriptor_array_trimming.to_value());
        let to_trim = (DescriptorArray::number_of_all_descriptors(descriptors.arrow()) as i32)
            .wrapping_sub(number_of_own_descriptors);
        // DCHECK_IMPLIES(to_trim == 0, descriptors->number_of_all_descriptors() == number_of_own_descriptors);
        if to_trim > 0 {
            DescriptorArray::set_number_of_descriptors(descriptors.arrow(), number_of_own_descriptors as i16);
            if can_trim {
                right_trim_descriptor_array((*this).heap, descriptors, to_trim);
            } else {
                memset_tagged_slot_base(
                    DescriptorArray::get_descriptor_slot(descriptors.arrow(), number_of_own_descriptors).base,
                    TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_heap((*this).heap).undefined_value()),
                    to_trim.wrapping_mul(DescriptorArray::ENTRY_SIZE) as usize,
                );
            }
            trim_enum_cache((*this).heap, map, descriptors);
            DescriptorArray::sort(descriptors.arrow());
        }
        // DCHECK_IMPLIES(can_trim, descriptors->number_of_all_descriptors() == number_of_own_descriptors);
        Map::set_owns_descriptors(map.arrow(), true);
    }

    /// After all reachable objects have been marked those weak map entries
    /// with an unreachable key are removed from all encountered weak maps.
    /// The linked list of all encountered weak maps is destroyed.
    pub unsafe fn clear_weak_collections(this: *mut Self) {
        let mut table = <Tagged<EphemeronHashTable>>::new();
        while WorklistLocal::pop(&raw mut (*Self::local_weak_objects(this)).ephemeron_hash_tables_local, &raw mut table)
        {
            let mut range = HashTableBase::iterate_entries(table.arrow() as *const HashTableBase);
            let mut begin = InternalIndexRange::begin(&raw mut range);
            let end = InternalIndexRange::end(&raw mut range);
            while begin.ne(end) {
                let i = InternalIndex::deref(&raw mut begin);
                let key = cast::<HeapObject, Object, _, TaggedHeapObject>(HashTable::key_at::<
                    { ENTRY_SIZE },
                    { ELEMENTS_START_INDEX },
                >(
                    table.arrow() as *mut HashTable<EphemeronHashTable, EphemeronHashTableShape>,
                    i,
                ));
                if MarkingHelper::is_unmarked_and_not_always_live_non_atomic_marking_state(
                    (*this).heap,
                    (*this).non_atomic_marking_state,
                    key,
                ) {
                    ObjectHashTableBase::remove_entry(
                        table.arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
                        i,
                    );
                }
                InternalIndex::inc(&raw mut begin);
            }
        }
    }

    /// Common implementation of the above two.
    pub unsafe fn clear_weak_references_heap_object_and_slot(
        this: *mut Self,
        worklist: *mut WorklistLocal<HeapObjectAndSlot, 64>,
        cleared_weak_ref: TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        let mut slot = HeapObjectAndSlot::new();
        while WorklistLocal::pop(worklist, &raw mut slot) {
            let mut value = TaggedHeapObject::new();
            // The slot could have been overwritten, so we have to treat it
            // as [Protected]MaybeObjectSlot.
            let location = CompressedMaybeObjectSlot::from_slot_base(slot.slot.base);
            if location.load().base.get_heap_object_if_weak_weak(&raw mut value) {
                // DCHECK(!is_weak_cell(value));
                // Values in RO space have already been filtered, but a non-RO value may
                // have been overwritten by a RO value since marking.
                if MarkingHelper::is_marked_or_always_live_non_atomic_marking_state(
                    (*this).heap,
                    (*this).non_atomic_marking_state,
                    value,
                ) {
                    // The value of the weak reference is alive.
                    Self::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(slot.heap_object, slot.slot, value);
                } else {
                    // DCHECK(MainMarkingVisitor::is_trivial_weak_reference_value(slot.heap_object, value));
                    // The value of the weak reference is non-live.
                    // This is a non-atomic store, which is fine as long as we only have a
                    // single clearing job.
                    location.store(TaggedUnion::from_tagged_union_3::<HeapObjectReference>(cleared_weak_ref));
                }
            }
        }
    }

    pub unsafe fn clear_weak_references_trusted_object_and_slot(
        this: *mut Self,
        worklist: *mut WorklistLocal<TrustedObjectAndSlot, 64>,
        cleared_weak_ref: TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        let mut slot = TrustedObjectAndSlot::new();
        while WorklistLocal::pop(worklist, &raw mut slot) {
            let mut value = TaggedHeapObject::new();
            // The slot could have been overwritten, so we have to treat it
            // as [Protected]MaybeObjectSlot.
            let location = slot.slot;
            if location.base.load().base.get_heap_object_if_weak_weak(&raw mut value) {
                // DCHECK(!is_weak_cell(value));
                // Values in RO space have already been filtered, but a non-RO value may
                // have been overwritten by a RO value since marking.
                if MarkingHelper::is_marked_or_always_live_non_atomic_marking_state(
                    (*this).heap,
                    (*this).non_atomic_marking_state,
                    value,
                ) {
                    // The value of the weak reference is alive.
                    Self::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(slot.heap_object, slot.slot, value);
                } else {
                    // DCHECK(MainMarkingVisitor::is_trivial_weak_reference_value(slot.heap_object, value));
                    // The value of the weak reference is non-live.
                    // This is a non-atomic store, which is fine as long as we only have a
                    // single clearing job.
                    location.base.store(TaggedUnion::from_tagged_union_3::<HeapObjectReference>(cleared_weak_ref));
                }
            }
        }
    }

    /// Goes through the list of encountered trivial weak references and clears
    /// those with dead values. This is performed in a parallel job. In short, a
    /// weak reference is considered trivial if its value does not require special
    /// weakness clearing.
    pub unsafe fn clear_trivial_weak_references(this: *mut Self) {
        let cleared_weak_ref = TaggedUnion::<
            HeapObjectReference,
            TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
        >::from_tagged_cleared_weak_value(cleared_value());
        Self::clear_weak_references_heap_object_and_slot(
            this,
            &raw mut (*Self::local_weak_objects(this)).weak_references_trivial_local,
            cleared_weak_ref,
        );
    }

    /// Same, but for trusted space.
    pub unsafe fn clear_trusted_weak_references(this: *mut Self) {
        let cleared_weak_ref = TaggedUnion::<
            HeapObjectReference,
            TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
        >::from_tagged_cleared_weak_value(cleared_trusted_value());
        Self::clear_weak_references_trusted_object_and_slot(
            this,
            &raw mut (*Self::local_weak_objects(this)).weak_references_trusted_local,
            cleared_weak_ref,
        );
    }

    /// Goes through the list of encountered non-trivial weak references with
    /// dead values. If the value is a dead map and the parent map transitions to
    /// the dead map via weak cell, then this function also clears the map
    /// transition.
    pub unsafe fn clear_non_trivial_weak_references(this: *mut Self) {
        let mut slot = HeapObjectAndSlot::new();
        let cleared_weak_ref = TaggedUnion::<
            HeapObjectReference,
            TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
        >::from_tagged_cleared_weak_value(cleared_value());
        while WorklistLocal::pop(
            &raw mut (*Self::local_weak_objects(this)).weak_references_non_trivial_local,
            &raw mut slot,
        ) {
            let mut value = TaggedHeapObject::new();
            // The slot could have been overwritten, so we have to treat it
            // as MaybeObjectSlot.
            let location = CompressedMaybeObjectSlot::from_slot_base(slot.slot.base);
            if location.deref().base.get_heap_object_if_weak_weak(&raw mut value) {
                rt::dcheck!(!is_weak_cell(value));
                // DCHECK(!MainMarkingVisitor::is_trivial_weak_reference_value(slot.heap_object, value));
                rt::dcheck!(!HeapLayout::in_read_only_space(value));
                // Values in RO space have already been filtered, but a non-RO value may
                // have been overwritten by a RO value since marking.
                if MarkingHelper::is_marked_or_always_live_non_atomic_marking_state(
                    (*this).heap,
                    (*this).non_atomic_marking_state,
                    value,
                ) {
                    // The value of the weak reference is alive.
                    Self::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(
                        slot.heap_object,
                        CompressedHeapObjectSlot::with_slot(location.base),
                        value,
                    );
                } else if !Self::special_clear_map_slot(
                    this,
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
    pub unsafe fn process_js_weak_refs(this: *mut Self, delegate: *mut JobDelegate) {
        let mut weak_ref = <Tagged<JSWeakRef>>::new();
        let isolate = Heap::isolate((*this).heap);
        while WorklistLocal::pop(&raw mut (*Self::local_weak_objects(this)).js_weak_refs_local, &raw mut weak_ref) {
            let target = cast::<HeapObject, Union3<Symbol, JSReceiver, Undefined>, _, TaggedHeapObject>(
                JSWeakRef::target(weak_ref.arrow()),
            );
            if MarkingHelper::is_unmarked_and_not_always_live_non_atomic_marking_state(
                (*this).heap,
                (*this).non_atomic_marking_state,
                target,
            ) {
                JSWeakRef::set_target(
                    weak_ref.arrow(),
                    TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
            } else {
                // The value of the JSWeakRef is alive.
                let slot = CompressedObjectSlot::from_tagged_impl(
                    &raw mut (*weak_ref.arrow()).target
                        as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
                );
                Self::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(weak_ref.base, slot, target);
            }
        }
        let mut weak_cell = <Tagged<WeakCell>>::new();
        while WorklistLocal::pop(&raw mut (*Self::local_weak_objects(this)).weak_cells_local, &raw mut weak_cell) {
            let gc_notify_updated_slot = ProcessJSWeakRefsClosure { _empty: 0 };
            let target = cast::<HeapObject, Union3<Symbol, JSReceiver, Undefined>, _, TaggedHeapObject>(
                WeakCell::target(weak_cell.arrow()),
            );
            if MarkingHelper::is_unmarked_and_not_always_live_non_atomic_marking_state(
                (*this).heap,
                (*this).non_atomic_marking_state,
                target,
            ) {
                rt::dcheck!(Object::can_be_held_weakly(TaggedObject::from_tagged_impl(target.base)));
                // The value of the WeakCell is dead.
                let finalization_registry =
                    cast::<JSFinalizationRegistry, JSFinalizationRegistry, _, Tagged<JSFinalizationRegistry>>(
                        WeakCell::finalization_registry(weak_cell.arrow()),
                    );
                if !JSFinalizationRegistry::scheduled_for_cleanup(finalization_registry.arrow()) {
                    {
                        rt::temp!(
                            t,
                            function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>
                        );
                        Heap::enqueue_dirty_js_finalization_registry(
                            (*this).heap,
                            finalization_registry,
                            {
                                function_7::<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>::construct(t.p(), gc_notify_updated_slot);
                                t.live()
                            },
                            WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC,
                        );
                    }
                }
                // We're modifying the pointers in WeakCell and JSFinalizationRegistry
                // during GC; thus we need to record the slots it writes. The normal write
                // barrier is not enough, since it's disabled before GC.
                WeakCell::nullify(weak_cell.arrow(), isolate, gc_notify_updated_slot);
            // DCHECK(finalization_registry->needs_cleanup());
            // DCHECK(finalization_registry->scheduled_for_cleanup());
            } else {
                // The value of the WeakCell is alive.
                let slot = CompressedObjectSlot::from_tagged_impl(
                    &raw mut (*weak_cell.arrow()).target
                        as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
                );
                Self::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(
                    weak_cell.base,
                    slot,
                    cast::<HeapObject, Object, _, _>(slot.deref()),
                );
            }
            let unregister_token = WeakCell::unregister_token(weak_cell.arrow()).base;
            if MarkingHelper::is_unmarked_and_not_always_live_non_atomic_marking_state(
                (*this).heap,
                (*this).non_atomic_marking_state,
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
                        WeakCell::finalization_registry(weak_cell.arrow()),
                    );
                JSFinalizationRegistry::remove_unregister_token(
                    finalization_registry.arrow(),
                    unregister_token,
                    isolate,
                    RemoveUnregisterTokenMode::KeepMatchedCellsInRegistry,
                    gc_notify_updated_slot,
                    WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC,
                );
            } else {
                // The unregister_token is alive.
                let slot = CompressedObjectSlot::from_tagged_impl(
                    &raw mut (*weak_cell.arrow()).unregister_token
                        as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
                );
                Self::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(
                    weak_cell.base,
                    slot,
                    cast::<HeapObject, Object, _, _>(slot.deref()),
                );
            }
        }
        Heap::post_finalization_registry_cleanup_task_if_needed((*this).heap);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessJSWeakRefsClosure {
    pub _empty: u8,
}

impl ProcessJSWeakRefsClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        object: TaggedHeapObject,
        slot: CompressedObjectSlot,
        target: TaggedHeapObject,
    ) {
        // Callers of `gc_notify_updated_slot` skip write barriers so this method
        // needs to cover old-to-new as well.
        MarkCompactCollector::record_slot::<_, { RecordYoungSlot::Yes as u8 }, true>(object, slot, target);
    }
}

rt::forward!(ProcessJSWeakRefsClosure as js_weak_refs::Call<TaggedHeapObject, CompressedObjectSlot, TaggedHeapObject>: call(this: *const Self, object: TaggedHeapObject, slot: CompressedObjectSlot, target: TaggedHeapObject) = Self::call);

impl MarkCompactCollector {
    pub unsafe fn should_record_reloc_slot(
        host: Tagged<InstructionStream>,
        rinfo: *mut RelocInfo,
        target: TaggedHeapObject,
    ) -> bool {
        let source_chunk = MemoryChunk::from_heap_object(host);
        let target_chunk = MemoryChunk::from_heap_object_heap_object(target);
        MemoryChunk::is_evacuation_candidate(target_chunk) && !(*source_chunk).should_skip_evacuation_slot_recording()
    }

    pub unsafe fn process_reloc_info(
        host: Tagged<InstructionStream>,
        rinfo: *mut RelocInfo,
        target: TaggedHeapObject,
    ) -> RecordRelocSlotInfo {
        let mut result = rt::room!(RecordRelocSlotInfo);
        let rmode = RelocInfo::rmode(rinfo);
        let mut slot_type = SlotType::EmbeddedObjectFull;
        let addr: usize;
        if RelocInfo::is_in_constant_pool(rinfo) {
            addr = RelocInfo::constant_pool_entry_address(rinfo);
            if RelocInfo::is_code_target_mode(rmode) {
                slot_type = SlotType::ConstPoolCodeEntry;
            } else if RelocInfo::is_compressed_embedded_object(rmode) {
                slot_type = SlotType::ConstPoolEmbeddedObjectCompressed;
            } else {
                rt::dcheck!(RelocInfo::is_full_embedded_object(rmode));
                slot_type = SlotType::ConstPoolEmbeddedObjectFull;
            }
        } else {
            addr = RelocInfo::pc(rinfo);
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
        let source_page_metadata =
            sbx_cast_ptr::<MutablePage, BasePage, CastTraitsMutablePage>(MemoryChunk::metadata(source_chunk));
        let offset = MemoryChunk::offset(source_chunk, addr);
        rt::dcheck!(offset < TypedSlots::MAX_OFFSET as usize);
        result.page_metadata = source_page_metadata;
        result.slot_type = slot_type;
        result.offset = offset as u32;
        result
    }

    pub unsafe fn record_reloc_slot(host: Tagged<InstructionStream>, rinfo: *mut RelocInfo, target: TaggedHeapObject) {
        if !Self::should_record_reloc_slot(host, rinfo, target) {
            return;
        }
        let info = Self::process_reloc_info(host, rinfo, target);
        // Access to TypeSlots need to be protected, since LocalHeaps might
        // publish code in the background thread.
        rt::scoped!(OptionalMutexGuard, opt_guard = OptionalMutexGuard::new());
        if V8_FLAGS.concurrent_sparkplug.to_value() {
            OptionalMutexGuard::emplace_mutex(&raw mut opt_guard, MutablePage::mutex(info.page_metadata));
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

impl<T: Copy> MakeSlotValue<TaggedObject, T, { HeapObjectReferenceType::STRONG as i32 }> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn make_slot_value(heap_object: Self) -> TaggedObject { make_slot_value(heap_object) }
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

impl<T: Copy>
    MakeSlotValue<
        TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        T,
        { HeapObjectReferenceType::STRONG as i32 },
    > for TaggedHeapObject
{
    #[inline(always)]
    unsafe fn make_slot_value(
        heap_object: Self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        make_slot_value_2(heap_object)
    }
}

impl<T: Copy>
    MakeSlotValue<
        TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        T,
        { HeapObjectReferenceType::WEAK as i32 },
    > for TaggedHeapObject
{
    #[inline(always)]
    unsafe fn make_slot_value(
        heap_object: Self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        make_slot_value_weak(heap_object)
    }
}

pub trait MakeSlotValue<T, TSlot, const REFERENCE_TYPE: i32>: Sized {
    unsafe fn make_slot_value(heap_object: TaggedHeapObject) -> T;
}

#[inline]
pub unsafe fn update_slot_with_heap_obj<const REFERENCE_TYPE: i32, TSlot: Copy, T: Copy>(
    cage_base: PtrComprCageBase,
    slot: TSlot,
    heap_obj: TaggedHeapObject,
) where
    TaggedHeapObject: MakeSlotValue<T, TSlot, REFERENCE_TYPE>,
    TSlot: RelaxedStore<T>,
{
    if HeapLayout::in_read_only_space(heap_obj) {
        return;
    }
    let map_word = HeapObject::map_word(heap_obj.arrow(), RELAXED_LOAD);
    if !map_word.is_forwarding_address() {
        return;
    }
    // DCHECK_IMPLIES((!v8_flags.minor_ms && !Heap::in_from_page(heap_obj)),
    //     MarkCompactCollector::is_on_evacuation_candidate(heap_obj) || MemoryChunk::from_heap_object(heap_obj)
    //     ->metadata() ->evacuation_was_aborted());
    let target = <TaggedHeapObject as MakeSlotValue<T, TSlot, REFERENCE_TYPE>>::make_slot_value(
        map_word.to_forwarding_address(heap_obj),
    );
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    <TSlot as RelaxedStore<T>>::relaxed_store(slot, target);
    // DCHECK_IMPLIES(!v8_flags.sticky_mark_bits, !Heap::in_from_page(target));
    // DCHECK(!MarkCompactCollector::is_on_evacuation_candidate(target));
}

#[inline]
pub unsafe fn update_slot_with_heap_obj_protected_maybe_object_slot<const REFERENCE_TYPE: i32>(
    cage_base: PtrComprCageBase,
    slot: ProtectedMaybeObjectSlot,
    heap_obj: TaggedHeapObject,
) where
    TaggedHeapObject: MakeSlotValue<
            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
            ProtectedMaybeObjectSlot,
            REFERENCE_TYPE,
        >,
{
    if HeapLayout::in_read_only_space(heap_obj) {
        return;
    }
    let map_word = HeapObject::map_word(heap_obj.arrow(), RELAXED_LOAD);
    if !map_word.is_forwarding_address() {
        return;
    }
    // DCHECK_IMPLIES((!v8_flags.minor_ms && !Heap::in_from_page(heap_obj)),
    //     MarkCompactCollector::is_on_evacuation_candidate(heap_obj) || MemoryChunk::from_heap_object(heap_obj)
    //     ->metadata() ->evacuation_was_aborted());
    let target = <TaggedHeapObject as MakeSlotValue<
        TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        ProtectedMaybeObjectSlot,
        REFERENCE_TYPE,
    >>::make_slot_value(map_word.to_forwarding_address(heap_obj));
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.base.relaxed_store(target);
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
    let map_word = HeapObject::map_word(heap_obj.arrow(), RELAXED_LOAD);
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
    slot.base.relaxed_store(target);
    // DCHECK_IMPLIES(!v8_flags.sticky_mark_bits, !Heap::in_from_page(target));
    // DCHECK(!MarkCompactCollector::is_on_evacuation_candidate(target));
}

pub trait RelaxedStore<T>: Sized {
    unsafe fn relaxed_store(this: Self, value: T);
}

#[inline]
pub unsafe fn update_slot<TSlot: Copy>(cage_base: PtrComprCageBase, slot: TSlot)
where
    TSlot: RelaxedLoad
        + RelaxedStore<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>,
{
    let obj = <TSlot as RelaxedLoad>::relaxed_load(slot, cage_base);
    let mut heap_obj = TaggedHeapObject::new();
    if obj.base.get_heap_object_if_weak_weak(&raw mut heap_obj) {
        update_slot_with_heap_obj::<
            { HeapObjectReferenceType::WEAK as i32 },
            TSlot,
            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        >(cage_base, slot, heap_obj);
        return;
    }
    if obj.base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>(&raw mut heap_obj) {
        update_slot_with_heap_obj::<{ HeapObjectReferenceType::STRONG as i32 }, TSlot, TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn update_slot_protected_maybe_object_slot(cage_base: PtrComprCageBase, slot: ProtectedMaybeObjectSlot) {
    let obj = slot.base.relaxed_load_with_cage_base(cage_base);
    let mut heap_obj = TaggedHeapObject::new();
    if obj.base.get_heap_object_if_weak_weak(&raw mut heap_obj) {
        update_slot_with_heap_obj_protected_maybe_object_slot::<{ HeapObjectReferenceType::WEAK as i32 }>(
            cage_base, slot, heap_obj,
        );
        return;
    }
    if obj.base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>(&raw mut heap_obj) {
        update_slot_with_heap_obj_protected_maybe_object_slot::<{ HeapObjectReferenceType::STRONG as i32 }>(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn update_slot_compressed_object_slot(
    cage_base: PtrComprCageBase,
    slot: WriteProtectedSlot<CompressedObjectSlot>,
) {
    let obj = slot.relaxed_load(cage_base);
    let mut heap_obj = TaggedHeapObject::new();
    if obj.base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize>::CAN_BE_WEAK_STRONG }>(&raw mut heap_obj) {
        update_slot_with_heap_obj::<{ HeapObjectReferenceType::STRONG as i32 }, _, _>(cage_base, slot, heap_obj);
    }
}

pub trait RelaxedLoad: Sized {
    unsafe fn relaxed_load(
        this: Self,
        cage_base: PtrComprCageBase,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;
}

#[inline]
pub unsafe fn update_old_to_shared_slot_compressed_maybe_object_slot(
    cage_base: PtrComprCageBase,
    slot: CompressedMaybeObjectSlot,
) -> SlotCallbackResult {
    let obj = slot.relaxed_load(cage_base);
    let mut heap_obj = TaggedHeapObject::new();
    if obj.base.get_heap_object_if_weak_weak(&raw mut heap_obj) {
        update_slot_with_heap_obj::<{ HeapObjectReferenceType::WEAK as i32 }, _, _>(cage_base, slot, heap_obj);
        return if HeapLayout::in_writable_shared_space(heap_obj) {
            SlotCallbackResult::KEEP_SLOT
        } else {
            SlotCallbackResult::REMOVE_SLOT
        };
    }
    if obj.base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>(&raw mut heap_obj) {
        update_slot_with_heap_obj::<{ HeapObjectReferenceType::STRONG as i32 }, _, _>(cage_base, slot, heap_obj);
        return if HeapLayout::in_writable_shared_space(heap_obj) { SlotCallbackResult::KEEP_SLOT } else { SlotCallbackResult::REMOVE_SLOT };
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
    if obj.base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize>::CAN_BE_WEAK_STRONG }>(&raw mut heap_obj) {
        update_slot_with_heap_obj_off_heap_compressed_object_slot(cage_base, slot, heap_obj);
        return if HeapLayout::in_writable_shared_space(heap_obj) { SlotCallbackResult::KEEP_SLOT } else { SlotCallbackResult::REMOVE_SLOT };
    }
    SlotCallbackResult::REMOVE_SLOT
}

#[inline]
pub unsafe fn update_strong_slot<TSlot: Copy>(cage_base: PtrComprCageBase, slot: TSlot)
where
    TSlot: RelaxedLoad_2 + RelaxedStore<TaggedObject>,
{
    let obj = <TSlot as RelaxedLoad_2>::relaxed_load(slot, cage_base);
    // DCHECK(!HAS_WEAK_HEAP_OBJECT_TAG(obj.ptr()));
    let mut heap_obj = TaggedHeapObject::new();
    if obj.base.get_heap_object_with_result_strong(&raw mut heap_obj) {
        update_slot_with_heap_obj::<{ HeapObjectReferenceType::STRONG as i32 }, _, TaggedObject>(
            cage_base, slot, heap_obj,
        );
    }
}

#[inline]
pub unsafe fn update_strong_slot_full_maybe_object_slot(cage_base: PtrComprCageBase, slot: FullMaybeObjectSlot) {
    let obj = slot.relaxed_load_with_cage_base(cage_base);
    // DCHECK(!HAS_WEAK_HEAP_OBJECT_TAG(obj.ptr()));
    let mut heap_obj = TaggedHeapObject::new();
    if obj.base.get_heap_object_with_result_weak(&raw mut heap_obj) {
        update_slot_with_heap_obj::<{ HeapObjectReferenceType::STRONG as i32 }, _, _>(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn update_strong_slot_off_heap_object_slot(cage_base: PtrComprCageBase, slot: OffHeapObjectSlot) {
    let obj = slot.base.relaxed_load_with_cage_base(cage_base);
    // DCHECK(!HAS_WEAK_HEAP_OBJECT_TAG(obj.ptr()));
    let mut heap_obj = TaggedHeapObject::new();
    if obj.base.get_heap_object_with_result_strong(&raw mut heap_obj) {
        update_slot_with_heap_obj_off_heap_compressed_object_slot(cage_base, slot, heap_obj);
    }
}

pub trait RelaxedLoad_2: Sized {
    unsafe fn relaxed_load(this: Self, cage_base: PtrComprCageBase) -> TaggedObject;
}

#[inline]
pub unsafe fn update_strong_old_to_shared_slot(
    cage_base: PtrComprCageBase,
    slot: FullMaybeObjectSlot,
) -> SlotCallbackResult {
    let obj = slot.relaxed_load_with_cage_base(cage_base);
    // DCHECK(!HAS_WEAK_HEAP_OBJECT_TAG(obj.ptr()));
    let mut heap_obj = TaggedHeapObject::new();
    if obj.base.get_heap_object_with_result_weak(&raw mut heap_obj) {
        update_slot_with_heap_obj::<{ HeapObjectReferenceType::STRONG as i32 }, _, _>(cage_base, slot, heap_obj);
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
    if obj.base.get_heap_object_with_result_strong(&raw mut heap_obj) {
        update_slot_with_heap_obj_off_heap_compressed_object_slot(cage_base, slot, heap_obj);
        let code = trusted_cast::<Code, HeapObject, _, Tagged<Code>>(HeapObject::from_address(
            slot.base.base.address().wrapping_sub(Code::INSTRUCTION_STREAM_OFFSET as usize),
        ));
        let instruction_stream = Code::instruction_stream(code.arrow());
        Code::update_instruction_start(code.arrow(), isolate, instruction_stream);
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

impl PointersUpdatingVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RootVisitor::destroy(&raw mut (*this).base_root_visitor);
        ObjectVisitorWithCageBases::destroy(this as *mut ObjectVisitorWithCageBases);
    }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        let mut this = Self {
            base_object_visitor_with_cage_bases: ObjectVisitorWithCageBases::from_heap(heap),
            base_root_visitor: RootVisitor::new(),
            isolate: IsolateForSandbox::new(Heap::isolate(heap)),
        };
        this.base_object_visitor_with_cage_bases.base.vptr = rt::table!(POINTERS_UPDATING_VISITOR_VTABLE);
        this.base_root_visitor.vptr = rt::table!(POINTERS_UPDATING_VISITOR_VTABLE, 1);
        this
    }

    #[inline]
    pub unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        Self::update_strong_slot_internal(
            ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases),
            p,
        );
    }

    #[inline]
    pub unsafe fn visit_pointer_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        Self::update_slot_internal(ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases), p);
    }

    #[inline]
    pub unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut p = start;
        while p.base.lt(end.base) {
            Self::update_strong_slot_internal(
                ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases),
                p,
            );
            SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut p = start;
        while p.base.lt(end.base) {
            Self::update_slot_internal(
                ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases),
                p,
            );
            SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(this: *mut Self, host: Tagged<Code>, slot: InstructionStreamSlot) {
        update_strong_code_slot(
            (*this).isolate,
            ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases),
            ObjectVisitorWithCageBases::code_cage_base(this as *const ObjectVisitorWithCageBases),
            slot,
        );
    }

    #[inline]
    pub unsafe fn visit_root_pointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        // DCHECK(!MapWord::IsPacked(p.relaxed_load().ptr()));
        Self::update_root_slot_internal_full_object_slot(
            this,
            ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases),
            p,
        );
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.base.lt(end.base) {
            Self::update_root_slot_internal_full_object_slot(
                this,
                ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases),
                p,
            );
            SlotBase::inc::<{ SLOT_DATA_SIZE_USIZE }>(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn visit_compressed_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        let mut p = start;
        while p.base.base.lt(end.base.base) {
            Self::update_root_slot_internal_off_heap_object_slot(
                this,
                ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases),
                p,
            );
            SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut p.base.base);
        }
    }

    #[inline]
    pub unsafe fn visit_code_target(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        // This visitor nevers visits code objects.
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_embedded_pointer(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        // This visitor nevers visits code objects.
        unreachable!()
    }

    #[inline]
    pub unsafe fn update_root_slot_internal_full_object_slot(
        this: *mut Self,
        cage_base: PtrComprCageBase,
        slot: FullObjectSlot,
    ) {
        update_strong_slot(cage_base, slot);
    }

    #[inline]
    pub unsafe fn update_root_slot_internal_off_heap_object_slot(
        this: *mut Self,
        cage_base: PtrComprCageBase,
        slot: OffHeapObjectSlot,
    ) {
        update_strong_slot_off_heap_object_slot(cage_base, slot);
    }

    #[inline]
    pub unsafe fn update_strong_slot_internal(cage_base: PtrComprCageBase, slot: CompressedObjectSlot) {
        update_strong_slot(cage_base, slot);
    }

    #[inline]
    pub unsafe fn update_slot_internal(cage_base: PtrComprCageBase, slot: CompressedMaybeObjectSlot) {
        update_slot(cage_base, slot);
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
            destroy: PointersUpdatingVisitor::destroy,
            delete: |p0| unsafe {
                PointersUpdatingVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                PointersUpdatingVisitor::visit_pointers(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                PointersUpdatingVisitor::visit_pointers_compressed_maybe_object_slot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                PointersUpdatingVisitor::visit_instruction_stream_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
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
                PointersUpdatingVisitor::visit_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                PointersUpdatingVisitor::visit_pointer_compressed_maybe_object_slot(
                    p0,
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
                PointersUpdatingVisitor::visit_code_target(p0, rt::same_bytes(p1), p2)
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                PointersUpdatingVisitor::visit_embedded_pointer(p0, rt::same_bytes(p1), p2)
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
                ObjectVisitor::visit_external_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_cpp_heap_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::visit_trusted_pointer(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::from_raw(p3),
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
                ObjectVisitor::visit_map_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1))
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                PointersUpdatingVisitor::visit_root_pointer(p0, Root::from_raw(p1), p2, rt::same_bytes(p3))
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                PointersUpdatingVisitor::visit_root_pointers(
                    p0,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                PointersUpdatingVisitor::visit_compressed_root_pointers(
                    p0,
                    Root::from_raw(p1),
                    p2,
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
                PointersUpdatingVisitor::destroy(
                    (p0 as *mut u8).sub(offset_of!(PointersUpdatingVisitor, base_root_visitor))
                        as *mut PointersUpdatingVisitor,
                )
            },
            delete: |p0| unsafe {
                PointersUpdatingVisitor::destroy(
                    (p0 as *mut u8).sub(offset_of!(PointersUpdatingVisitor, base_root_visitor))
                        as *mut PointersUpdatingVisitor,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(PointersUpdatingVisitor, base_root_visitor)) as *mut rt::c_void
                );
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                PointersUpdatingVisitor::visit_root_pointers(
                    (p0 as *mut u8).sub(offset_of!(PointersUpdatingVisitor, base_root_visitor))
                        as *mut PointersUpdatingVisitor,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                PointersUpdatingVisitor::visit_root_pointer(
                    (p0 as *mut u8).sub(offset_of!(PointersUpdatingVisitor, base_root_visitor))
                        as *mut PointersUpdatingVisitor,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                )
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                PointersUpdatingVisitor::visit_compressed_root_pointers(
                    (p0 as *mut u8).sub(offset_of!(PointersUpdatingVisitor, base_root_visitor))
                        as *mut PointersUpdatingVisitor,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                RootVisitor::visit_running_code(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0, SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { RootVisitor::collector(p0) as i32 },
        },
    },
));

pub unsafe fn update_reference_in_external_string_table_entry(heap: *mut Heap, p: FullObjectSlot) -> Tagged<String> {
    let old_string = cast::<HeapObject, Object, _, TaggedHeapObject>(p.deref());
    let map_word = HeapObject::map_word(old_string.arrow(), RELAXED_LOAD);
    if map_word.is_forwarding_address() {
        let new_string = cast::<String, HeapObject, _, Tagged<String>>(map_word.to_forwarding_address(old_string));
        return new_string;
    }
    cast::<String, Object, _, _>(p.deref())
}

pub unsafe fn update_reference_in_external_string_table_entry_plain(p0: *mut Heap, p1: usize) -> Tagged<String> {
    update_reference_in_external_string_table_entry(p0, rt::same_bytes(p1))
}

impl MarkCompactCollector {
    pub unsafe fn evacuate_prologue(this: *mut Self) {
        // New space.
        let new_space = Heap::new_space((*this).heap);
        if !new_space.is_null() {
            // DCHECK(new_space_evacuation_pages.empty());
            copy_if(
                NewSpace::begin(new_space),
                NewSpace::end(new_space),
                back_inserter(&raw mut (*this).new_space_evacuation_pages),
                |p: *mut NormalPage| MutablePage::live_bytes(p as *const MutablePage) > 0,
            );
            if !V8_FLAGS.minor_ms.to_value() {
                SemiSpaceNewSpace::swap_semi_spaces(SemiSpaceNewSpace::from(new_space));
            }
        }
        // Large new space.
        let new_lo_space = Heap::new_lo_space((*this).heap);
        if !new_lo_space.is_null() {
            NewLargeObjectSpace::flip(new_lo_space);
        }
        // Old space.
        // DCHECK(old_space_evacuation_pages.empty());
        vector::assign_move(&raw mut (*this).old_space_evacuation_pages, &raw mut (*this).evacuation_candidates);
        vector::clear(&raw mut (*this).evacuation_candidates);
        // DCHECK(evacuation_candidates.empty());
    }

    pub unsafe fn evacuate_epilogue(this: *mut Self) {
        VectorUsizePairNormalPage::clear(&raw mut (*this).aborted_evacuation_candidates_due_to_oom);
        vector::clear(&raw mut (*this).aborted_evacuation_candidates_due_to_flags);
        raw_hash_set_2::clear::<true, 8>(&raw mut (*this).aborted_evacuation_candidates_due_to_running_code.base);
        // New space.
        // DCHECK_EQ(0, heap->new_space()->Size());
        if !Heap::new_space((*this).heap).is_null() {}
        for p in rt::values(
            vector::begin_mut(&raw mut (*this).new_space_evacuation_pages).__i,
            vector::end_mut(&raw mut (*this).new_space_evacuation_pages).__i,
        ) {
            if BasePage::evacuation_was_aborted(p as *const BasePage) {
                // Page evacuation was aborted. Promote the page in-place to old space and
                // sweep it.
                // DCHECK(v8_flags.page_promotion_on_evacuation_failure);
                rt::dcheck!(!BasePage::will_be_promoted(p as *const BasePage));
                rt::dcheck!(matches!(BasePage::owner_identity(p as *const BasePage), AllocationSpace::NEW_SPACE));
                EvacuateNewToOldSpacePageVisitor::move_(p);
                // Move() sets will_be_promoted(), so we will enter the branch below to
                // clear the flag and add the page to the sweeper.
                rt::dcheck!(BasePage::will_be_promoted(p as *const BasePage));
                PagedSpaceBase::decrease_allocated_bytes(
                    Heap::old_space((*this).heap) as *mut PagedSpaceBase,
                    BasePage::allocated_bytes(p as *const BasePage),
                    p,
                );
                Heap::increment_promoted_objects_size((*this).heap, MutablePage::live_bytes(p as *const MutablePage));
                Heap::increment_young_survivors_counter((*this).heap, MutablePage::live_bytes(p as *const MutablePage));
            }
            if BasePage::will_be_promoted(p as *const BasePage) {
                BasePage::set_will_be_promoted(p as *mut BasePage, false);
                rt::dcheck!(matches!(BasePage::owner_identity(p as *const BasePage), AllocationSpace::OLD_SPACE));
                Sweeper::add_page((*this).sweeper, AllocationSpace::OLD_SPACE, p);
            } else if V8_FLAGS.minor_ms.to_value() {
                // Sweep non-promoted pages to add them back to the free list.
                rt::dcheck!(matches!(BasePage::owner_identity(p as *const BasePage), AllocationSpace::NEW_SPACE));
                rt::dcheck!(0 == MutablePage::live_bytes(p as *const MutablePage));
                rt::dcheck!(MutablePage::sweeping_done(p as *const MutablePage));
                let space = Heap::paged_new_space((*this).heap);
                if PagedNewSpace::should_release_empty_page(space) {
                    Self::release_page(this, PagedNewSpace::paged_space_mut(space) as *mut PagedSpaceBase, p);
                } else {
                    Sweeper::sweep_empty_new_space_page((*this).sweeper, p);
                }
            }
        }
        vector::clear(&raw mut (*this).new_space_evacuation_pages);
        for p in rt::values(
            vector::begin_mut(&raw mut (*this).promoted_large_pages).__i,
            vector::end_mut(&raw mut (*this).promoted_large_pages).__i,
        ) {
            rt::dcheck!(BasePage::will_be_promoted(p as *const BasePage));
            BasePage::set_will_be_promoted(p as *mut BasePage, false);
            let object = LargePage::get_object(p);
            if !FlagValues::STICKY_MARK_BITS.to_value() {
                MarkBit::clear(&mut MarkBit::from(Heap::isolate((*this).heap), object));
                MutablePage::set_live_bytes(p as *mut MutablePage, 0);
            }
            MarkingProgressTracker::reset_if_enabled(MutablePage::marking_progress_tracker(p as *mut MutablePage));
        }
        vector::clear(&raw mut (*this).promoted_large_pages);
        // Release evacuation candidates that were successfully processed and re-add
        // aborted pages to the sweeper.
        for page in rt::values(
            vector::begin_mut(&raw mut (*this).old_space_evacuation_pages).__i,
            vector::end_mut(&raw mut (*this).old_space_evacuation_pages).__i,
        ) {
            rt::dcheck!(BasePage::is_evacuation_candidate(page as *const BasePage));
            if BasePage::evacuation_was_aborted(page as *const BasePage) {
                // Fix up page flags and re-add aborted pages back to the sweeper.
                NormalPage::clear_evacuation_candidate(page);
                Sweeper::add_page((*this).sweeper, BasePage::owner_identity(page as *const BasePage), page);
            } else {
                // No need to fix up the flags as the page will be released here.
                MutablePage::set_live_bytes(page as *mut MutablePage, 0);
                check!(MutablePage::sweeping_done(page as *const MutablePage), c"page->SweepingDone()");
                Self::release_page(this, MutablePage::owner(page as *const MutablePage) as *mut PagedSpaceBase, page);
            }
        }
        vector::clear(&raw mut (*this).old_space_evacuation_pages);
        (*this).compacting = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Evacuator {
    pub heap: *mut Heap,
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
    pub unsafe fn destroy(this: *mut Self) {
        EvacuateOldSpaceVisitor::destroy(&raw mut (*this).old_space_visitor);
        EvacuateNewToOldSpacePageVisitor::destroy(&raw mut (*this).new_to_old_page_visitor);
        EvacuateNewSpaceVisitor::destroy(&raw mut (*this).new_space_visitor);
        RecordMigratedSlotVisitor::destroy(&raw mut (*this).record_visitor);
        EvacuationAllocator::destroy(&raw mut (*this).local_allocator);
    }
}

rt::forward!(Evacuator as Destroy: destroy(this: *mut Self) = Self::destroy);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EvacuationMode {
    ObjectsNewToOld,
    PageNewToOld,
    ObjectsOldToOld,
}

impl Evacuator {
    #[inline]
    pub unsafe fn compute_evacuation_mode(metadata: *const MutablePage) -> EvacuationMode {
        // Note: The order of checks is important in this function.
        if BasePage::will_be_promoted(metadata as *const BasePage) {
            return EvacuationMode::PageNewToOld;
        }
        if matches!(BasePage::owner_identity(metadata as *const BasePage), AllocationSpace::NEW_SPACE) {
            return EvacuationMode::ObjectsNewToOld;
        }
        rt::dcheck!(BasePage::is_evacuation_candidate(metadata as *const BasePage));
        EvacuationMode::ObjectsOldToOld
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        (*this).heap = heap;
        EvacuationAllocator::construct(
            &raw mut (*this).local_allocator,
            (*this).heap,
            CompactionSpaceKind::CompactionSpaceForMarkCompact,
        );
        (*this).record_visitor = RecordMigratedSlotVisitor::new((*this).heap);
        EvacuateNewSpaceVisitor::construct(
            &raw mut (*this).new_space_visitor,
            (*this).heap,
            &raw mut (*this).local_allocator,
            &raw mut (*this).record_visitor,
        );
        (*this).new_to_old_page_visitor =
            EvacuateNewToOldSpacePageVisitor::new((*this).heap, &raw mut (*this).record_visitor);
        (*this).old_space_visitor = EvacuateOldSpaceVisitor::new(
            (*this).heap,
            &raw mut (*this).local_allocator,
            &raw mut (*this).record_visitor,
        );
        (*this).duration = 0.0;
        (*this).bytes_compacted = 0;
    }

    #[inline]
    pub unsafe fn add_observer(this: *mut Self, observer: *mut MigrationObserver) {
        EvacuateVisitorBase::add_observer(&raw mut (*this).new_space_visitor.base, observer);
        EvacuateVisitorBase::add_observer(&raw mut (*this).old_space_visitor.base, observer);
    }

    #[inline]
    pub unsafe fn report_compaction_progress(this: *mut Self, duration: f64, bytes_compacted: isize) {
        (*this).duration += duration;
        (*this).bytes_compacted = (*this).bytes_compacted.wrapping_add(bytes_compacted);
    }
}

rt::forward!(Evacuator as ConstructWithHeap: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

impl Evacuator {
    pub unsafe fn evacuate_page(this: *mut Self, page: *mut MutablePage) {
        rt::dcheck!(MutablePage::sweeping_done(page));
        let saved_live_bytes = MutablePage::live_bytes(page) as isize;
        let mut evacuation_time: f64 = 0.0;
        let success: bool = {
            let _timed_scope = rt::scoped(TimedScope::new(&raw mut evacuation_time));
            Self::raw_evacuate_page(this, page)
        };
        Self::report_compaction_progress(this, evacuation_time, saved_live_bytes);
        if V8_FLAGS.trace_evacuation.to_value() {
            let chunk = BasePage::chunk_mut(page as *mut BasePage);
            print_isolate(Heap::isolate((*this).heap) as *mut rt::c_void, c"evacuation[%p]: page=%p new_space=%d page_evacuation=%d executable=%d can_promote=%d live_bytes=%ld time=%f success=%d\n".as_ptr(), rt::va!(this as *mut rt::c_void, page as *mut rt::c_void, MemoryChunk::in_new_space(chunk) as i32, BasePage::will_be_promoted(page as *const BasePage) as i32, BasePage::is_executable(page as *const BasePage) as i32, if !Heap::new_space((*this).heap).is_null() && MemoryChunk::in_new_space(chunk) { NewSpace::is_promotion_candidate(Heap::new_space((*this).heap), page) } else { false } as i32, saved_live_bytes, evacuation_time, success as i32));
        }
    }

    /// Merge back locally cached info sequentially. Note that this method needs
    /// to be called from the main thread.
    pub unsafe fn finalize(this: *mut Self) {
        EvacuationAllocator::finalize(&raw mut (*this).local_allocator);
        GCTracer::add_compaction_event(Heap::tracer((*this).heap), (*this).duration, (*this).bytes_compacted as usize);
        Heap::increment_promoted_objects_size(
            (*this).heap,
            EvacuateNewSpaceVisitor::promoted_size(&raw mut (*this).new_space_visitor)
                .wrapping_add(EvacuateNewToOldSpacePageVisitor::moved_bytes(&raw mut (*this).new_to_old_page_visitor))
                as usize,
        );
        Heap::increment_young_survivors_counter(
            (*this).heap,
            EvacuateNewSpaceVisitor::promoted_size(&raw mut (*this).new_space_visitor)
                .wrapping_add(EvacuateNewToOldSpacePageVisitor::moved_bytes(&raw mut (*this).new_to_old_page_visitor))
                as usize,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveObjectVisitor {
    pub _empty: u8,
}

pub trait Visit: Sized {
    unsafe fn visit(this: *mut Self, object: TaggedHeapObject, size: SafeHeapObjectSize) -> bool;
}

impl LiveObjectVisitor {
    /// Visits marked objects using `bool Visitor::Visit(HeapObject object, size_t
    /// size)` as long as the return value is true.
    ///
    /// Returns whether all objects were successfully visited. Upon returning
    /// false, also sets `failed_object` to the object for which the visitor
    /// returned false.
    pub unsafe fn visit_marked_objects<Visitor: Copy>(
        page: *mut NormalPage,
        visitor: *mut Visitor,
        failed_object: *mut TaggedHeapObject,
    ) -> bool
    where
        Visitor: Visit,
    {
        let mut range = LiveObjectRange::<{ ConcurrencyMode::Synchronous as u8 }>::new(page);
        let mut begin = LiveObjectRange::begin(&raw mut range);
        let end = LiveObjectRange::end(&raw mut range);
        while LiveObjectRangeIterator::ne(&raw const begin, end) {
            let pair { first: object, second: size } = LiveObjectRangeIterator::deref(&raw mut begin);
            if !<Visitor as Visit>::visit(visitor, object, size) {
                *failed_object = object;
                return false;
            }
            LiveObjectRangeIterator::inc(&raw mut begin);
        }
        true
    }

    /// Visits marked objects using `bool Visitor::Visit(HeapObject object, size_t
    /// size)` as long as the return value is true. Assumes that the return value
    /// is always true (success).
    pub unsafe fn visit_marked_objects_no_fail<Visitor: Copy>(page: *mut NormalPage, visitor: *mut Visitor)
    where
        Visitor: Visit_2,
    {
        let mut range = LiveObjectRange::<{ ConcurrencyMode::Synchronous as u8 }>::new(page);
        let mut begin = LiveObjectRange::begin(&raw mut range);
        let end = LiveObjectRange::end(&raw mut range);
        while LiveObjectRangeIterator::ne(&raw const begin, end) {
            let pair { first: object, second: size } = LiveObjectRangeIterator::deref(&raw mut begin);
            <Visitor as Visit_2>::visit(visitor, object, size);
            // DCHECK(success);
            LiveObjectRangeIterator::inc(&raw mut begin);
        }
    }
}

pub trait Visit_2: Sized {
    unsafe fn visit(this: *mut Self, object: TaggedHeapObject, size: SafeHeapObjectSize) -> bool;
}

impl Evacuator {
    /// |saved_live_bytes| returns the live bytes of the page that was processed.
    pub unsafe fn raw_evacuate_page(this: *mut Self, page: *mut MutablePage) -> bool {
        let evacuation_mode = Self::compute_evacuation_mode(page);
        match evacuation_mode {
            EvacuationMode::ObjectsNewToOld => {
                let mut failed_object = TaggedHeapObject::new();
                if LiveObjectVisitor::visit_marked_objects(
                    sbx_cast_ptr::<NormalPage, MutablePage, CastTraitsNormalPage>(page),
                    &raw mut (*this).new_space_visitor,
                    &raw mut failed_object,
                ) {
                    MutablePage::clear_liveness(page);
                } else {
                    // Aborted compaction page. Actual processing happens on the main
                    // thread for simplicity reasons.
                    MarkCompactCollector::report_aborted_evacuation_candidate_due_to_oom(
                        Heap::mark_compact_collector((*this).heap),
                        failed_object.address(),
                        sbx_cast_ptr::<NormalPage, MutablePage, CastTraitsNormalPage>(page),
                    );
                    return false;
                }
            }
            EvacuationMode::PageNewToOld => {
                if BasePage::is_large(page as *const BasePage) {
                    let object =
                        LargePage::get_object(sbx_cast_ptr::<LargePage, MutablePage, CastTraitsLargePage>(page));
                    EvacuateNewToOldSpacePageVisitor::visit(
                        &raw mut (*this).new_to_old_page_visitor,
                        object,
                        SafeHeapObjectSize::new(HeapObject::size(object.arrow()) as u32),
                    );
                // DCHECK(success);
                } else {
                    LiveObjectVisitor::visit_marked_objects_no_fail(
                        sbx_cast_ptr::<NormalPage, MutablePage, CastTraitsNormalPage>(page),
                        &raw mut (*this).new_to_old_page_visitor,
                    );
                }
                EvacuateNewToOldSpacePageVisitor::account_moved_bytes(
                    &raw mut (*this).new_to_old_page_visitor,
                    MutablePage::live_bytes(page) as isize,
                );
            }
            EvacuationMode::ObjectsOldToOld => {
                let mut failed_object = TaggedHeapObject::new();
                if LiveObjectVisitor::visit_marked_objects(
                    sbx_cast_ptr::<NormalPage, MutablePage, CastTraitsNormalPage>(page),
                    &raw mut (*this).old_space_visitor,
                    &raw mut failed_object,
                ) {
                    MutablePage::clear_liveness(page);
                } else {
                    // Aborted compaction page. Actual processing happens on the main
                    // thread for simplicity reasons.
                    MarkCompactCollector::report_aborted_evacuation_candidate_due_to_oom(
                        Heap::mark_compact_collector((*this).heap),
                        failed_object.address(),
                        page as *mut NormalPage,
                    );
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
    pub collector: *mut MarkCompactCollector,
    pub evacuators: *mut VectorEvacuator,
    pub evacuation_items: VectorParallelWorkItem,
    pub remaining_evacuation_items: atomic<usize, AtomicBaseTrue<usize>>,
    pub generator: IndexGenerator,
    pub tracer: *mut GCTracer,
    pub trace_id: usize,
}

impl PageEvacuationJob {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const PageEvacuationJobVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PAGE_EVACUATION_JOB_VTABLE);
        IndexGenerator::destroy(&raw mut (*this).generator);
        VectorParallelWorkItem::destroy(&raw mut (*this).evacuation_items);
        JobTask::destroy(this as *mut JobTask);
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(PageEvacuationJob as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl PageEvacuationJob {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        collector: *mut MarkCompactCollector,
        evacuators: *mut VectorEvacuator,
        evacuation_items: *mut VectorParallelWorkItem,
    ) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr = rt::table!(PAGE_EVACUATION_JOB_VTABLE);
        (*this).collector = collector;
        (*this).evacuators = evacuators;
        (*this).evacuation_items = VectorParallelWorkItem::new_move(evacuation_items);
        (*this).remaining_evacuation_items =
            atomic::from_value(VectorParallelWorkItem::size(&raw const (*this).evacuation_items));
        IndexGenerator::construct(
            &raw mut (*this).generator,
            VectorParallelWorkItem::size(&raw const (*this).evacuation_items),
        );
        (*this).tracer = Heap::tracer(Isolate::heap_mut(isolate));
        (*this).trace_id = this as usize ^ GCTracer::current_epoch((*this).tracer) as usize;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope =
            rt::scoped(SetCurrentIsolateScope::new(Heap::isolate(MarkCompactCollector::heap_mut((*this).collector))));
        let evacuator =
            (*VectorEvacuator::index_mut((*this).evacuators, JobDelegate::get_task_id(delegate) as usize)).get();
        if JobDelegate::is_joining_thread(delegate) {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_COPY_PARALLEL);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_COPY_PARALLEL);
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                (*this).tracer,
                ScopeId::MC_EVACUATE_COPY_PARALLEL,
                ThreadKind::Main,
            ));
            Self::process_items(this, delegate, evacuator);
        } else {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                (*this).tracer,
                ScopeId::MC_BACKGROUND_EVACUATE_COPY,
                ThreadKind::Background,
            ));
            Self::process_items(this, delegate, evacuator);
        }
    }

    #[inline]
    pub unsafe fn process_items(this: *mut Self, delegate: *mut JobDelegate, evacuator: *mut Evacuator) {
        while __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
            &raw const (*this).remaining_evacuation_items.base.base,
            MEMORY_ORDER_RELAXED,
        ) > 0
        {
            let mut index = IndexGenerator::get_next(&raw mut (*this).generator);
            if !index.to_bool() {
                return;
            }
            let mut i = *optional::deref_mut(&raw mut index);
            while i < VectorParallelWorkItem::size(&raw const (*this).evacuation_items) {
                let work_item = VectorParallelWorkItem::index_mut(&raw mut (*this).evacuation_items, i);
                if !ParallelWorkItem::try_acquire(&raw mut (*work_item).first) {
                    break;
                }
                Evacuator::evacuate_page(evacuator, (*work_item).second);
                if AtomicBaseTrue::fetch_sub(&raw mut (*this).remaining_evacuation_items.base, 1, MEMORY_ORDER_RELAXED)
                    <= 1
                {
                    return;
                }
                i += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        let items_per_worker: usize = 4;
        // Ceiling division to ensure enough workers for all
        // |remaining_evacuation_items|
        let mut wanted_num_workers = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
            &raw const (*this).remaining_evacuation_items.base.base,
            MEMORY_ORDER_RELAXED,
        )
        .wrapping_add(items_per_worker)
        .wrapping_sub(1)
            / items_per_worker;
        wanted_num_workers = wanted_num_workers.min(VectorEvacuator::size((*this).evacuators));
        if !MarkCompactCollector::use_background_threads_in_cycle((*this).collector) {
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
            destroy: PageEvacuationJob::destroy,
            delete: |p0| unsafe {
                PageEvacuationJob::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: PageEvacuationJob::run,
            get_max_concurrency: PageEvacuationJob::get_max_concurrency,
        },
    },));

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn create_and_execute_evacuation_tasks(
    mut heap: *mut Heap,
    collector: *mut MarkCompactCollector,
    evacuation_items: *mut VectorParallelWorkItem,
) -> usize {
    rt::scoped!(OptionalProfilingMigrationObserver, profiling_observer = OptionalProfilingMigrationObserver::new());
    if Isolate::log_object_relocation(Heap::isolate(heap)) {
        OptionalProfilingMigrationObserver::emplace_ref_0(&raw mut profiling_observer, &raw mut heap);
    }
    rt::scoped!(VectorEvacuator, evacuators = VectorEvacuator::new());
    let wanted_num_tasks = number_of_parallel_compaction_tasks(heap);
    for _ in 0..wanted_num_tasks {
        rt::scoped!(unique_ptr<Evacuator, default_delete<Evacuator>>, evacuator = make_unique_heap::<Evacuator>(heap));
        if OptionalProfilingMigrationObserver::to_bool(&raw const profiling_observer) {
            Evacuator::add_observer(
                evacuator.arrow(),
                OptionalProfilingMigrationObserver::value_mut(&raw mut profiling_observer) as *mut MigrationObserver,
            );
        }
        VectorEvacuator::push_back_move(&raw mut evacuators, &raw mut evacuator);
    }
    rt::scoped!(unique_ptr<PageEvacuationJob, default_delete<PageEvacuationJob>>, page_evacuation_job = make_unique_page_evacuation_job(Heap::isolate(heap), collector, &raw mut evacuators, evacuation_items));
    JobHandle::join(
        rt::scoped(Platform::create_job(
            V8::get_current_platform(),
            TaskPriority::UserBlocking,
            unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(&raw mut page_evacuation_job),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_140_VALUE.p() }),
        ))
        .0
        .arrow(),
    );
    for evacuator in
        rt::each(VectorEvacuator::begin_mut(&raw mut evacuators).__i, VectorEvacuator::end_mut(&raw mut evacuators).__i)
    {
        Evacuator::finalize((*evacuator).arrow());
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
    p: *mut NormalPage,
    live_bytes: isize,
    memory_reduction_mode: MemoryReductionMode,
) -> bool {
    let heap = BasePage::heap(p as *const BasePage);
    rt::dcheck!(!BasePage::never_evacuate(p as *const BasePage));
    let should_move_page = (V8_FLAGS.page_promotion.to_value()
        && matches!(memory_reduction_mode, MemoryReductionMode::None)
        && live_bytes > new_space_page_evacuation_threshold()
        && Heap::can_expand_old_generation(heap, live_bytes as usize))
        || BasePage::is_quarantined(p as *const BasePage);
    if V8_FLAGS.trace_page_promotions.to_value() {
        print_isolate(Heap::isolate(heap) as *mut rt::c_void, c"[Page Promotion] %p: collector=mc, move: %d, live bytes = %zu, promotion threshold = %zu, allocated labs size = %zu, quarantined=%d\n".as_ptr(), rt::va!(p, should_move_page as i32, live_bytes, new_space_page_evacuation_threshold(), MutablePage::allocated_lab_size(p as *const MutablePage), BasePage::is_quarantined(p as *const BasePage) as i32));
    }
    should_move_page
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn trace_evacuation(
    isolate: *mut Isolate,
    pages_count: usize,
    wanted_num_tasks: usize,
    live_bytes: usize,
    aborted_pages: usize,
) {
    // DCHECK(v8_flags.trace_evacuation);
    print_isolate(isolate as *mut rt::c_void, c"%8.0f ms: evacuation-summary: parallel=%s pages=%zu wanted_tasks=%zu cores=%d live_bytes=%ld compaction_speed=%.f aborted=%zu\n".as_ptr(), rt::va!(Isolate::time_millis_since_init(isolate), if V8_FLAGS.parallel_compaction.to_value() { c"yes".as_ptr() } else { c"no".as_ptr() }, pages_count, wanted_num_tasks, Platform::number_of_worker_threads(V8::get_current_platform()).wrapping_add(1), live_bytes, optional::<f64>::value_or_move_f64(&mut GCTracer::compaction_speed_in_bytes_per_millisecond(Heap::tracer(Isolate::heap_mut(isolate))), &mut 0), aborted_pages));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrecisePagePinningVisitor {
    pub base: RootVisitor,
    pub collector: *mut MarkCompactCollector,
    pub should_pin_in_shared_space: bool,
}

impl PrecisePagePinningVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RootVisitor::destroy(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn new(collector: *mut MarkCompactCollector) -> Self {
        let mut this = Self {
            base: RootVisitor::new(),
            collector,
            should_pin_in_shared_space: Isolate::is_shared_space_isolate(Heap::isolate(
                MarkCompactCollector::heap_mut(collector),
            )),
        };
        this.base.vptr = rt::table!(PRECISE_PAGE_PINNING_VISITOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_root_pointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        Self::handle_pointer(this, p);
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.base.lt(end.base) {
            Self::handle_pointer(this, p);
            SlotBase::inc::<{ SLOT_DATA_SIZE_USIZE }>(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn handle_pointer(this: *mut Self, p: FullObjectSlot) {
        let object = p.deref();
        if !object.base.is_heap_object_strong() {
            return;
        }
        let chunk = MemoryChunk::from_heap_object_heap_object(cast::<HeapObject, Object, _, _>(object));
        // Large objects and read only objects are not evacuated and thus don't
        // need to be pinned.
        if MemoryChunk::in_read_only_space(chunk) {
            return;
        }
        let page = sbx_cast_ptr::<MutablePage, BasePage, CastTraitsMutablePage>(MemoryChunk::metadata(chunk));
        if BasePage::is_large(page as *const BasePage) {
            // Large objects and read only objects are not evacuated and thus don't
            // need to be pinned.
            return;
        }
        if !(*this).should_pin_in_shared_space && BasePage::is_writable_shared(page as *const BasePage) {
            return;
        }
        if matches!(BasePage::owner_identity(page as *const BasePage), AllocationSpace::NEW_SPACE) {
            // Young gen pages are not considered evacuation candidates. Pinning is
            // done by marking them as quarantined and promoting the page as is.
            // DCHECK(v8_flags.minor_ms ? chunk->IsToPage() : chunk->IsFromPage());
            if BasePage::is_quarantined(page as *const BasePage) {
                return;
            }
            BasePage::set_is_quarantined(page as *mut BasePage, true);
            return;
        }
        if !BasePage::is_evacuation_candidate(page as *const BasePage) {
            return;
        }
        MarkCompactCollector::report_aborted_evacuation_candidate_due_to_flags(
            (*this).collector,
            sbx_cast_ptr::<NormalPage, MutablePage, CastTraitsNormalPage>(page),
        );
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
            destroy: PrecisePagePinningVisitor::destroy,
            delete: |p0| unsafe {
                PrecisePagePinningVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                PrecisePagePinningVisitor::visit_root_pointers(
                    p0,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                PrecisePagePinningVisitor::visit_root_pointer(p0, Root::from_raw(p1), p2, rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::visit_compressed_root_pointers(
                    p0 as *mut RootVisitor,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0 as *mut RootVisitor, SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        },
    },));

impl MarkCompactCollector {
    pub unsafe fn pin_precise_roots_if_needed(this: *mut Self) {
        if !Heap::should_use_precise_pinning_for_major_gc((*this).heap) {
            return;
        }
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_PIN_PAGES);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_PIN_PAGES);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::MC_EVACUATE_PIN_PAGES,
            ThreadKind::Main,
        ));
        let isolate = Heap::isolate((*this).heap);
        let mut root_visitor = PrecisePagePinningVisitor::new(this);
        // Mark the heap roots including global variables, stack variables,
        // etc., and all objects reachable from them.
        Heap::iterate_roots_for_precise_pinning((*this).heap, &raw mut root_visitor as *mut RootVisitor);
        if Isolate::is_shared_space_isolate(isolate) {
            let mut client_root_visitor = ClientRootVisitor::new(&raw mut root_visitor as *mut RootVisitor);
            GlobalSafepoint::iterate_client_isolates(Isolate::global_safepoint(isolate), {
                let client_root_visitor = &raw mut client_root_visitor;
                move |client: *mut Isolate| {
                    Heap::iterate_roots_for_precise_pinning(
                        Isolate::heap_mut(client),
                        client_root_visitor as *mut RootVisitor,
                    );
                }
            });
        }
    }

    pub unsafe fn evacuate_pages_in_parallel(this: *mut Self) {
        rt::scoped!(VectorParallelWorkItem, evacuation_items = VectorParallelWorkItem::new());
        let mut live_bytes: isize = 0;
        Self::pin_precise_roots_if_needed(this);
        let force_page_promotion = Heap::is_gc_with_stack((*this).heap) && !V8_FLAGS.compact_with_stack.to_value();
        for page in rt::values(
            vector::begin_mut(&raw mut (*this).new_space_evacuation_pages).__i,
            vector::end_mut(&raw mut (*this).new_space_evacuation_pages).__i,
        ) {
            let live_bytes_on_page = MutablePage::live_bytes(page as *const MutablePage) as isize;
            rt::dcheck!(0 < live_bytes_on_page);
            let memory_reduction_mode: MemoryReductionMode = if Heap::should_reduce_memory((*this).heap) {
                MemoryReductionMode::ShouldReduceMemory
            } else {
                MemoryReductionMode::None
            };
            if should_move_page(page, live_bytes_on_page, memory_reduction_mode) || force_page_promotion {
                EvacuateNewToOldSpacePageVisitor::move_(page);
                rt::dcheck!(
                    Heap::old_space((*this).heap) as *mut Space == MutablePage::owner(page as *const MutablePage)
                );
                // The move added page->allocated_bytes to the old space, but we are
                // going to sweep the page and add page->live_byte_count.
                PagedSpaceBase::decrease_allocated_bytes(
                    Heap::old_space((*this).heap) as *mut PagedSpaceBase,
                    BasePage::allocated_bytes(page as *const BasePage),
                    page,
                );
            }
        }
        let mut begin = raw_hash_set_2::begin_mut::<*mut NormalPage>(
            &raw mut (*this).aborted_evacuation_candidates_due_to_running_code.base,
        );
        let end = raw_hash_set_2::end_mut::<*mut NormalPage>(
            &raw mut (*this).aborted_evacuation_candidates_due_to_running_code.base,
        );
        while ne(&raw const begin, &raw const end) {
            let page = *raw_hash_set_iterator::deref::<*const *mut NormalPage>(&raw const begin);
            Self::report_aborted_evacuation_candidate_due_to_flags(this, page);
            raw_hash_set_iterator::inc(&raw mut begin);
        }
        if Heap::is_gc_with_stack((*this).heap) && !V8_FLAGS.compact_with_stack.to_value() {
            for page in rt::values(
                vector::begin_mut(&raw mut (*this).old_space_evacuation_pages).__i,
                vector::end_mut(&raw mut (*this).old_space_evacuation_pages).__i,
            ) {
                Self::report_aborted_evacuation_candidate_due_to_flags(this, page);
            }
        }
        if V8_FLAGS.stress_compaction.to_value() || V8_FLAGS.stress_compaction_random.to_value() {
            // Stress aborting of evacuation by aborting ~5% of evacuation candidates
            // when stress testing.
            let maybe_abort_page = move |page: *mut NormalPage| {
                let fraction: f64 = 0.05;
                if RandomNumberGenerator::next_double(Isolate::fuzzer_rng(Heap::isolate((*this).heap))) < fraction {
                    Self::report_aborted_evacuation_candidate_due_to_flags(this, page);
                }
            };
            for page in rt::values(
                vector::begin_mut(&raw mut (*this).old_space_evacuation_pages).__i,
                vector::end_mut(&raw mut (*this).old_space_evacuation_pages).__i,
            ) {
                maybe_abort_page(page);
            }
            if V8_FLAGS.page_promotion_on_evacuation_failure.to_value() {
                for page in rt::values(
                    vector::begin_mut(&raw mut (*this).new_space_evacuation_pages).__i,
                    vector::end_mut(&raw mut (*this).new_space_evacuation_pages).__i,
                ) {
                    if !BasePage::will_be_promoted(page as *const BasePage) {
                        maybe_abort_page(page);
                    }
                }
            }
        }
        for page in rt::values(
            vector::begin_mut(&raw mut (*this).new_space_evacuation_pages).__i,
            vector::end_mut(&raw mut (*this).new_space_evacuation_pages).__i,
        ) {
            if BasePage::evacuation_was_aborted(page as *const BasePage) {
                continue;
            }
            live_bytes = live_bytes.wrapping_add(MutablePage::live_bytes(page as *const MutablePage) as isize);
            VectorParallelWorkItem::emplace_back_with_2_args::<
                ParallelWorkItem,
                *mut *mut NormalPage,
                ParallelWorkItem,
                *mut NormalPage,
            >(&raw mut evacuation_items, ParallelWorkItem::new(), page);
        }
        for page in rt::values(
            vector::begin_mut(&raw mut (*this).old_space_evacuation_pages).__i,
            vector::end_mut(&raw mut (*this).old_space_evacuation_pages).__i,
        ) {
            if BasePage::evacuation_was_aborted(page as *const BasePage) {
                continue;
            }
            live_bytes = live_bytes.wrapping_add(MutablePage::live_bytes(page as *const MutablePage) as isize);
            VectorParallelWorkItem::emplace_back_with_2_args::<
                ParallelWorkItem,
                *mut *mut NormalPage,
                ParallelWorkItem,
                *mut NormalPage,
            >(&raw mut evacuation_items, ParallelWorkItem::new(), page);
        }
        // Promote young generation large objects.
        let new_lo_space = Heap::new_lo_space((*this).heap);
        if !new_lo_space.is_null() {
            let mut it = LargeObjectSpace::begin_mut(new_lo_space as *mut LargeObjectSpace);
            while it.ne(LargeObjectSpace::end_mut(new_lo_space as *mut LargeObjectSpace)) {
                let current = LargePageIterator::deref(&mut LargePageIterator::post_inc(&raw mut it, 0));
                let object = LargePage::get_object(current);
                // The black-allocated flag was already cleared in sweep_large_space().
                // DCHECK_IMPLIES(v8_flags.black_allocated_pages, !TrustedHeapLayout::in_black_allocated_page(object));
                if (*(*this).marking_state).base.is_marked(object) {
                    OldLargeObjectSpace::promote_new_large_object(Heap::lo_space((*this).heap), current);
                    BasePage::set_will_be_promoted(current as *mut BasePage, true);
                    vector::push_back_copy(&raw mut (*this).promoted_large_pages, current);
                    VectorParallelWorkItem::emplace_back_with_2_args::<
                        ParallelWorkItem,
                        *mut *mut LargePage,
                        ParallelWorkItem,
                        *mut LargePage,
                    >(&raw mut evacuation_items, ParallelWorkItem::new(), current);
                }
            }
            LargeObjectSpace::set_objects_size(new_lo_space as *mut LargeObjectSpace, 0);
        }
        let pages_count = VectorParallelWorkItem::size(&raw const evacuation_items);
        let mut wanted_num_tasks: usize = 0;
        if !VectorParallelWorkItem::empty(&raw const evacuation_items) {
            wanted_num_tasks = create_and_execute_evacuation_tasks(
                (*this).heap,
                this,
                &mut rt::scoped(VectorParallelWorkItem::new_move(&raw mut evacuation_items)).0,
            );
        }
        let aborted_pages = Self::post_process_aborted_evacuation_candidates(this);
        if V8_FLAGS.trace_evacuation.to_value() {
            trace_evacuation(
                Heap::isolate((*this).heap),
                pages_count,
                wanted_num_tasks,
                live_bytes as usize,
                aborted_pages,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuationWeakObjectRetainer {
    pub base: WeakObjectRetainer,
}

impl EvacuationWeakObjectRetainer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: WeakObjectRetainer::new() };
        this.base.vptr = rt::table!(EVACUATION_WEAK_OBJECT_RETAINER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WeakObjectRetainer::destroy(this as *mut WeakObjectRetainer); }

    #[inline]
    pub unsafe fn retain_as(this: *mut Self, object: TaggedObject) -> TaggedObject {
        if object.base.is_heap_object_strong() {
            let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(object);
            let map_word = HeapObject::map_word(heap_object.arrow(), RELAXED_LOAD);
            if map_word.is_forwarding_address() {
                return TaggedObject::from_tagged_impl(map_word.to_forwarding_address(heap_object).base);
            }
        }
        object
    }

    #[inline]
    pub unsafe fn should_record_slots(this: *const Self) -> bool {
        // We are already in evacuation. All slots should already be recorded.
        false
    }

    #[inline]
    pub unsafe fn record_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: CompressedObjectSlot,
        object: TaggedHeapObject,
    ) {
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
            destroy: EvacuationWeakObjectRetainer::destroy,
            delete: |p0| unsafe {
                EvacuationWeakObjectRetainer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            retain_as: |p0, p1| unsafe { EvacuationWeakObjectRetainer::retain_as(p0, rt::same_bytes(p1)) },
            should_record_slots: EvacuationWeakObjectRetainer::should_record_slots,
            record_slot: |p0, p1, p2, p3| unsafe {
                EvacuationWeakObjectRetainer::record_slot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
        },
    },));

impl MarkCompactCollector {
    pub unsafe fn evacuate(this: *mut Self) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::MC_EVACUATE,
            ThreadKind::Main,
        ));
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_PROLOGUE);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_PROLOGUE);
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_EVACUATE_PROLOGUE,
                ThreadKind::Main,
            ));
            Self::evacuate_prologue(this);
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_COPY);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_COPY);
            let _gc_tracer_scope_3 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_EVACUATE_COPY,
                ThreadKind::Main,
            ));
            Self::evacuate_pages_in_parallel(this);
        }
        Self::update_pointers_after_evacuation(this);
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_EPILOGUE);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_EPILOGUE);
            let _gc_tracer_scope_4 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_EVACUATE_EPILOGUE,
                ThreadKind::Main,
            ));
            Self::evacuate_epilogue(this);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdatingItem {
    pub vptr: *const rt::Table,
    pub base: ParallelWorkItem,
}

impl UpdatingItem {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(UPDATING_ITEM_VTABLE), base: ParallelWorkItem::new() } }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const UpdatingItemVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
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
        destroy: UpdatingItem::destroy,
        delete: |p0| unsafe {
            UpdatingItem::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        process: |p0| rt::pure_virtual(),
    },
},));

rt::forward!(UpdatingItem as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointersUpdatingJob {
    pub base: JobTask,
    pub collector: *mut MarkCompactCollector,
    pub updating_items: VectorUpdatingItem,
    pub remaining_updating_items: atomic<usize, AtomicBaseTrue<usize>>,
    pub generator: IndexGenerator,
    pub tracer: *mut GCTracer,
    pub trace_id: usize,
}

impl PointersUpdatingJob {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const PointersUpdatingJobVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(POINTERS_UPDATING_JOB_VTABLE);
        IndexGenerator::destroy(&raw mut (*this).generator);
        VectorUpdatingItem::destroy_2(&raw mut (*this).updating_items);
        JobTask::destroy(this as *mut JobTask);
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(PointersUpdatingJob as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl PointersUpdatingJob {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        collector: *mut MarkCompactCollector,
        updating_items: *mut VectorUpdatingItem,
    ) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr = rt::table!(POINTERS_UPDATING_JOB_VTABLE);
        (*this).collector = collector;
        (*this).updating_items = VectorUpdatingItem::new_move(updating_items);
        (*this).remaining_updating_items =
            atomic::from_value(VectorUpdatingItem::size(&raw const (*this).updating_items));
        IndexGenerator::construct(
            &raw mut (*this).generator,
            VectorUpdatingItem::size(&raw const (*this).updating_items),
        );
        (*this).tracer = Heap::tracer(Isolate::heap_mut(isolate));
        (*this).trace_id = this as usize ^ GCTracer::current_epoch((*this).tracer) as usize;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope =
            rt::scoped(SetCurrentIsolateScope::new(Heap::isolate(MarkCompactCollector::heap_mut((*this).collector))));
        if JobDelegate::is_joining_thread(delegate) {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_UPDATE_POINTERS_PARALLEL);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_UPDATE_POINTERS_PARALLEL);
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                (*this).tracer,
                ScopeId::MC_EVACUATE_UPDATE_POINTERS_PARALLEL,
                ThreadKind::Main,
            ));
            Self::update_pointers(this, delegate);
        } else {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                (*this).tracer,
                ScopeId::MC_BACKGROUND_EVACUATE_UPDATE_POINTERS,
                ThreadKind::Background,
            ));
            Self::update_pointers(this, delegate);
        }
    }

    #[inline]
    pub unsafe fn update_pointers(this: *mut Self, delegate: *mut JobDelegate) {
        while __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
            &raw const (*this).remaining_updating_items.base.base,
            MEMORY_ORDER_RELAXED,
        ) > 0
        {
            let mut index = IndexGenerator::get_next(&raw mut (*this).generator);
            if !index.to_bool() {
                return;
            }
            let mut i = *optional::deref_mut(&raw mut index);
            while i < VectorUpdatingItem::size(&raw const (*this).updating_items) {
                let work_item = VectorUpdatingItem::index_mut(&raw mut (*this).updating_items, i);
                if !ParallelWorkItem::try_acquire(&raw mut (*(*work_item).arrow()).base) {
                    break;
                }
                RememberedSetUpdatingItem::process((*work_item).arrow() as *mut RememberedSetUpdatingItem);
                if AtomicBaseTrue::fetch_sub(&raw mut (*this).remaining_updating_items.base, 1, MEMORY_ORDER_RELAXED)
                    <= 1
                {
                    return;
                }
                i += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        let items = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
            &raw const (*this).remaining_updating_items.base.base,
            MEMORY_ORDER_RELAXED,
        );
        if !V8_FLAGS.parallel_pointer_update.to_value()
            || !MarkCompactCollector::use_background_threads_in_cycle((*this).collector)
        {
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
            destroy: PointersUpdatingJob::destroy,
            delete: |p0| unsafe {
                PointersUpdatingJob::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: PointersUpdatingJob::run,
            get_max_concurrency: PointersUpdatingJob::get_max_concurrency,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSetUpdatingItem {
    pub base: UpdatingItem,
    pub heap: *mut Heap,
    pub marking_state: *mut NonAtomicMarkingState,
    pub page: *mut MutablePage,
    pub record_old_to_shared_slots: bool,
}

impl RememberedSetUpdatingItem {
    #[inline]
    pub unsafe fn new(heap: *mut Heap, page: *mut MutablePage) -> Self {
        let mut this = Self {
            base: UpdatingItem::new(),
            heap,
            marking_state: ptr::null_mut(),
            page: ptr::null_mut(),
            record_old_to_shared_slots: false,
        };
        this.base.vptr = rt::table!(REMEMBERED_SET_UPDATING_ITEM_VTABLE);
        this.marking_state = Heap::non_atomic_marking_state(this.heap);
        this.page = page;
        this.record_old_to_shared_slots =
            Isolate::has_shared_space(Heap::isolate(heap)) && !BasePage::is_writable_shared(page as *const BasePage);
        this
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const RememberedSetUpdatingItemVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UpdatingItem::destroy(this as *mut UpdatingItem); }

    #[inline]
    pub unsafe fn process(this: *mut Self) {
        Self::update_untyped_pointers(this);
        Self::update_typed_pointers(this);
    }

    #[inline]
    pub unsafe fn check_slot_for_old_to_shared_untyped(
        this: *mut Self,
        cage_base: PtrComprCageBase,
        page: *mut MutablePage,
        slot: CompressedMaybeObjectSlot,
    ) {
        let mut heap_object = TaggedHeapObject::new();
        if !slot.load_with_cage_base(cage_base).base.get_heap_object_with_result_weak(&raw mut heap_object) {
            return;
        }
        if HeapLayout::in_writable_shared_space(heap_object) {
            RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
                { AccessMode::NON_ATOMIC as i32 },
                { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                0,
            >(page, BasePage::offset(page as *const BasePage, slot.base.address()));
        }
    }

    #[inline]
    pub unsafe fn check_slot_for_old_to_shared_typed(
        this: *mut Self,
        page: *mut MutablePage,
        slot_type: SlotType,
        addr: usize,
        jit_allocation: *mut WritableJitAllocation,
    ) {
        let heap_object =
            UpdateTypedSlotHelper::get_target_object(BasePage::heap(page as *const BasePage), slot_type, addr);
        if HeapLayout::in_writable_shared_space(heap_object) {
            let offset = BasePage::offset(page as *const BasePage, addr);
            rt::dcheck!(offset < TypedSlots::MAX_OFFSET as usize);
            RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert_typed(page, slot_type, offset as u32);
        }
    }

    #[inline]
    pub unsafe fn check_and_update_old_to_new_slot<TSlot: Copy>(
        this: *mut Self,
        slot: TSlot,
        cage_base: PtrComprCageBase,
    ) where
        TSlot: Deref
            + RelaxedLoad
            + RelaxedStore<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>,
    {
        let mut heap_object = TaggedHeapObject::new();
        if !<TSlot as Deref>::deref(slot).base.get_heap_object_with_result_weak(&raw mut heap_object) {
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
        //     !marking_state->IsMarked(heap_object) || MemoryChunk::from_heap_object(heap_object) ->metadata()
        //     ->evacuation_was_aborted());
        update_slot(cage_base, slot);
    }

    #[inline]
    pub unsafe fn update_untyped_old_to_new_pointers<const OLD_TO_NEW_TYPE: u32>(this: *mut Self) {
        if MutablePage::slot_set_non_atomic::<OLD_TO_NEW_TYPE>((*this).page).is_null() {
            return;
        }
        let cage_base = PtrComprCageBase::from_isolate(Heap::isolate((*this).heap));
        // Marking bits are cleared already when the page is already swept. This
        // is fine since in that case the sweeper has already removed dead invalid
        // objects as well.
        RememberedSet::<OLD_TO_NEW_TYPE>::iterate(
            (*this).page,
            move |slot: CompressedMaybeObjectSlot| -> SlotCallbackResult {
                Self::check_and_update_old_to_new_slot(this, slot, cage_base);
                // A new space string might have been promoted into the shared heap
                // during GC.
                if (*this).record_old_to_shared_slots {
                    Self::check_slot_for_old_to_shared_untyped(this, cage_base, (*this).page, slot);
                }
                // Always keep slot since all slots are dropped at once after
                // iteration.
                SlotCallbackResult::KEEP_SLOT
            },
            EmptyBucketMode::KEEP_EMPTY_BUCKETS,
        );
        // Full GCs will empty new space, so [old_to_new_type] is empty.
        MutablePage::release_slot_set((*this).page, RememberedSetType::from_raw(OLD_TO_NEW_TYPE));
    }

    #[inline]
    pub unsafe fn update_untyped_pointers(this: *mut Self) {
        Self::update_untyped_old_to_new_pointers::<{ RememberedSetType::OLD_TO_NEW as u32 }>(this);
        Self::update_untyped_old_to_new_pointers::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>(this);
        Self::update_untyped_old_to_old_pointers(this);
        Self::update_untyped_trusted_to_code_pointers(this);
        Self::update_untyped_trusted_to_trusted_pointers(this);
    }

    #[inline]
    pub unsafe fn update_untyped_old_to_old_pointers(this: *mut Self) {
        if MutablePage::slot_set_non_atomic::<{ RememberedSetType::OLD_TO_OLD as u32 }>((*this).page).is_null() {
            return;
        }
        let cage_base = PtrComprCageBase::from_isolate(Heap::isolate((*this).heap));
        if BasePage::is_executable((*this).page as *const BasePage) {
            // When updating pointer in an InstructionStream (in particular, the
            // pointer to relocation info), we need to use WriteProtectedSlots that
            // ensure that the code page is unlocked.
            rt::object!(
                jit_page = WritableJitPage::construct(
                    BasePage::area_start((*this).page as *const BasePage),
                    BasePage::area_size((*this).page as *const BasePage)
                )
            );
            RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::iterate(
                (*this).page,
                move |slot: CompressedMaybeObjectSlot| -> SlotCallbackResult {
                    let mut jit_allocation = rt::room!(WritableJitAllocation);
                    WritableJitPage::lookup_allocation_containing(
                        &raw mut jit_allocation,
                        jit_page,
                        slot.base.address(),
                    );
                    let _jit_allocation = rt::guard(&raw mut jit_allocation);
                    update_slot_compressed_object_slot(
                        cage_base,
                        WriteProtectedSlot::new(&raw mut jit_allocation, slot.base.address()),
                    );
                    // Always keep slot since all slots are dropped at once after
                    // iteration.
                    SlotCallbackResult::KEEP_SLOT
                },
                EmptyBucketMode::KEEP_EMPTY_BUCKETS,
            );
        } else {
            RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::iterate(
                (*this).page,
                move |slot: CompressedMaybeObjectSlot| -> SlotCallbackResult {
                    update_slot(cage_base, slot);
                    // A string might have been promoted into the shared heap during
                    // GC.
                    if (*this).record_old_to_shared_slots {
                        Self::check_slot_for_old_to_shared_untyped(this, cage_base, (*this).page, slot);
                    }
                    // Always keep slot since all slots are dropped at once after
                    // iteration.
                    SlotCallbackResult::KEEP_SLOT
                },
                EmptyBucketMode::KEEP_EMPTY_BUCKETS,
            );
        }
        MutablePage::release_slot_set((*this).page, RememberedSetType::OLD_TO_OLD);
    }

    #[inline]
    pub unsafe fn update_untyped_trusted_to_code_pointers(this: *mut Self) {
        if MutablePage::slot_set_non_atomic::<{ RememberedSetType::TRUSTED_TO_CODE as u32 }>((*this).page).is_null() {
            return;
        }
        // When the sandbox is enabled, we must not process the TRUSTED_TO_CODE
        // remembered set on any chunk that is located inside the sandbox (in which
        // case the set should be unused). This is because an attacker could either
        // directly modify the TRUSTED_TO_CODE set on such a chunk, or trick the GC
        // into populating it with invalid pointers, both of which may lead to
        // memory corruption inside the (trusted) code space here.
        sbxcheck!(
            outside_sandbox(BasePage::chunk_address((*this).page as *const BasePage)),
            c"OutsideSandbox(page_->ChunkAddress())"
        );
        let cage_base = PtrComprCageBase::from_isolate(Heap::isolate((*this).heap));
        let code_cage_base = PtrComprCageBase::new(Isolate::code_cage_base(Heap::isolate((*this).heap)));
        RememberedSet::<{ RememberedSetType::TRUSTED_TO_CODE as u32 }>::iterate(
            (*this).page,
            {
                let isolate = IsolateForSandbox::new(Heap::isolate((*this).heap));
                move |slot: CompressedMaybeObjectSlot| -> SlotCallbackResult {
                    // DCHECK(IsCode(HeapObject::FromAddress(slot.address() - Code::INSTRUCTION_STREAM_OFFSET)));
                    update_strong_code_slot(
                        isolate,
                        cage_base,
                        code_cage_base,
                        InstructionStreamSlot::new(slot.base.address()),
                    );
                    // Always keep slot since all slots are dropped at once after
                    // iteration.
                    SlotCallbackResult::KEEP_SLOT
                }
            },
            EmptyBucketMode::FREE_EMPTY_BUCKETS,
        );
        MutablePage::release_slot_set((*this).page, RememberedSetType::TRUSTED_TO_CODE);
    }

    #[inline]
    pub unsafe fn update_untyped_trusted_to_trusted_pointers(this: *mut Self) {
        if MutablePage::slot_set_non_atomic::<{ RememberedSetType::TRUSTED_TO_TRUSTED as u32 }>((*this).page).is_null()
        {
            return;
        }
        // When the sandbox is enabled, we must not process the TRUSTED_TO_TRUSTED
        // remembered set on any chunk that is located inside the sandbox (in which
        // case the set should be unused). This is because an attacker could either
        // directly modify the TRUSTED_TO_TRUSTED set on such a chunk, or trick the
        // GC into populating it with invalid pointers, both of which may lead to
        // memory corruption inside the trusted space here.
        sbxcheck!(
            outside_sandbox(BasePage::chunk_address((*this).page as *const BasePage)),
            c"OutsideSandbox(page_->ChunkAddress())"
        );
        // TODO(saelo) we can probably drop all the cage_bases here once we no
        // longer need to pass them into our slot implementations.
        let unused_cage_base = PtrComprCageBase::new(NULL_ADDRESS);
        if BasePage::is_executable((*this).page as *const BasePage) {
            // When updating the InstructionStream -> Code pointer, we need to use
            // WriteProtectedSlots that ensure that the code page is unlocked.
            rt::object!(
                jit_page = WritableJitPage::construct(
                    BasePage::area_start((*this).page as *const BasePage),
                    BasePage::area_size((*this).page as *const BasePage)
                )
            );
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_TRUSTED as u32 }>::iterate(
                (*this).page,
                move |slot: CompressedMaybeObjectSlot| -> SlotCallbackResult {
                    let mut jit_allocation = rt::room!(WritableJitAllocation);
                    WritableJitPage::lookup_allocation_containing(
                        &raw mut jit_allocation,
                        jit_page,
                        slot.base.address(),
                    );
                    let _jit_allocation = rt::guard(&raw mut jit_allocation);
                    update_strong_slot(
                        unused_cage_base,
                        WriteProtectedSlot::<ProtectedPointerSlot>::new(&raw mut jit_allocation, slot.base.address()),
                    );
                    // Always keep slot since all slots are dropped at once after
                    // iteration.
                    SlotCallbackResult::KEEP_SLOT
                },
                EmptyBucketMode::FREE_EMPTY_BUCKETS,
            );
        } else {
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_TRUSTED as u32 }>::iterate(
                (*this).page,
                move |slot: CompressedMaybeObjectSlot| -> SlotCallbackResult {
                    update_slot_protected_maybe_object_slot(
                        unused_cage_base,
                        ProtectedMaybeObjectSlot::with_ptr(slot.base.address()),
                    );
                    // Always keep slot since all slots are dropped at once after
                    // iteration.
                    SlotCallbackResult::KEEP_SLOT
                },
                EmptyBucketMode::FREE_EMPTY_BUCKETS,
            );
        }
        MutablePage::release_slot_set((*this).page, RememberedSetType::TRUSTED_TO_TRUSTED);
    }

    #[inline]
    pub unsafe fn update_typed_pointers(this: *mut Self) {
        if !BasePage::is_executable((*this).page as *const BasePage) {
            // DCHECK_NULL((page->typed_slot_set<OLD_TO_NEW>()));
            // DCHECK_NULL((page->typed_slot_set<OLD_TO_OLD>()));
            return;
        }
        rt::object!(
            WritableJitPage,
            jit_page = ThreadIsolation::lookup_writable_jit_page(
                BasePage::area_start((*this).page as *const BasePage),
                BasePage::area_size((*this).page as *const BasePage)
            )
        );
        Self::update_typed_old_to_new_pointers(this, jit_page);
        Self::update_typed_old_to_old_pointers(this, jit_page);
    }

    #[inline]
    pub unsafe fn update_typed_old_to_new_pointers(this: *mut Self, jit_page: *mut WritableJitPage) {
        if MutablePage::typed_slot_set_non_atomic::<{ RememberedSetType::OLD_TO_NEW as u32 }>((*this).page).is_null() {
            return;
        }
        let cage_base = PtrComprCageBase::from_isolate(Heap::isolate((*this).heap));
        let check_and_update_old_to_new_slot_fn = move |slot: FullMaybeObjectSlot| -> SlotCallbackResult {
            Self::check_and_update_old_to_new_slot(this, slot, cage_base);
            SlotCallbackResult::KEEP_SLOT
        };
        RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::iterate_typed(
            (*this).page,
            move |slot_type: SlotType, slot: usize| -> SlotCallbackResult {
                let mut jit_allocation = rt::room!(WritableJitAllocation);
                WritableJitPage::lookup_allocation_containing(&raw mut jit_allocation, jit_page, slot);
                let _jit_allocation = rt::guard(&raw mut jit_allocation);
                UpdateTypedSlotHelper::update_typed_slot(
                    &raw mut jit_allocation,
                    (*this).heap,
                    slot_type,
                    slot,
                    check_and_update_old_to_new_slot_fn,
                );
                // A new space string might have been promoted into the shared heap
                // during GC.
                if (*this).record_old_to_shared_slots {
                    Self::check_slot_for_old_to_shared_typed(
                        this,
                        (*this).page,
                        slot_type,
                        slot,
                        &raw mut jit_allocation,
                    );
                }
                // Always keep slot since all slots are dropped at once after
                // iteration.
                SlotCallbackResult::KEEP_SLOT
            },
        );
        // Full GCs will empty new space, so OLD_TO_NEW is empty.
        MutablePage::release_typed_slot_set((*this).page, RememberedSetType::OLD_TO_NEW);
        // OLD_TO_NEW_BACKGROUND typed slots set should always be empty.
        // DCHECK_NULL(page->typed_slot_set<OLD_TO_NEW_BACKGROUND>());
    }

    #[inline]
    pub unsafe fn update_typed_old_to_old_pointers(this: *mut Self, jit_page: *mut WritableJitPage) {
        if MutablePage::typed_slot_set_non_atomic::<{ RememberedSetType::OLD_TO_OLD as u32 }>((*this).page).is_null() {
            return;
        }
        let cage_base = PtrComprCageBase::from_isolate(Heap::isolate((*this).heap));
        RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::iterate_typed(
            (*this).page,
            move |slot_type: SlotType, slot: usize| -> SlotCallbackResult {
                // Using update_strong_slot is OK here, because there are no weak
                // typed slots.
                let mut jit_allocation = rt::room!(WritableJitAllocation);
                WritableJitPage::lookup_allocation_containing(&raw mut jit_allocation, jit_page, slot);
                let _jit_allocation = rt::guard(&raw mut jit_allocation);
                let result = UpdateTypedSlotHelper::update_typed_slot(
                    &raw mut jit_allocation,
                    (*this).heap,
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
                if (*this).record_old_to_shared_slots {
                    Self::check_slot_for_old_to_shared_typed(
                        this,
                        (*this).page,
                        slot_type,
                        slot,
                        &raw mut jit_allocation,
                    );
                }
                result
            },
        );
        MutablePage::release_typed_slot_set((*this).page, RememberedSetType::OLD_TO_OLD);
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
            destroy: RememberedSetUpdatingItem::destroy,
            delete: |p0| unsafe {
                RememberedSetUpdatingItem::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            process: RememberedSetUpdatingItem::process,
        },
    },));

rt::forward!(RememberedSetUpdatingItem as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

pub trait Deref: Sized {
    unsafe fn deref(
        this: Self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;
}

pub unsafe fn collect_remembered_set_updating_items<IterateableSpace: Copy, T: Copy, U: Copy>(
    items: *mut VectorUpdatingItem,
    space: *mut IterateableSpace,
) where
    T: Begin<U> + End<U>,
    U: NextPage<*mut U>,
{
    let mut begin = <T as Begin<U>>::begin(space as *mut T);
    let end = <T as End<U>>::end(space as *mut T);
    while begin.ne(end) {
        'next: {
            let page = PageIteratorImpl::deref(&raw mut begin) as *mut MutablePage;
            // No need to update pointers on evacuation candidates. Evacuated pages will
            // be released after this phase.
            if BasePage::is_evacuation_candidate(page as *const BasePage)
                && !BasePage::evacuation_was_aborted(page as *const BasePage)
            {
                break 'next;
            }
            if MutablePage::contains_any_slots(page) {
                VectorUpdatingItem::emplace_back_remembered_set_updating_item(
                    items,
                    &mut rt::scoped(make_unique::<
                        _,
                        unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>,
                    >(RememberedSetUpdatingItem::new(
                        BaseSpace::heap(space as *const BaseSpace),
                        page,
                    )))
                    .0,
                );
            }
        }
        PageIteratorImpl::<U, *mut U>::inc(&raw mut begin);
    }
}

impl MarkCompactCollector {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn update_pointers_after_evacuation(this: *mut Self) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_UPDATE_POINTERS);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_UPDATE_POINTERS);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::MC_EVACUATE_UPDATE_POINTERS,
            ThreadKind::Main,
        ));
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_UPDATE_POINTERS_TO_NEW_ROOTS);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_UPDATE_POINTERS_TO_NEW_ROOTS);
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_EVACUATE_UPDATE_POINTERS_TO_NEW_ROOTS,
                ThreadKind::Main,
            ));
            // The external string table is updated at the end.
            let mut updating_visitor = PointersUpdatingVisitor::new((*this).heap);
            Heap::iterate_roots_including_clients(
                (*this).heap,
                &raw mut updating_visitor.base_root_visitor,
                EnumSet::<SkipRoot, i32> { bits: 769, _of: PhantomData },
            );
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_UPDATE_POINTERS_CLIENT_HEAPS);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_UPDATE_POINTERS_CLIENT_HEAPS);
            let _gc_tracer_scope_3 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_EVACUATE_UPDATE_POINTERS_CLIENT_HEAPS,
                ThreadKind::Main,
            ));
            Self::update_pointers_in_client_heaps(this);
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_UPDATE_POINTERS_SLOTS_MAIN);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_UPDATE_POINTERS_SLOTS_MAIN);
            let _gc_tracer_scope_4 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_EVACUATE_UPDATE_POINTERS_SLOTS_MAIN,
                ThreadKind::Main,
            ));
            rt::scoped!(VectorUpdatingItem, updating_items = VectorUpdatingItem::new());
            collect_remembered_set_updating_items::<_, PagedSpaceBase, _>(
                &raw mut updating_items,
                Heap::old_space((*this).heap),
            );
            collect_remembered_set_updating_items::<_, PagedSpaceBase, _>(
                &raw mut updating_items,
                Heap::code_space((*this).heap),
            );
            if !Heap::shared_space((*this).heap).is_null() {
                collect_remembered_set_updating_items::<_, PagedSpaceBase, _>(
                    &raw mut updating_items,
                    Heap::shared_space((*this).heap),
                );
            }
            collect_remembered_set_updating_items::<_, LargeObjectSpace, _>(
                &raw mut updating_items,
                Heap::lo_space((*this).heap),
            );
            collect_remembered_set_updating_items::<_, LargeObjectSpace, _>(
                &raw mut updating_items,
                Heap::code_lo_space((*this).heap),
            );
            if !Heap::shared_lo_space((*this).heap).is_null() {
                collect_remembered_set_updating_items::<_, LargeObjectSpace, _>(
                    &raw mut updating_items,
                    Heap::shared_lo_space((*this).heap),
                );
            }
            collect_remembered_set_updating_items::<_, PagedSpaceBase, _>(
                &raw mut updating_items,
                Heap::trusted_space((*this).heap),
            );
            collect_remembered_set_updating_items::<_, LargeObjectSpace, _>(
                &raw mut updating_items,
                Heap::trusted_lo_space((*this).heap),
            );
            if !Heap::shared_trusted_space((*this).heap).is_null() {
                collect_remembered_set_updating_items::<_, PagedSpaceBase, _>(
                    &raw mut updating_items,
                    Heap::shared_trusted_space((*this).heap),
                );
            }
            if !Heap::shared_trusted_lo_space((*this).heap).is_null() {
                collect_remembered_set_updating_items::<_, LargeObjectSpace, _>(
                    &raw mut updating_items,
                    Heap::shared_trusted_lo_space((*this).heap),
                );
            }
            for page in rt::values(
                vector::begin_mut(&raw mut (*this).new_space_evacuation_pages).__i,
                vector::end_mut(&raw mut (*this).new_space_evacuation_pages).__i,
            ) {
                if BasePage::evacuation_was_aborted(page as *const BasePage)
                    && MutablePage::contains_any_slots(page as *const MutablePage)
                {
                    VectorUpdatingItem::emplace_back_remembered_set_updating_item(
                        &raw mut updating_items,
                        &mut rt::scoped(make_unique::<
                            _,
                            unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>,
                        >(RememberedSetUpdatingItem::new(
                            (*this).heap,
                            page as *mut MutablePage,
                        )))
                        .0,
                    );
                }
            }
            // Iterating to space may require a valid body descriptor for e.g.
            // WasmStruct which races with updating a slot in Map. Since to space is
            // empty after a full GC, such races can't happen.
            rt::dcheck!(
                Heap::new_space((*this).heap).is_null()
                    || BaseSpace::size(Heap::new_space((*this).heap) as *const BaseSpace) == 0
            );
            rt::scoped!(unique_ptr<PointersUpdatingJob, default_delete<PointersUpdatingJob>>, pointers_updating_job = make_unique_pointers_updating_job(Heap::isolate((*this).heap), this, &raw mut updating_items));
            JobHandle::join(
                rt::scoped(Platform::create_job(
                    V8::get_current_platform(),
                    TaskPriority::UserBlocking,
                    unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(&raw mut pointers_updating_job),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_630_VALUE.p() }),
                ))
                .0
                .arrow(),
            );
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_UPDATE_POINTERS_WEAK);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_UPDATE_POINTERS_WEAK);
            let _gc_tracer_scope_5 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_EVACUATE_UPDATE_POINTERS_WEAK,
                ThreadKind::Main,
            ));
            // Update pointers from external string table.
            ExternalStringTable::update_references(
                &raw mut (*(*this).heap).external_string_table,
                Some(update_reference_in_external_string_table_entry_plain),
            );
            let mut evacuation_object_retainer = EvacuationWeakObjectRetainer::new();
            Heap::process_weak_list_roots((*this).heap, &raw mut evacuation_object_retainer as *mut WeakObjectRetainer);
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EVACUATE_UPDATE_POINTERS_POINTER_TABLES);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EVACUATE_UPDATE_POINTERS_POINTER_TABLES);
            let _gc_tracer_scope_6 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_EVACUATE_UPDATE_POINTERS_POINTER_TABLES,
                ThreadKind::Main,
            ));
            Self::update_pointers_in_pointer_tables(this);
        }
        // Flush the inner_pointer_to_code_cache which may now have stale contents.
        InnerPointerToCodeCache::flush(Isolate::inner_pointer_to_code_cache(Heap::isolate((*this).heap)));
    }

    /// Updates pointers to shared objects from client heaps.
    pub unsafe fn update_pointers_in_client_heaps(this: *mut Self) {
        let isolate = Heap::isolate((*this).heap);
        if !Isolate::is_shared_space_isolate(isolate) {
            return;
        }
        GlobalSafepoint::iterate_client_isolates(Isolate::global_safepoint(isolate), move |client: *mut Isolate| {
            Self::update_pointers_in_client_heap(this, client);
        });
    }

    pub unsafe fn update_pointers_in_client_heap(this: *mut Self, client: *mut Isolate) {
        let cage_base = PtrComprCageBase::from_isolate(client);
        rt::object!(chunk_iterator = MemoryChunkIterator::construct(Isolate::heap_mut(client)));
        while MemoryChunkIterator::has_next(chunk_iterator) {
            let page = MemoryChunkIterator::next(chunk_iterator);
            let slot_count = RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::iterate(
                page,
                move |slot: CompressedMaybeObjectSlot| {
                    update_old_to_shared_slot_compressed_maybe_object_slot(cage_base, slot)
                },
                EmptyBucketMode::FREE_EMPTY_BUCKETS,
            );
            let owner = BasePage::owner_identity(page as *const BasePage);
            if slot_count == 0 || matches!(owner, AllocationSpace::NEW_SPACE | AllocationSpace::NEW_LO_SPACE) {
                MutablePage::release_slot_set(page, RememberedSetType::OLD_TO_SHARED);
            }
            let unused_cage_base = PtrComprCageBase::new(NULL_ADDRESS);
            let protected_slot_count =
                RememberedSet::<{ RememberedSetType::TRUSTED_TO_SHARED_TRUSTED as u32 }>::iterate(
                    page,
                    move |slot: CompressedMaybeObjectSlot| -> SlotCallbackResult {
                        let protected_slot = ProtectedPointerSlot::new(slot.base.address());
                        update_old_to_shared_slot_protected_pointer_slot(unused_cage_base, protected_slot)
                    },
                    EmptyBucketMode::FREE_EMPTY_BUCKETS,
                );
            if protected_slot_count == 0 {
                MutablePage::release_slot_set(page, RememberedSetType::TRUSTED_TO_SHARED_TRUSTED);
            }
            if !BasePage::is_executable(page as *const BasePage) {
                // DCHECK_NULL(page->typed_slot_set<OLD_TO_SHARED>());
                continue;
            }
            rt::object!(
                WritableJitPage,
                jit_page = ThreadIsolation::lookup_writable_jit_page(
                    BasePage::area_start(page as *const BasePage),
                    BasePage::area_size(page as *const BasePage)
                )
            );
            let typed_slot_count = RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::iterate_typed(
                page,
                move |slot_type: SlotType, slot: usize| -> SlotCallbackResult {
                    // Using update_strong_slot is OK here, because there are no weak
                    // typed slots.
                    let cage_base = PtrComprCageBase::from_isolate(Heap::isolate((*this).heap));
                    let mut jit_allocation = rt::room!(WritableJitAllocation);
                    WritableJitPage::lookup_allocation_containing(&raw mut jit_allocation, jit_page, slot);
                    let _jit_allocation = rt::guard(&raw mut jit_allocation);
                    UpdateTypedSlotHelper::update_typed_slot(
                        &raw mut jit_allocation,
                        (*this).heap,
                        slot_type,
                        slot,
                        move |slot: FullMaybeObjectSlot| update_strong_old_to_shared_slot(cage_base, slot),
                    )
                },
            );
            rt::dcheck!(!matches!(owner, AllocationSpace::NEW_SPACE));
            rt::dcheck!(!matches!(owner, AllocationSpace::NEW_LO_SPACE));
            if typed_slot_count == 0 {
                MutablePage::release_typed_slot_set(page, RememberedSetType::OLD_TO_SHARED);
            }
        }
    }

    /// Update pointers in sandbox-related pointer tables.
    pub unsafe fn update_pointers_in_pointer_tables(this: *mut Self) {
        // Process an entry of a pointer table, returning either the relocated object
        // or a null pointer if the object wasn't relocated.
        let process_entry = |content: usize| -> Tagged<ExposedTrustedObject> {
            let heap_obj = cast::<HeapObject, Object, _, TaggedHeapObject>(TaggedObject::with_usize(content));
            let map_word = HeapObject::map_word(heap_obj.arrow(), RELAXED_LOAD);
            if !map_word.is_forwarding_address() {
                return <Tagged<ExposedTrustedObject>>::new();
            }
            let relocated_object = map_word.to_forwarding_address(heap_obj);
            trusted_cast::<ExposedTrustedObject, HeapObject, _, Tagged<ExposedTrustedObject>>(relocated_object)
        };
        let process_table =
            move |table: *mut TrustedPointerTable,
                  space: *mut ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>| {
                TrustedPointerTable::iterate_active_entries_in(table, space, move |handle: u32, content: usize| {
                    let relocated_object: Tagged<ExposedTrustedObject> = process_entry(content);
                    if relocated_object.base.is_null() {
                        return;
                    }
                    // DCHECK_EQ(handle, relocated_object->self_trusted_pointer_handle());
                    TrustedPointerTable::update(table, handle, relocated_object.base.base.ptr());
                });
            };
        process_table(
            Isolate::trusted_pointer_table(Heap::isolate((*this).heap)),
            Heap::trusted_pointer_space((*this).heap),
        );
        process_table(
            Isolate::shared_trusted_pointer_table(Heap::isolate((*this).heap)),
            Isolate::shared_trusted_pointer_space(Heap::isolate((*this).heap)),
        );
        let jdt = Isolate::js_dispatch_table(Heap::isolate((*this).heap));
        let embedded_data = EmbeddedData::from_blob_with_isolate(Heap::isolate((*this).heap));
        JSDispatchTable::iterate_active_entries_in(
            jdt,
            Heap::js_dispatch_table_space((*this).heap),
            move |handle: JSDispatchHandle| {
                let code_address = JSDispatchTable::get_code_address(jdt, handle);
                let entrypoint_address = JSDispatchTable::get_entrypoint(jdt, handle);
                let relocated_code =
                    <Tagged<TrustedObject>>::from_tagged::<ExposedTrustedObject>(process_entry(code_address));
                let code_object_was_relocated = !relocated_code.base.is_null();
                let code = trusted_cast::<Code, Object, TaggedObject, Tagged<Code>>(if code_object_was_relocated {
                    TaggedObject::from_tagged_impl(relocated_code.base.base)
                } else {
                    TaggedObject::with_usize(code_address)
                });
                let instruction_stream_was_relocated = Code::instruction_start(code.arrow()) != entrypoint_address;
                if code_object_was_relocated || instruction_stream_was_relocated {
                    let old_entrypoint = JSDispatchTable::get_entrypoint(jdt, handle);
                    // Ensure tiering trampolines are not overwritten here.
                    let new_entrypoint: usize = 'at_once: {
                        if old_entrypoint
                            == EmbeddedData::instruction_start_of(
                                &raw const embedded_data,
                                builtin::StartMaglevOptimizeJob,
                            )
                        {
                            break 'at_once old_entrypoint;
                        }
                        if old_entrypoint
                            == EmbeddedData::instruction_start_of(
                                &raw const embedded_data,
                                builtin::OptimizeMaglevEager,
                            )
                        {
                            break 'at_once old_entrypoint;
                        }
                        if old_entrypoint
                            == EmbeddedData::instruction_start_of(
                                &raw const embedded_data,
                                builtin::StartTurbofanOptimizeJob,
                            )
                        {
                            break 'at_once old_entrypoint;
                        }
                        if old_entrypoint
                            == EmbeddedData::instruction_start_of(
                                &raw const embedded_data,
                                builtin::OptimizeTurbofanEager,
                            )
                        {
                            break 'at_once old_entrypoint;
                        }
                        if old_entrypoint
                            == EmbeddedData::instruction_start_of(
                                &raw const embedded_data,
                                builtin::FunctionLogNextExecution,
                            )
                        {
                            break 'at_once old_entrypoint;
                        }
                        if old_entrypoint
                            == EmbeddedData::instruction_start_of(
                                &raw const embedded_data,
                                builtin::MarkReoptimizeLazyDeoptimized,
                            )
                        {
                            break 'at_once old_entrypoint;
                        }
                        if old_entrypoint
                            == EmbeddedData::instruction_start_of(
                                &raw const embedded_data,
                                builtin::MarkLazyDeoptimized,
                            )
                        {
                            break 'at_once old_entrypoint;
                        }
                        if old_entrypoint
                            == EmbeddedData::instruction_start_of(&raw const embedded_data, builtin::MarkFlushed)
                        {
                            break 'at_once old_entrypoint;
                        }
                        Code::instruction_start(code.arrow())
                    };
                    JSDispatchTable::set_code_and_entrypoint_no_write_barrier(
                        jdt,
                        handle,
                        code,
                        new_entrypoint,
                        Heap::isolate((*this).heap),
                    );
                    check_implies!(
                        JSDispatchTable::is_tiering_requested(jdt, handle),
                        old_entrypoint == new_entrypoint,
                        c"jdt.IsTieringRequested(handle) implies old_entrypoint == new_entrypoint"
                    );
                }
            },
        );
    }

    pub unsafe fn report_aborted_evacuation_candidate_due_to_oom(
        this: *mut Self,
        failed_start: usize,
        page: *mut NormalPage,
    ) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        VectorUsizePairNormalPage::push_back(
            &raw mut (*this).aborted_evacuation_candidates_due_to_oom,
            make_pair(failed_start, page),
        );
    }

    pub unsafe fn report_aborted_evacuation_candidate_due_to_flags(this: *mut Self, page: *mut NormalPage) {
        if BasePage::evacuation_was_aborted(page as *const BasePage) {
            // There could be multiple references leading to pages that should be
            // aborted.
            return;
        }
        NormalPage::abort_evacuation(page);
        vector::push_back_copy(&raw mut (*this).aborted_evacuation_candidates_due_to_flags, page);
    }

    pub unsafe fn report_aborted_evacuation_candidate_due_to_running_code(this: *mut Self, page: *mut NormalPage) {
        raw_hash_set_2::<FlatHashSetPolicy<*mut NormalPage>>::insert(
            &raw mut (*this).aborted_evacuation_candidates_due_to_running_code.base,
            page,
        );
    }
}

pub unsafe fn re_record_page(heap: *mut Heap, failed_start: usize, page: *mut NormalPage) {
    rt::dcheck!(BasePage::evacuation_was_aborted(page as *const BasePage));
    // Aborted compaction page. We have to record slots here, since we
    // might not have recorded them in first place.

    // Remove mark bits in evacuated area.
    MarkingBitmap::clear_range::<{ AccessMode::NON_ATOMIC as i32 }>(
        MutablePage::marking_bitmap_mut(page as *mut MutablePage),
        MarkingBitmap::address_to_index(BasePage::area_start(page as *const BasePage)),
        MarkingBitmap::limit_address_to_index(failed_start),
    );
    // Remove outdated slots.
    RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::remove_range(
        page as *mut MutablePage,
        BasePage::area_start(page as *const BasePage),
        failed_start,
        EmptyBucketMode::FREE_EMPTY_BUCKETS,
    );
    RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::remove_range_typed(
        page as *mut MutablePage,
        BasePage::area_start(page as *const BasePage),
        failed_start,
    );
    RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::remove_range(
        page as *mut MutablePage,
        BasePage::area_start(page as *const BasePage),
        failed_start,
        EmptyBucketMode::FREE_EMPTY_BUCKETS,
    );
    // DCHECK_NULL(page->typed_slot_set<OLD_TO_NEW_BACKGROUND>());
    RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::remove_range(
        page as *mut MutablePage,
        BasePage::area_start(page as *const BasePage),
        failed_start,
        EmptyBucketMode::FREE_EMPTY_BUCKETS,
    );
    RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::remove_range_typed(
        page as *mut MutablePage,
        BasePage::area_start(page as *const BasePage),
        failed_start,
    );
    // Re-record slots and recompute live bytes.
    let mut visitor = EvacuateRecordOnlyVisitor::new(heap);
    LiveObjectVisitor::visit_marked_objects_no_fail(page, &raw mut visitor);
    MutablePage::set_live_bytes(
        page as *mut MutablePage,
        EvacuateRecordOnlyVisitor::live_object_size(&raw const visitor),
    );
    // Array buffers will be processed during pointer updating.
}

impl MarkCompactCollector {
    /// Returns number of aborted pages.
    pub unsafe fn post_process_aborted_evacuation_candidates(this: *mut Self) -> usize {
        // Actually abort evacuation on pages that ran into OOM during parallel
        // compaction.
        for start_and_page in rt::values(
            VectorUsizePairNormalPage::begin_mut(&raw mut (*this).aborted_evacuation_candidates_due_to_oom).__i,
            VectorUsizePairNormalPage::end_mut(&raw mut (*this).aborted_evacuation_candidates_due_to_oom).__i,
        ) {
            let page = start_and_page.second;
            rt::dcheck!(!BasePage::evacuation_was_aborted(page as *const BasePage));
            NormalPage::abort_evacuation(page);
        }
        // Re-record slots on aborted pages. Note that pages that were aborted due to
        // OOM have half of their objects copied away while the other half stays in
        // place. In order to be able to re-record slots these pages must be marked as
        // evacuation candidate as there could be multiple such pages that have inter
        // aborted-page references.
        for start_and_page in rt::values(
            VectorUsizePairNormalPage::begin_mut(&raw mut (*this).aborted_evacuation_candidates_due_to_oom).__i,
            VectorUsizePairNormalPage::end_mut(&raw mut (*this).aborted_evacuation_candidates_due_to_oom).__i,
        ) {
            re_record_page((*this).heap, start_and_page.first, start_and_page.second);
        }
        for page in rt::values(
            vector::begin_mut(&raw mut (*this).aborted_evacuation_candidates_due_to_flags).__i,
            vector::end_mut(&raw mut (*this).aborted_evacuation_candidates_due_to_flags).__i,
        ) {
            re_record_page((*this).heap, BasePage::area_start(page as *const BasePage), page);
        }
        let aborted_pages =
            VectorUsizePairNormalPage::size(&raw const (*this).aborted_evacuation_candidates_due_to_oom)
                .wrapping_add(vector::size(&raw const (*this).aborted_evacuation_candidates_due_to_flags));
        let mut aborted_pages_verified: usize = 0;
        for page in rt::values(
            vector::begin_mut(&raw mut (*this).old_space_evacuation_pages).__i,
            vector::end_mut(&raw mut (*this).old_space_evacuation_pages).__i,
        ) {
            rt::dcheck!(BasePage::is_evacuation_candidate(page as *const BasePage));
            if BasePage::evacuation_was_aborted(page as *const BasePage) {
                // Pages are handled later when the non-aborted ones are released.
                aborted_pages_verified = aborted_pages_verified.wrapping_add(1);
            } else {
                // There's no need to fix flags for successful evacuation candidates as
                // such pages will be released momentarily.
                rt::dcheck!(MutablePage::sweeping_done(page as *const MutablePage));
            }
        }
        for page in rt::values(
            vector::begin_mut(&raw mut (*this).new_space_evacuation_pages).__i,
            vector::end_mut(&raw mut (*this).new_space_evacuation_pages).__i,
        ) {
            if BasePage::evacuation_was_aborted(page as *const BasePage) {
                aborted_pages_verified = aborted_pages_verified.wrapping_add(1);
            }
        }
        check_eq_3!(aborted_pages_verified, aborted_pages, c"aborted_pages_verified == aborted_pages");
        aborted_pages
    }

    pub unsafe fn release_page(this: *mut Self, space: *mut PagedSpaceBase, page: *mut NormalPage) {
        PagedSpaceBase::dyn_remove_page_from_space(space, page);
        match BaseSpace::identity(space as *const BaseSpace) {
            AllocationSpace::SHARED_SPACE => {
                // Old-to-new slots in old objects may be overwritten with references to
                // shared objects. Postpone releasing empty pages so that updating
                // old-to-new slots in dead old objects may access the dead shared
                // objects.
                MemoryAllocator::free(
                    Heap::memory_allocator_mut(Self::heap_mut(this)),
                    MemoryAllocatorFreeMode::DelayThenRelease,
                    page as *mut MutablePage,
                );
            }
            AllocationSpace::OLD_SPACE | AllocationSpace::NEW_SPACE => {
                MemoryAllocator::free(
                    Heap::memory_allocator_mut(Self::heap_mut(this)),
                    MemoryAllocatorFreeMode::DelayThenPool,
                    page as *mut MutablePage,
                );
            }
            _ => {
                MemoryAllocator::free(
                    Heap::memory_allocator_mut(Self::heap_mut(this)),
                    MemoryAllocatorFreeMode::Immediately,
                    page as *mut MutablePage,
                );
            }
        }
    }

    pub unsafe fn start_sweep_new_space(this: *mut Self) {
        let paged_space = PagedNewSpace::paged_space_mut(Heap::paged_new_space((*this).heap));
        PagedSpaceBase::clear_allocator_state(paged_space as *mut PagedSpaceBase);
        Heap::start_resize_new_space((*this).heap);
        // DCHECK(empty_new_space_pages_to_be_swept.empty());
        let mut it = PagedSpaceBase::begin_mut(paged_space as *mut PagedSpaceBase);
        while it.ne(PagedSpaceBase::end_mut(paged_space as *mut PagedSpaceBase)) {
            let p = PageIterator::deref(&mut PageIterator::post_inc(&raw mut it, 0));
            rt::dcheck!(MutablePage::sweeping_done(p as *const MutablePage));
            rt::dcheck!(!BasePage::is_black_allocated(p as *const BasePage));
            if MutablePage::live_bytes(p as *const MutablePage) > 0 {
                // Non-empty pages will be evacuated/promoted.
                continue;
            }
            if PagedSpaceForNewSpace::should_release_empty_page(paged_space) {
                Self::release_page(this, paged_space as *mut PagedSpaceBase, p);
            } else {
                vector::push_back_copy(&raw mut (*this).empty_new_space_pages_to_be_swept, p);
            }
        }
    }

    pub unsafe fn reset_and_relink_black_allocated_page(
        this: *mut Self,
        space: *mut PagedSpace,
        page: *mut NormalPage,
    ) {
        rt::dcheck!(BasePage::is_black_allocated(page as *const BasePage));
        rt::dcheck!(MutablePage::live_bytes(page as *const MutablePage) == 0);
        rt::dcheck!(BasePage::allocated_bytes(page as *const BasePage) >= 0);
        rt::dcheck!(MarkingBitmap::is_clean(MutablePage::marking_bitmap_mut(page as *mut MutablePage)));
        rt::scoped!(OptionalRwxMemoryWriteScope, scope = OptionalRwxMemoryWriteScope::new());
        if BasePage::is_executable(page as *const BasePage) {
            OptionalRwxMemoryWriteScope::emplace_i8(&raw mut scope, rt::literal(b"For writing flags.\0"));
        }
        NormalPage::clear_black_allocation(page);
        PagedSpaceBase::increase_allocated_bytes(
            space as *mut PagedSpaceBase,
            BasePage::allocated_bytes(page as *const BasePage),
            page,
        );
        PagedSpaceBase::relink_free_list_categories(space as *mut PagedSpaceBase, page);
    }

    pub unsafe fn start_sweep_space(this: *mut Self, space: *mut PagedSpace) {
        rt::dcheck!(!matches!(BaseSpace::identity(space as *const BaseSpace), AllocationSpace::NEW_SPACE));
        PagedSpaceBase::clear_allocator_state(space as *mut PagedSpaceBase);
        let mut unused_page_present = false;
        let sweeper = Heap::sweeper((*this).heap);
        // Loop needs to support deletion if live bytes == 0 for a page.
        let mut it = PagedSpaceBase::begin_mut(space as *mut PagedSpaceBase);
        while it.ne(PagedSpaceBase::end_mut(space as *mut PagedSpaceBase)) {
            let p = PageIterator::deref(&mut PageIterator::post_inc(&raw mut it, 0));
            rt::dcheck!(MutablePage::sweeping_done(p as *const MutablePage));
            if BasePage::is_evacuation_candidate(p as *const BasePage) {
                rt::dcheck!(!BasePage::is_black_allocated(p as *const BasePage));
                rt::dcheck!(!matches!(BaseSpace::identity(space as *const BaseSpace), AllocationSpace::NEW_SPACE));
                // Will be processed in Evacuate.
                continue;
            }
            // If the page is black, just reset the flag and don't add the page to the
            // sweeper.
            if BasePage::is_black_allocated(p as *const BasePage) {
                Self::reset_and_relink_black_allocated_page(this, space, p);
                continue;
            }
            // One unused page is kept, all further are released before sweeping them.
            if MutablePage::live_bytes(p as *const MutablePage) == 0 {
                if unused_page_present {
                    Self::release_page(this, space as *mut PagedSpaceBase, p);
                    continue;
                }
                unused_page_present = true;
            }
            Sweeper::add_page(sweeper, BaseSpace::identity(space as *const BaseSpace), p);
        }
        if FlagValues::STICKY_MARK_BITS.to_value()
            && matches!(BaseSpace::identity(space as *const BaseSpace), AllocationSpace::OLD_SPACE)
        {
            StickySpace::set_old_objects_size(
                space as *mut StickySpace,
                PagedSpaceBase::size(space as *const PagedSpaceBase),
            );
        }
    }
}

pub unsafe fn should_delay_freeing_empty_pages(space: *mut LargeObjectSpace) -> bool {
    // Delay releasing dead old large object pages until after pointer updating is
    // done because dead old space objects may have old-to-new slots (which
    // were possibly later overriden with old-to-old references) that are
    // pointing to these pages and will need to be updated.
    if matches!(BaseSpace::identity(space as *const BaseSpace), AllocationSpace::LO_SPACE) {
        return true;
    }
    // Old-to-new slots may also point to shared spaces. Delay releasing so that
    // updating slots in dead old objects can access the dead shared objects.
    if matches!(BaseSpace::identity(space as *const BaseSpace), AllocationSpace::SHARED_LO_SPACE) {
        return true;
    }
    false
}

impl MarkCompactCollector {
    pub unsafe fn sweep_large_space(this: *mut Self, space: *mut LargeObjectSpace) {
        let mut surviving_object_size: usize = 0;
        let delay_freeing = should_delay_freeing_empty_pages(space);
        let add_to_pool = V8_FLAGS.large_page_pool.to_value()
            && matches!(BaseSpace::identity(space as *const BaseSpace), AllocationSpace::NEW_LO_SPACE);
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
        let mut it = LargeObjectSpace::begin_mut(space);
        while it.ne(LargeObjectSpace::end_mut(space)) {
            let current = LargePageIterator::deref(&mut LargePageIterator::post_inc(&raw mut it, 0));
            rt::dcheck!(!BasePage::is_black_allocated(current as *const BasePage));
            let object = LargePage::get_object(current);
            if !(*(*this).marking_state).base.is_marked(object) {
                // Object is dead and page can be released.
                LargeObjectSpace::dyn_remove_page(space, current);
                MemoryAllocator::free(Heap::memory_allocator_mut((*this).heap), free_mode, current as *mut MutablePage);
                continue;
            }
            if !FlagValues::STICKY_MARK_BITS.to_value() {
                MarkBit::clear(&mut MarkBit::from(Heap::isolate((*this).heap), object));
                MutablePage::set_live_bytes(current as *mut MutablePage, 0);
            }
            MarkingProgressTracker::reset_if_enabled(MutablePage::marking_progress_tracker(
                current as *mut MutablePage,
            ));
            surviving_object_size = surviving_object_size.wrapping_add(HeapObject::size(object.arrow()) as usize);
        }
        LargeObjectSpace::set_objects_size(space, surviving_object_size);
    }

    /// Starts sweeping of spaces by contributing on the main thread and setting
    /// up other pages for sweeping. Does not start sweeper tasks.
    pub unsafe fn sweep(this: *mut Self) {
        rt::dcheck!(!Sweeper::sweeping_in_progress((*this).sweeper));
        Sweeper::initialize_major_sweeping((*this).sweeper);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::MC_SWEEP,
            ThreadKind::Main,
        ));
        {
            let _sweep_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_SWEEP_LO,
                ThreadKind::Main,
            ));
            Self::sweep_large_space(this, Heap::lo_space((*this).heap) as *mut LargeObjectSpace);
        }
        {
            let _sweep_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_SWEEP_CODE_LO,
                ThreadKind::Main,
            ));
            Self::sweep_large_space(this, Heap::code_lo_space((*this).heap) as *mut LargeObjectSpace);
        }
        if !Heap::shared_space((*this).heap).is_null() {
            let _sweep_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_SWEEP_SHARED_LO,
                ThreadKind::Main,
            ));
            Self::sweep_large_space(this, Heap::shared_lo_space((*this).heap) as *mut LargeObjectSpace);
        }
        {
            let _sweep_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_SWEEP_OLD,
                ThreadKind::Main,
            ));
            Self::start_sweep_space(this, Heap::old_space((*this).heap) as *mut PagedSpace);
        }
        {
            let _sweep_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_SWEEP_CODE,
                ThreadKind::Main,
            ));
            Self::start_sweep_space(this, Heap::code_space((*this).heap) as *mut PagedSpace);
        }
        if !Heap::shared_space((*this).heap).is_null() {
            let _sweep_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_SWEEP_SHARED,
                ThreadKind::Main,
            ));
            Self::start_sweep_space(this, Heap::shared_space((*this).heap) as *mut PagedSpace);
        }
        {
            let _sweep_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_SWEEP_TRUSTED,
                ThreadKind::Main,
            ));
            Self::start_sweep_space(this, Heap::trusted_space((*this).heap) as *mut PagedSpace);
        }
        if !Heap::shared_trusted_space((*this).heap).is_null() {
            let _sweep_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_SWEEP_SHARED,
                ThreadKind::Main,
            ));
            Self::start_sweep_space(this, Heap::shared_trusted_space((*this).heap) as *mut PagedSpace);
        }
        {
            let _sweep_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_SWEEP_TRUSTED_LO,
                ThreadKind::Main,
            ));
            Self::sweep_large_space(this, Heap::trusted_lo_space((*this).heap) as *mut LargeObjectSpace);
        }
        if V8_FLAGS.minor_ms.to_value() && !Heap::new_space((*this).heap).is_null() {
            let _sweep_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_SWEEP_NEW,
                ThreadKind::Main,
            ));
            Self::start_sweep_new_space(this);
        }
        Sweeper::start_major_sweeping((*this).sweeper);
    }
}

impl RootMarkingVisitor {
    pub unsafe fn construct(this: *mut Self, collector: *mut MarkCompactCollector) {
        *(this as *mut RootVisitor) = RootVisitor::new();
        (*this).base.vptr = rt::table!(ROOT_MARKING_VISITOR_VTABLE);
        (*this).collector = collector;
    }

    pub unsafe fn destroy(this: *mut Self) { RootVisitor::destroy(this as *mut RootVisitor); }

    /// Keep this synced with `RootsReferencesExtractor::visit_running_code()`.
    pub unsafe fn visit_running_code(
        this: *mut Self,
        code_slot: FullObjectSlot,
        istream_or_smi_zero_slot: FullObjectSlot,
    ) {
        let istream_or_smi_zero = istream_or_smi_zero_slot.deref();
        // DCHECK(istream_or_smi_zero == Smi::zero() || IsInstructionStream(istream_or_smi_zero));
        let code = trusted_cast::<Code, Object, _, Tagged<Code>>(code_slot.deref());
        // DCHECK_EQ(code->raw_instruction_stream(), istream_or_smi_zero);
        // We must not remove deoptimization literals which may be needed in
        // order to successfully deoptimize.
        Code::iterate_deoptimization_literals(code.arrow(), this as *mut RootVisitor);
        if istream_or_smi_zero.base.ne(Smi::zero().base) {
            let istream = trusted_cast::<InstructionStream, Object, _, Tagged<InstructionStream>>(istream_or_smi_zero);
            let page = BasePage::from_heap_object_isolate(
                Heap::isolate(MarkCompactCollector::heap_mut((*this).collector)),
                istream.base,
            );
            if BasePage::is_evacuation_candidate(page) {
                MarkCompactCollector::report_aborted_evacuation_candidate_due_to_running_code(
                    (*this).collector,
                    sbx_cast_ptr::<NormalPage, BasePage, CastTraitsNormalPage>(page),
                );
            }
            Self::visit_root_pointer(this, Root::StackRoots, ptr::null(), istream_or_smi_zero_slot);
        }
        Self::visit_root_pointer(this, Root::StackRoots, ptr::null(), code_slot);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/mark_compact.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
