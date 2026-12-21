// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/heap-inl.h, src/heap/heap.cc, src/heap/heap.h

use crate::instance_types;
use crate::imports::stdout;
use crate::include::{v8_context, v8_cppgc, v8_isolate};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::internal::base_page_handle::BasePageHandle;
use crate::include::v8_callbacks::{
    CrashKeySize, GCCallbackFlags, GCType, GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE,
    GC_CALLBACK_FLAG_COLLECT_ALL_EXTERNAL_MEMORY, GC_CALLBACK_FLAG_FORCED, GC_CALLBACK_FLAG_LAST_RESORT,
    GC_CALLBACK_FLAG_SYNCHRONOUS_PHANTOM_CALLBACK_PROCESSING, GC_CALLBACK_SCHEDULE_IDLE_GARBAGE_COLLECTION,
    GC_TYPE_INCREMENTAL_MARKING, GC_TYPE_MARK_SWEEP_COMPACT, GC_TYPE_MINOR_MARK_SWEEP, GC_TYPE_SCAVENGE,
    NO_GC_CALLBACK_FLAGS,
};
use crate::include::v8_cppgc::CppHeapCreateParams;
use crate::include::v8_embedder_heap::EmbedderRootsHandler;
use crate::include::v8_internal::{
    GB, HEAP_OBJECT_TAG, KB, MB, NULL_ADDRESS, PTR_COMPR_CAGE_RESERVATION_SIZE, StrongRootAllocatorBase,
};
use crate::include::v8_isolate::{IsolatePriority, MemoryPressureLevel, ResourceConstraints, UseCounterFeature};
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_platform::{PageAllocator, Task, TaskPriority, TaskRunner, TaskVtable};
use crate::include::v8_promise::PromiseResolver;
use crate::include::v8_script::UnboundScript;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_statistics::{
    HeapSpaceStatistics, HeapStatistics, MeasureMemoryDelegate, MeasureMemoryExecution, MeasureMemoryMode,
};
use crate::include::v8_unwinder::StateTag;
use crate::lib::unordered_map;
use crate::lib::absl::functional::overload::{Overload255, OverloadReportStatsAsCrashKeysClosure};
use crate::lib::algorithm::{clamp, find, max};
use crate::lib::array::array;
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicHeapState, AtomicMemoryPressureLevel, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED,
    MEMORY_ORDER_RELEASE, __atomic_base, __cxx_atomic_base_impl, atomic, atomic_2, atomic_thread_fence,
};
use crate::lib::bit::bit_ceil;
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::functional::{function_2, function_7};
use crate::lib::iomanip::{print___iom_t5, print___iom_t6, setprecision_2, setw};
use crate::lib::ios::{dec_plain, fixed_plain, hex_plain, ios_base};
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, make_unique, shared_ptr, unique_ptr};
use crate::lib::optional::{
    NULLOPT, OptionalMutexGuard, OptionalOptionalTimedHistogramScope, OptionalSafepointScope,
    OptionalTimedHistogramScope, optional_2, optional_3,
};
use crate::lib::ostream::{print_str, print_string, shl, shl_2};
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_145_VALUE, SOURCE_LOCATION_IMPL_286_VALUE, SOURCE_LOCATION_IMPL_461_VALUE,
    SOURCE_LOCATION_IMPL_624_VALUE, SOURCE_LOCATION_IMPL_634_VALUE, SOURCE_LOCATION_IMPL_850_VALUE, source_location,
};
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::IGNORE_STATIC;
use crate::lib::unordered_map::UnorderedMapHeapObject;
use crate::lib::unordered_set::UnorderedSetHeapObject;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::{
    VectorCustomSpaceBase, VectorNativeContext, VectorPrototypeInfo, VectorTaggedImpl, VectorWeakArrayList, erase,
    vector,
};
use crate::opaque::VerifyNoSlotsRecordedTag;
use crate::src::api::api::Utils;
use crate::src::base::bounded_page_allocator;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::atomicops::relaxed_store_i32;
use crate::src::base::bit_field::BitField;
use crate::src::base::bounded_page_allocator::BoundedPageAllocatorAllocationStatus;
use crate::src::base::build_config::PAGE_SIZE_BITS;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::{GCFlags, bitand_4};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::{
    check, check_eq_3, check_ge, check_lt, check_not_null, cmp_le_impl_lhs_i32, fatal_no_security_impact, unreachable,
    v8_fatal,
};
use crate::src::base::macros::round_up_usize;
use crate::src::base::numerics::safe_conversions::{SATURATE_FAST_OP_IS_SUPPORTED_2, SaturateFastOp, saturated_cast};
use crate::src::base::numerics::safe_conversions_impl::{DstRangeRelationToSrcRangeImpl_2, IntegerRepresentation};
use crate::src::base::platform::memory::{free, malloc};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{OS, PreventNonDefaultParameters, Stack, default_current_frame_address};
use crate::src::base::platform::time::{TimeConstants, TimeDelta, TimeTicks};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{
    AllowAllocation, ByteSize, ClearFreedMemoryMode, ClearRecordedSlots, GCEpoch, HexAddress,
    InvalidateExternalPointerSlots, InvalidateRecordedSlots, PerformHeapLimitCheck, PerformIneffectiveMarkCompactCheck,
    SafeHeapObjectSize, StrongAlias, eq, eq_2, print_gc_epoch,
};
use crate::src::base::thread_id::ThreadId;
use crate::src::base::vector::{Vector, vector_of};
use crate::src::builtins::builtins::{Builtins, inc};
use crate::src::codegen::code_stub_assembler::OffsetOfDataStart;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::assert_scope::{
    DisallowGarbageCollection, DisallowJSObjectModification, DisallowJavascriptExecution,
};
use crate::src::common::code_memory_access::{
    JitAllocationType, RwxMemoryWriteScope, ThreadIsolation, WritableFreeSpace, WritableJitPage,
};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AccessMode, AllocationAlignment, AllocationHint, AllocationSpace, AllocationType, BlockingBehavior,
    CLEARED_FREE_MEMORY_VALUE, DOUBLE_ALIGNMENT, DOUBLE_SIZE, EXTERNAL_ALLOCATION_SOFT_LIMIT, Executability,
    GarbageCollectionReason, GarbageCollector, HeapGrowingMode, HeapObjectReferenceType, INITIAL_GC_EPOCH,
    IsolateMarkingFlag, MAXIMAL_CODE_RANGE_SIZE, PtrComprCageBase, RELAXED_LOAD, RELAXED_STORE, RELEASE_STORE,
    RequestedGCKind, SYSTEM_POINTER_SIZE, TAGGED_SIZE, ThreadKind, TrustedPointerMode, is_any_code_space,
    requested_gc_kind, to_string, to_string_garbage_collection_reason,
};
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::copies::base::logging::cmp_ne_impl_fn;
use crate::src::copies::base::macros::{round_down_262144, round_up_value_i32};
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::copies::lib::memory::{
    make_unique_activate_memory_reducer_task, make_unique_allocation_tracker_for_debugging,
    make_unique_class_name_as_heap_object_name_scope, make_unique_code_large_object_space, make_unique_code_space,
    make_unique_finalization_registry_cleanup_task, make_unique_heap_profiler, make_unique_isolate_safepoint,
    make_unique_memory_pressure_interrupt_task, make_unique_new_large_object_space, make_unique_old_large_object_space,
    make_unique_old_space, make_unique_paged_new_space, make_unique_semi_space_new_space,
    make_unique_shared_large_object_space, make_unique_shared_space, make_unique_shared_trusted_large_object_space,
    make_unique_shared_trusted_space, make_unique_sticky_space, make_unique_stress_concurrent_allocation_task,
    make_unique_task_on_context_dispose, make_unique_trusted_large_object_space, make_unique_trusted_space,
    make_unique_unreachable_objects_filter, make_unique_young_pending_allocations,
};
use crate::src::copies::lib::optional::ne_value_embedder_stack_state_origin;
use crate::src::execution::isolate::{ExecutionAccess, Isolate, PrintStackMode};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::allocation_observer::{AllocationObserver, PauseAllocationObserversScope};
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult};
use crate::src::heap::array_buffer_sweeper::ArrayBufferSweeper;
use crate::src::heap::base::stack;
use crate::src::heap::base::basic_slot_set::{BasicSlotSetAccessMode, EmptyBucketMode};
use crate::src::heap::base::stack::StackVisitor;
use crate::src::heap::base::worklist::WorklistBase;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::code_range::CodeRange;
use crate::src::heap::code_stats::CodeStatistics;
use crate::src::heap::collection_barrier::CollectionBarrier;
use crate::src::heap::concurrent_marking::ConcurrentMarking;
use crate::src::heap::conservative_stack_visitor::ConservativeStackVisitor;
use crate::src::heap::cppgc_internal::heap_base::{ClassNameAsHeapObjectNameScope, HeapBase};
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::ephemeron_remembered_set::EphemeronRememberedSet;
use crate::src::heap::finalization_registry_cleanup_task::FinalizationRegistryCleanupTask;
use crate::src::heap::free_list::{FIRST_CATEGORY, FreeList};
use crate::src::heap::gc_callbacks::{GCCallbacks, GCCallbacksInSafepoint, GCRootsProvider};
use crate::src::heap::gc_tracer::{
    GCTracer, GCTracerMarkingType, GCTracerScope, RecordGCPhasesInfo, ScopeId, YoungGenerationSpeedMode,
};
use crate::src::heap::heap_allocator::{AllocationRetryMode, HeapAllocator};
use crate::src::heap::heap_controller::{HeapLimitBounds, HeapLimits};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_layout_tracer::HeapLayoutTracer;
use crate::src::heap::heap_visitor::{
    HeapVisitor, SLOT_OFFSET_CONTEXT, SLOT_OFFSET_JS_FINALIZATION_REGISTRY, WeakListVisitorContext,
    WeakListVisitorJSFinalizationRegistry, visit_weak_list,
};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::large_spaces::{
    CodeLargeObjectSpace, LargeObjectSpace, NewLargeObjectSpace, OldLargeObjectSpace, SharedLargeObjectSpace,
    SharedTrustedLargeObjectSpace, TrustedLargeObjectSpace,
};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::heap::mark_compact::MarkCompactCollector;
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::marking_state::{MarkingState, NonAtomicMarkingState};
use crate::src::heap::memory_allocator::MemoryAllocator;
use crate::src::heap::memory_balancer::MemoryBalancer;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_measurement::MemoryMeasurement;
use crate::src::heap::memory_reducer::MemoryReducerBase;
use crate::src::heap::minor_gc_job::MinorGCJob;
use crate::src::heap::minor_mark_sweep::MinorMarkSweepCollector;
use crate::src::heap::mutable_page::{CastTraitsMutablePage, MutablePage, RememberedSetType};
use crate::src::heap::new_spaces::{NewSpace, PagedNewSpace, SemiSpaceNewSpace};
use crate::src::heap::normal_page::{CastTraitsNormalPage, NormalPage};
use crate::src::heap::object_lock::ObjectLock;
use crate::src::heap::object_stats::ObjectStats;
use crate::src::heap::paged_spaces::{
    CodeSpace, OldSpace, PagedSpace, PagedSpaceBase, SharedSpace, SharedTrustedSpace, StickySpace, TrustedSpace,
};
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::heap::pending_allocations::YoungPendingAllocations;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::heap::read_only_spaces::{ReadOnlySpace, SharedReadOnlySpace};
use crate::src::heap::remembered_set::RememberedSet;
use crate::src::heap::safepoint::{
    GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE, GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE_STATIC,
    GlobalSafepointForSharedSpaceIsolateTag, IsolateSafepoint, SafepointScope,
};
use crate::src::heap::scavenger::ScavengerCollector;
use crate::src::heap::spaces::{ObjectIterator, Space, SpaceIterator};
use crate::src::heap::stress_scavenge_observer::StressScavengeObserver;
use crate::src::heap::sweeper::Sweeper;
use crate::src::heap::visit_object::visit_object;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::v8::{HEAP_OOM, V8};
use crate::src::logging::counters::TimedHistogram;
use crate::src::logging::counters_scopes::OptionalTimedHistogramScopeMode;
use crate::src::logging::log::log;
use crate::src::logging::tracing_flags::TracingFlags;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    CastTraitsHeapObject, CastTraitsImpl, cast, sbx_cast_ptr, trusted_cast, try_cast, unchecked_cast, unchecked_cast_2,
    unchecked_cast_heap_object, unchecked_cast_union_2,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::{Code, GcSafeCode};
use crate::src::objects::compressed_slots::{
    CompressedMaybeObjectSlot, CompressedObjectSlot, InstructionStreamSlot, OffHeapObjectSlot,
};
use crate::src::objects::contexts::{Context, ContextCell, ContextField, NativeContext};
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{NameDictionary, NumberDictionary};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata};
use crate::src::objects::fixed_array::{
    ArrayList, CapacityField, ELEMENT_SIZE, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TaggedArrayBase,
    TrustedFixedArray, TrustedWeakFixedArray, WeakArrayList, WeakFixedArray,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray, PrimitiveArrayBase, TrustedByteArray};
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::hash_seed_wrapper::HashSeedWrapper;
use crate::src::objects::hash_table::RegisteredSymbolTable;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, is_byte_array_heap_object, is_external_string_heap_object, is_fixed_array_heap_object,
    is_fixed_double_array_heap_object, is_internalized_string_heap_object, is_map_heap_object,
    is_native_context_heap_object, is_prototype_info_heap_object, is_shared_function_info_heap_object, is_thin_string,
    is_weak_array_list,
};
use crate::src::objects::hole::{
    ArgumentsMarker, BasicBlockCountersMarker, ExceptionHole, HashTableHole, OptimizedOut, PromiseHole,
    PropertyCellHole, SelfReferenceMarker, StaleRegister, TdzHole, TerminationException, TheHole, UninitializedHole,
};
use crate::src::objects::instance_type::is_free_space_or_filler;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array_buffer::ArrayBufferExtension;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_weak_refs::JSFinalizationRegistry;
use crate::src::objects::literal_objects::{ArrayBoilerplateDescription, ObjectBoilerplateDescription};
use crate::src::objects::map::Map;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::{Object, Relocatable, WriteBarrierMode};
use crate::src::objects::oddball::{Boolean, False, Null, True, Undefined};
use crate::src::objects::oddball_predicates::{is_inaccessible, is_the_hole_object, is_undefined, is_undefined_object};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::prototype_info::{PrototypeInfo, PrototypeUsers};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::{
    CppHeapPointerSlot, ExternalPointerSlot, FullObjectSlot, SLOT_DATA_SIZE_U32, SLOT_DATA_SIZE_USIZE, SlotBase,
    TrustedPointerSlot, relaxed_memset_tagged_compressed_object_slot,
};
use crate::src::objects::slots_atomic::AtomicSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ExternalString, InternalizedString, String};
use crate::src::objects::string_table::ShortStringCache;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion, make_weak};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::{FunctionTemplateInfo, TemplateInfo};
use crate::src::objects::union::{MaybeObject, Union};
use crate::src::objects::visitors::{
    ClientRootVisitor, ObjectVisitor, ObjectVisitorWithCageBases, Root, RootVisitor, RootVisitorVtable, SyncTag,
};
use crate::src::profiler::heap_profiler::HeapProfiler;
use crate::src::regexp::regexp::{ResultsCache, ResultsCacheMatchGlobalAtom};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable};
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableSpace;
use crate::src::sandbox::external_entity_table::ExternalEntityTableSpace;
use crate::src::sandbox::external_pointer_table::ExternalPointerTableSpace;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
use crate::src::sandbox::trusted_pointer_scope::DisableTrustedPointerPublishingScope;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
use crate::src::snapshot::embedded::embedded_data::OffHeapInstructionStream;
use crate::src::snapshot::serializer_deserializer::SerializerDeserializer;
use crate::src::strings::string_hasher::RunningStringHasher;
use crate::src::tasks::cancelable_task::CancelableTask;
use crate::src::tracing::trace_event::TraceEventHelper;
use crate::src::tracing::trace_event_no_perfetto::{NamedTrack, StaticString};
use crate::src::utils::allocation::{VirtualMemory, VirtualMemoryCage, get_random_mmap_addr};
use crate::src::utils::memcopy::{copy_tagged, mem_copy, mem_move};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::{get_current_stack_position, print_isolate, printf};
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_objects::{WasmDispatchTable, WasmNull};
use rt::{Place as _, Ptr, Text as _, offset_of};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::__wrap_iter;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::PairFn;
#[cfg(feature = "dchecks")]
use crate::{
    src::common::globals::OBJECT_ALIGNMENT8_GB_HEAP, src::copies::base::macros::is_aligned_i32_isize,
    src::copies::base::macros::is_aligned_usize_i32, src::copies::base::macros::is_aligned_usize_isize,
    src::heap::base_space::BaseSpace, src::objects::heap_object, src::objects::heap_object::is_external_string,
    src::objects::heap_object::is_js_finalization_registry, src::objects::heap_object::is_ordered_hash_set_heap_object,
    src::objects::heap_object::is_string_heap_object, src::objects::heap_object::is_thin_string_heap_object,
    src::objects::js_array_buffer::JSArrayBuffer, src::objects::object_predicates::is_smi,
};

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SlotClearingMode {
    CheckSweeping,
    Unconditional,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SkipRoot {
    ExternalStringTable,
    GlobalHandles,
    TracedHandles,
    OldGeneration,
    Stack,
    MainThreadHandles,
    Unserializable,
    Weak,
    ConservativeStack,
    ReadOnlyBuiltins,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EmbedderStackStateOrigin {
    ImplicitThroughTask,
    ExplicitInvocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootsEntry {
    /// Label that identifies the roots in tooling.
    pub label: Ptr<i8>,
    pub start: FullObjectSlot,
    pub end: FullObjectSlot,
    pub prev: Ptr<StrongRootsEntry>,
    pub next: Ptr<StrongRootsEntry>,
}

impl StrongRootsEntry {
    #[inline]
    pub unsafe fn new(label: Ptr<i8>) -> Self {
        Self { label, start: FullObjectSlot::new(), end: FullObjectSlot::new(), prev: Ptr::null(), next: Ptr::null() }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LeaveHeapState {
    Notify,
    ReachedTimeout,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GCFlag {
    NoFlags = 0,
    ReduceMemoryFootprint = 1 << 0,
    /// GCs that are forced, either through testing configurations (requiring
    /// --expose-gc) or through DevTools (using low_memory_notification).
    Forced = 1 << 1,
    LastResort = 1 << 2,
}

/// Temporarily enables CSS to conservatively scan the stack starting from the
/// current frame. This scope should not yet be used in production!
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativePinningScope {
    pub heap: Ptr<Heap>,
}

impl rt::Destroy for ConservativePinningScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConservativePinningScope) { ConservativePinningScope::destroy(&*this) }
}

#[inline]
pub unsafe fn bitnot(val: GCFlag) -> GCFlags { GCFlags::from_flag_gc_flag(val).bitnot() }

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompleteSweepingReason {
    CollectCodeStatistics,
    HeapObjectIterator,
    StartMinorMarking,
    StartMajorMarking,
    MinorGC,
    MajorGC,
    HeapSnapshot,
    TearDown,
    Freeze,
    Testing,
    ReadOnly,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap {
    /// The amount of external memory registered through the API.
    pub external_memory_total: atomic<usize, __atomic_base<usize>>,
    /// This can be calculated directly from a pointer to the heap; however, it is
    /// more expedient to get at the isolate directly from within Heap methods.
    pub isolate: Ptr<Isolate>,
    pub heap_allocator: Ptr<HeapAllocator>,
    /// These limits are initialized in Heap::configure_heap based on the resource
    /// constraints and flags.
    pub code_range_size: usize,
    pub max_semi_space_size: usize,
    pub min_semi_space_size: usize,
    pub initial_semispace_size: usize,
    pub initial_max_old_generation_size_threshold: usize,
    /// True if initial heap size was provided by the embedder.
    pub initial_size_overwritten: bool,
    /// True if the old space size was preconfigured. This is different from
    /// initial_size_overwritten because it is not also minimum and because of
    /// different behavior in notify_context_disposed().
    pub preconfigured_old_generation_size: bool,
    /// See has_high_young_generation_survival_rate().
    pub high_young_generation_survival_rate: bool,
    pub old_generation_capacity_after_bootstrap: usize,
    /// For keeping track of how much data has survived
    /// scavenge since last new space expansion.
    pub survived_since_last_expansion: usize,
    /// This is not the depth of nested AlwaysAllocateScope's but rather a single
    /// count, as scopes can be acquired from multiple tasks (read: threads).
    pub always_allocate_scope_count: atomic<usize, __atomic_base<usize>>,
    /// Stores the memory pressure level that set by memory_pressure_notification
    /// and reset by a mark-compact garbage collection.
    pub memory_pressure_level: AtomicMemoryPressureLevel,
    pub near_heap_limit_callbacks: vector<PairFn, allocator<PairFn>>,
    /// For keeping track of context disposals.
    pub contexts_disposed: i32,
    /// Spaces owned by this heap through space.
    pub new_space: Ptr<NewSpace>,
    pub old_space: Ptr<OldSpace>,
    pub code_space: Ptr<CodeSpace>,
    pub shared_space: Ptr<SharedSpace>,
    pub lo_space: Ptr<OldLargeObjectSpace>,
    pub code_lo_space: Ptr<CodeLargeObjectSpace>,
    pub new_lo_space: Ptr<NewLargeObjectSpace>,
    pub shared_lo_space: Ptr<SharedLargeObjectSpace>,
    pub read_only_space: Ptr<ReadOnlySpace>,
    pub trusted_space: Ptr<TrustedSpace>,
    pub shared_trusted_space: Ptr<SharedTrustedSpace>,
    pub trusted_lo_space: Ptr<TrustedLargeObjectSpace>,
    pub shared_trusted_lo_space: Ptr<SharedTrustedLargeObjectSpace>,
    /// Either pointer to owned shared spaces or pointer to unowned shared spaces
    /// in another isolate.
    pub shared_allocation_space: Ptr<PagedSpace>,
    pub shared_lo_allocation_space: Ptr<OldLargeObjectSpace>,
    pub shared_trusted_allocation_space: Ptr<SharedTrustedSpace>,
    pub shared_trusted_lo_allocation_space: Ptr<SharedTrustedLargeObjectSpace>,
    /// Map from the space id to the space.
    pub space: [unique_ptr<Space, default_delete<Space>>; (AllocationSpace::LAST_SPACE as i32 + 1) as usize],
    /// The spaces in the ExternalPointerTable containing entries owned by objects
    /// in this heap.
    pub young_external_pointer_space: ExternalPointerTableSpace,
    pub old_external_pointer_space: ExternalPointerTableSpace,
    /// Likewise but for slots in host objects in ReadOnlySpace.
    pub read_only_external_pointer_space: ExternalPointerTableSpace,
    /// Space in the ExternalPointerTable containing entries owned by objects in
    /// this heap. The entries exclusively point to CppHeap objects.
    pub cpp_heap_pointer_space: CppHeapPointerTableSpace,
    /// Likewise, but for the trusted pointer table.
    pub trusted_pointer_space: ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>,
    pub read_only_trusted_pointer_space: ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>,
    /// The spaces in the JSDispatchTable containing entries owned by objects
    /// in this heap
    pub js_dispatch_table_space: ExternalEntityTableSpace<JSDispatchEntry, 536870912>,
    pub read_only_js_dispatch_table_space: ExternalEntityTableSpace<JSDispatchEntry, 536870912>,
    pub main_thread_local_heap: Ptr<LocalHeap>,
    pub gc_state: AtomicHeapState,
    /// Set between notify_object_layout_change() and notify_object_layout_change_done() if
    /// incremental marking is on.
    pub object_with_changing_layout: atomic<usize, __atomic_base<usize>>,
    /// Starts marking when stress_marking_percentage% of the marking start limit
    /// is reached.
    pub stress_marking_percentage: i32,
    /// Observer that can cause early scavenge start.
    pub stress_scavenge_observer: Ptr<StressScavengeObserver>,
    /// The maximum percent of the marking limit reached without causing marking.
    /// This is tracked when specifying --fuzzer-gc-analysis.
    pub max_marking_limit_reached: atomic_2<f64>,
    /// How many mark-sweep collections happened.
    pub ms_count: u32,
    /// How many gc happened.
    pub gc_count: GCEpoch,
    /// The number of Mark-Compact garbage collections that are considered as
    /// ineffective. See is_ineffective_mark_compact() predicate.
    pub consecutive_ineffective_mark_compacts: atomic<i32, __atomic_base<i32>>,
    pub mmap_region_base: usize,
    /// For post mortem debugging.
    pub remembered_unmapped_pages_index: i32,
    pub remembered_unmapped_pages: [usize; Heap::REMEMBERED_UNMAPPED_PAGES as usize],
    /// Weak list heads, threaded through the objects.
    /// List heads are initialized lazily and contain the undefined_value at start.
    /// {native_contexts_list} is an Address instead of an Object to allow the use
    /// of atomic accessors.
    pub native_contexts_list: atomic<usize, __atomic_base<usize>>,
    pub dirty_js_finalization_registries_list: TaggedObject,
    /// Weak list tails.
    pub dirty_js_finalization_registries_list_tail: TaggedObject,
    pub gc_prologue_callbacks: GCCallbacks,
    pub gc_epilogue_callbacks: GCCallbacks,
    /// Global list of GCRootsProvider objects. This should only be used for
    /// objects, which aren't strictly tied to a single thread/LocalHeap.
    pub global_gc_roots_providers_mutex: Mutex,
    pub global_gc_roots_providers: SmallVector<Ptr<GCRootsProvider>, 4>,
    pub external_memory_callback: Option<unsafe fn() -> usize>,
    pub deferred_counters: SmallVector<UseCounterFeature, 8>,
    pub promoted_objects_size: usize,
    pub promotion_ratio: f64,
    pub promotion_rate: f64,
    pub new_space_surviving_object_size: usize,
    pub previous_new_space_surviving_object_size: usize,
    pub new_space_surviving_rate: f64,
    pub nodes_died_in_new_space: i32,
    pub nodes_copied_in_new_space: i32,
    pub nodes_promoted: i32,
    /// Total time spent in GC.
    pub total_gc_time_ms: TimeDelta,
    /// Last time a garbage collection happened.
    pub last_gc_time: f64,
    pub tracer: unique_ptr<GCTracer, default_delete<GCTracer>>,
    pub sweeper: unique_ptr<Sweeper, default_delete<Sweeper>>,
    pub mark_compact_collector: unique_ptr<MarkCompactCollector, default_delete<MarkCompactCollector>>,
    pub minor_mark_sweep_collector: unique_ptr<MinorMarkSweepCollector, default_delete<MinorMarkSweepCollector>>,
    pub scavenger_collector: unique_ptr<ScavengerCollector, default_delete<ScavengerCollector>>,
    pub array_buffer_sweeper: unique_ptr<ArrayBufferSweeper, default_delete<ArrayBufferSweeper>>,
    pub memory_allocator: unique_ptr<MemoryAllocator, default_delete<MemoryAllocator>>,
    pub limits: unique_ptr<HeapLimits, default_delete<HeapLimits>>,
    pub incremental_marking: unique_ptr<IncrementalMarking, default_delete<IncrementalMarking>>,
    pub concurrent_marking: unique_ptr<ConcurrentMarking, default_delete<ConcurrentMarking>>,
    pub memory_measurement: unique_ptr<MemoryMeasurement, default_delete<MemoryMeasurement>>,
    pub memory_reducer: unique_ptr<MemoryReducerBase, default_delete<MemoryReducerBase>>,
    pub live_object_stats: unique_ptr<ObjectStats, default_delete<ObjectStats>>,
    pub dead_object_stats: unique_ptr<ObjectStats, default_delete<ObjectStats>>,
    pub minor_gc_job: unique_ptr<MinorGCJob, default_delete<MinorGCJob>>,
    pub stress_concurrent_allocation_observer: unique_ptr<AllocationObserver, default_delete<AllocationObserver>>,
    pub allocation_tracker_for_debugging:
        unique_ptr<AllocationTrackerForDebugging, default_delete<AllocationTrackerForDebugging>>,
    pub ephemeron_remembered_set: unique_ptr<EphemeronRememberedSet, default_delete<EphemeronRememberedSet>>,
    pub heap_profiler: unique_ptr<HeapProfiler, default_delete<HeapProfiler>>,
    pub task_runner: shared_ptr<TaskRunner>,
    pub young_pending_allocations: unique_ptr<YoungPendingAllocations, default_delete<YoungPendingAllocations>>,
    // This object controls virtual space reserved for code on the V8 heap. This
    // is only valid for 64-bit architectures where PLATFORM_REQUIRES_CODE_RANGE.
    //
    // Owned by the isolate group when V8_COMPRESS_POINTERS, otherwise owned by
    // the heap.
    pub code_range: Ptr<CodeRange>,
    /// V8 configuration where V8 owns the heap which is either created or passed
    /// in during Isolate initialization.
    pub owning_cpp_heap: unique_ptr<CppHeap, default_delete<CppHeap>>,
    /// Deprecated API where the heap is owned by the embedder. This field is
    /// always set, independent of which CppHeap configuration (owned, unowned) is
    /// used. As soon as Isolate::AttachCppHeap() is removed, this field should
    /// also be removed and we should exclusively rely on the owning version.
    pub cpp_heap: Ptr<v8_cppgc::CppHeap>,
    /// Owned by the embedder.
    pub embedder_roots_handler: Ptr<EmbedderRootsHandler>,
    pub embedder_stack_state: EmbedderStackState,
    pub embedder_stack_state_origin: optional_2<EmbedderStackStateOrigin>,
    pub stack_start_marker: Ptr<rt::c_void>,
    pub strong_roots_head: Ptr<StrongRootsEntry>,
    pub strong_roots_mutex: Mutex,
    pub heap_expansion_mutex: Mutex,
    pub old_to_new_pages: vector<Ptr<MutablePage>, allocator<Ptr<MutablePage>>>,
    pub old_to_new_pages_mutex: Mutex,
    pub need_to_remove_stress_concurrent_allocation_observer: bool,
    /// This counter is increased before each GC and never reset.
    /// To account for the bytes allocated since the last GC, use the
    /// new_space_allocation_counter() function.
    pub new_space_allocation_counter: usize,
    /// This counter is increased before each GC and never reset. To
    /// account for the bytes allocated since the last GC, use the
    /// old_generation_allocation_counter() function.
    pub old_generation_allocation_counter_at_last_gc: usize,
    /// This counter is increased before each GC and never reset. To account for
    /// the bytes allocated since the last GC, use the external_allocation_counter()
    /// function.
    pub external_allocation_counter_at_last_gc: usize,
    pub trace_ring_buffer: [i8; Heap::TRACE_RING_BUFFER_SIZE as usize],
    /// If it's not full then the data is from 0 to ring_buffer_end.  If it's
    /// full then the data is from ring_buffer_end to the end of the buffer and
    /// from 0 to ring_buffer_end.
    pub ring_buffer_full: bool,
    pub ring_buffer_end: usize,
    /// Flag is set when the heap has been configured.  The heap can be repeatedly
    /// configured through the API until it is set up.
    pub configured: bool,
    /// Currently set GC flags that are respected by all GC components.
    pub current_gc_flags: GCFlags,
    /// Currently set GC callback flags that are used to pass information between
    /// the embedder and V8's GC.
    pub current_gc_callback_flags: GCCallbackFlags,
    pub safepoint: unique_ptr<IsolateSafepoint, default_delete<IsolateSafepoint>>,
    pub is_current_gc_forced: bool,
    pub is_current_gc_for_heap_profiler: bool,
    pub current_or_last_garbage_collector: GarbageCollector,
    pub external_string_table: ExternalStringTable,
    pub allocation_type_for_in_place_internalizable_strings: AllocationType,
    pub collection_barrier: unique_ptr<CollectionBarrier, default_delete<CollectionBarrier>>,
    pub ignore_local_gc_requests_depth: i32,
    pub gc_callbacks_depth: i32,
    pub deserialization_complete: bool,
    pub inline_allocation_enabled: bool,
    pub pause_allocation_observers_depth: i32,
    /// Used for testing purposes.
    pub force_oom: bool,
    pub force_gc_on_next_allocation: bool,
    pub delay_sweeper_tasks_for_testing: bool,
    pub dispatch_table_allocations: i32,
    pub dispatch_table_gc_interval: i32,
    pub allocation_trackers: vector<Ptr<HeapObjectAllocationTracker>, allocator<Ptr<HeapObjectAllocationTracker>>>,
    pub is_finalization_registry_cleanup_task_posted: bool,
    pub marking_state: MarkingState,
    pub non_atomic_marking_state: NonAtomicMarkingState,
    /// This field is used only when not running with MinorMS.
    pub resize_new_space_mode: ResizeNewSpaceMode,
    pub mb: unique_ptr<MemoryBalancer, default_delete<MemoryBalancer>>,
    pub tracing_track: unique_ptr<NamedTrack, default_delete<NamedTrack>>,
    pub loading_state: GCHintState,
    pub input_handling_state: GCHintState,
    /// On-stack address used for selective consevative stack scanning. No value
    /// means that selective conservative stack scanning is not enabled.
    pub selective_stack_scan_start_address: optional_2<Ptr<rt::c_void>>,
    /// The amount of physical memory on the device passed in by the embedder. If
    /// no value was provided this will be 0.
    pub physical_memory: usize,
    pub total_allocated_bytes: atomic<usize, __atomic_base<usize>>,
    pub gc_tracing_category_enabled: Ptr<u8>,
    pub gc_extra_tracing_category_enabled: Ptr<u8>,
    pub notify_context_disposed_counter: usize,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HeapState {
    NOT_IN_GC,
    SCAVENGE,
    MARK_COMPACT,
    MINOR_MARK_SWEEP,
    TEAR_DOWN,
}

/// Emits GC events for DevTools timeline.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DevToolsTraceEventScope {
    pub heap: Ptr<Heap>,
    pub event_name: Ptr<i8>,
}

impl rt::Destroy for DevToolsTraceEventScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DevToolsTraceEventScope) { DevToolsTraceEventScope::destroy(&*this) }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StackScanMode {
    None,
    Full,
    Selective,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OldGenerationExpansionNotificationOrigin {
    /// Specifies that the notification is coming from the client heap.
    FromClientHeap,
    /// Specifies that the notification is done within the same heap.
    FromSameHeap,
}

// ===========================================================================
// Iterators. ================================================================
// ===========================================================================

/// In the case of shared GC, MainIsolate is used for the main isolate and
/// ClientIsolate for the (other) client isolates.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IterateRootsMode {
    MainIsolate,
    ClientIsolate,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SweepingForcedFinalizationMode {
    UnifiedHeap,
    V8Only,
}

/// External strings table is a place where all external strings are
/// registered.  We need to keep track of such strings to properly
/// finalize them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTable {
    pub heap: Ptr<Heap>,
    pub bytes: usize,
    pub old_strings: VectorTaggedImpl,
    /// Used to protect access with --shared-string-table.
    pub mutex: Mutex,
}

impl ExternalStringTable {
    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        self.m().heap = heap;
        self.m().bytes = 0;
        self.m().old_strings = VectorTaggedImpl::new();
        self.mutex.construct();
    }

    #[inline]
    pub unsafe fn get_bytes(&self) -> usize { self.bytes }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ResizeNewSpaceMode {
    Shrink,
    Grow,
    None,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IncrementalMarkingLimit {
    NoLimit,
    SoftLimit,
    HardLimit,
    FallbackForEmbedderLimit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitsComputationResult {
    pub old_generation_allocation_limit: usize,
    pub global_allocation_limit: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHintState {
    /// The time that we entered high responsiveness mode, or |INACTIVE|.
    pub start_time_ms: atomic_2<f64>,
    /// Maximum time spent in high responsiveness mode.
    pub max_time_ms: f64,
    /// Track used to record whether or not high responsiveness mode is active.
    pub track: unique_ptr<NamedTrack, default_delete<NamedTrack>>,
    /// What to tag |track| with when high responsiveness mode is active.
    pub tag: Ptr<i8>,
}

impl GCHintState {
    /// Maximum time spent in high responsiveness mode, in ms.
    #[inline]
    pub unsafe fn max_time(&self) -> f64 { self.max_time_ms }

    /// Sentinel value meaning that we are not currently in high responsiveness
    /// mode.
    pub const INACTIVE: f64 = -1.0;
}

impl Heap {
    #[inline]
    pub unsafe fn increment_dispatch_table_allocations(&self) -> i32 {
        self.m().dispatch_table_allocations = self.dispatch_table_allocations.wrapping_add(1);
        self.dispatch_table_allocations
    }

    #[inline]
    pub unsafe fn dispatch_table_gc_interval(&self) -> i32 { self.dispatch_table_gc_interval }

    #[inline]
    pub unsafe fn set_dispatch_table_gc_interval(&self, interval: i32) {
        self.m().dispatch_table_gc_interval = interval;
    }

    /// These constants control heap configuration based on the physical memory.
    pub const PHYSICAL_MEMORY_TO_OLD_GENERATION_RATIO: usize = 4;

    pub const NEW_LARGE_OBJECT_SPACE_TO_SEMI_SPACE_RATIO: usize = 1;

    pub const DEFAULT_MIN_HEAP_SIZE: usize = (256 * MB as u32) as usize;

    pub const DEFAULT_MAX_HEAP_SIZE: usize = 4 * GB as usize;

    // Limit on the max old generation size imposed by the underlying allocator.

    pub const ALLOCATOR_LIMIT_ON_MAX_OLD_GENERATION_SIZE: usize = PTR_COMPR_CAGE_RESERVATION_SIZE;
}

pub static ALLOCATOR_LIMIT_ON_MAX_OLD_GENERATION_SIZE_STATIC: rt::Const<usize> =
    rt::Const::new(Heap::ALLOCATOR_LIMIT_ON_MAX_OLD_GENERATION_SIZE);

impl Heap {
    pub const TRACE_RING_BUFFER_SIZE: i32 = 512;

    /// The minimum size of a HeapObject on the heap.
    pub const MIN_OBJECT_SIZE_IN_TAGGED_WORDS: i32 = 2;

    #[inline]
    pub unsafe fn try_get_allocation_space_from_index(index: usize) -> optional_2<AllocationSpace> {
        if index > AllocationSpace::LAST_SPACE as usize {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        const { assert!(AllocationSpace::FIRST_SPACE as i32 == 0) };
        optional_2::from_value(AllocationSpace::from_raw(index as u32))
    }

    #[inline]
    pub unsafe fn is_young_generation_collector(collector: GarbageCollector) -> bool {
        matches!(collector, GarbageCollector::SCAVENGER | GarbageCollector::MINOR_MARK_SWEEPER)
    }

    #[inline]
    pub unsafe fn young_generation_collector() -> GarbageCollector {
        if V8_FLAGS.minor_ms.to_value() { GarbageCollector::MINOR_MARK_SWEEPER } else { GarbageCollector::SCAVENGER }
    }

    #[inline]
    pub unsafe fn tracing_track(&self) -> Ptr<NamedTrack> { self.tracing_track.deref() }

    #[inline]
    pub unsafe fn is_gc_tracing_category_enabled(&self) -> bool { *self.gc_tracing_category_enabled != 0 }

    #[inline]
    pub unsafe fn is_gc_extra_tracing_category_enabled(&self) -> bool { *self.gc_extra_tracing_category_enabled != 0 }

    #[inline]
    pub unsafe fn conservative_stack_scanning_mode_for_minor_gc(&self) -> StackScanMode {
        if V8_FLAGS.scavenger_conservative_object_pinning.to_value() {
            return StackScanMode::Full;
        }
        if self.selective_stack_scan_start_address.has_value() {
            rt::dcheck!(self.is_gc_with_stack());
            return StackScanMode::Selective;
        }
        StackScanMode::None
    }

    #[inline]
    pub unsafe fn conservative_stack_scanning_mode_for_major_gc(&self) -> StackScanMode {
        if V8_FLAGS.conservative_stack_scanning.to_value() {
            return StackScanMode::Full;
        }
        if self.selective_stack_scan_start_address.has_value() {
            rt::dcheck!(self.is_gc_with_stack());
            return StackScanMode::Selective;
        }
        StackScanMode::None
    }

    #[inline]
    pub unsafe fn should_use_precise_pinning_for_minor_gc(&self) -> bool {
        V8_FLAGS.scavenger_precise_object_pinning.to_value()
    }

    #[inline]
    pub unsafe fn should_use_precise_pinning_for_major_gc(&self) -> bool { V8_FLAGS.precise_object_pinning.to_value() }

    #[inline]
    pub unsafe fn ephemeron_remembered_set(&self) -> Ptr<EphemeronRememberedSet> { self.ephemeron_remembered_set.get() }

    #[inline]
    pub unsafe fn heap_profiler(&self) -> Ptr<HeapProfiler> { self.heap_profiler.get() }

    #[inline]
    pub unsafe fn set_native_contexts_list(&self, object: TaggedObject) {
        self.native_contexts_list.store(object.ptr(), MEMORY_ORDER_RELEASE);
    }

    #[inline]
    pub unsafe fn native_contexts_list(&self) -> TaggedObject {
        TaggedObject::with_usize(self.native_contexts_list.load(MEMORY_ORDER_ACQUIRE))
    }

    #[inline]
    pub unsafe fn set_dirty_js_finalization_registries_list(&self, object: TaggedObject) {
        self.m().dirty_js_finalization_registries_list = object;
    }

    #[inline]
    pub unsafe fn dirty_js_finalization_registries_list(&self) -> TaggedObject {
        self.dirty_js_finalization_registries_list
    }

    #[inline]
    pub unsafe fn set_dirty_js_finalization_registries_list_tail(&self, object: TaggedObject) {
        self.m().dirty_js_finalization_registries_list_tail = object;
    }

    #[inline]
    pub unsafe fn dirty_js_finalization_registries_list_tail(&self) -> TaggedObject {
        self.dirty_js_finalization_registries_list_tail
    }

    /// Number of mark-sweeps.
    #[inline]
    pub unsafe fn ms_count(&self) -> i32 { self.ms_count as i32 }

    #[inline]
    pub unsafe fn gc_state(&self) -> HeapState {
        AtomicBaseFalse::<HeapState, __cxx_atomic_base_impl<HeapState>>::load(&self.gc_state, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn is_tearing_down(&self) -> bool { matches!(self.gc_state(), HeapState::TEAR_DOWN) }

    #[inline]
    pub unsafe fn is_in_gc(&self) -> bool {
        // Load state only once and store it in local variable. Otherwise multiples
        // loads could return different states on background threads.
        let state = self.gc_state();
        !matches!(state, HeapState::NOT_IN_GC | HeapState::TEAR_DOWN)
    }

    #[inline]
    pub unsafe fn force_oom(&self) -> bool { self.force_oom }

    #[inline]
    pub unsafe fn ignore_local_gc_requests(&self) -> bool { self.ignore_local_gc_requests_depth > 0 }

    #[inline]
    pub unsafe fn is_allocation_observer_active(&self) -> bool { self.pause_allocation_observers_depth == 0 }

    #[inline]
    pub unsafe fn safepoint(&self) -> Ptr<IsolateSafepoint> { self.safepoint.get() }

    #[inline]
    pub unsafe fn deserialization_complete(&self) -> bool { self.deserialization_complete }

    /// We can only invoke Safepoint() on the main thread local heap after
    /// deserialization is complete. Before that, main_thread_local_heap might be
    /// null.
    #[inline(always)]
    pub unsafe fn can_safepoint(&self) -> bool { self.deserialization_complete() }

    #[inline]
    pub unsafe fn high_memory_pressure(&self) -> bool {
        !matches!(
            AtomicBaseFalse::<MemoryPressureLevel, __cxx_atomic_base_impl<MemoryPressureLevel>>::load(
                &self.memory_pressure_level,
                MEMORY_ORDER_RELAXED
            ),
            MemoryPressureLevel::None
        )
    }

    #[inline]
    pub unsafe fn new_space(&self) -> Ptr<NewSpace> { self.new_space }

    #[inline]
    pub unsafe fn old_space(&self) -> Ptr<OldSpace> { self.old_space }

    #[inline]
    pub unsafe fn code_space(&self) -> Ptr<CodeSpace> { self.code_space }

    #[inline]
    pub unsafe fn shared_space(&self) -> Ptr<SharedSpace> { self.shared_space }

    #[inline]
    pub unsafe fn lo_space(&self) -> Ptr<OldLargeObjectSpace> { self.lo_space }

    #[inline]
    pub unsafe fn code_lo_space(&self) -> Ptr<CodeLargeObjectSpace> { self.code_lo_space }

    #[inline]
    pub unsafe fn shared_lo_space(&self) -> Ptr<SharedLargeObjectSpace> { self.shared_lo_space }

    #[inline]
    pub unsafe fn new_lo_space(&self) -> Ptr<NewLargeObjectSpace> { self.new_lo_space }

    #[inline]
    pub unsafe fn read_only_space(&self) -> Ptr<ReadOnlySpace> { self.read_only_space }

    #[inline]
    pub unsafe fn trusted_space(&self) -> Ptr<TrustedSpace> { self.trusted_space }

    #[inline]
    pub unsafe fn shared_trusted_space(&self) -> Ptr<SharedTrustedSpace> { self.shared_trusted_space }

    #[inline]
    pub unsafe fn trusted_lo_space(&self) -> Ptr<TrustedLargeObjectSpace> { self.trusted_lo_space }

    #[inline]
    pub unsafe fn shared_trusted_lo_space(&self) -> Ptr<SharedTrustedLargeObjectSpace> { self.shared_trusted_lo_space }

    #[inline]
    pub unsafe fn shared_allocation_space(&self) -> Ptr<PagedSpace> { self.shared_allocation_space }

    #[inline]
    pub unsafe fn shared_lo_allocation_space(&self) -> Ptr<OldLargeObjectSpace> { self.shared_lo_allocation_space }

    #[inline]
    pub unsafe fn shared_trusted_allocation_space(&self) -> Ptr<SharedTrustedSpace> {
        self.shared_trusted_allocation_space
    }

    #[inline]
    pub unsafe fn shared_trusted_lo_allocation_space(&self) -> Ptr<SharedTrustedLargeObjectSpace> {
        self.shared_trusted_lo_allocation_space
    }

    #[inline]
    pub unsafe fn young_external_pointer_space(&self) -> Ptr<ExternalPointerTableSpace> {
        self.young_external_pointer_space.p()
    }

    #[inline]
    pub unsafe fn old_external_pointer_space(&self) -> Ptr<ExternalPointerTableSpace> {
        self.old_external_pointer_space.p()
    }

    #[inline]
    pub unsafe fn read_only_external_pointer_space(&self) -> Ptr<ExternalPointerTableSpace> {
        self.read_only_external_pointer_space.p()
    }

    #[inline]
    pub unsafe fn cpp_heap_pointer_space(&self) -> Ptr<CppHeapPointerTableSpace> { self.cpp_heap_pointer_space.p() }

    #[inline]
    pub unsafe fn trusted_pointer_space(&self) -> Ptr<ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>> {
        self.trusted_pointer_space.p()
    }

    #[inline]
    pub unsafe fn read_only_trusted_pointer_space(
        &self,
    ) -> Ptr<ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>> {
        self.read_only_trusted_pointer_space.p()
    }

    #[inline]
    pub unsafe fn js_dispatch_table_space(&self) -> Ptr<ExternalEntityTableSpace<JSDispatchEntry, 536870912>> {
        self.js_dispatch_table_space.p()
    }

    #[inline]
    pub unsafe fn read_only_js_dispatch_table_space(
        &self,
    ) -> Ptr<ExternalEntityTableSpace<JSDispatchEntry, 536870912>> {
        self.read_only_js_dispatch_table_space.p()
    }

    // ===========================================================================
    // Getters to other components. ==============================================
    // ===========================================================================

    #[inline]
    pub unsafe fn tracer(&self) -> Ptr<GCTracer> { self.tracer.get() }

    #[inline]
    pub unsafe fn memory_allocator_mut(&self) -> Ptr<MemoryAllocator> { self.memory_allocator.get() }

    #[inline]
    pub unsafe fn memory_allocator(&self) -> Ptr<MemoryAllocator> { self.memory_allocator.get() }

    #[inline]
    pub unsafe fn mark_compact_collector(&self) -> Ptr<MarkCompactCollector> { self.mark_compact_collector.get() }

    #[inline]
    pub unsafe fn minor_mark_sweep_collector(&self) -> Ptr<MinorMarkSweepCollector> {
        self.minor_mark_sweep_collector.get()
    }

    #[inline]
    pub unsafe fn sweeper(&self) -> Ptr<Sweeper> { self.sweeper.get() }

    #[inline]
    pub unsafe fn array_buffer_sweeper(&self) -> Ptr<ArrayBufferSweeper> { self.array_buffer_sweeper.get() }

    #[inline]
    pub unsafe fn code_range(&self) -> Ptr<CodeRange> { self.code_range }

    #[inline]
    pub unsafe fn main_thread_local_heap(&self) -> Ptr<LocalHeap> { self.main_thread_local_heap }

    #[inline]
    pub unsafe fn as_heap(&self) -> Ptr<Self> { self.p() }

    #[inline]
    pub unsafe fn young_pending_allocations(&self) -> Ptr<YoungPendingAllocations> {
        self.young_pending_allocations.get()
    }

    #[inline]
    pub unsafe fn set_is_finalization_registry_cleanup_task_posted(&self, posted: bool) {
        self.m().is_finalization_registry_cleanup_task_posted = posted;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_get_externally_allocated_memory_in_bytes_callback(&self, callback: Option<unsafe fn() -> usize>) {
        self.m().external_memory_callback = callback;
    }

    pub unsafe fn insert_into_remembered_set_from_code_plain(p0: *mut MutablePage, p1: usize) -> i32 {
        Self::insert_into_remembered_set_from_code(Ptr::new(p0), p1)
    }

    // ===========================================================================
    // Incremental marking API. ==================================================
    // ===========================================================================

    #[inline]
    pub unsafe fn gc_flags_for_incremental_marking(&self) -> GCFlags {
        GCFlags::from_flag_gc_flag(if self.should_optimize_for_memory_usage() {
            GCFlag::ReduceMemoryFootprint
        } else {
            GCFlag::NoFlags
        })
    }

    #[inline]
    pub unsafe fn memory_reducer(&self) -> Ptr<MemoryReducerBase> { self.memory_reducer.get() }

    #[inline]
    pub unsafe fn limits(&self) -> Ptr<HeapLimits> { self.limits.get() }

    #[inline]
    pub unsafe fn incremental_marking(&self) -> Ptr<IncrementalMarking> { self.incremental_marking.get() }

    // ===========================================================================
    // Concurrent marking API. ===================================================
    // ===========================================================================

    #[inline]
    pub unsafe fn concurrent_marking(&self) -> Ptr<ConcurrentMarking> { self.concurrent_marking.get() }

    /// For concurrent markers that read the fields of `object` without its lock.
    /// The values are from before a layout change if they were loaded with acquire
    /// semantics, and if afterwards first this returns false and then the map is
    /// still the same.
    #[inline]
    pub unsafe fn is_layout_changing(&self, object: TaggedHeapObject) -> bool {
        self.object_with_changing_layout.load(MEMORY_ORDER_ACQUIRE) == object.address()
    }

    // ===========================================================================
    // Unified heap (C++) support. ===============================================
    // ===========================================================================

    #[inline]
    pub unsafe fn cpp_heap(&self) -> Ptr<v8_cppgc::CppHeap> { self.cpp_heap }

    #[inline]
    pub unsafe fn max_semi_space_size(&self) -> usize { self.max_semi_space_size }

    #[inline]
    pub unsafe fn initial_semi_space_size(&self) -> usize { self.initial_semispace_size }

    #[inline]
    pub unsafe fn physical_memory(&self) -> usize {
        // Prevent access before its initialization in configure_heap().
        rt::dcheck!(self.configured);
        self.physical_memory
    }

    #[inline]
    pub unsafe fn heap_expansion_mutex(&self) -> Ptr<Mutex> { self.heap_expansion_mutex.p() }

    #[inline]
    pub unsafe fn increment_promoted_objects_size(&self, object_size: usize) {
        self.m().promoted_objects_size = self.promoted_objects_size.wrapping_add(object_size);
    }

    #[inline]
    pub unsafe fn promoted_objects_size(&self) -> usize { self.promoted_objects_size }

    #[inline]
    pub unsafe fn increment_new_space_surviving_object_size(&self, object_size: usize) {
        self.m().new_space_surviving_object_size = self.new_space_surviving_object_size.wrapping_add(object_size);
    }

    #[inline]
    pub unsafe fn new_space_surviving_object_size(&self) -> usize { self.new_space_surviving_object_size }

    #[inline]
    pub unsafe fn survived_young_object_size(&self) -> usize {
        self.promoted_objects_size.wrapping_add(self.new_space_surviving_object_size)
    }

    #[inline]
    pub unsafe fn increment_nodes_died_in_new_space(&self, count: i32) {
        self.m().nodes_died_in_new_space = self.nodes_died_in_new_space.wrapping_add(count);
    }

    #[inline]
    pub unsafe fn increment_nodes_copied_in_new_space(&self) {
        self.m().nodes_copied_in_new_space = self.nodes_copied_in_new_space.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn increment_nodes_promoted(&self) { self.m().nodes_promoted = self.nodes_promoted.wrapping_add(1); }

    #[inline]
    pub unsafe fn increment_young_survivors_counter(&self, survived: usize) {
        self.m().survived_since_last_expansion = self.survived_since_last_expansion.wrapping_add(survived);
    }

    /// Returns true if the last scavenge had a high survival rate, i.e., at least
    /// --scavenger-high-survival-threshold percent of the young generation
    /// capacity survived.
    #[inline]
    pub unsafe fn has_high_young_generation_survival_rate(&self) -> bool { self.high_young_generation_survival_rate }

    #[inline]
    pub unsafe fn set_new_space_allocation_counter_for_testing(&self, new_value: usize) {
        self.m().new_space_allocation_counter = new_value;
    }

    #[inline]
    pub unsafe fn update_old_generation_allocation_counter(&self) {
        self.m().old_generation_allocation_counter_at_last_gc = self.old_generation_allocation_counter();
    }

    #[inline]
    pub unsafe fn old_generation_allocation_counter(&self) -> usize {
        self.old_generation_allocation_counter_at_last_gc.wrapping_add(self.promoted_since_last_gc())
    }

    /// This should be used only for testing.
    #[inline]
    pub unsafe fn set_old_generation_allocation_counter_at_last_gc(&self, new_value: usize) {
        self.m().old_generation_allocation_counter_at_last_gc = new_value;
    }

    #[inline]
    pub unsafe fn gc_count(&self) -> GCEpoch { self.gc_count }

    #[inline]
    pub unsafe fn is_current_gc_forced(&self) -> bool { self.is_current_gc_forced }

    #[inline]
    pub unsafe fn current_or_last_garbage_collector(&self) -> GarbageCollector {
        self.current_or_last_garbage_collector
    }

    /// Returns whether the currently in-progress GC should avoid increasing the
    /// ages on any objects that live for a set number of collections.
    #[inline]
    pub unsafe fn should_current_gc_keep_ages_unchanged(&self) -> bool {
        self.is_current_gc_forced || self.is_current_gc_for_heap_profiler
    }

    #[inline]
    pub unsafe fn has_heap_object_allocation_tracker(&self) -> bool { !self.allocation_trackers.empty() }

    // ===========================================================================
    // Sweeping. =================================================================
    // ===========================================================================

    #[inline]
    pub unsafe fn sweeping_in_progress(&self) -> bool { self.sweeper.sweeping_in_progress() }

    #[inline]
    pub unsafe fn sweeping_in_progress_for_space(&self, space: AllocationSpace) -> bool {
        self.sweeper.sweeping_in_progress_for_space(space)
    }

    #[inline]
    pub unsafe fn minor_sweeping_in_progress(&self) -> bool { self.sweeper.minor_sweeping_in_progress() }

    #[inline]
    pub unsafe fn major_sweeping_in_progress(&self) -> bool { self.sweeper.major_sweeping_in_progress() }

    #[inline]
    pub unsafe fn get_random_mmap_addr(&self) -> Ptr<rt::c_void> {
        let result = get_random_mmap_addr();
        result
    }

    #[inline]
    pub unsafe fn should_reduce_memory(&self) -> bool {
        bitand_4(self.current_gc_flags, GCFlag::ReduceMemoryFootprint).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn is_last_resort_gc(&self) -> bool {
        bitand_4(self.current_gc_flags, GCFlag::LastResort).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn marking_state(&self) -> Ptr<MarkingState> { self.marking_state.p() }

    #[inline]
    pub unsafe fn non_atomic_marking_state(&self) -> Ptr<NonAtomicMarkingState> { self.non_atomic_marking_state.p() }

    #[inline]
    pub unsafe fn is_inline_allocation_enabled(&self) -> bool { self.inline_allocation_enabled }

    #[inline]
    pub unsafe fn add_total_allocated_bytes(&self, size: usize) {
        self.total_allocated_bytes.fetch_add(size, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn allocator(&self) -> Ptr<HeapAllocator> { self.heap_allocator }

    #[inline]
    // DCHECK_IMPLIES(new_space(), !v8_flags.sticky_mark_bits);
    pub unsafe fn use_new_space(&self) -> bool {
        !self.new_space().is_null() || FlagValues::STICKY_MARK_BITS.to_value()
    }
}

impl ExternalStringTable {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.mutex.destroy();
        self.old_strings.destroy();
    }
}

impl Heap {
    pub const REMEMBERED_UNMAPPED_PAGES: i32 = 128;

    pub const RETAIN_MAP_ENTRY_SIZE: i32 = 2;

    // ===========================================================================
    // Growing strategy. =========================================================
    // ===========================================================================

    /// For some webpages notify_loading_ended() is never called.
    /// This constant limits the effect of load time on GC.
    /// The value is arbitrary and chosen as the largest load time observed in
    /// v8 browsing benchmarks.
    pub const MAX_LOAD_TIME_MS: i32 = 7000;

    /// We use this timeout in case the embedder doesn't ever reset the input
    /// handling state. Note that input may actually be relatively long in a few
    /// cases, such as scrolling.
    /// The value is arbitrary; it was chosen to match a similar timeout in
    /// Chrome.
    pub const MAX_INPUT_HANDLING_TIME_MS: i32 = 3000;

    #[inline]
    pub unsafe fn always_allocate(&self) -> bool { self.always_allocate_scope_count.to_value() != 0 }

    #[inline]
    pub unsafe fn minor_gc_job(&self) -> Ptr<MinorGCJob> { self.minor_gc_job.get() }

    #[inline]
    pub unsafe fn set_force_oom(&self, value: bool) { self.m().force_oom = value; }

    #[inline]
    pub unsafe fn set_force_gc_on_next_allocation(&self, value: bool) { self.m().force_gc_on_next_allocation = value; }

    #[inline]
    pub unsafe fn memory_measurement(&self) -> Ptr<MemoryMeasurement> { self.memory_measurement.get() }

    #[inline]
    pub unsafe fn allocation_type_for_in_place_internalizable_strings(&self) -> AllocationType {
        self.allocation_type_for_in_place_internalizable_strings
    }

    pub const MMAP_REGION_MASK: usize = 0xFFFFFFFF;
}

/// When changing any of these fields please also update cs/crash::ReadHeapStats.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CageStats {
    pub start: HexAddress,
    pub size: ByteSize,
    pub free_size: ByteSize,
    pub largest_free_region: ByteSize,
    pub last_allocation_status: BoundedPageAllocatorAllocationStatus,
}

/// When changing any of these fields please also update cs/crash::ReadHeapStats.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStats {
    pub start_marker: isize,
    pub ro_space_size: ByteSize,
    pub ro_space_capacity: ByteSize,
    pub new_space_size: ByteSize,
    pub new_space_capacity: ByteSize,
    pub old_space_size: ByteSize,
    pub old_space_capacity: ByteSize,
    pub code_space_size: ByteSize,
    pub code_space_capacity: ByteSize,
    pub map_space_size: ByteSize,
    pub map_space_capacity: ByteSize,
    pub lo_space_size: ByteSize,
    pub code_lo_space_size: ByteSize,
    pub global_handle_count: usize,
    pub weak_global_handle_count: usize,
    pub pending_global_handle_count: usize,
    pub near_death_global_handle_count: usize,
    pub free_global_handle_count: usize,
    pub memory_allocator_size: ByteSize,
    pub memory_allocator_capacity: ByteSize,
    pub malloced_memory: ByteSize,
    pub malloced_peak_memory: ByteSize,
    pub isolate_count: usize,
    pub native_context_count: usize,
    pub last_os_error: usize,
    pub is_main_isolate: bool,
    pub main_cage: CageStats,
    pub trusted_cage: CageStats,
    pub code_cage: CageStats,
    pub last_few_messages: [i8; (Heap::TRACE_RING_BUFFER_SIZE + 1) as usize],
    pub end_marker: isize,
}

impl HeapStats {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().start_marker = 0;
        self.m().ro_space_size = rt::zeroed!(ByteSize);
        self.m().ro_space_capacity = rt::zeroed!(ByteSize);
        self.m().new_space_size = rt::zeroed!(ByteSize);
        self.m().new_space_capacity = rt::zeroed!(ByteSize);
        self.m().old_space_size = rt::zeroed!(ByteSize);
        self.m().old_space_capacity = rt::zeroed!(ByteSize);
        self.m().code_space_size = rt::zeroed!(ByteSize);
        self.m().code_space_capacity = rt::zeroed!(ByteSize);
        self.m().map_space_size = rt::zeroed!(ByteSize);
        self.m().map_space_capacity = rt::zeroed!(ByteSize);
        self.m().lo_space_size = rt::zeroed!(ByteSize);
        self.m().code_lo_space_size = rt::zeroed!(ByteSize);
        self.m().global_handle_count = 0;
        self.m().weak_global_handle_count = 0;
        self.m().pending_global_handle_count = 0;
        self.m().near_death_global_handle_count = 0;
        self.m().free_global_handle_count = 0;
        self.m().memory_allocator_size = rt::zeroed!(ByteSize);
        self.m().memory_allocator_capacity = rt::zeroed!(ByteSize);
        self.m().malloced_memory = rt::zeroed!(ByteSize);
        self.m().malloced_peak_memory = rt::zeroed!(ByteSize);
        self.m().isolate_count = 0;
        self.m().native_context_count = 0;
        self.m().last_os_error = 0;
        self.m().is_main_isolate = false;
        self.m().main_cage = CageStats {
            start: rt::zeroed!(HexAddress),
            size: rt::zeroed!(ByteSize),
            free_size: rt::zeroed!(ByteSize),
            largest_free_region: rt::zeroed!(ByteSize),
            last_allocation_status: BoundedPageAllocatorAllocationStatus::Success,
        };
        self.m().trusted_cage = CageStats {
            start: rt::zeroed!(HexAddress),
            size: rt::zeroed!(ByteSize),
            free_size: rt::zeroed!(ByteSize),
            largest_free_region: rt::zeroed!(ByteSize),
            last_allocation_status: BoundedPageAllocatorAllocationStatus::Success,
        };
        self.m().code_cage = CageStats {
            start: rt::zeroed!(HexAddress),
            size: rt::zeroed!(ByteSize),
            free_size: rt::zeroed!(ByteSize),
            largest_free_region: rt::zeroed!(ByteSize),
            last_allocation_status: BoundedPageAllocatorAllocationStatus::Success,
        };
        self.m().last_few_messages = [0; (Heap::TRACE_RING_BUFFER_SIZE + 1) as usize];
        self.m().end_marker = 0;
    }

    pub const START_MARKER: i32 = -557130240;

    pub const END_MARKER: i32 = -557130239;
}

/// Disables GC for all allocations. It should not be used
/// outside heap, deserializer, and isolate bootstrap.
/// Use AlwaysAllocateScopeForTesting in tests.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlwaysAllocateScope {
    pub heap: Ptr<Heap>,
}

impl rt::Destroy for AlwaysAllocateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut AlwaysAllocateScope) { AlwaysAllocateScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksScope {
    pub heap: Ptr<Heap>,
}

impl rt::Destroy for GCCallbacksScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut GCCallbacksScope) { GCCallbacksScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlwaysAllocateScopeForTesting {
    pub scope: AlwaysAllocateScope,
}

impl AlwaysAllocateScopeForTesting {
    #[inline]
    pub unsafe fn destroy(&self) { self.scope.destroy(); }
}

impl rt::Destroy for AlwaysAllocateScopeForTesting {
    #[inline(always)]
    unsafe fn destroy(this: *mut AlwaysAllocateScopeForTesting) { AlwaysAllocateScopeForTesting::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePageMemoryModificationScopeForDebugging {
    pub rwx_write_scope: RwxMemoryWriteScope,
}

impl rt::Destroy for CodePageMemoryModificationScopeForDebugging {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodePageMemoryModificationScopeForDebugging) {
        CodePageMemoryModificationScopeForDebugging::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IgnoreLocalGCRequests {
    pub heap: Ptr<Heap>,
}

impl rt::Destroy for IgnoreLocalGCRequests {
    #[inline(always)]
    unsafe fn destroy(this: *mut IgnoreLocalGCRequests) { IgnoreLocalGCRequests::destroy(&*this) }
}

/// Space iterator for iterating over all the paged spaces of the heap: Map
/// space, old space and code space. Returns each space in turn, and null when it
/// is done.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpaceIterator {
    pub heap: Ptr<Heap>,
    pub counter: i32,
}

impl PagedSpaceIterator {
    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>) -> Self {
        Self { heap, counter: AllocationSpace::FIRST_GROWABLE_PAGED_SPACE as i32 }
    }
}

/// A HeapObjectIterator provides iteration over the entire non-read-only heap.
/// It aggregates the specific iterators for the different spaces as these can
/// only iterate over one space only.
///
/// HeapObjectIterator ensures there is no allocation during its lifetime (using
/// an embedded DisallowGarbageCollection instance).
///
/// HeapObjectIterator can skip free list nodes (that is, de-allocated heap
/// objects that still remain in the heap).
///
/// See ReadOnlyHeapObjectIterator if you need to iterate over read-only space
/// objects, or CombinedHeapObjectIterator if you need to iterate over both
/// heaps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectIterator {
    pub heap: Ptr<Heap>,
    /// The safepoint scope pointer is null if a scope already existed when the
    /// iterator was created (i.e. when using the constructor that passes a
    /// safepoint_scope reference).
    /// nullable
    pub safepoint_scope: unique_ptr<SafepointScope, default_delete<SafepointScope>>,
    pub filter: unique_ptr<HeapObjectsFilter, default_delete<HeapObjectsFilter>>,
    /// Space iterator for iterating all the spaces.
    pub space_iterator: SpaceIterator,
    /// Object iterator for the space currently being iterated.
    pub object_iterator: unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HeapObjectsFiltering {
    NoFiltering,
    FilterUnreachable,
}

impl rt::Destroy for HeapObjectIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut HeapObjectIterator) { HeapObjectIterator::destroy(&*this) }
}

/// Abstract base class for checking whether a weak object should be retained.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakObjectRetainer {
    pub vptr: Ptr<rt::Table>,
}

impl WeakObjectRetainer {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(WEAK_OBJECT_RETAINER_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}

    /// Return whether this object should be retained. If nullptr is returned the
    /// object has no references. Otherwise the address of the retained object
    /// should be returned as in some GC situations the object has been moved.
    #[inline(always)]
    pub unsafe fn retain_as(&self, object: TaggedObject) -> TaggedObject {
        ((*self.p().cast::<Ptr<WeakObjectRetainerVtable>>()).retain_as)(self.p().raw(), rt::same_bytes(object))
    }

    /// Return whether updated slots should be recorded.
    #[inline(always)]
    pub unsafe fn should_record_slots(&self) -> bool {
        ((*self.p().cast::<Ptr<WeakObjectRetainerVtable>>()).should_record_slots)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn record_slot(&self, host: TaggedHeapObject, slot: CompressedObjectSlot, object: TaggedHeapObject) {
        ((*self.p().cast::<Ptr<WeakObjectRetainerVtable>>()).record_slot)(
            self.p().raw(),
            rt::same_bytes(host),
            rt::same_bytes(slot),
            rt::same_bytes(object),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakObjectRetainerVtable {
    pub destroy: unsafe fn(*mut WeakObjectRetainer),
    pub delete: unsafe fn(*mut WeakObjectRetainer),
    pub retain_as: unsafe fn(*mut WeakObjectRetainer, usize) -> TaggedObject,
    pub should_record_slots: unsafe fn(*const WeakObjectRetainer) -> bool,
    pub record_slot: unsafe fn(*mut WeakObjectRetainer, usize, usize, usize),
}

pub static WEAK_OBJECT_RETAINER_VTABLE: rt::Const<(rt::VTable<WeakObjectRetainerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WeakObjectRetainerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            retain_as: |p0, p1| rt::pure_virtual(),
            should_record_slots: |p0| rt::pure_virtual(),
            record_slot: |p0, p1, p2, p3| rt::pure_virtual(),
        },
    },));

/// -----------------------------------------------------------------------------
/// Allows observation of heap object allocations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectAllocationTracker {
    pub vptr: Ptr<rt::Table>,
}

impl HeapObjectAllocationTracker {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(HEAP_OBJECT_ALLOCATION_TRACKER_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn allocation_event(&self, addr: usize, size: i32) {
        ((*self.p().cast::<Ptr<HeapObjectAllocationTrackerVtable>>()).allocation_event)(self.p().raw(), addr, size)
    }

    #[inline(always)]
    pub unsafe fn dyn_move_event(&self, from: usize, to: usize, size: i32) {
        ((*self.p().cast::<Ptr<HeapObjectAllocationTrackerVtable>>()).move_event)(self.p().raw(), from, to, size)
    }

    #[inline]
    pub unsafe fn move_event(&self, from: usize, to: usize, size: i32) {}

    #[inline(always)]
    pub unsafe fn dyn_update_object_size_event(&self, addr: usize, size: i32) {
        ((*self.p().cast::<Ptr<HeapObjectAllocationTrackerVtable>>()).update_object_size_event)(
            self.p().raw(),
            addr,
            size,
        )
    }

    #[inline]
    pub unsafe fn update_object_size_event(&self, addr: usize, size: i32) {}

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectAllocationTrackerVtable {
    pub allocation_event: unsafe fn(*mut HeapObjectAllocationTracker, usize, i32),
    pub move_event: unsafe fn(*mut HeapObjectAllocationTracker, usize, usize, i32),
    pub update_object_size_event: unsafe fn(*mut HeapObjectAllocationTracker, usize, i32),
    pub destroy: unsafe fn(*mut HeapObjectAllocationTracker),
    pub delete: unsafe fn(*mut HeapObjectAllocationTracker),
}

pub static HEAP_OBJECT_ALLOCATION_TRACKER_VTABLE: rt::Const<(rt::VTable<HeapObjectAllocationTrackerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HeapObjectAllocationTrackerVtable {
            allocation_event: |p0, p1, p2| rt::pure_virtual(),
            move_event: |p0, p1, p2, p3| unsafe { (*p0).move_event(p1, p2, p3) },
            update_object_size_event: |p0, p1, p2| unsafe { (*p0).update_object_size_event(p1, p2) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

/// Specialized strong root allocator for blocks of Addresses, retained
/// as strong references.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorUsize {
    pub base: StrongRootAllocatorBase,
}

rt::derives!(StrongRootAllocatorUsize, base: StrongRootAllocatorBase);

impl StrongRootAllocatorUsize {
    #[inline]
    pub unsafe fn new(heap_or_isolate: Ptr<Heap>) -> Self {
        Self { base: StrongRootAllocatorBase::new(heap_or_isolate) }
    }

    #[inline]
    pub unsafe fn allocate(&self, n: usize) -> Ptr<usize> { self.allocate_impl(n) }

    #[inline]
    pub unsafe fn deallocate(&self, p: Ptr<usize>, n: usize) { self.deallocate_impl(p, n); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderStackStateScope {
    pub heap: Ptr<Heap>,
    pub old_stack_state: EmbedderStackState,
    pub old_origin: optional_2<EmbedderStackStateOrigin>,
}

impl rt::Destroy for EmbedderStackStateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut EmbedderStackStateScope) { EmbedderStackStateScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisableConservativeStackScanningScopeForTesting {
    pub embedder_scope: EmbedderStackStateScope,
}

impl DisableConservativeStackScanningScopeForTesting {
    #[inline]
    pub unsafe fn destroy(&self) { self.embedder_scope.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        self.embedder_scope.construct(
            heap,
            EmbedderStackStateOrigin::ExplicitInvocation,
            EmbedderStackState::NoHeapPointers,
        );
    }
}

impl rt::Destroy for DisableConservativeStackScanningScopeForTesting {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisableConservativeStackScanningScopeForTesting) {
        DisableConservativeStackScanningScopeForTesting::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppClassNamesAsHeapObjectNameScope {
    pub scope: unique_ptr<ClassNameAsHeapObjectNameScope, default_delete<ClassNameAsHeapObjectNameScope>>,
}

impl rt::Destroy for CppClassNamesAsHeapObjectNameScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppClassNamesAsHeapObjectNameScope) {
        CppClassNamesAsHeapObjectNameScope::destroy(&*this)
    }
}

/// We cannot avoid stale handles to left-trimmed objects, but can only make
/// sure all handles still needed are updated. Filter out a stale pointer
/// and clear the slot to allow post processing of handles (needed because
/// the sweeper might actually free the underlying page).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearStaleLeftTrimmedPointerVisitor {
    pub base: RootVisitor,
    pub heap: Ptr<Heap>,
    pub visitor: Ptr<RootVisitor>,
    pub cage_base: PtrComprCageBase,
}

rt::derives!(ClearStaleLeftTrimmedPointerVisitor, base: RootVisitor);

impl ClearStaleLeftTrimmedPointerVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { RootVisitor::destroy(self); }

    #[inline]
    pub unsafe fn synchronize(&self, tag: SyncTag) { self.visitor.dyn_synchronize(tag); }

    #[inline]
    pub unsafe fn collector(&self) -> GarbageCollector { self.visitor.dyn_collector() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearStaleLeftTrimmedPointerVisitorVtable {
    pub destroy: unsafe fn(*mut ClearStaleLeftTrimmedPointerVisitor),
    pub delete: unsafe fn(*mut ClearStaleLeftTrimmedPointerVisitor),
    pub visit_root_pointers: unsafe fn(*mut ClearStaleLeftTrimmedPointerVisitor, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut ClearStaleLeftTrimmedPointerVisitor, i32, *const i8, usize),
    pub visit_compressed_root_pointers:
        unsafe fn(*mut ClearStaleLeftTrimmedPointerVisitor, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut ClearStaleLeftTrimmedPointerVisitor, usize, usize),
    pub synchronize: unsafe fn(*mut ClearStaleLeftTrimmedPointerVisitor, u32),
    pub collector: unsafe fn(*const ClearStaleLeftTrimmedPointerVisitor) -> i32,
}

pub static CLEAR_STALE_LEFT_TRIMMED_POINTER_VISITOR_VTABLE: rt::Const<(
    rt::VTable<ClearStaleLeftTrimmedPointerVisitorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ClearStaleLeftTrimmedPointerVisitorVtable {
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
        visit_running_code: |p0, p1, p2| unsafe { (*p0).visit_running_code(rt::same_bytes(p1), rt::same_bytes(p2)) },
        synchronize: |p0, p1| unsafe { (*p0).synchronize(SyncTag::from_raw(p1)) },
        collector: |p0| unsafe { (*p0).collector() as i32 },
    },
},));

impl Heap {
    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { Isolate::from_heap(self.p()) }

    pub unsafe fn isolate_raw(p0: *const Self) -> *mut Isolate { (*p0).isolate().raw() }

    /// Check if we run on isolate's main thread.
    #[inline]
    pub unsafe fn is_main_thread(&self) -> bool { self.isolate().thread_id().eq(ThreadId::current()) }

    #[inline(always)]
    pub unsafe fn external_memory(&self) -> usize { self.external_memory_total.load(MEMORY_ORDER_RELAXED) }

    // ===========================================================================
    // Root set access. ==========================================================
    // ===========================================================================

    /// Shortcut to the roots table stored in the Isolate.
    #[inline(always)]
    pub unsafe fn roots_table(&self) -> Ptr<RootsTable> { self.isolate().roots_table() }

    #[inline]
    pub unsafe fn api_private_symbol_table(&self) -> Tagged<RegisteredSymbolTable> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::ApiPrivateSymbolTable));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn api_symbol_table(&self) -> Tagged<RegisteredSymbolTable> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::ApiSymbolTable));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn arguments_iterator_accessor(&self) -> Tagged<AccessorInfo> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::ArgumentsIteratorAccessor));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn array_buffer_detaching_protector(&self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::ArrayBufferDetachingProtector));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn array_buffer_mutable_protector(&self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::ArrayBufferMutableProtector));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_fulfilled_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(
            *self.roots_table().index_mut(RootIndex::ArrayFromAsyncArrayLikeOnFulfilledSharedFun),
        );
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_rejected_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(
            *self.roots_table().index_mut(RootIndex::ArrayFromAsyncArrayLikeOnRejectedSharedFun),
        );
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_fulfilled_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(
            *self.roots_table().index_mut(RootIndex::ArrayFromAsyncIterableOnFulfilledSharedFun),
        );
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_rejected_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(
            *self.roots_table().index_mut(RootIndex::ArrayFromAsyncIterableOnRejectedSharedFun),
        );
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn array_iterator_protector(&self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::ArrayIteratorProtector));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn array_length_accessor(&self) -> Tagged<AccessorInfo> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::ArrayLengthAccessor));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn array_species_protector(&self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::ArraySpeciesProtector));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_fulfilled_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(
            *self.roots_table().index_mut(RootIndex::AsyncDisposableStackOnFulfilledSharedFun),
        );
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_rejected_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj =
            TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::AsyncDisposableStackOnRejectedSharedFun));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn async_dispose_from_sync_dispose_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj =
            TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::AsyncDisposeFromSyncDisposeSharedFun));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn async_from_sync_iterator_close_sync_and_rethrow_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(
            *self.roots_table().index_mut(RootIndex::AsyncFromSyncIteratorCloseSyncAndRethrowSharedFun),
        );
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn async_function_await_reject_closure_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(
            *self.roots_table().index_mut(RootIndex::AsyncFunctionAwaitRejectClosureSharedFun),
        );
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn async_function_await_resolve_closure_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(
            *self.roots_table().index_mut(RootIndex::AsyncFunctionAwaitResolveClosureSharedFun),
        );
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn async_generator_await_reject_closure_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(
            *self.roots_table().index_mut(RootIndex::AsyncGeneratorAwaitRejectClosureSharedFun),
        );
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn async_generator_await_resolve_closure_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(
            *self.roots_table().index_mut(RootIndex::AsyncGeneratorAwaitResolveClosureSharedFun),
        );
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_reject_closure_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(
            *self.roots_table().index_mut(RootIndex::AsyncGeneratorReturnClosedRejectClosureSharedFun),
        );
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_resolve_closure_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(
            *self.roots_table().index_mut(RootIndex::AsyncGeneratorReturnClosedResolveClosureSharedFun),
        );
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn async_generator_return_resolve_closure_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(
            *self.roots_table().index_mut(RootIndex::AsyncGeneratorReturnResolveClosureSharedFun),
        );
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn async_generator_yield_with_await_resolve_closure_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(
            *self.roots_table().index_mut(RootIndex::AsyncGeneratorYieldWithAwaitResolveClosureSharedFun),
        );
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn async_iterator_prototype_async_dispose_resolve_closure_shared_fun(
        &self,
    ) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(
            *self.roots_table().index_mut(RootIndex::AsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun),
        );
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn async_iterator_value_unwrap_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::AsyncIteratorValueUnwrapSharedFun));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn basic_block_profiling_data(&self) -> Tagged<ArrayList> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::BasicBlockProfilingData));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn bound_function_length_accessor(&self) -> Tagged<AccessorInfo> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::BoundFunctionLengthAccessor));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn bound_function_name_accessor(&self) -> Tagged<AccessorInfo> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::BoundFunctionNameAccessor));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn builtins_constants_table(&self) -> Tagged<FixedArray> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::BuiltinsConstantsTable));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn cached_bigint_divisor(&self) -> TaggedObject {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::CachedBigIntDivisor));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn construct_stub_create_deopt_pc_offset(&self) -> TaggedSmi {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::ConstructStubCreateDeoptPCOffset));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn construct_stub_invoke_deopt_pc_offset(&self) -> TaggedSmi {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::ConstructStubInvokeDeoptPCOffset));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn current_microtask(&self) -> TaggedHeapObject {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::CurrentMicrotask));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn deopt_pc_offset_after_adapt_shadow_stack(&self) -> TaggedSmi {
        let obj =
            TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::DeoptPCOffsetAfterAdaptShadowStack));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn detached_contexts(&self) -> Tagged<WeakArrayList> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::DetachedContexts));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn double_string_cache(&self) -> Tagged<DoubleStringCache> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::DoubleStringCache));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn empty_protected_fixed_array(&self) -> Tagged<ProtectedFixedArray> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::EmptyProtectedFixedArray));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn empty_protected_weak_fixed_array(&self) -> Tagged<ProtectedWeakFixedArray> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::EmptyProtectedWeakFixedArray));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn empty_script(&self) -> Tagged<Script> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::EmptyScript));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn empty_trusted_byte_array(&self) -> Tagged<TrustedByteArray> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::EmptyTrustedByteArray));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn empty_trusted_fixed_array(&self) -> Tagged<TrustedFixedArray> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::EmptyTrustedFixedArray));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn empty_trusted_weak_fixed_array(&self) -> Tagged<TrustedWeakFixedArray> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::EmptyTrustedWeakFixedArray));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn empty_wasm_dispatch_table(&self) -> Tagged<WasmDispatchTable> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::EmptyWasmDispatchTable));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn error_stack_getter_fun_template(&self) -> Tagged<FunctionTemplateInfo> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::ErrorStackGetterSharedFun));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn error_stack_setter_fun_template(&self) -> Tagged<FunctionTemplateInfo> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::ErrorStackSetterSharedFun));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn feedback_vectors_for_profiling_tools(&self) -> TaggedObject {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::FeedbackVectorsForProfilingTools));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn function_length_accessor(&self) -> Tagged<AccessorInfo> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::FunctionLengthAccessor));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn function_name_accessor(&self) -> Tagged<AccessorInfo> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::FunctionNameAccessor));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn function_prototype_accessor(&self) -> Tagged<AccessorInfo> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::FunctionPrototypeAccessor));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn functions_marked_for_disabled_eager_inlining(&self) -> TaggedObject {
        let obj =
            TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::FunctionsMarkedForDisabledEagerInlining));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn functions_marked_for_manual_optimization(&self) -> TaggedObject {
        let obj =
            TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::FunctionsMarkedForManualOptimization));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn interpreter_entry_return_pc_offset(&self) -> TaggedSmi {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::InterpreterEntryReturnPCOffset));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn is_concat_spreadable_protector(&self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::IsConcatSpreadableProtector));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn js_to_wasm_wrappers(&self) -> Tagged<ProtectedWeakFixedArray> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::JSToWasmWrappers));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn last_debugging_id(&self) -> TaggedSmi {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::LastDebuggingId));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn last_script_id(&self) -> TaggedSmi {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::LastScriptId));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn last_stack_trace_id(&self) -> TaggedSmi {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::LastStackTraceId));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn lazy_closure_accessor(&self) -> Tagged<AccessorInfo> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::InstantiateLazyClosureAccessor));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn locals_block_list_cache(&self) -> TaggedHeapObject {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::DebugLocalsBlockListCache));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn map_iterator_protector(&self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::MapIteratorProtector));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn materialized_objects(&self) -> Tagged<FixedArray> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::MaterializedObjects));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn mega_dom_protector(&self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::MegaDOMProtector));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn message_listeners(&self) -> Tagged<ArrayList> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::MessageListeners));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn module_namespace_property_accessor(&self) -> Tagged<AccessorInfo> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::ModuleNamespaceEntryAccessor));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn next_cached_bigint_divisor(&self) -> TaggedObject {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::NextCachedBigIntDivisor));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn next_template_serial_number(&self) -> TaggedSmi {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::NextTemplateSerialNumber));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn no_date_time_configuration_change_protector(&self) -> Tagged<PropertyCell> {
        let obj =
            TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::NoDateTimeConfigurationChangeProtector));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn no_elements_protector(&self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::NoElementsProtector));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn no_profiling_protector(&self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::NoProfilingProtector));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn no_undetectable_objects_protector(&self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::NoUndetectableObjectsProtector));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn number_string_not_regexp_like_protector(&self) -> Tagged<PropertyCell> {
        let obj =
            TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::NumberStringNotRegexpLikeProtector));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn promise_all_resolve_element_closure_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(
            *self.roots_table().index_mut(RootIndex::PromiseAllResolveElementClosureSharedFun),
        );
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn promise_all_settled_reject_element_closure_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(
            *self.roots_table().index_mut(RootIndex::PromiseAllSettledRejectElementClosureSharedFun),
        );
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn promise_all_settled_resolve_element_closure_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(
            *self.roots_table().index_mut(RootIndex::PromiseAllSettledResolveElementClosureSharedFun),
        );
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn promise_any_reject_element_closure_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj =
            TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::PromiseAnyRejectElementClosureSharedFun));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn promise_capability_default_reject_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj =
            TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::PromiseCapabilityDefaultRejectSharedFun));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn promise_capability_default_resolve_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(
            *self.roots_table().index_mut(RootIndex::PromiseCapabilityDefaultResolveSharedFun),
        );
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn promise_catch_finally_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::PromiseCatchFinallySharedFun));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn promise_get_capabilities_executor_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj =
            TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::PromiseGetCapabilitiesExecutorSharedFun));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn promise_hook_protector(&self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::PromiseHookProtector));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn promise_resolve_protector(&self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::PromiseResolveProtector));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn promise_species_protector(&self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::PromiseSpeciesProtector));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn promise_then_finally_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::PromiseThenFinallySharedFun));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn promise_then_protector(&self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::PromiseThenProtector));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn promise_thrower_finally_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::PromiseThrowerFinallySharedFun));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn promise_value_thunk_finally_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::PromiseValueThunkFinallySharedFun));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn proxy_revoke_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::ProxyRevokeSharedFun));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn public_symbol_table(&self) -> Tagged<RegisteredSymbolTable> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::PublicSymbolTable));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn regexp_match_global_atom_cache(&self) -> Tagged<FixedArray> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::RegExpMatchGlobalAtomCache));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn regexp_multiple_cache(&self) -> Tagged<FixedArray> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::RegExpMultipleCache));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn regexp_species_protector(&self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::RegExpSpeciesProtector));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn regexp_split_cache(&self) -> Tagged<FixedArray> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::RegExpSplitCache));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn script_list(&self) -> Tagged<WeakArrayList> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::ScriptList));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn serialized_global_proxy_sizes(&self) -> Tagged<FixedArray> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::SerializedGlobalProxySizes));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn serialized_objects(&self) -> TaggedHeapObject {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::SerializedObjects));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn set_iterator_protector(&self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::SetIteratorProtector));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn shadow_realm_import_value_fulfilled_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(
            *self.roots_table().index_mut(RootIndex::ShadowRealmImportValueFulfilledSharedFun),
        );
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn shared_wasm_memories(&self) -> Tagged<WeakArrayList> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::SharedWasmMemories));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn short_string_cache(&self) -> Tagged<FixedArray> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::ShortStringCache));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn smi_string_cache(&self) -> Tagged<SmiStringCache> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::SmiStringCache));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_fulfilled_sfi(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(
            *self.roots_table().index_mut(RootIndex::SourceTextModuleExecuteAsyncModuleFulfilledSFI),
        );
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_rejected_sfi(&self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_usize(
            *self.roots_table().index_mut(RootIndex::SourceTextModuleExecuteAsyncModuleRejectedSFI),
        );
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn string_iterator_protector(&self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::StringIteratorProtector));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn string_length_accessor(&self) -> Tagged<AccessorInfo> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::StringLengthAccessor));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn string_length_protector(&self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::StringLengthProtector));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn string_split_cache(&self) -> Tagged<FixedArray> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::StringSplitCache));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn string_wrapper_to_primitive_protector(&self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::StringWrapperToPrimitiveProtector));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn typed_array_species_protector(&self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::TypedArraySpeciesProtector));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn value_unavailable_accessor(&self) -> Tagged<AccessorInfo> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::ValueUnavailableAccessor));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn wasm_canonical_rtts(&self) -> Tagged<WeakFixedArray> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::WasmCanonicalRtts));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn wasm_shared_canonical_rtts(&self) -> Tagged<WeakFixedArray> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::WasmSharedCanonicalRtts));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn weak_refs_keep_during_job(&self) -> TaggedHeapObject {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::WeakRefsKeepDuringJob));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn wrapped_function_length_accessor(&self) -> Tagged<AccessorInfo> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::WrappedFunctionLengthAccessor));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn wrapped_function_name_accessor(&self) -> Tagged<AccessorInfo> {
        let obj = TaggedObject::with_usize(*self.roots_table().index_mut(RootIndex::WrappedFunctionNameAccessor));
        unchecked_cast(obj)
    }

    #[inline]
    pub unsafe fn set_accessor_info_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::AccessorInfoMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::AccessorInfoMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_api_private_symbol_table(&self, value: Tagged<RegisteredSymbolTable>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::ApiPrivateSymbolTable)
        );
        *self.roots_table().index_mut(RootIndex::ApiPrivateSymbolTable).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_api_symbol_table(&self, value: Tagged<RegisteredSymbolTable>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::ApiSymbolTable));
        *self.roots_table().index_mut(RootIndex::ApiSymbolTable).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_arguments_marker(&self, value: Tagged<ArgumentsMarker>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::ArgumentsMarker));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::ArgumentsMarker).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_buffer_detaching_protector(&self, value: Tagged<PropertyCell>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::ArrayBufferDetachingProtector)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::ArrayBufferDetachingProtector).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_buffer_mutable_protector(&self, value: Tagged<PropertyCell>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::ArrayBufferMutableProtector)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::ArrayBufferMutableProtector).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_from_async_array_like_on_fulfilled_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::ArrayFromAsyncArrayLikeOnFulfilledSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::ArrayFromAsyncArrayLikeOnFulfilledSharedFun).m() =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_from_async_array_like_on_rejected_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::ArrayFromAsyncArrayLikeOnRejectedSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::ArrayFromAsyncArrayLikeOnRejectedSharedFun).m() =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_from_async_iterable_on_fulfilled_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::ArrayFromAsyncIterableOnFulfilledSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::ArrayFromAsyncIterableOnFulfilledSharedFun).m() =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_from_async_iterable_on_rejected_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::ArrayFromAsyncIterableOnRejectedSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::ArrayFromAsyncIterableOnRejectedSharedFun).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_iterator_protector(&self, value: Tagged<PropertyCell>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::ArrayIteratorProtector)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::ArrayIteratorProtector).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_list_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::ArrayListMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::ArrayListMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_species_protector(&self, value: Tagged<PropertyCell>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::ArraySpeciesProtector)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::ArraySpeciesProtector).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_disposable_stack_on_fulfilled_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::AsyncDisposableStackOnFulfilledSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::AsyncDisposableStackOnFulfilledSharedFun).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_disposable_stack_on_rejected_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::AsyncDisposableStackOnRejectedSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::AsyncDisposableStackOnRejectedSharedFun).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_dispose_from_sync_dispose_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::AsyncDisposeFromSyncDisposeSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::AsyncDisposeFromSyncDisposeSharedFun).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_from_sync_iterator_close_sync_and_rethrow_shared_fun(
        &self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::AsyncFromSyncIteratorCloseSyncAndRethrowSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::AsyncFromSyncIteratorCloseSyncAndRethrowSharedFun).m() =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_function_await_reject_closure_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::AsyncFunctionAwaitRejectClosureSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::AsyncFunctionAwaitRejectClosureSharedFun).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_function_await_resolve_closure_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::AsyncFunctionAwaitResolveClosureSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::AsyncFunctionAwaitResolveClosureSharedFun).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_generator_await_reject_closure_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::AsyncGeneratorAwaitRejectClosureSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::AsyncGeneratorAwaitRejectClosureSharedFun).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_generator_await_resolve_closure_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::AsyncGeneratorAwaitResolveClosureSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::AsyncGeneratorAwaitResolveClosureSharedFun).m() =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_generator_return_closed_reject_closure_shared_fun(
        &self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::AsyncGeneratorReturnClosedRejectClosureSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::AsyncGeneratorReturnClosedRejectClosureSharedFun).m() =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_generator_return_closed_resolve_closure_shared_fun(
        &self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::AsyncGeneratorReturnClosedResolveClosureSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::AsyncGeneratorReturnClosedResolveClosureSharedFun).m() =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_generator_return_resolve_closure_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::AsyncGeneratorReturnResolveClosureSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::AsyncGeneratorReturnResolveClosureSharedFun).m() =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_generator_yield_with_await_resolve_closure_shared_fun(
        &self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::AsyncGeneratorYieldWithAwaitResolveClosureSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::AsyncGeneratorYieldWithAwaitResolveClosureSharedFun).m() =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_iterator_prototype_async_dispose_resolve_closure_shared_fun(
        &self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(
                    RootIndex::AsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun
                )
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::AsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun).m() =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_iterator_value_unwrap_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::AsyncIteratorValueUnwrapSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::AsyncIteratorValueUnwrapSharedFun).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_atom_regexp_data_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::AtomRegExpDataMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::AtomRegExpDataMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_basic_block_counters_marker(&self, value: Tagged<BasicBlockCountersMarker>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::BasicBlockCountersMarker)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::BasicBlockCountersMarker).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_basic_block_profiling_data(&self, value: Tagged<ArrayList>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::BasicBlockProfilingData)
        );
        *self.roots_table().index_mut(RootIndex::BasicBlockProfilingData).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_bigint_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::BigIntMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::BigIntMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_boolean_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::BooleanMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::BooleanMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_builtins_constants_table(&self, value: Tagged<FixedArray>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::BuiltinsConstantsTable)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::BuiltinsConstantsTable).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_byte_array_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::ByteArrayMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::ByteArrayMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_bytecode_array_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::BytecodeArrayMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::BytecodeArrayMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_cached_bigint_divisor(&self, value: TaggedObject) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::CachedBigIntDivisor)
        );
        *self.roots_table().index_mut(RootIndex::CachedBigIntDivisor).m() = value.ptr();
    }

    #[inline]
    pub unsafe fn set_cell_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::CellMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::CellMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_closure_feedback_cell_array_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::ClosureFeedbackCellArrayMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::ClosureFeedbackCellArrayMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_code_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::CodeMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::CodeMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_construct_stub_create_deopt_pc_offset(&self, value: TaggedSmi) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::ConstructStubCreateDeoptPCOffset)
        );
        *self.roots_table().index_mut(RootIndex::ConstructStubCreateDeoptPCOffset).m() = value.ptr();
    }

    #[inline]
    pub unsafe fn set_construct_stub_invoke_deopt_pc_offset(&self, value: TaggedSmi) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::ConstructStubInvokeDeoptPCOffset)
        );
        *self.roots_table().index_mut(RootIndex::ConstructStubInvokeDeoptPCOffset).m() = value.ptr();
    }

    #[inline]
    pub unsafe fn set_context_cell_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::ContextCellMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::ContextCellMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_coverage_info_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::CoverageInfoMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::CoverageInfoMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_cpp_gc_managed_base_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::CppGCManagedBaseMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::CppGCManagedBaseMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_cpp_heap_external_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::CppHeapExternalMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::CppHeapExternalMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_current_microtask(&self, value: TaggedHeapObject) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::CurrentMicrotask)
        );
        *self.roots_table().index_mut(RootIndex::CurrentMicrotask).m() = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_debug_info_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::DebugInfoMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::DebugInfoMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_deopt_pc_offset_after_adapt_shadow_stack(&self, value: TaggedSmi) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::DeoptPCOffsetAfterAdaptShadowStack)
        );
        *self.roots_table().index_mut(RootIndex::DeoptPCOffsetAfterAdaptShadowStack).m() = value.ptr();
    }

    #[inline]
    pub unsafe fn set_descriptor_array_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::DescriptorArrayMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::DescriptorArrayMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_detached_contexts(&self, value: Tagged<WeakArrayList>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::DetachedContexts)
        );
        *self.roots_table().index_mut(RootIndex::DetachedContexts).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_dictionary_template_info_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::DictionaryTemplateInfoMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::DictionaryTemplateInfoMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_double_string_cache(&self, value: Tagged<DoubleStringCache>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::DoubleStringCache)
        );
        *self.roots_table().index_mut(RootIndex::DoubleStringCache).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_double_string_cache_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::DoubleStringCacheMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::DoubleStringCacheMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_embedder_data_array_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::EmbedderDataArrayMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::EmbedderDataArrayMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_array_boilerplate_description(&self, value: Tagged<ArrayBoilerplateDescription>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::EmptyArrayBoilerplateDescription)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::EmptyArrayBoilerplateDescription).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_array_list(&self, value: Tagged<ArrayList>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::EmptyArrayList));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::EmptyArrayList).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_byte_array(&self, value: Tagged<ByteArray>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::EmptyByteArray));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::EmptyByteArray).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_closure_feedback_cell_array(&self, value: Tagged<ClosureFeedbackCellArray>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::EmptyClosureFeedbackCellArray)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::EmptyClosureFeedbackCellArray).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_descriptor_array(&self, value: Tagged<DescriptorArray>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::EmptyDescriptorArray)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::EmptyDescriptorArray).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_enum_cache(&self, value: Tagged<EnumCache>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::EmptyEnumCache));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::EmptyEnumCache).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_feedback_metadata(&self, value: Tagged<FeedbackMetadata>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::EmptyFeedbackMetadata)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::EmptyFeedbackMetadata).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_fixed_array(&self, value: Tagged<FixedArray>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::EmptyFixedArray));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::EmptyFixedArray).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_function_scope_info(&self, value: Tagged<ScopeInfo>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::EmptyFunctionScopeInfo)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::EmptyFunctionScopeInfo).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_object_boilerplate_description(&self, value: Tagged<ObjectBoilerplateDescription>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::EmptyObjectBoilerplateDescription)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::EmptyObjectBoilerplateDescription).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_ordered_hash_map(&self, value: Tagged<OrderedHashMap>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::EmptyOrderedHashMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::EmptyOrderedHashMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_ordered_hash_set(&self, value: Tagged<OrderedHashSet>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::EmptyOrderedHashSet)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::EmptyOrderedHashSet).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_ordered_property_dictionary(&self, value: Tagged<OrderedNameDictionary>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::EmptyOrderedPropertyDictionary)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::EmptyOrderedPropertyDictionary).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_property_array(&self, value: Tagged<PropertyArray>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::EmptyPropertyArray)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::EmptyPropertyArray).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_property_dictionary(&self, value: Tagged<NameDictionary>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::EmptyPropertyDictionary)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::EmptyPropertyDictionary).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_protected_fixed_array(&self, value: Tagged<ProtectedFixedArray>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::EmptyProtectedFixedArray)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::EmptyProtectedFixedArray).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_protected_weak_fixed_array(&self, value: Tagged<ProtectedWeakFixedArray>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::EmptyProtectedWeakFixedArray)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::EmptyProtectedWeakFixedArray).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_scope_info(&self, value: Tagged<ScopeInfo>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::EmptyScopeInfo));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::EmptyScopeInfo).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_script(&self, value: Tagged<Script>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::EmptyScript));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::EmptyScript).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_slow_element_dictionary(&self, value: Tagged<NumberDictionary>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::EmptySlowElementDictionary)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::EmptySlowElementDictionary).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_string(&self, value: Tagged<InternalizedString>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::KemptyString));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::KemptyString).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_swiss_property_dictionary(&self, value: Tagged<SwissNameDictionary>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::EmptySwissPropertyDictionary)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::EmptySwissPropertyDictionary).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_symbol_table(&self, value: Tagged<RegisteredSymbolTable>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::EmptySymbolTable)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::EmptySymbolTable).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_trusted_byte_array(&self, value: Tagged<TrustedByteArray>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::EmptyTrustedByteArray)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::EmptyTrustedByteArray).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_trusted_fixed_array(&self, value: Tagged<TrustedFixedArray>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::EmptyTrustedFixedArray)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::EmptyTrustedFixedArray).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_trusted_weak_fixed_array(&self, value: Tagged<TrustedWeakFixedArray>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::EmptyTrustedWeakFixedArray)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::EmptyTrustedWeakFixedArray).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_wasm_dispatch_table(&self, value: Tagged<WasmDispatchTable>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::EmptyWasmDispatchTable)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::EmptyWasmDispatchTable).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_weak_array_list(&self, value: Tagged<WeakArrayList>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::EmptyWeakArrayList)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::EmptyWeakArrayList).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_weak_fixed_array(&self, value: Tagged<WeakFixedArray>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::EmptyWeakFixedArray)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::EmptyWeakFixedArray).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_ephemeron_hash_table_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::EphemeronHashTableMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::EphemeronHashTableMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_error_stack_getter_fun_template(&self, value: Tagged<FunctionTemplateInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::ErrorStackGetterSharedFun)
        );
        *self.roots_table().index_mut(RootIndex::ErrorStackGetterSharedFun).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_error_stack_setter_fun_template(&self, value: Tagged<FunctionTemplateInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::ErrorStackSetterSharedFun)
        );
        *self.roots_table().index_mut(RootIndex::ErrorStackSetterSharedFun).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_exception(&self, value: Tagged<ExceptionHole>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::Exception));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::Exception).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_external_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::ExternalMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::ExternalMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_false_value(&self, value: Tagged<False>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::FalseValue));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::FalseValue).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_feedback_metadata_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::FeedbackMetadataArrayMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::FeedbackMetadataArrayMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_feedback_vector_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::FeedbackVectorMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::FeedbackVectorMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_feedback_vectors_for_profiling_tools(&self, value: TaggedObject) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::FeedbackVectorsForProfilingTools)
        );
        *self.roots_table().index_mut(RootIndex::FeedbackVectorsForProfilingTools).m() = value.ptr();
    }

    #[inline]
    pub unsafe fn set_fixed_array_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::FixedArrayMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::FixedArrayMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_fixed_cow_array_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::FixedCOWArrayMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::FixedCOWArrayMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_fixed_double_array_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::FixedDoubleArrayMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::FixedDoubleArrayMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_foreign_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::ForeignMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::ForeignMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_free_space_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::FreeSpaceMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::FreeSpaceMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_function_template_info_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::FunctionTemplateInfoMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::FunctionTemplateInfoMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_functions_marked_for_disabled_eager_inlining(&self, value: TaggedObject) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::FunctionsMarkedForDisabledEagerInlining)
        );
        *self.roots_table().index_mut(RootIndex::FunctionsMarkedForDisabledEagerInlining).m() = value.ptr();
    }

    #[inline]
    pub unsafe fn set_functions_marked_for_manual_optimization(&self, value: TaggedObject) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::FunctionsMarkedForManualOptimization)
        );
        *self.roots_table().index_mut(RootIndex::FunctionsMarkedForManualOptimization).m() = value.ptr();
    }

    #[inline]
    pub unsafe fn set_global_dictionary_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::GlobalDictionaryMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::GlobalDictionaryMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_global_property_cell_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::GlobalPropertyCellMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::GlobalPropertyCellMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_global_this_binding_scope_info(&self, value: Tagged<ScopeInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::GlobalThisBindingScopeInfo)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::GlobalThisBindingScopeInfo).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_hash_seed(&self, value: Tagged<HashSeedWrapper>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::HashSeed));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::HashSeed).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_hash_seed_wrapper_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::HashSeedWrapperMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::HashSeedWrapperMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_hash_table_hole_value(&self, value: Tagged<HashTableHole>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::HashTableHoleValue)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::HashTableHoleValue).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_hash_table_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::HashTableMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::HashTableMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_heap_number_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::HeapNumberMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::HeapNumberMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_hole_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::HoleMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::HoleMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_hole_nan_value(&self, value: Tagged<HeapNumber>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::HoleNanValue));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::HoleNanValue).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_infinity_value(&self, value: Tagged<HeapNumber>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::InfinityValue));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::InfinityValue).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_instruction_stream_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::InstructionStreamMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::InstructionStreamMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_interceptor_info_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::InterceptorInfoMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::InterceptorInfoMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_interpreter_data_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::InterpreterDataMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::InterpreterDataMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_interpreter_entry_return_pc_offset(&self, value: TaggedSmi) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::InterpreterEntryReturnPCOffset)
        );
        *self.roots_table().index_mut(RootIndex::InterpreterEntryReturnPCOffset).m() = value.ptr();
    }

    #[inline]
    pub unsafe fn set_invalid_prototype_validity_cell(&self, value: Tagged<Cell>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::InvalidPrototypeValidityCell)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::InvalidPrototypeValidityCell).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_ir_regexp_data_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::IrRegExpDataMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::IrRegExpDataMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_is_concat_spreadable_protector(&self, value: Tagged<PropertyCell>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::IsConcatSpreadableProtector)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::IsConcatSpreadableProtector).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_js_to_wasm_wrappers(&self, value: Tagged<ProtectedWeakFixedArray>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::JSToWasmWrappers)
        );
        *self.roots_table().index_mut(RootIndex::JSToWasmWrappers).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_last_debugging_id(&self, value: TaggedSmi) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::LastDebuggingId));
        *self.roots_table().index_mut(RootIndex::LastDebuggingId).m() = value.ptr();
    }

    #[inline]
    pub unsafe fn set_last_script_id(&self, value: TaggedSmi) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::LastScriptId));
        *self.roots_table().index_mut(RootIndex::LastScriptId).m() = value.ptr();
    }

    #[inline]
    pub unsafe fn set_last_stack_trace_id(&self, value: TaggedSmi) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::LastStackTraceId)
        );
        *self.roots_table().index_mut(RootIndex::LastStackTraceId).m() = value.ptr();
    }

    #[inline]
    pub unsafe fn set_locals_block_list_cache(&self, value: TaggedHeapObject) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::DebugLocalsBlockListCache)
        );
        *self.roots_table().index_mut(RootIndex::DebugLocalsBlockListCache).m() = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_many_closures_cell(&self, value: Tagged<FeedbackCell>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::ManyClosuresCell)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::ManyClosuresCell).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_many_closures_cell_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::ManyClosuresCellMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::ManyClosuresCellMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_map_iterator_protector(&self, value: Tagged<PropertyCell>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::MapIteratorProtector)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::MapIteratorProtector).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_materialized_objects(&self, value: Tagged<FixedArray>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::MaterializedObjects)
        );
        *self.roots_table().index_mut(RootIndex::MaterializedObjects).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_max_safe_integer(&self, value: Tagged<HeapNumber>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::MaxSafeInteger));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::MaxSafeInteger).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_max_uint_32(&self, value: Tagged<HeapNumber>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::MaxUInt32));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::MaxUInt32).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_mega_dom_handler_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::MegaDomHandlerMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::MegaDomHandlerMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_mega_dom_protector(&self, value: Tagged<PropertyCell>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::MegaDOMProtector)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::MegaDOMProtector).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_message_listeners(&self, value: Tagged<ArrayList>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::MessageListeners)
        );
        *self.roots_table().index_mut(RootIndex::MessageListeners).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_message_object_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::JSMessageObjectMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::JSMessageObjectMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_meta_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::MetaMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::MetaMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_minus_infinity_value(&self, value: Tagged<HeapNumber>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::MinusInfinityValue)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::MinusInfinityValue).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_minus_zero_value(&self, value: Tagged<HeapNumber>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::MinusZeroValue));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::MinusZeroValue).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_module_info_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::ModuleInfoMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::ModuleInfoMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_name_dictionary_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::NameDictionaryMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::NameDictionaryMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_name_to_index_hash_table_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::NameToIndexHashTableMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::NameToIndexHashTableMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_nan_value(&self, value: Tagged<HeapNumber>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::NanValue));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::NanValue).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_native_scope_info(&self, value: Tagged<ScopeInfo>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::NativeScopeInfo));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::NativeScopeInfo).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_next_cached_bigint_divisor(&self, value: TaggedObject) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::NextCachedBigIntDivisor)
        );
        *self.roots_table().index_mut(RootIndex::NextCachedBigIntDivisor).m() = value.ptr();
    }

    #[inline]
    pub unsafe fn set_next_template_serial_number(&self, value: TaggedSmi) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::NextTemplateSerialNumber)
        );
        *self.roots_table().index_mut(RootIndex::NextTemplateSerialNumber).m() = value.ptr();
    }

    #[inline]
    pub unsafe fn set_no_closures_cell_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::NoClosuresCellMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::NoClosuresCellMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_no_date_time_configuration_change_protector(&self, value: Tagged<PropertyCell>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::NoDateTimeConfigurationChangeProtector)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::NoDateTimeConfigurationChangeProtector).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_no_elements_protector(&self, value: Tagged<PropertyCell>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::NoElementsProtector)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::NoElementsProtector).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_no_profiling_protector(&self, value: Tagged<PropertyCell>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::NoProfilingProtector)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::NoProfilingProtector).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_no_undetectable_objects_protector(&self, value: Tagged<PropertyCell>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::NoUndetectableObjectsProtector)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::NoUndetectableObjectsProtector).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_noop_indexed_interceptor_info(&self, value: Tagged<InterceptorInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::NoOpIndexedInterceptorInfo)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::NoOpIndexedInterceptorInfo).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_noop_named_interceptor_info(&self, value: Tagged<InterceptorInfo>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::NoOpNamedInterceptorInfo)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::NoOpNamedInterceptorInfo).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_null_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::NullMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::NullMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_null_value(&self, value: Tagged<Null>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::NullValue));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::NullValue).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_number_dictionary_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::NumberDictionaryMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::NumberDictionaryMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_number_string_not_regexp_like_protector(&self, value: Tagged<PropertyCell>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::NumberStringNotRegexpLikeProtector)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::NumberStringNotRegexpLikeProtector).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_object_boilerplate_description_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::ObjectBoilerplateDescriptionMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::ObjectBoilerplateDescriptionMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_object_template_info_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::ObjectTemplateInfoMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::ObjectTemplateInfoMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_on_heap_basic_block_profiler_data_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::OnHeapBasicBlockProfilerDataMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::OnHeapBasicBlockProfilerDataMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_one_closure_cell_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::OneClosureCellMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::OneClosureCellMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_one_pointer_filler_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::OnePointerFillerMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::OnePointerFillerMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_optimized_out(&self, value: Tagged<OptimizedOut>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::OptimizedOut));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::OptimizedOut).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_ordered_hash_map_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::OrderedHashMapMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::OrderedHashMapMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_ordered_hash_set_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::OrderedHashSetMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::OrderedHashSetMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_ordered_name_dictionary_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::OrderedNameDictionaryMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::OrderedNameDictionaryMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_preallocated_number_string_table(&self, value: Tagged<FixedArray>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::PreallocatedNumberStringTable)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::PreallocatedNumberStringTable).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_preparse_data_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::PreparseDataMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::PreparseDataMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_all_resolve_element_closure_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::PromiseAllResolveElementClosureSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::PromiseAllResolveElementClosureSharedFun).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_all_settled_reject_element_closure_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::PromiseAllSettledRejectElementClosureSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::PromiseAllSettledRejectElementClosureSharedFun).m() =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_all_settled_resolve_element_closure_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::PromiseAllSettledResolveElementClosureSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::PromiseAllSettledResolveElementClosureSharedFun).m() =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_any_reject_element_closure_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::PromiseAnyRejectElementClosureSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::PromiseAnyRejectElementClosureSharedFun).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_capability_default_reject_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::PromiseCapabilityDefaultRejectSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::PromiseCapabilityDefaultRejectSharedFun).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_capability_default_resolve_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::PromiseCapabilityDefaultResolveSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::PromiseCapabilityDefaultResolveSharedFun).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_catch_finally_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::PromiseCatchFinallySharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::PromiseCatchFinallySharedFun).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_get_capabilities_executor_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::PromiseGetCapabilitiesExecutorSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::PromiseGetCapabilitiesExecutorSharedFun).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_hole_value(&self, value: Tagged<PromiseHole>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::PromiseHoleValue)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::PromiseHoleValue).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_hook_protector(&self, value: Tagged<PropertyCell>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::PromiseHookProtector)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::PromiseHookProtector).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_resolve_protector(&self, value: Tagged<PropertyCell>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::PromiseResolveProtector)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::PromiseResolveProtector).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_species_protector(&self, value: Tagged<PropertyCell>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::PromiseSpeciesProtector)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::PromiseSpeciesProtector).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_then_finally_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::PromiseThenFinallySharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::PromiseThenFinallySharedFun).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_then_protector(&self, value: Tagged<PropertyCell>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::PromiseThenProtector)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::PromiseThenProtector).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_thrower_finally_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::PromiseThrowerFinallySharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::PromiseThrowerFinallySharedFun).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_value_thunk_finally_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::PromiseValueThunkFinallySharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::PromiseValueThunkFinallySharedFun).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_property_array_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::PropertyArrayMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::PropertyArrayMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_property_cell_hole_value(&self, value: Tagged<PropertyCellHole>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::PropertyCellHoleValue)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::PropertyCellHoleValue).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_protected_fixed_array_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::ProtectedFixedArrayMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::ProtectedFixedArrayMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_protected_weak_fixed_array_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::ProtectedWeakFixedArrayMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::ProtectedWeakFixedArrayMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_proxy_revoke_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::ProxyRevokeSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::ProxyRevokeSharedFun).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_public_symbol_table(&self, value: Tagged<RegisteredSymbolTable>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::PublicSymbolTable)
        );
        *self.roots_table().index_mut(RootIndex::PublicSymbolTable).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_regexp_data_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::RegExpDataMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::RegExpDataMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_regexp_match_global_atom_cache(&self, value: Tagged<FixedArray>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::RegExpMatchGlobalAtomCache)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::RegExpMatchGlobalAtomCache).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_regexp_match_info_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::RegExpMatchInfoMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::RegExpMatchInfoMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_regexp_multiple_cache(&self, value: Tagged<FixedArray>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::RegExpMultipleCache)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::RegExpMultipleCache).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_regexp_species_protector(&self, value: Tagged<PropertyCell>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::RegExpSpeciesProtector)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::RegExpSpeciesProtector).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_regexp_split_cache(&self, value: Tagged<FixedArray>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::RegExpSplitCache)
        );
        *self.roots_table().index_mut(RootIndex::RegExpSplitCache).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_registered_symbol_table_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::RegisteredSymbolTableMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::RegisteredSymbolTableMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_scope_info_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::ScopeInfoMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::ScopeInfoMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_script_context_table_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::ScriptContextTableMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::ScriptContextTableMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_script_list(&self, value: Tagged<WeakArrayList>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::ScriptList));
        *self.roots_table().index_mut(RootIndex::ScriptList).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_self_reference_marker(&self, value: Tagged<SelfReferenceMarker>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::SelfReferenceMarker)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::SelfReferenceMarker).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_serialized_global_proxy_sizes(&self, value: Tagged<FixedArray>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::SerializedGlobalProxySizes)
        );
        *self.roots_table().index_mut(RootIndex::SerializedGlobalProxySizes).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_serialized_objects(&self, value: TaggedHeapObject) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::SerializedObjects)
        );
        *self.roots_table().index_mut(RootIndex::SerializedObjects).m() = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_set_iterator_protector(&self, value: Tagged<PropertyCell>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::SetIteratorProtector)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::SetIteratorProtector).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_shadow_realm_import_value_fulfilled_shared_fun(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::ShadowRealmImportValueFulfilledSharedFun)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::ShadowRealmImportValueFulfilledSharedFun).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_shadow_realm_scope_info(&self, value: Tagged<ScopeInfo>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::ShadowRealmScopeInfo)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::ShadowRealmScopeInfo).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_shared_function_info_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::SharedFunctionInfoMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::SharedFunctionInfoMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_shared_function_info_wrapper_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::SharedFunctionInfoWrapperMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::SharedFunctionInfoWrapperMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_shared_wasm_memories(&self, value: Tagged<WeakArrayList>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::SharedWasmMemories)
        );
        *self.roots_table().index_mut(RootIndex::SharedWasmMemories).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_short_string_cache(&self, value: Tagged<FixedArray>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::ShortStringCache)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::ShortStringCache).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_simple_name_dictionary_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::SimpleNameDictionaryMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::SimpleNameDictionaryMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_simple_number_dictionary_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::SimpleNumberDictionaryMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::SimpleNumberDictionaryMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_sloppy_arguments_elements_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::SloppyArgumentsElementsMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::SloppyArgumentsElementsMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_small_ordered_hash_map_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::SmallOrderedHashMapMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::SmallOrderedHashMapMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_small_ordered_hash_set_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::SmallOrderedHashSetMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::SmallOrderedHashSetMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_small_ordered_name_dictionary_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::SmallOrderedNameDictionaryMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::SmallOrderedNameDictionaryMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_smi_max_value_plus_one(&self, value: Tagged<HeapNumber>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::SmiMaxValuePlusOne)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::SmiMaxValuePlusOne).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_smi_min_value(&self, value: Tagged<HeapNumber>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::SmiMinValue));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::SmiMinValue).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_smi_string_cache(&self, value: Tagged<SmiStringCache>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::SmiStringCache));
        *self.roots_table().index_mut(RootIndex::SmiStringCache).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_sort_state_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::SortStateMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::SortStateMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_source_text_module_execute_async_module_fulfilled_sfi(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::SourceTextModuleExecuteAsyncModuleFulfilledSFI)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::SourceTextModuleExecuteAsyncModuleFulfilledSFI).m() =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_source_text_module_execute_async_module_rejected_sfi(&self, value: Tagged<SharedFunctionInfo>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::SourceTextModuleExecuteAsyncModuleRejectedSFI)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::SourceTextModuleExecuteAsyncModuleRejectedSFI).m() =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_source_text_module_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::SourceTextModuleMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::SourceTextModuleMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_stale_register(&self, value: Tagged<StaleRegister>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::StaleRegister));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::StaleRegister).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_string_iterator_protector(&self, value: Tagged<PropertyCell>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::StringIteratorProtector)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::StringIteratorProtector).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_string_length_protector(&self, value: Tagged<PropertyCell>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::StringLengthProtector)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::StringLengthProtector).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_string_split_cache(&self, value: Tagged<FixedArray>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::StringSplitCache)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::StringSplitCache).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_string_wrapper_to_primitive_protector(&self, value: Tagged<PropertyCell>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::StringWrapperToPrimitiveProtector)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::StringWrapperToPrimitiveProtector).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_swiss_name_dictionary_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::SwissNameDictionaryMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::SwissNameDictionaryMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_symbol_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::SymbolMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::SymbolMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_synthetic_module_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::SyntheticModuleMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::SyntheticModuleMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_tdz_hole_value(&self, value: Tagged<TdzHole>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::TdzHoleValue));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::TdzHoleValue).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_termination_exception(&self, value: Tagged<TerminationException>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::TerminationException)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::TerminationException).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_the_hole_value(&self, value: Tagged<TheHole>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::TheHoleValue));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::TheHoleValue).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_transition_array_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::TransitionArrayMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::TransitionArrayMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_true_value(&self, value: Tagged<True>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::TrueValue));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::TrueValue).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_trusted_byte_array_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::TrustedByteArrayMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::TrustedByteArrayMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_trusted_fixed_array_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::TrustedFixedArrayMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::TrustedFixedArrayMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_trusted_foreign_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::TrustedForeignMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::TrustedForeignMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_trusted_weak_fixed_array_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::TrustedWeakFixedArrayMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::TrustedWeakFixedArrayMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turbofan_bitset_type_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::TurbofanBitsetTypeMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::TurbofanBitsetTypeMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turbofan_heap_constant_type_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::TurbofanHeapConstantTypeMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::TurbofanHeapConstantTypeMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turbofan_other_number_constant_type_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::TurbofanOtherNumberConstantTypeMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::TurbofanOtherNumberConstantTypeMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turbofan_range_type_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::TurbofanRangeTypeMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::TurbofanRangeTypeMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turbofan_union_type_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::TurbofanUnionTypeMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::TurbofanUnionTypeMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turboshaft_float64range_type_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::TurboshaftFloat64RangeTypeMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::TurboshaftFloat64RangeTypeMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turboshaft_float64set_type_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::TurboshaftFloat64SetTypeMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::TurboshaftFloat64SetTypeMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turboshaft_word32range_type_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::TurboshaftWord32RangeTypeMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::TurboshaftWord32RangeTypeMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turboshaft_word32set_type_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::TurboshaftWord32SetTypeMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::TurboshaftWord32SetTypeMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turboshaft_word64range_type_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::TurboshaftWord64RangeTypeMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::TurboshaftWord64RangeTypeMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turboshaft_word64set_type_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::TurboshaftWord64SetTypeMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::TurboshaftWord64SetTypeMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_two_pointer_filler_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::TwoPointerFillerMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::TwoPointerFillerMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_typed_array_species_protector(&self, value: Tagged<PropertyCell>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::TypedArraySpeciesProtector)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        *self.roots_table().index_mut(RootIndex::TypedArraySpeciesProtector).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_uncompiled_data_with_preparse_data_and_job_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::UncompiledDataWithPreparseDataAndJobMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::UncompiledDataWithPreparseDataAndJobMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_uncompiled_data_with_preparse_data_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::UncompiledDataWithPreparseDataMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::UncompiledDataWithPreparseDataMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_uncompiled_data_without_preparse_data_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::UncompiledDataWithoutPreparseDataMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::UncompiledDataWithoutPreparseDataMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_uncompiled_data_without_preparse_data_with_job_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::UncompiledDataWithoutPreparseDataWithJobMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::UncompiledDataWithoutPreparseDataWithJobMap).m() =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_undefined_context_cell(&self, value: Tagged<ContextCell>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::UndefinedContextCell)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::UndefinedContextCell).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_undefined_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::UndefinedMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::UndefinedMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_undefined_nan_value(&self, value: Tagged<HeapNumber>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::UndefinedNanValue)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::UndefinedNanValue).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_undefined_value(&self, value: Tagged<Undefined>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::UndefinedValue));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::UndefinedValue).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_uninitialized_heap_number_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::UninitializedHeapNumberMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::UninitializedHeapNumberMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_uninitialized_value(&self, value: Tagged<UninitializedHole>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::UninitializedValue)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::UninitializedValue).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_canonical_rtts(&self, value: Tagged<WeakFixedArray>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::WasmCanonicalRtts)
        );
        *self.roots_table().index_mut(RootIndex::WasmCanonicalRtts).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_capi_function_data_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::WasmCapiFunctionDataMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::WasmCapiFunctionDataMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_continuation_object_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::WasmContinuationObjectMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::WasmContinuationObjectMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_dispatch_table_for_imports_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::WasmDispatchTableForImportsMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::WasmDispatchTableForImportsMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_dispatch_table_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::WasmDispatchTableMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::WasmDispatchTableMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_exported_function_data_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::WasmExportedFunctionDataMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::WasmExportedFunctionDataMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_fast_api_call_data_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::WasmFastApiCallDataMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::WasmFastApiCallDataMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_func_ref_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::WasmFuncRefMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::WasmFuncRefMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_import_data_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::WasmImportDataMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::WasmImportDataMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_internal_function_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::WasmInternalFunctionMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::WasmInternalFunctionMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_null(&self, value: Tagged<WasmNull>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::WasmNull));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::WasmNull).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_null_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::WasmNullMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::WasmNullMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_resume_data_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::WasmResumeDataMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::WasmResumeDataMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_shared_canonical_rtts(&self, value: Tagged<WeakFixedArray>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::WasmSharedCanonicalRtts)
        );
        *self.roots_table().index_mut(RootIndex::WasmSharedCanonicalRtts).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_stack_object_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::WasmStackObjectMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::WasmStackObjectMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_string_view_iter_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::WasmStringViewIterMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::WasmStringViewIterMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_suspender_object_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::WasmSuspenderObjectMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::WasmSuspenderObjectMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_trusted_instance_data_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::WasmTrustedInstanceDataMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::WasmTrustedInstanceDataMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_type_info_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::WasmTypeInfoMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::WasmTypeInfoMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_weak_array_list_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::WeakArrayListMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::WeakArrayListMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_weak_cell_map(&self, value: Tagged<Map>) {
        rt::dcheck!(!self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::WeakCellMap));
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::WeakCellMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_weak_fixed_array_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::WeakFixedArrayMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::WeakFixedArrayMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_weak_homomorphic_fixed_array_map(&self, value: Tagged<Map>) {
        rt::dcheck!(
            !self.deserialization_complete()
                || !RootsTable::is_immortal_immovable(RootIndex::WeakHomomorphicFixedArrayMap)
        );
        // DCHECK(is_immovable(Cast<HeapObject>(Cast<Object>(value))));
        // DCHECK_STATIC_ROOT(value, CamelName);
        *self.roots_table().index_mut(RootIndex::WeakHomomorphicFixedArrayMap).m() = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_weak_refs_keep_during_job(&self, value: TaggedHeapObject) {
        rt::dcheck!(
            !self.deserialization_complete() || !RootsTable::is_immortal_immovable(RootIndex::WeakRefsKeepDuringJob)
        );
        *self.roots_table().index_mut(RootIndex::WeakRefsKeepDuringJob).m() = value.base.ptr();
    }

    #[inline(always)]
    pub unsafe fn set_root_materialized_objects(&self, objects: Tagged<FixedArray>) {
        *self.roots_table().index_mut(RootIndex::MaterializedObjects).m() = objects.base.base.ptr();
    }

    #[inline(always)]
    pub unsafe fn set_root_script_list(&self, value: TaggedObject) {
        *self.roots_table().index_mut(RootIndex::ScriptList).m() = value.ptr();
    }

    #[inline(always)]
    pub unsafe fn set_message_listeners_2(&self, value: Tagged<ArrayList>) {
        *self.roots_table().index_mut(RootIndex::MessageListeners).m() = value.base.base.ptr();
    }

    #[inline(always)]
    pub unsafe fn set_functions_marked_for_manual_optimization_2(&self, hash_table: TaggedObject) {
        // DCHECK(IsObjectHashTable(hash_table) || IsUndefined(hash_table));
        *self.roots_table().index_mut(RootIndex::FunctionsMarkedForManualOptimization).m() = hash_table.ptr();
    }

    #[inline(always)]
    pub unsafe fn set_functions_marked_for_disabled_eager_inlining_2(&self, hash_table: TaggedObject) {
        // DCHECK(IsObjectHashTable(hash_table) || IsUndefined(hash_table));
        *self.roots_table().index_mut(RootIndex::FunctionsMarkedForDisabledEagerInlining).m() = hash_table.ptr();
    }

    #[inline(always)]
    pub unsafe fn set_smi_string_cache_2(&self, cache: Tagged<SmiStringCache>) { self.set_smi_string_cache(cache); }

    #[inline(always)]
    pub unsafe fn set_double_string_cache_2(&self, cache: Tagged<DoubleStringCache>) {
        self.set_double_string_cache(cache);
    }

    #[inline(always)]
    pub unsafe fn set_cached_bigint_divisor_bigint(&self, divisor: Tagged<BigInt>) {
        self.set_cached_bigint_divisor(TaggedObject::from_tagged_impl(divisor.base.base));
    }

    #[inline(always)]
    pub unsafe fn set_next_cached_bigint_divisor_bigint(&self, divisor: Tagged<BigInt>) {
        self.set_next_cached_bigint_divisor(TaggedObject::from_tagged_impl(divisor.base.base));
    }

    #[inline(always)]
    pub unsafe fn set_regexp_split_cache_2(&self, cache: Tagged<FixedArray>) { self.set_regexp_split_cache(cache); }

    #[inline(always)]
    pub unsafe fn set_wasm_canonical_rtts_2(&self, rtts: Tagged<WeakFixedArray>) { self.set_wasm_canonical_rtts(rtts); }

    #[inline(always)]
    pub unsafe fn set_wasm_shared_canonical_rtts_2(&self, rtts: Tagged<WeakFixedArray>) {
        self.set_wasm_shared_canonical_rtts(rtts);
    }

    #[inline(always)]
    pub unsafe fn set_js_to_wasm_wrappers_2(&self, js_to_wasm_wrappers: Tagged<ProtectedWeakFixedArray>) {
        self.set_js_to_wasm_wrappers(js_to_wasm_wrappers);
    }

    #[inline]
    // DCHECK(index == OLD_SPACE || index == CODE_SPACE || index == SHARED_SPACE || index == TRUSTED_SPACE || index
    //     == SHARED_TRUSTED_SPACE);
    pub unsafe fn paged_space(&self, index: i32) -> Ptr<PagedSpace> {
        self.space.p().cast::<unique_ptr<Space, default_delete<Space>>>().offset(index as isize).get().cast()
    }

    #[inline]
    // DCHECK_LE(AllocationSpace::FIRST_SPACE, index);
    // DCHECK_LE(index, AllocationSpace::LAST_SPACE);
    pub unsafe fn space(&self, index: i32) -> Ptr<Space> {
        self.space.p().cast::<unique_ptr<Space, default_delete<Space>>>().offset(index as isize).get()
    }

    #[inline]
    pub unsafe fn space_allocation_space(&self, allocation_space: AllocationSpace) -> Ptr<Space> {
        self.space(allocation_space as i32)
    }

    /// The potentially overreserved address space region reserved by the code
    /// range if it exists or empty region otherwise.
    #[inline]
    pub unsafe fn code_region(&self) -> Ptr<AddressRegion> {
        if !self.code_range.is_null() { self.code_range.reservation().region() } else { EMPTY_REGION_STATIC.p() }
    }
}

pub const EMPTY_REGION: AddressRegion = AddressRegion { address: 0, size: 0 };

pub static EMPTY_REGION_STATIC: rt::Const<AddressRegion> = rt::Const::new(EMPTY_REGION);

impl Heap {
    /// The base of the code range if it exists or null address.
    #[inline]
    pub unsafe fn code_range_base(&self) -> usize {
        if !self.code_range.is_null() { self.code_range.base() } else { NULL_ADDRESS }
    }

    /// Return the maximum size objects can be before having to allocate them as
    /// large objects.
    #[inline]
    pub unsafe fn max_regular_heap_object_size(&self, allocation: AllocationType) -> i32 {
        self.heap_allocator.max_regular_heap_object_size(allocation)
    }

    /// Allocate an uninitialized object.  The memory is non-executable if the
    /// hardware and OS allow.  This is the single choke-point for allocations
    /// performed by the runtime and should not be bypassed (to extend this to
    /// inlined allocations, use the Heap::disable_inline_allocation() support).
    #[inline(always)]
    pub unsafe fn allocate_raw(
        &self,
        size_in_bytes: i32,
        type_: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
    ) -> AllocationResult {
        self.heap_allocator.allocate_raw_allocation_type(size_in_bytes, type_, origin, alignment, AllocationHint::new())
    }

    /// Call allocate_raw_with with RetryOrFail. Matches the method in LocalHeap.
    #[inline]
    pub unsafe fn allocate_raw_or_fail(
        &self,
        size: i32,
        allocation: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
    ) -> usize {
        self.heap_allocator
            .allocate_raw_with::<{ AllocationRetryMode::RetryOrFail as u32 }>(
                size,
                allocation,
                origin,
                alignment,
                AllocationHint::new(),
            )
            .address()
    }

    // ===========================================================================
    // External string table API. ================================================
    // ===========================================================================

    /// Registers an external string.
    #[inline]
    pub unsafe fn register_external_string(&self, string: Tagged<String>) {
        rt::dcheck!(is_external_string_heap_object(string.base));
        rt::dcheck!(!is_thin_string_heap_object(string.base));
        self.external_string_table.add_string(string);
    }

    // ===========================================================================
    // Getters for spaces. =======================================================
    // ===========================================================================

    #[inline(always)]
    pub unsafe fn new_space_top(&self) -> usize {
        if !self.new_space.is_null() || FlagValues::STICKY_MARK_BITS.to_value() {
            self.allocator().new_space_allocator().top()
        } else {
            NULL_ADDRESS
        }
    }

    #[inline(always)]
    pub unsafe fn new_space_limit(&self) -> usize {
        if !self.new_space.is_null() || FlagValues::STICKY_MARK_BITS.to_value() {
            self.allocator().new_space_allocator().limit()
        } else {
            NULL_ADDRESS
        }
    }

    // ===========================================================================
    // Methods checking/returning the space of a given object/address. ===========
    // ===========================================================================

    /// Returns whether the object resides in new space.
    #[inline]
    // DCHECK(!HasWeakHeapObjectTag(object));
    pub unsafe fn in_from_page(object: TaggedObject) -> bool {
        is_heap_object(object) && Self::in_from_page_heap_object(cast::<HeapObject, Object, _, _>(object))
    }

    #[inline]
    pub unsafe fn in_from_page_maybe_object(
        object: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        let mut heap_object = TaggedHeapObject::new();
        object.get_heap_object_with_result_weak(heap_object.p()) && Self::in_from_page_heap_object(heap_object)
    }

    #[inline]
    pub unsafe fn in_from_page_heap_object(heap_object: TaggedHeapObject) -> bool {
        MemoryChunk::from_heap_object_heap_object(heap_object).is_from_page()
    }

    #[inline]
    pub unsafe fn in_to_page(
        object: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        let mut heap_object = TaggedHeapObject::new();
        object.get_heap_object_with_result_weak(heap_object.p()) && Self::in_to_page_heap_object(heap_object)
    }

    #[inline]
    pub unsafe fn in_to_page_heap_object(heap_object: TaggedHeapObject) -> bool {
        MemoryChunk::from_heap_object_heap_object(heap_object).is_to_page()
    }

    /// Returns whether the object resides in old space.
    #[inline]
    pub unsafe fn in_old_space(&self, object: TaggedObject) -> bool {
        self.old_space.contains(object)
            && (!FlagValues::STICKY_MARK_BITS.to_value() || !HeapLayout::in_young_generation(object))
    }

    #[inline]
    pub unsafe fn from_writable_heap_object(obj: TaggedHeapObject) -> Ptr<Self> {
        // TODO(leszeks): It's probably not right to use the current Isolate to infer
        // the current heap from an object, rather than reading the heap from the
        // current isolate directly.
        let chunk = BasePage::from_heap_object_isolate(Isolate::Current(), obj);
        // RO_SPACE can be shared between heaps, so we can't use RO_SPACE objects to
        // find a heap. The exception is when the ReadOnlySpace is writeable, during
        // bootstrapping, so explicitly allow this case.
        let heap = chunk.heap();
        heap
    }

    /// Copy block of memory from src to dst. Size of block should be aligned
    /// by tagged size.
    #[inline]
    pub unsafe fn copy_block(dst: usize, src: usize, byte_size: SafeHeapObjectSize) {
        // DCHECK(is_aligned(byte_size.value(), TAGGED_SIZE));
        copy_tagged(dst, src, *byte_size.value_mut() / TAGGED_SIZE as u32);
    }

    /// Helper for is_pending_allocation.
    #[inline]
    pub unsafe fn is_pending_allocation_internal(&self, object: TaggedHeapObject) -> bool {
        rt::dcheck!(self.deserialization_complete());
        let chunk = MemoryChunk::from_heap_object_heap_object(object);
        if chunk.in_read_only_space() {
            return false;
        }
        self.is_pending_allocation_slow(object, chunk)
    }

    /// Check if the given object was recently allocated and its fields may appear
    /// as uninitialized to background threads.
    /// This predicate may be invoked from a background thread.
    #[inline]
    pub unsafe fn is_pending_allocation(&self, object: TaggedHeapObject) -> bool {
        let result = self.is_pending_allocation_internal(object);
        if V8_FLAGS.trace_pending_allocations.to_value() && result {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 2>(
                shl_2::<_, Option<unsafe fn(*mut ios_base) -> *mut ios_base>>(
                    shl_2(
                        shl::<_, 3>(
                            shl_2::<_, Option<unsafe fn(*mut ios_base) -> *mut ios_base>>(
                                shl::<_, 21>(t, Ptr::new(rt::literal(b"Pending allocation: \0"))),
                                Some(hex_plain),
                            ),
                            Ptr::new(rt::literal(b"0x\0")),
                        ),
                        object.base.ptr(),
                    ),
                    Some(dec_plain),
                ),
                Ptr::new(rt::literal(b"\n\0")),
            );
        }
        result
    }

    #[inline]
    pub unsafe fn is_pending_allocation_object(&self, object: TaggedObject) -> bool {
        is_heap_object(object) && self.is_pending_allocation(cast::<HeapObject, Object, _, _>(object))
    }
}

impl ExternalStringTable {
    /// Registers an external string.
    #[inline]
    pub unsafe fn add_string(&self, string: Tagged<String>) {
        rt::scoped!(OptionalMutexGuard, guard = OptionalMutexGuard::new());
        // With --shared-string-table client isolates may insert into the main
        // isolate's table concurrently.
        if FlagValues::SHARED_STRING_TABLE.to_value() && self.heap.isolate().is_shared_space_isolate() {
            guard.emplace_with_arg_2::<Ptr<Mutex>, Ptr<Mutex>>(Ptr::to(&mut self.mutex.p()));
        }
        rt::dcheck!(is_external_string_heap_object(string.base));
        rt::dcheck!(!self.contains(string));
        rt::dcheck!(!HeapLayout::in_young_generation_heap_object(string.base));
        self.old_strings.push_back_copy(string.base.base);
        self.m().bytes = self.bytes.wrapping_add(string.length() as usize);
    }
}

impl Heap {
    /// Converts the given boolean condition to JavaScript boolean value.
    #[inline]
    pub unsafe fn to_boolean(&self, condition: bool) -> Tagged<Boolean> {
        let roots = ReadOnlyRoots::from_heap(self.p());
        Tagged::from_tagged_read_only(roots.boolean_value(condition))
    }

    #[inline]
    pub unsafe fn get_next_template_serial_number(&self) -> u32 {
        let mut next_serial_number = self.next_template_serial_number().value() as u32;
        if next_serial_number < Smi::MAX_VALUE as u32 {
            next_serial_number += 1;
        } else {
            // In case of overflow, restart from a range where it's ok for serial
            // numbers to be non-unique.
            next_serial_number = TemplateInfo::FIRST_NON_UNIQUE_SERIAL_NUMBER as u32;
        }
        rt::dcheck!(next_serial_number != TemplateInfo::UNINITIALIZED_SERIAL_NUMBER as u32);
        self.set_next_template_serial_number(Smi::from_int(next_serial_number as i32));
        next_serial_number
    }
}

impl AlwaysAllocateScope {
    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>) -> Self {
        let this = Self { heap };
        this.heap.always_allocate_scope_count.post_inc(0);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.heap.always_allocate_scope_count.post_dec(0); }
}

impl AlwaysAllocateScopeForTesting {
    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>) -> Self { Self { scope: AlwaysAllocateScope::new(heap) } }
}

impl Heap {
    #[inline]
    pub unsafe fn paged_new_space(&self) -> Ptr<PagedNewSpace> { PagedNewSpace::from(self.new_space()) }

    #[inline]
    pub unsafe fn semi_space_new_space(&self) -> Ptr<SemiSpaceNewSpace> { SemiSpaceNewSpace::from(self.new_space()) }

    pub unsafe fn semi_space_new_space_raw(p0: *const Self) -> *mut SemiSpaceNewSpace {
        (*p0).semi_space_new_space().raw()
    }

    #[inline]
    // DCHECK(v8_flags.sticky_mark_bits);
    pub unsafe fn sticky_space(&self) -> Ptr<StickySpace> { StickySpace::from(self.old_space()) }
}

impl IgnoreLocalGCRequests {
    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>) -> Self {
        let this = Self { heap };
        this.heap.m().ignore_local_gc_requests_depth = this.heap.ignore_local_gc_requests_depth.wrapping_add(1);
        this
    }
}

rt::forward!(IgnoreLocalGCRequests as NewWithZone<Ptr<Heap>, false, (), (), (), false>: new(heap: Ptr<Heap>) -> Self = Self::new);

impl IgnoreLocalGCRequests {
    #[inline]
    pub unsafe fn destroy(&self) {
        rt::dcheck!(self.heap.ignore_local_gc_requests_depth > 0);
        self.heap.m().ignore_local_gc_requests_depth = self.heap.ignore_local_gc_requests_depth.wrapping_sub(1);
    }
}

// Has to be the last include (doesn't have include guards):

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTrackerForDebugging {
    pub base: HeapObjectAllocationTracker,
    pub heap: Ptr<Heap>,
    /// Count of all allocations performed through C++ bottlenecks. This needs to
    /// be atomic as objects are moved in parallel in the GC which counts as
    /// allocations.
    pub allocations_count: atomic<usize, __atomic_base<usize>>,
    /// Running hash over allocations performed.
    pub raw_allocations_hash: RunningStringHasher,
}

rt::derives!(AllocationTrackerForDebugging, base: HeapObjectAllocationTracker);

impl AllocationTrackerForDebugging {
    #[inline]
    pub unsafe fn is_needed() -> bool {
        FlagValues::VERIFY_PREDICTABLE.to_value()
            || V8_FLAGS.fuzzer_gc_analysis.to_value()
            || V8_FLAGS.trace_allocation_stack_interval.to_value() > 0
    }

    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        *self.p().cast::<HeapObjectAllocationTracker>().m() = HeapObjectAllocationTracker::new();
        self.m().vptr = Ptr::new(rt::table!(ALLOCATION_TRACKER_FOR_DEBUGGING_VTABLE));
        self.m().heap = heap;
        self.m().allocations_count = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().raw_allocations_hash = RunningStringHasher::new(0);
        check!(Self::is_needed(), c"IsNeeded()");
        self.heap.add_heap_object_allocation_tracker(self.p().cast());
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<AllocationTrackerForDebuggingVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.heap.remove_heap_object_allocation_tracker(self.p().cast());
        if FlagValues::VERIFY_PREDICTABLE.to_value() || V8_FLAGS.fuzzer_gc_analysis.to_value() {
            self.print_allocations_hash();
        }
        HeapObjectAllocationTracker::destroy(self);
    }

    #[inline]
    pub unsafe fn allocation_event(&self, addr: usize, size: i32) {
        if FlagValues::VERIFY_PREDICTABLE.to_value() {
            self.allocations_count.fetch_add(1, MEMORY_ORDER_RELAXED);
            // Advance synthetic time by making a time request.
            self.heap.monotonically_increasing_time_in_ms();
            self.update_allocations_hash(HeapObject::from_address(addr));
            self.update_allocations_hash_u32(size as u32);
            if rt::rem(
                self.allocations_count.to_value(),
                FlagValues::DUMP_ALLOCATIONS_DIGEST_AT_ALLOC.to_value() as usize,
            ) == 0
            {
                self.print_allocations_hash();
            }
        } else if V8_FLAGS.fuzzer_gc_analysis.to_value() {
            self.allocations_count.fetch_add(1, MEMORY_ORDER_RELAXED);
        } else if V8_FLAGS.trace_allocation_stack_interval.to_value() > 0 {
            self.allocations_count.fetch_add(1, MEMORY_ORDER_RELAXED);
            if rt::rem(self.allocations_count.to_value(), V8_FLAGS.trace_allocation_stack_interval.to_value() as usize)
                == 0
            {
                self.heap.isolate().print_stack(
                    *stdout.p(),
                    PrintStackMode::PrintStackConcise,
                    AllowAllocation::new(false),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn move_event(&self, source: usize, target: usize, size: i32) {
        if FlagValues::VERIFY_PREDICTABLE.to_value() {
            self.allocations_count.fetch_add(1, MEMORY_ORDER_RELAXED);
            // Advance synthetic time by making a time request.
            self.heap.monotonically_increasing_time_in_ms();
            self.update_allocations_hash(HeapObject::from_address(source));
            self.update_allocations_hash(HeapObject::from_address(target));
            self.update_allocations_hash_u32(size as u32);
            if rt::rem(
                self.allocations_count.to_value(),
                FlagValues::DUMP_ALLOCATIONS_DIGEST_AT_ALLOC.to_value() as usize,
            ) == 0
            {
                self.print_allocations_hash();
            }
        } else if V8_FLAGS.fuzzer_gc_analysis.to_value() {
            self.allocations_count.fetch_add(1, MEMORY_ORDER_RELAXED);
        }
    }

    #[inline]
    pub unsafe fn update_object_size_event(&self, p1: usize, p2: i32) {}

    #[inline]
    pub unsafe fn update_allocations_hash(&self, object: TaggedHeapObject) {
        let object_address = object.address();
        let memory_chunk = MemoryChunk::from_address(object_address);
        let allocation_space =
            sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(memory_chunk.metadata()).owner_identity();
        let value = (*memory_chunk).offset(object_address) as u32 | ((allocation_space as u32) << PAGE_SIZE_BITS);
        self.update_allocations_hash_u32(value);
    }

    #[inline]
    pub unsafe fn update_allocations_hash_u32(&self, value: u32) {
        let c1 = value as u16;
        let c2 = (value >> 16) as u16;
        self.raw_allocations_hash.add_character(c1);
        self.raw_allocations_hash.add_character(c2);
    }

    #[inline]
    pub unsafe fn print_allocations_hash(&self) {
        let hash = self.raw_allocations_hash.finalize();
        printf(
            c"\n### Allocations = %zu, hash = 0x%08x\n".p(),
            rt::va!(self.allocations_count.load(MEMORY_ORDER_RELAXED), hash),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTrackerForDebuggingVtable {
    pub allocation_event: unsafe fn(*mut AllocationTrackerForDebugging, usize, i32),
    pub move_event: unsafe fn(*mut AllocationTrackerForDebugging, usize, usize, i32),
    pub update_object_size_event: unsafe fn(*mut AllocationTrackerForDebugging, usize, i32),
    pub destroy: unsafe fn(*mut AllocationTrackerForDebugging),
    pub delete: unsafe fn(*mut AllocationTrackerForDebugging),
}

pub static ALLOCATION_TRACKER_FOR_DEBUGGING_VTABLE: rt::Const<(rt::VTable<AllocationTrackerForDebuggingVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AllocationTrackerForDebuggingVtable {
            allocation_event: |p0, p1, p2| unsafe { (*p0).allocation_event(p1, p2) },
            move_event: |p0, p1, p2, p3| unsafe { (*p0).move_event(p1, p2, p3) },
            update_object_size_event: |p0, p1, p2| unsafe { (*p0).update_object_size_event(p1, p2) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

impl Heap {
    // ===========================================================================
    // Deoptimization support API. ===============================================
    // ===========================================================================

    /// Setters for code offsets of well-known deoptimization targets.
    pub unsafe fn set_construct_stub_create_deopt_pc_offset_i32(&self, pc_offset: i32) {
        // DCHECK_EQ(Smi::zero(), construct_stub_create_deopt_pc_offset());
        self.set_construct_stub_create_deopt_pc_offset(Smi::from_int(pc_offset));
    }

    pub unsafe fn set_construct_stub_invoke_deopt_pc_offset_i32(&self, pc_offset: i32) {
        // DCHECK_EQ(Smi::zero(), construct_stub_invoke_deopt_pc_offset());
        self.set_construct_stub_invoke_deopt_pc_offset(Smi::from_int(pc_offset));
    }

    pub unsafe fn set_deopt_pc_offset_after_adapt_shadow_stack_i32(&self, pc_offset: i32) {
        // DCHECK((Smi::zero() == deopt_pc_offset_after_adapt_shadow_stack()) || (pc_offset ==
        //     deopt_pc_offset_after_adapt_shadow_stack().value()));
        self.set_deopt_pc_offset_after_adapt_shadow_stack(Smi::from_int(pc_offset));
    }

    pub unsafe fn set_interpreter_entry_return_pc_offset_i32(&self, pc_offset: i32) {
        // DCHECK_EQ(Smi::zero(), interpreter_entry_return_pc_offset());
        self.set_interpreter_entry_return_pc_offset(Smi::from_int(pc_offset));
    }

    pub unsafe fn set_serialized_objects_2(&self, objects: TaggedHeapObject) {
        rt::dcheck!(self.isolate().serializer_enabled());
        self.set_serialized_objects(objects);
    }

    pub unsafe fn set_serialized_global_proxy_sizes_2(&self, sizes: Tagged<FixedArray>) {
        rt::dcheck!(self.isolate().serializer_enabled());
        self.set_serialized_global_proxy_sizes(sizes);
    }

    pub unsafe fn set_basic_block_profiling_data_direct_handle(&self, list: DirectHandle<ArrayList>) {
        self.set_basic_block_profiling_data(list.deref());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(&self) {
        self.m().external_memory_total = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().isolate = self.isolate();
        self.m().heap_allocator = Ptr::null();
        self.m().code_range_size = 0;
        self.m().max_semi_space_size = 0;
        self.m().min_semi_space_size = 0;
        self.m().initial_semispace_size = 0;
        self.m().initial_max_old_generation_size_threshold = 0;
        self.m().initial_size_overwritten = false;
        self.m().preconfigured_old_generation_size = false;
        self.m().high_young_generation_survival_rate = false;
        self.m().old_generation_capacity_after_bootstrap = 0;
        self.m().survived_since_last_expansion = 0;
        self.m().always_allocate_scope_count = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().memory_pressure_level = AtomicMemoryPressureLevel::from_value(MemoryPressureLevel::None);
        self.m().near_heap_limit_callbacks = vector::<PairFn, allocator<PairFn>>::new();
        self.m().contexts_disposed = 0;
        self.m().new_space = Ptr::null();
        self.m().old_space = Ptr::null();
        self.m().code_space = Ptr::null();
        self.m().shared_space = Ptr::null();
        self.m().lo_space = Ptr::null();
        self.m().code_lo_space = Ptr::null();
        self.m().new_lo_space = Ptr::null();
        self.m().shared_lo_space = Ptr::null();
        self.m().read_only_space = Ptr::null();
        self.m().trusted_space = Ptr::null();
        self.m().shared_trusted_space = Ptr::null();
        self.m().trusted_lo_space = Ptr::null();
        self.m().shared_trusted_lo_space = Ptr::null();
        self.m().shared_allocation_space = Ptr::null();
        self.m().shared_lo_allocation_space = Ptr::null();
        self.m().shared_trusted_allocation_space = Ptr::null();
        self.m().shared_trusted_lo_allocation_space = Ptr::null();
        rt::construct_array(
            self.space.p().cast::<unique_ptr<Space, default_delete<Space>>>(),
            rt::len(self.space.p()),
            |e_1| *e_1.m() = unique_ptr::<Space, default_delete<Space>>::new(),
        );
        self.young_external_pointer_space.construct();
        self.old_external_pointer_space.construct();
        self.read_only_external_pointer_space.construct();
        self.cpp_heap_pointer_space.construct();
        self.trusted_pointer_space.construct();
        self.read_only_trusted_pointer_space.construct();
        self.js_dispatch_table_space.construct();
        self.read_only_js_dispatch_table_space.construct();
        self.m().main_thread_local_heap = Ptr::null();
        self.m().gc_state = AtomicHeapState::from_value(HeapState::NOT_IN_GC);
        self.m().object_with_changing_layout = atomic::<usize, __atomic_base<usize>>::from_value(NULL_ADDRESS);
        self.m().stress_marking_percentage = 0;
        self.m().stress_scavenge_observer = Ptr::null();
        self.m().max_marking_limit_reached = atomic_2::<f64>::new(0.0);
        self.m().ms_count = 0;
        self.m().gc_count = INITIAL_GC_EPOCH;
        self.m().consecutive_ineffective_mark_compacts = atomic::<i32, __atomic_base<i32>>::from_value(0);
        self.m().mmap_region_base = 0;
        self.m().remembered_unmapped_pages_index = 0;
        self.m().native_contexts_list = atomic::<usize, __atomic_base<usize>>::new();
        self.m().dirty_js_finalization_registries_list = TaggedObject::from_tagged_impl(Smi::zero().base);
        self.m().dirty_js_finalization_registries_list_tail = TaggedObject::from_tagged_impl(Smi::zero().base);
        self.m().gc_prologue_callbacks = GCCallbacks::new();
        self.m().gc_epilogue_callbacks = GCCallbacks::new();
        self.global_gc_roots_providers_mutex.construct();
        self.global_gc_roots_providers.construct();
        self.deferred_counters.construct();
        self.m().promoted_objects_size = 0;
        self.m().promotion_ratio = 0.0;
        self.m().promotion_rate = 0.0;
        self.m().new_space_surviving_object_size = 0;
        self.m().previous_new_space_surviving_object_size = 0;
        self.m().new_space_surviving_rate = 0.0;
        self.m().nodes_died_in_new_space = 0;
        self.m().nodes_copied_in_new_space = 0;
        self.m().nodes_promoted = 0;
        self.m().total_gc_time_ms = TimeDelta::new();
        self.m().last_gc_time = 0.0;
        self.m().tracer = unique_ptr::<GCTracer, default_delete<GCTracer>>::new();
        self.m().sweeper = unique_ptr::<Sweeper, default_delete<Sweeper>>::new();
        self.m().mark_compact_collector =
            unique_ptr::<MarkCompactCollector, default_delete<MarkCompactCollector>>::new();
        self.m().minor_mark_sweep_collector =
            unique_ptr::<MinorMarkSweepCollector, default_delete<MinorMarkSweepCollector>>::new();
        self.m().scavenger_collector = unique_ptr::<ScavengerCollector, default_delete<ScavengerCollector>>::new();
        self.m().array_buffer_sweeper = unique_ptr::<ArrayBufferSweeper, default_delete<ArrayBufferSweeper>>::new();
        self.m().memory_allocator = unique_ptr::<MemoryAllocator, default_delete<MemoryAllocator>>::new();
        self.m().limits = unique_ptr::<HeapLimits, default_delete<HeapLimits>>::new();
        self.m().incremental_marking = unique_ptr::<IncrementalMarking, default_delete<IncrementalMarking>>::new();
        self.m().concurrent_marking = unique_ptr::<ConcurrentMarking, default_delete<ConcurrentMarking>>::new();
        self.m().memory_measurement = unique_ptr::<MemoryMeasurement, default_delete<MemoryMeasurement>>::new();
        self.m().memory_reducer = unique_ptr::<MemoryReducerBase, default_delete<MemoryReducerBase>>::new();
        self.m().live_object_stats = unique_ptr::<ObjectStats, default_delete<ObjectStats>>::new();
        self.m().dead_object_stats = unique_ptr::<ObjectStats, default_delete<ObjectStats>>::new();
        self.m().minor_gc_job = unique_ptr::<MinorGCJob, default_delete<MinorGCJob>>::new();
        self.m().stress_concurrent_allocation_observer =
            unique_ptr::<AllocationObserver, default_delete<AllocationObserver>>::new();
        self.m().allocation_tracker_for_debugging =
            unique_ptr::<AllocationTrackerForDebugging, default_delete<AllocationTrackerForDebugging>>::new();
        self.m().ephemeron_remembered_set =
            unique_ptr::<EphemeronRememberedSet, default_delete<EphemeronRememberedSet>>::new();
        self.m().heap_profiler = unique_ptr::<HeapProfiler, default_delete<HeapProfiler>>::new();
        self.m().task_runner = <shared_ptr<TaskRunner>>::new();
        self.m().young_pending_allocations =
            unique_ptr::<YoungPendingAllocations, default_delete<YoungPendingAllocations>>::new();
        self.m().code_range = Ptr::null();
        self.m().owning_cpp_heap = unique_ptr::<CppHeap, default_delete<CppHeap>>::new();
        self.m().cpp_heap = Ptr::null();
        self.m().embedder_roots_handler = Ptr::null();
        self.m().embedder_stack_state = EmbedderStackState::MayContainHeapPointers;
        self.m().embedder_stack_state_origin = optional_2::<EmbedderStackStateOrigin>::new();
        self.m().stack_start_marker = Ptr::null();
        self.m().strong_roots_head = Ptr::null();
        self.strong_roots_mutex.construct();
        self.heap_expansion_mutex.construct();
        self.m().old_to_new_pages = vector::<Ptr<MutablePage>, allocator<Ptr<MutablePage>>>::new();
        self.old_to_new_pages_mutex.construct();
        self.m().need_to_remove_stress_concurrent_allocation_observer = false;
        self.m().new_space_allocation_counter = 0;
        self.m().old_generation_allocation_counter_at_last_gc = 0;
        self.m().external_allocation_counter_at_last_gc = 0;
        self.m().ring_buffer_full = false;
        self.m().ring_buffer_end = 0;
        self.m().configured = false;
        self.m().current_gc_flags = GCFlags::from_flag_gc_flag(GCFlag::NoFlags);
        self.m().current_gc_callback_flags = NO_GC_CALLBACK_FLAGS;
        self.m().safepoint = make_unique_isolate_safepoint(self.p());
        self.m().is_current_gc_forced = false;
        self.m().is_current_gc_for_heap_profiler = false;
        self.m().current_or_last_garbage_collector = GarbageCollector::SCAVENGER;
        self.external_string_table.construct(self.p());
        self.m().allocation_type_for_in_place_internalizable_strings =
            if FlagValues::SHARED_STRING_TABLE.to_value() { AllocationType::SharedOld } else { AllocationType::Old };
        self.m().collection_barrier = unique_ptr::<CollectionBarrier, default_delete<CollectionBarrier>>::new();
        self.m().ignore_local_gc_requests_depth = 0;
        self.m().gc_callbacks_depth = 0;
        self.m().deserialization_complete = false;
        self.m().inline_allocation_enabled = true;
        self.m().pause_allocation_observers_depth = 0;
        self.m().force_oom = false;
        self.m().force_gc_on_next_allocation = false;
        self.m().delay_sweeper_tasks_for_testing = false;
        self.m().dispatch_table_allocations = 0;
        self.m().dispatch_table_gc_interval = V8_FLAGS.dispatch_table_gc_interval.to_value();
        self.m().allocation_trackers =
            vector::<Ptr<HeapObjectAllocationTracker>, allocator<Ptr<HeapObjectAllocationTracker>>>::new();
        self.m().is_finalization_registry_cleanup_task_posted = false;
        self.m().marking_state = MarkingState::new(self.isolate);
        self.m().non_atomic_marking_state = NonAtomicMarkingState::new(self.isolate);
        self.m().resize_new_space_mode = ResizeNewSpaceMode::None;
        self.m().mb = unique_ptr::<MemoryBalancer, default_delete<MemoryBalancer>>::new();
        self.m().tracing_track = make_unique::<_, unique_ptr<NamedTrack, default_delete<NamedTrack>>>(
            Ptr::to(&mut NamedTrack::from_pointer(c"v8::Heap".p(), self.p().cast())).disable_sibling_merge(),
        );
        self.loading_state.construct(
            Self::MAX_LOAD_TIME_MS as f64,
            c"Loading".p(),
            c"IsLoading".p(),
            self.tracing_track.deref(),
        );
        self.input_handling_state.construct(
            Self::MAX_INPUT_HANDLING_TIME_MS as f64,
            c"InputHandling".p(),
            c"IsInputHandling".p(),
            self.tracing_track.deref(),
        );
        self.m().selective_stack_scan_start_address = optional_2::<Ptr<rt::c_void>>::new();
        self.m().total_allocated_bytes = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().gc_tracing_category_enabled =
            TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"disabled-by-default-v8.gc".p());
        self.m().gc_extra_tracing_category_enabled = TraceEventHelper::get_tracing_controller()
            .dyn_get_category_group_enabled(c"disabled-by-default-v8.gc_extra".p());
        self.m().notify_context_disposed_counter = 1;
        self.set_native_contexts_list(TaggedObject::from_tagged_impl(Smi::zero().base));
        // Put a dummy entry in the remembered pages so we can find the list the
        // minidump even if there are no real unmapped pages.
        self.remember_unmapped_page(NULL_ADDRESS, false);
    }

    pub unsafe fn destroy(&self) {
        self.input_handling_state.destroy();
        self.loading_state.destroy();
        self.tracing_track.destroy_2();
        self.mb.destroy_2();
        self.allocation_trackers.destroy();
        self.collection_barrier.destroy::<(), (), (), ()>();
        self.external_string_table.destroy();
        self.safepoint.destroy::<(), (), (), ()>();
        self.old_to_new_pages_mutex.destroy();
        self.old_to_new_pages.destroy();
        self.heap_expansion_mutex.destroy();
        self.strong_roots_mutex.destroy();
        self.owning_cpp_heap.destroy::<(), (), (), ()>();
        self.young_pending_allocations.destroy::<(), (), (), ()>();
        self.task_runner.destroy();
        self.heap_profiler.destroy::<(), (), (), ()>();
        self.ephemeron_remembered_set.destroy::<(), (), (), ()>();
        self.allocation_tracker_for_debugging.destroy::<(), (), (), ()>();
        self.stress_concurrent_allocation_observer.destroy::<(), (), (), ()>();
        self.minor_gc_job.destroy::<(), (), (), ()>();
        self.dead_object_stats.destroy::<(), (), (), ()>();
        self.live_object_stats.destroy::<(), (), (), ()>();
        self.memory_reducer.destroy::<(), (), (), ()>();
        self.memory_measurement.destroy::<(), (), (), ()>();
        self.concurrent_marking.destroy::<(), (), (), ()>();
        self.incremental_marking.destroy::<(), (), (), ()>();
        self.limits.destroy_2();
        self.memory_allocator.destroy::<(), (), (), ()>();
        self.array_buffer_sweeper.destroy::<(), (), (), ()>();
        self.scavenger_collector.destroy::<(), (), (), ()>();
        self.minor_mark_sweep_collector.destroy::<(), (), (), ()>();
        self.mark_compact_collector.destroy::<(), (), (), ()>();
        self.sweeper.destroy::<(), (), (), ()>();
        self.tracer.destroy::<(), (), (), ()>();
        self.deferred_counters.destroy();
        self.global_gc_roots_providers.destroy();
        self.global_gc_roots_providers_mutex.destroy();
        self.gc_epilogue_callbacks.destroy();
        self.gc_prologue_callbacks.destroy();
        self.read_only_js_dispatch_table_space.destroy();
        self.js_dispatch_table_space.destroy();
        self.read_only_trusted_pointer_space.destroy();
        self.trusted_pointer_space.destroy();
        self.cpp_heap_pointer_space.destroy();
        self.read_only_external_pointer_space.destroy();
        self.old_external_pointer_space.destroy();
        self.young_external_pointer_space.destroy();
        rt::destroy_array(self.space.p().cast::<unique_ptr<Space, default_delete<Space>>>(), rt::len(self.space.p()));
        self.near_heap_limit_callbacks.destroy();
    }

    pub unsafe fn max_reserved(&self) -> usize {
        let max_new_large_object_space_size = self.max_semi_space_size;
        (if V8_FLAGS.minor_ms.to_value() { 1i32 } else { 2i32 } as usize)
            .wrapping_mul(self.max_semi_space_size)
            .wrapping_add(max_new_large_object_space_size)
            .wrapping_add(self.limits().max_old_generation_size())
    }

    pub unsafe fn young_generation_size_from_physical_memory(physical_memory: usize) -> usize {
        // `physical_memory / PHYSICAL_MEMORY_TO_OLD_GENERATION_RATIO` is not the actual
        // heap size, but achieves desires scaling w.r.t. `physical_memory`.
        let target_heap_size = physical_memory / Self::PHYSICAL_MEMORY_TO_OLD_GENERATION_RATIO;
        let capped_heap_size = saturated_cast::<
            usize,
            _,
            { SATURATE_FAST_OP_IS_SUPPORTED_2 },
            SaturateFastOp<usize, usize>,
            DstRangeRelationToSrcRangeImpl_2<usize, { IntegerRepresentation::Unsigned as i32 }>,
        >(target_heap_size);
        Self::young_generation_size_from_heap_size(physical_memory, capped_heap_size)
    }

    pub unsafe fn young_generation_size_from_heap_size(physical_memory: usize, heap_size: usize) -> usize {
        // Compute the semi space size and cap it.
        let mut semi_space: usize = rt::div(heap_size, Self::heap_size_to_semi_space_ratio(physical_memory));
        semi_space = round_up_usize(
            *clamp(
                semi_space.p(),
                Ptr::to(&mut ((2 * MB) as usize)),
                Ptr::to(&mut Self::default_max_semi_space_size(physical_memory)),
            ),
            NormalPage::PAGE_SIZE as isize,
        );
        Self::young_generation_size_from_semi_space_size(semi_space)
    }

    pub unsafe fn old_generation_size_from_physical_memory(physical_memory: usize) -> usize {
        // On 64-bit 8GB of physical memory is enough for the maximum of 4GB.
        let mut old_generation = physical_memory / OLD_GENERATION_SIZE_FROM_PHYSICAL_MEMORY_RATIO;
        old_generation = rt::clamp(old_generation, Self::DEFAULT_MIN_HEAP_SIZE, Self::DEFAULT_MAX_HEAP_SIZE);
        round_up_usize(old_generation, NormalPage::PAGE_SIZE as isize)
    }
}

/// On 64-bit 8GB of physical memory is enough for the maximum of 4GB.
pub const OLD_GENERATION_SIZE_FROM_PHYSICAL_MEMORY_RATIO: usize = 2;

impl Heap {
    pub unsafe fn generation_sizes_from_heap_size(
        physical_memory: usize,
        heap_size: usize,
        young_generation_size: Ptr<usize>,
        old_generation_size: Ptr<usize>,
    ) {
        // Initialize values for the case when the given heap size is too small.
        *young_generation_size.m() =
            round_up_usize(Self::young_generation_size_from_heap_size(physical_memory, heap_size), MB as isize);
        if *young_generation_size < heap_size {
            *old_generation_size.m() = heap_size.wrapping_sub(*young_generation_size);
        } else {
            *young_generation_size.m() = 0;
            *old_generation_size.m() = 0;
        }
    }

    pub unsafe fn min_young_generation_size() -> usize {
        Self::young_generation_size_from_semi_space_size(Self::default_min_semi_space_size())
    }

    pub unsafe fn min_old_generation_size() -> usize {
        let paged_space_count = (AllocationSpace::LAST_GROWABLE_PAGED_SPACE as i32
            - AllocationSpace::FIRST_GROWABLE_PAGED_SPACE as i32
            + 1) as usize;
        paged_space_count * NormalPage::PAGE_SIZE as usize
    }

    pub unsafe fn max_old_generation_size(&self) -> usize { self.limits().max_old_generation_size() }
}

pub unsafe fn number_of_semi_spaces() -> i32 { if V8_FLAGS.minor_ms.to_value() { 1 } else { 2 } }

impl Heap {
    pub unsafe fn young_generation_size_from_semi_space_size(semi_space_size: usize) -> usize {
        semi_space_size.wrapping_mul(
            (number_of_semi_spaces() as usize).wrapping_add(Self::NEW_LARGE_OBJECT_SPACE_TO_SEMI_SPACE_RATIO),
        )
    }

    pub unsafe fn semi_space_size_from_young_generation_size(young_generation_size: usize) -> usize {
        rt::div(
            young_generation_size,
            (number_of_semi_spaces() as usize).wrapping_add(Self::NEW_LARGE_OBJECT_SPACE_TO_SEMI_SPACE_RATIO),
        )
    }

    /// Returns the capacity of the heap in bytes w/o growing. Heap grows when
    /// more spaces are needed until it reaches the limit.
    pub unsafe fn capacity(&self) -> usize {
        if !self.has_been_set_up() {
            return 0;
        }
        self.new_space_capacity().wrapping_add(self.old_generation_capacity())
    }

    pub unsafe fn old_generation_capacity(&self) -> usize {
        if !self.has_been_set_up() {
            return 0;
        }
        let spaces = PagedSpaceIterator::new(self.p());
        let mut total: usize = 0;
        let mut space = spaces.next();
        while !space.is_null() {
            total = total.wrapping_add(space.capacity());
            space = spaces.next();
        }
        if !self.shared_lo_space.is_null() {
            total = total.wrapping_add(self.shared_lo_space.size_of_objects());
        }
        total
            .wrapping_add(self.lo_space.size_of_objects())
            .wrapping_add(self.code_lo_space.size_of_objects())
            .wrapping_add(self.trusted_lo_space.size_of_objects())
    }

    /// Returns the amount of memory currently committed for the old space.
    pub unsafe fn committed_old_generation_memory(&self) -> usize {
        if !self.has_been_set_up() {
            return 0;
        }
        let spaces = PagedSpaceIterator::new(self.p());
        let mut total: usize = 0;
        let mut space = spaces.next();
        while !space.is_null() {
            total = total.wrapping_add(space.committed_memory());
            space = spaces.next();
        }
        if !self.shared_lo_space.is_null() {
            total = total.wrapping_add(self.shared_lo_space.size());
        }
        total
            .wrapping_add(self.lo_space.size())
            .wrapping_add(self.code_lo_space.size())
            .wrapping_add(self.trusted_lo_space.size())
    }

    /// Returns the amount of memory currently committed for the heap.
    pub unsafe fn committed_memory(&self) -> usize {
        if !self.has_been_set_up() {
            return 0;
        }
        let new_space_committed: usize =
            if !self.new_space.is_null() { self.new_space.dyn_committed_memory() } else { 0 };
        let new_lo_space_committed: usize = if !self.new_lo_space.is_null() { self.new_lo_space.size() } else { 0 };
        new_space_committed.wrapping_add(new_lo_space_committed).wrapping_add(self.committed_old_generation_memory())
    }

    /// Returns the amount of physical memory currently committed for the heap.
    pub unsafe fn committed_physical_memory(&self) -> usize {
        if !self.has_been_set_up() {
            return 0;
        }
        let mut total: usize = 0;
        {
            rt::object!(it = SpaceIterator::construct(self.p()));
            while it.has_next() {
                total = total.wrapping_add(it.next().committed_physical_memory());
            }
        }
        total
    }

    /// Returns the amount of executable memory currently committed for the heap.
    pub unsafe fn committed_memory_executable(&self) -> usize {
        if !self.has_been_set_up() {
            return 0;
        }
        self.memory_allocator_mut().size_executable()
    }

    /// Returns the available bytes in space w/o growing.
    /// Heap doesn't guarantee that it can allocate an object that requires
    /// all available bytes. Check MaxHeapObjectSize() instead.
    pub unsafe fn available(&self) -> usize {
        if !self.has_been_set_up() {
            return 0;
        }
        let mut total: usize = 0;
        {
            rt::object!(it = SpaceIterator::construct(self.p()));
            while it.has_next() {
                total = total.wrapping_add(it.next().available());
            }
        }
        total = total.wrapping_add(self.memory_allocator_mut().available());
        total
    }

    pub unsafe fn can_expand_old_generation(&self, size: usize) -> bool {
        if self.force_oom || self.force_gc_on_next_allocation {
            return false;
        }
        if self.old_generation_capacity().wrapping_add(size) > self.limits().max_old_generation_size() {
            return false;
        }
        // Stay below `max_reserved()` such that it is more likely that committing the
        // second semi space at the beginning of a GC succeeds.
        self.memory_allocator().size().wrapping_add(size) <= self.max_reserved()
    }

    pub unsafe fn is_old_generation_expansion_allowed(
        &self,
        size: usize,
        expansion_mutex_witness: Ptr<MutexGuard>,
    ) -> bool {
        self.old_generation_capacity().wrapping_add(size) <= self.limits().max_old_generation_size()
    }

    pub unsafe fn can_promote_young_and_expand_old_generation(&self, size: usize) -> bool {
        if FlagValues::STICKY_MARK_BITS.to_value() {
            rt::dcheck!(self.new_space().is_null());
            let new_space_capacity =
                self.sticky_space().capacity().wrapping_sub(self.sticky_space().young_objects_size());
            let new_lo_space_capacity: usize = if !self.new_lo_space.is_null() { self.new_lo_space.size() } else { 0 };
            return self
                .can_expand_old_generation(size.wrapping_add(new_space_capacity).wrapping_add(new_lo_space_capacity));
        }
        if self.new_space().is_null() {
            rt::dcheck!(self.new_lo_space().is_null());
            return self.can_expand_old_generation(size);
        }
        let new_space_capacity = self.new_space().capacity().wrapping_add(self.new_lo_space().size()).wrapping_add(
            if V8_FLAGS.minor_ms.to_value() {
                0
            } else {
                self.semi_space_new_space().quarantined_page_count().wrapping_mul(NormalPage::PAGE_SIZE as usize)
            },
        );
        // Over-estimate the new space size using capacity to allow some slack.
        self.can_expand_old_generation(size.wrapping_add(new_space_capacity))
    }

    /// Returns whether set_up has been called.
    pub unsafe fn has_been_set_up(&self) -> bool {
        // We will always have an old space when the heap is set up.
        !self.old_space.is_null()
    }

    pub unsafe fn should_use_background_threads(&self) -> bool {
        !V8_FLAGS.single_threaded_gc_in_background.to_value() || !self.isolate().efficiency_mode_enabled()
    }

    pub unsafe fn should_use_incremental_marking(&self) -> bool {
        if V8_FLAGS.single_threaded_gc_in_background.to_value() && self.isolate().efficiency_mode_enabled() {
            V8_FLAGS.incremental_marking_for_gc_in_background.to_value()
        } else {
            true
        }
    }

    pub unsafe fn should_optimize_for_battery(&self) -> bool {
        V8_FLAGS.optimize_gc_for_battery.to_value() || self.isolate().battery_saver_mode_enabled()
    }

    /// Checks whether a global GC is necessary
    pub unsafe fn select_garbage_collector(
        &self,
        space: AllocationSpace,
        gc_reason: GarbageCollectionReason,
        reason: Ptr<Ptr<i8>>,
    ) -> GarbageCollector {
        if matches!(gc_reason, GarbageCollectionReason::FinalizeMinorMSForMajorGC) {
            // DCHECK_NE(static_cast<bool>(new_space()), v8_flags.sticky_mark_bits.value());
            rt::dcheck!(!self.should_reduce_memory());
            *reason.m() = c"MinorMS finalization for starting major GC".p();
            return GarbageCollector::MINOR_MARK_SWEEPER;
        }
        if matches!(gc_reason, GarbageCollectionReason::FinalizeConcurrentMinorMS) {
            // DCHECK_NE(static_cast<bool>(new_space()), v8_flags.sticky_mark_bits.value());
            rt::dcheck!(!self.should_reduce_memory());
            *reason.m() = c"Concurrent MinorMS needs finalization".p();
            return GarbageCollector::MINOR_MARK_SWEEPER;
        }
        // Is global GC requested?
        if !matches!(space, AllocationSpace::NEW_SPACE | AllocationSpace::NEW_LO_SPACE) {
            self.isolate.counters().gc_compactor_caused_by_request().increment(1);
            *reason.m() = c"GC in old space requested".p();
            return GarbageCollector::MARK_COMPACTOR;
        }
        // DCHECK_IMPLIES(should_stress_compaction(), v8_flags.gc_global);
        if V8_FLAGS.gc_global.to_value() || !self.use_new_space() {
            *reason.m() = c"GC in old space forced by flags".p();
            return GarbageCollector::MARK_COMPACTOR;
        }
        if self.incremental_marking().is_major_marking() {
            *reason.m() = c"Incremental marking forced finalization".p();
            return GarbageCollector::MARK_COMPACTOR;
        }
        if !self.can_promote_young_and_expand_old_generation(0) {
            self.isolate.counters().gc_compactor_caused_by_oldspace_exhaustion().increment(1);
            *reason.m() = c"scavenge might not succeed".p();
            return GarbageCollector::MARK_COMPACTOR;
        }
        // DCHECK(!v8_flags.single_generation);
        // DCHECK(!v8_flags.gc_global);
        // Default
        *reason.m() = Ptr::null();
        Self::young_generation_collector()
    }

    pub unsafe fn set_gc_state(&self, state: HeapState) {
        AtomicBaseFalse::<HeapState, __cxx_atomic_base_impl<HeapState>>::store(
            &self.gc_state,
            state,
            MEMORY_ORDER_RELAXED,
        );
    }

    pub unsafe fn is_gc_with_main_thread_stack(&self) -> bool {
        matches!(self.embedder_stack_state, EmbedderStackState::MayContainHeapPointers)
    }

    pub unsafe fn is_gc_with_stack(&self) -> bool {
        self.is_gc_with_main_thread_stack() || self.stack().has_background_stacks()
    }

    pub unsafe fn can_shortcut_strings_during_gc(&self, collector: GarbageCollector) -> bool {
        if !V8_FLAGS.shortcut_strings_with_stack.to_value() && self.is_gc_with_stack() {
            return false;
        }
        match collector {
            GarbageCollector::MINOR_MARK_SWEEPER => {
                if !FlagValues::MINOR_MS_SHORTCUT_STRINGS.to_value() {
                    return false;
                }
                rt::dcheck!(!self.incremental_marking().is_major_marking());
                // Minor MS cannot short cut strings during concurrent marking.
                if self.incremental_marking().is_minor_marking() {
                    return false;
                }
                // Minor MS uses static roots to check for strings to shortcut.
                if !true {
                    return false;
                }
            }
            GarbageCollector::SCAVENGER => {
                // Scavenger cannot short cut strings during incremental marking.
                rt::dcheck!(!self.incremental_marking().is_major_marking());
                if self.isolate().has_shared_space()
                    && !self.isolate().is_shared_space_isolate()
                    && self.isolate().shared_space_isolate().heap_mut().incremental_marking().is_marking()
                {
                    rt::dcheck!(
                        self.isolate().shared_space_isolate().heap_mut().incremental_marking().is_major_marking()
                    );
                    return false;
                }
            }
            _ => {
                unreachable!();
            }
        }
        true
    }

    /// Print short heap statistics.
    pub unsafe fn print_short_heap_statistics(&self) {
        if !V8_FLAGS.trace_gc_verbose.to_value() {
            return;
        }
        print_isolate(
            self.isolate.cast(),
            c"Memory allocator,           used: %6zu KB, available:  %7zu KB\n".p(),
            rt::va!(
                self.memory_allocator_mut().size() / KB as usize,
                self.memory_allocator_mut().available() / KB as usize
            ),
        );
        print_isolate(
            self.isolate.cast(),
            c"Read-only space,            used: %6zu KB, available:  %7zu KB, committed: %6zu KB\n".p(),
            rt::va!(
                self.read_only_space.size() / KB as usize,
                0usize,
                self.read_only_space.committed_memory() / KB as usize
            ),
        );
        print_isolate(
            self.isolate.cast(),
            c"New space,                  used: %6zu KB, available:%c %7zu KB, committed: %6zu KB\n".p(),
            rt::va!(
                self.new_space_size() / KB as usize,
                if V8_FLAGS.minor_ms.to_value() && self.minor_sweeping_in_progress() { b'*' as i8 } else { b' ' as i8 }
                    as i32,
                self.new_space.available() / KB as usize,
                self.new_space.dyn_committed_memory() / KB as usize
            ),
        );
        print_isolate(
            self.isolate.cast(),
            c"New large object space,     used: %6zu KB, available:  %7zu KB, committed: %6zu KB\n".p(),
            rt::va!(
                self.new_lo_space.size_of_objects() / KB as usize,
                self.new_lo_space.available() / KB as usize,
                self.new_lo_space.committed_memory() / KB as usize
            ),
        );
        print_isolate(
            self.isolate.cast(),
            c"Old space,                  used: %6zu KB, available:%c %7zu KB, committed: %6zu KB\n".p(),
            rt::va!(
                self.old_space.size_of_objects() / KB as usize,
                if self.major_sweeping_in_progress() { b'*' as i8 } else { b' ' as i8 } as i32,
                self.old_space.available() / KB as usize,
                self.old_space.committed_memory() / KB as usize
            ),
        );
        print_isolate(
            self.isolate.cast(),
            c"Code space,                 used: %6zu KB, available:%c %7zu KB, committed: %6zu KB\n".p(),
            rt::va!(
                self.code_space.size_of_objects() / KB as usize,
                if self.major_sweeping_in_progress() { b'*' as i8 } else { b' ' as i8 } as i32,
                self.code_space.available() / KB as usize,
                self.code_space.committed_memory() / KB as usize
            ),
        );
        print_isolate(
            self.isolate.cast(),
            c"Large object space,         used: %6zu KB, available:  %7zu KB, committed: %6zu KB\n".p(),
            rt::va!(
                self.lo_space.size_of_objects() / KB as usize,
                self.lo_space.available() / KB as usize,
                self.lo_space.committed_memory() / KB as usize
            ),
        );
        print_isolate(
            self.isolate.cast(),
            c"Code large object space,    used: %6zu KB, available:  %7zu KB, committed: %6zu KB\n".p(),
            rt::va!(
                self.code_lo_space.size_of_objects() / KB as usize,
                self.code_lo_space.available() / KB as usize,
                self.code_lo_space.committed_memory() / KB as usize
            ),
        );
        print_isolate(
            self.isolate.cast(),
            c"Trusted space,              used: %6zu KB, available:%c %7zu KB, committed: %6zu KB\n".p(),
            rt::va!(
                self.trusted_space.size_of_objects() / KB as usize,
                if self.major_sweeping_in_progress() { b'*' as i8 } else { b' ' as i8 } as i32,
                self.trusted_space.available() / KB as usize,
                self.trusted_space.committed_memory() / KB as usize
            ),
        );
        print_isolate(
            self.isolate.cast(),
            c"Trusted large object space, used: %6zu KB, available:  %7zu KB, committed: %6zu KB\n".p(),
            rt::va!(
                self.trusted_lo_space.size_of_objects() / KB as usize,
                self.trusted_lo_space.available() / KB as usize,
                self.trusted_lo_space.committed_memory() / KB as usize
            ),
        );
        let ro_space = self.read_only_space;
        print_isolate(
            self.isolate.cast(),
            c"All spaces,                 used: %6zu KB, available:%c %7zu KB, committed: %6zu KB\n".p(),
            rt::va!(
                self.size_of_objects().wrapping_add(ro_space.size()) / KB as usize,
                if self.sweeping_in_progress() { b'*' as i8 } else { b' ' as i8 } as i32,
                self.available() / KB as usize,
                self.committed_memory().wrapping_add(ro_space.committed_memory()) / KB as usize
            ),
        );
        let chunks = self.memory_allocator_mut().get_pooled_chunks_count();
        print_isolate(
            self.isolate.cast(),
            c"Pool buffering %4zu chunk(s) of committed: %7zu KB\n".p(),
            rt::va!(chunks, chunks.wrapping_mul(NormalPage::PAGE_SIZE as usize) / KB as usize),
        );
        print_isolate(
            self.isolate.cast(),
            c"External memory reported:                  %7ld KB\n".p(),
            rt::va!(self.external_memory() / KB as usize),
        );
        print_isolate(
            self.isolate.cast(),
            c"Backing store memory:                      %7lu KB\n".p(),
            rt::va!(self.backing_store_bytes() / KB as usize),
        );
        print_isolate(
            self.isolate.cast(),
            c"External memory global:                    %7zu KB\n".p(),
            rt::va!(rt::known(self.external_memory_callback)() / KB as usize),
        );
        print_isolate(
            self.isolate.cast(),
            c"Total time spent in GC:                    %7.1f ms\n".p(),
            rt::va!(self.total_gc_time_ms.in_milliseconds_f()),
        );
        if self.sweeping_in_progress() {
            print_isolate(
                self.isolate.cast(),
                c"(*) Sweeping is still in progress, making available sizes inaccurate.\n".p(),
                rt::va!(),
            );
        }
    }

    /// Print statistics of freelists of old_space:
    ///  with v8_flags.trace_gc_freelists: summary of each FreeListCategory.
    ///  with v8_flags.trace_gc_freelists_verbose: also prints the statistics of
    ///  each FreeListCategory of each page.
    pub unsafe fn print_free_lists_stats(&self) {
        // DCHECK(v8_flags.trace_gc_freelists);
        if V8_FLAGS.trace_gc_freelists_verbose.to_value() {
            print_isolate(
                self.isolate.cast(),
                c"Freelists statistics per Page: [category: length || total free bytes]\n".p(),
                rt::va!(),
            );
        }
        rt::scoped!(vector<i32, allocator<i32>>, categories_lengths = vector::<i32, allocator<i32>>::with_n_and_value_2(FreeList::NUMBER_OF_CATEGORIES as usize, Ptr::to(&mut 0)));
        rt::scoped!(vector<usize, allocator<usize>>, categories_sums = vector::<usize, allocator<usize>>::with_n_and_value_2(FreeList::NUMBER_OF_CATEGORIES as usize, Ptr::to(&mut 0)));
        let mut page_cnt: u32 = 0;
        // This loops computes freelists lengths and sum.
        // If v8_flags.trace_gc_freelists_verbose is enabled, it also prints
        // the stats of each FreeListCategory of each Page.
        let range = self.old_space();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while begin.ne(end) {
            {
                let page = begin.deref();
                rt::object!(out_str = ostringstream::construct());
                if V8_FLAGS.trace_gc_freelists_verbose.to_value() {
                    print___iom_t6(print_str(out_str.cast(), c"Page ".p()), setw(4)).shl_u32(page_cnt);
                }
                let mut cat = FIRST_CATEGORY;
                while cat <= FreeList::LAST_CATEGORY {
                    let free_list = page.free_list_category(cat);
                    let length = free_list.free_list_length();
                    let sum = free_list.sum_free_list();
                    if V8_FLAGS.trace_gc_freelists_verbose.to_value() {
                        print_str(
                            print_str(
                                print___iom_t6(
                                    print_str(
                                        print___iom_t6(
                                            print_str(print_str(out_str.cast(), c"[".p()).shl_i32(cat), c": ".p()),
                                            setw(4),
                                        )
                                        .shl_i32(length),
                                        c" || ".p(),
                                    ),
                                    setw(6),
                                )
                                .shl_usize(sum),
                                c" ]".p(),
                            ),
                            if cat == FreeList::LAST_CATEGORY { c"\n".p() } else { c", ".p() },
                        );
                    }
                    let p = categories_lengths.index_mut(cat as usize);
                    *p.m() = (*p).wrapping_add(length);
                    let p_2 = categories_sums.index_mut(cat as usize);
                    *p_2.m() = (*p_2).wrapping_add(sum);
                    cat += 1;
                }
                if V8_FLAGS.trace_gc_freelists_verbose.to_value() {
                    let isolate = self.isolate.cast::<rt::c_void>();
                    rt::object!(string, t = out_str.str());
                    print_isolate(isolate, c"%s".p(), rt::va!(t.c_str()));
                }
                page_cnt = page_cnt.wrapping_add(1);
            }
            begin.inc_normal_page();
        }
        // Print statistics about old_space (pages, free/wasted/used memory...).
        print_isolate(
            self.isolate.cast(),
            c"%d pages. Free space: %.1f MB (waste: %.2f). Usage: %.1f/%.1f (MB) -> %.2f%%.\n".p(),
            rt::va!(
                page_cnt,
                self.old_space.available() as f64 / MB as f64,
                self.old_space.waste() as f64 / MB as f64,
                self.old_space.size() as f64 / MB as f64,
                self.old_space.capacity() as f64 / MB as f64,
                self.old_space.size() as f64 / self.old_space.capacity() as f64 * 1e02
            ),
        );
        // Print global statistics of each FreeListCategory (length & sum).
        print_isolate(
            self.isolate.cast(),
            c"FreeLists global statistics: [category: length || total free KB]\n".p(),
            rt::va!(),
        );
        rt::object!(out_str = ostringstream::construct());
        let mut cat = FIRST_CATEGORY;
        while cat <= FreeList::LAST_CATEGORY {
            print_str(
                print_str(
                    print___iom_t5(
                        print_str(
                            print_str(print_str(out_str.cast(), c"[".p()).shl_i32(cat), c": ".p())
                                .shl_i32(*categories_lengths.index_mut(cat as usize)),
                            c" || ".p(),
                        )
                        .shl_2(Some(fixed_plain)),
                        setprecision_2(2),
                    )
                    .shl_f64(*categories_sums.index_mut(cat as usize) as f64 / KB as f64),
                    c" KB]".p(),
                ),
                if cat == FreeList::LAST_CATEGORY { c"\n".p() } else { c", ".p() },
            );
            cat += 1;
        }
        let isolate = self.isolate.cast::<rt::c_void>();
        rt::object!(string, t = out_str.str());
        print_isolate(isolate, c"%s".p(), rt::va!(t.c_str()));
    }

    /// Dump heap statistics in JSON format.
    pub unsafe fn dump_json_heap_statistics(&self, stream: Ptr<stringstream>) {
        rt::local!(stats = HeapStatistics::construct());
        self.isolate().cast::<v8_isolate::Isolate>().get_heap_statistics(stats);
        // clang-format off

        let space_statistics = move |ret: Ptr<string>, space_index: i32| {
            rt::local!(space_stats = HeapSpaceStatistics::construct());
            self.isolate().cast::<v8_isolate::Isolate>().get_heap_space_statistics(space_stats, space_index as usize);
            rt::object!(stream = stringstream::construct());
            print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"{".p()), c"\"".p()), c"name".p()), c"\"".p()), c":".p()), c"\"".p()), to_string(AllocationSpace::from_raw(space_index as u32))), c"\"".p()), c",\"".p()), c"size".p()), c"\"".p()), c":".p()).shl_usize(space_stats.space_size()), c",\"".p()), c"used_size".p()), c"\"".p()), c":".p()).shl_usize(space_stats.space_used_size()), c",\"".p()), c"available_size".p()), c"\"".p()), c":".p()).shl_usize(space_stats.space_available_size()), c",\"".p()), c"physical_size".p()), c"\"".p()), c":".p()).shl_usize(space_stats.physical_space_size()), c"}".p());
            stream.str(ret);
        };
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            rt::temp!(t_6, string);
            rt::temp!(t_7, string);
            rt::temp!(t_8, string);
            rt::temp!(t_9, string);
            print_str(print_str(print_string(print_str(print_string(print_str(print_string(print_str(print_string(print_str(print_string(print_str(print_string(print_str(print_string(print_str(print_string(print_str(print_string(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_gc_epoch(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"{".p()), c"\"".p()), c"isolate".p()), c"\"".p()), c":".p()), c"\"".p()).shl_void(self.isolate().cast()), c"\"".p()), c",\"".p()), c"id".p()), c"\"".p()), c":".p()), Ptr::to(&mut self.gc_count())), c",\"".p()), c"time_ms".p()), c"\"".p()), c":".p()).shl_f64(self.isolate().time_millis_since_init()), c",\"".p()), c"total_heap_size".p()), c"\"".p()), c":".p()).shl_usize(stats.total_heap_size()), c",\"".p()), c"total_heap_size_executable".p()), c"\"".p()), c":".p()).shl_usize(stats.total_heap_size_executable()), c",\"".p()), c"total_physical_size".p()), c"\"".p()), c":".p()).shl_usize(stats.total_physical_size()), c",\"".p()), c"total_available_size".p()), c"\"".p()), c":".p()).shl_usize(stats.total_available_size()), c",\"".p()), c"used_heap_size".p()), c"\"".p()), c":".p()).shl_usize(stats.used_heap_size()), c",\"".p()), c"heap_size_limit".p()), c"\"".p()), c":".p()).shl_usize(stats.heap_size_limit()), c",\"".p()), c"malloced_memory".p()), c"\"".p()), c":".p()).shl_usize(stats.malloced_memory()), c",\"".p()), c"external_memory".p()), c"\"".p()), c":".p()).shl_usize(stats.external_memory()), c",\"".p()), c"peak_malloced_memory".p()), c"\"".p()), c":".p()).shl_usize(stats.peak_malloced_memory()), c",\"".p()), c"spaces".p()), c"\"".p()), c":".p()), c"[".p()), {
                space_statistics(t.p(), AllocationSpace::RO_SPACE as i32);
                t.live()
            }), c",".p()), {
                space_statistics(t_2.p(), AllocationSpace::NEW_SPACE as i32);
                t_2.live()
            }), c",".p()), {
                space_statistics(t_3.p(), AllocationSpace::OLD_SPACE as i32);
                t_3.live()
            }), c",".p()), {
                space_statistics(t_4.p(), AllocationSpace::CODE_SPACE as i32);
                t_4.live()
            }), c",".p()), {
                space_statistics(t_5.p(), AllocationSpace::LO_SPACE as i32);
                t_5.live()
            }), c",".p()), {
                space_statistics(t_6.p(), AllocationSpace::CODE_LO_SPACE as i32);
                t_6.live()
            }), c",".p()), {
                space_statistics(t_7.p(), AllocationSpace::NEW_LO_SPACE as i32);
                t_7.live()
            }), c",".p()), {
                space_statistics(t_8.p(), AllocationSpace::TRUSTED_SPACE as i32);
                t_8.live()
            }), c",".p()), {
                space_statistics(t_9.p(), AllocationSpace::TRUSTED_LO_SPACE as i32);
                t_9.live()
            }), c"]".p()), c"}".p());
        }
        // clang-format on
    }

    /// Record statistics after garbage collection.
    pub unsafe fn report_statistics_after_gc(&self) {
        if self.deferred_counters.empty() {
            return;
        }
        // Move the contents into a new SmallVector first, in case
        // {Isolate::count_usage} puts the counters into {deferred_counters} again.
        rt::object!(SmallVector<UseCounterFeature, 8>, to_report = <SmallVector<UseCounterFeature, 8>>::construct_move::<{ INLINE_SIZE_8 }, 32>(self.deferred_counters.p()));
        // DCHECK(deferred_counters.empty());
        self.isolate().count_usage_vector(
            vector_of::<_, UseCounterFeature, SmallVector<UseCounterFeature, 8>>(to_report).to_vector(),
        );
    }

    pub unsafe fn add_heap_object_allocation_tracker(&self, tracker: Ptr<HeapObjectAllocationTracker>) {
        if self.allocation_trackers.empty() && V8_FLAGS.inline_new.to_value() {
            self.disable_inline_allocation();
        }
        self.allocation_trackers.push_back_copy(tracker);
        if self.allocation_trackers.size() == 1 {
            self.isolate.update_log_object_relocation();
        }
    }

    pub unsafe fn remove_heap_object_allocation_tracker(&self, tracker: Ptr<HeapObjectAllocationTracker>) {
        erase(self.allocation_trackers.p(), tracker.p());
        if self.allocation_trackers.empty() {
            self.isolate.update_log_object_relocation();
        }
        if self.allocation_trackers.empty() && V8_FLAGS.inline_new.to_value() {
            self.enable_inline_allocation();
        }
    }

    pub unsafe fn increment_deferred_counts(&self, features: Vector<UseCounterFeature>) {
        self.deferred_counters.insert_with_end(self.deferred_counters.end_mut(), features.begin(), features.end());
    }

    // ===========================================================================
    // Actual GC. ================================================================
    // ===========================================================================

    /// Code that should be run before and after each GC.  Includes
    /// some reporting/verification activities when compiled with DEBUG set.
    pub unsafe fn garbage_collection_prologue(
        &self,
        gc_reason: GarbageCollectionReason,
        gc_callback_flags: GCCallbackFlags,
    ) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::HEAP_PROLOGUE);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::HEAP_PROLOGUE);
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(self.tracer(), ScopeId::HEAP_PROLOGUE, ThreadKind::Main));
        self.m().is_current_gc_forced = (gc_callback_flags & GC_CALLBACK_FLAG_FORCED) as i32 != 0
            || bitand_4(self.current_gc_flags, GCFlag::Forced).to_mask_type() != 0
            || self.force_gc_on_next_allocation;
        self.m().is_current_gc_for_heap_profiler = matches!(gc_reason, GarbageCollectionReason::HeapProfiler);
        if self.force_gc_on_next_allocation {
            self.m().force_gc_on_next_allocation = false;
        }
        self.heap_allocator.update_allocation_timeout();
        if !self.minor_gc_job().is_null() {
            rt::dcheck!(self.use_new_space());
            self.minor_gc_job().cancel_task_if_scheduled();
        }
        // Reset GC statistics.
        self.m().promoted_objects_size = 0;
        self.m().previous_new_space_surviving_object_size = self.new_space_surviving_object_size;
        self.m().new_space_surviving_object_size = 0;
        self.m().nodes_died_in_new_space = 0;
        self.m().nodes_copied_in_new_space = 0;
        self.m().nodes_promoted = 0;
        // DCHECK(!AllowGarbageCollection::is_allowed());
        rt::dcheck!(matches!(self.gc_state(), HeapState::NOT_IN_GC));
    }

    pub unsafe fn garbage_collection_prologue_in_safepoint(&self, collector: GarbageCollector) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::HEAP_PROLOGUE_SAFEPOINT);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::HEAP_PROLOGUE_SAFEPOINT);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.tracer(),
            ScopeId::HEAP_PROLOGUE_SAFEPOINT,
            ThreadKind::Main,
        ));
        self.isolate.allocation_site_cache().clear();
        self.isolate.clear_current_microtask_queue();
        self.m().gc_count = GCEpoch::new((*self.gc_count.value_mut()).wrapping_add(1));
        self.m().new_space_allocation_counter = self.new_space_allocation_counter();
        // We provide a fallback for the case when the page pool timeout is disabled.
        // This is to prevent unbounded growth of the pool for the non-default
        // configuration.
        if V8_FLAGS.memory_pool_timeout.to_value() == 0 && matches!(collector, GarbageCollector::MARK_COMPACTOR) {
            let memory_pool = self.isolate.isolate_group().memory_pool();
            if !memory_pool.is_null() {
                memory_pool.release_immediately(self.isolate);
            }
        }
    }

    pub unsafe fn new_space_allocation_counter(&self) -> usize {
        let mut counter = self.new_space_allocation_counter;
        if !self.new_space.is_null() {
            // DCHECK(!allocator()->new_space_allocator()->is_lab_valid());
            counter = counter.wrapping_add(self.new_space().allocated_since_last_gc());
        }
        counter
    }

    pub unsafe fn size_of_objects(&self) -> usize {
        let mut total: usize = 0;
        {
            rt::object!(it = SpaceIterator::construct(self.p()));
            while it.has_next() {
                total = total.wrapping_add(it.next().dyn_size_of_objects());
            }
        }
        total
    }

    pub unsafe fn total_global_handles_size(&self) -> usize {
        self.isolate.global_handles().total_size().wrapping_add(self.isolate.traced_handles().total_size_bytes())
    }

    pub unsafe fn used_global_handles_size(&self) -> usize {
        self.isolate.global_handles().used_size().wrapping_add(self.isolate.traced_handles().used_size_bytes())
    }

    // ===========================================================================
    // Allocation tracking. ======================================================
    // ===========================================================================

    /// Adds {new_space_observer} to new space and {observer} to any other space.
    pub unsafe fn add_allocation_observers_to_all_spaces(
        &self,
        observer: Ptr<AllocationObserver>,
        new_space_observer: Ptr<AllocationObserver>,
    ) {
        rt::dcheck!(!observer.is_null() && !new_space_observer.is_null());
        self.free_main_thread_linear_allocation_areas();
        self.allocator().add_allocation_observer(observer, new_space_observer);
    }

    /// Removes {new_space_observer} from new space and {observer} from any other
    /// space.
    pub unsafe fn remove_allocation_observers_from_all_spaces(
        &self,
        observer: Ptr<AllocationObserver>,
        new_space_observer: Ptr<AllocationObserver>,
    ) {
        rt::dcheck!(!observer.is_null() && !new_space_observer.is_null());
        self.allocator().remove_allocation_observer(observer, new_space_observer);
    }

    pub unsafe fn publish_main_thread_pending_allocations(&self) { self.allocator().publish_pending_allocations(); }
}

pub unsafe fn get_gc_type_from_garbage_collector(collector: GarbageCollector) -> GCType {
    match collector {
        GarbageCollector::MARK_COMPACTOR => GC_TYPE_MARK_SWEEP_COMPACT,
        GarbageCollector::SCAVENGER => GC_TYPE_SCAVENGE,
        GarbageCollector::MINOR_MARK_SWEEPER => GC_TYPE_MINOR_MARK_SWEEP,
    }
}

impl Heap {
    pub unsafe fn garbage_collection_epilogue_in_safepoint(&self, collector: GarbageCollector) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::HEAP_EPILOGUE_SAFEPOINT);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::HEAP_EPILOGUE_SAFEPOINT);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.tracer(),
            ScopeId::HEAP_EPILOGUE_SAFEPOINT,
            ThreadKind::Main,
        ));
        // Invoke GCEpilogueCallbacks for all involved LocalHeaps.
        // Allows handle derefs for all threads/isolates from this thread.
        self.safepoint().iterate_local_heaps(|local_heap: Ptr<LocalHeap>| {
            local_heap.invoke_gc_epilogue_callbacks_in_safepoint(GCCallbacksInSafepoint::LOCAL);
        });
        if matches!(collector, GarbageCollector::MARK_COMPACTOR) && self.isolate().is_shared_space_isolate() {
            self.isolate().global_safepoint().iterate_client_isolates(|client: Ptr<Isolate>| {
                client.heap_mut().safepoint().iterate_local_heaps(|local_heap: Ptr<LocalHeap>| {
                    local_heap.invoke_gc_epilogue_callbacks_in_safepoint(GCCallbacksInSafepoint::SHARED);
                });
            });
        }
        // Invoke global GCRootsProviders for all involved Heap.
        let gc_type = get_gc_type_from_garbage_collector(collector);
        for provider in rt::values(self.global_gc_roots_providers.begin_mut(), self.global_gc_roots_providers.end_mut())
        {
            provider.dyn_gc_epilogue_in_safepoint(gc_type);
        }
        if matches!(collector, GarbageCollector::MARK_COMPACTOR) && self.isolate().is_shared_space_isolate() {
            self.isolate().global_safepoint().iterate_client_isolates(move |client: Ptr<Isolate>| {
                let range = client.heap_mut().global_gc_roots_providers.p();
                for provider in rt::values(range.begin_mut(), range.end_mut()) {
                    provider.dyn_gc_epilogue_in_safepoint(gc_type);
                }
            });
        }
        if !self.new_space().is_null() {
            self.isolate.counters().new_space_bytes_available().set(self.new_space().available() as i32);
            self.isolate.counters().new_space_bytes_committed().set(self.new_space().dyn_committed_memory() as i32);
            self.isolate.counters().new_space_bytes_used().set(self.new_space().dyn_size_of_objects() as i32);
        }
        self.isolate.counters().old_space_bytes_available().set(self.old_space().available() as i32);
        self.isolate.counters().old_space_bytes_committed().set(self.old_space().committed_memory() as i32);
        self.isolate.counters().old_space_bytes_used().set(self.old_space().size_of_objects() as i32);
        self.isolate.counters().code_space_bytes_available().set(self.code_space().available() as i32);
        self.isolate.counters().code_space_bytes_committed().set(self.code_space().committed_memory() as i32);
        self.isolate.counters().code_space_bytes_used().set(self.code_space().size_of_objects() as i32);
        self.isolate.counters().lo_space_bytes_available().set(self.lo_space().available() as i32);
        self.isolate.counters().lo_space_bytes_committed().set(self.lo_space().committed_memory() as i32);
        self.isolate.counters().lo_space_bytes_used().set(self.lo_space().size_of_objects() as i32);
        // Young generation GCs only run with  memory reducing flags during
        // interleaved GCs.
        rt::dcheck!(!Self::is_young_generation_collector(collector) || !self.should_reduce_memory());
        if matches!(collector, GarbageCollector::MARK_COMPACTOR) {
            AtomicBaseFalse::<MemoryPressureLevel, __cxx_atomic_base_impl<MemoryPressureLevel>>::store(
                &self.memory_pressure_level,
                MemoryPressureLevel::None,
                MEMORY_ORDER_RELAXED,
            );
            if V8_FLAGS.stress_marking.to_value() > 0 {
                self.m().stress_marking_percentage = self.next_stress_marking_limit();
            }
            // Discard memory if the GC was requested to reduce memory.
            if self.should_reduce_memory() {
                self.memory_allocator.release_pooled_chunks_immediately();
                self.isolate.stack_pool().release_finished_stacks();
            }
        }
        // Remove collection_requested flag from main thread state, as the collection
        // was just performed.
        let old_state = self.main_thread_local_heap().state.clear_collection_requested();
        check!(old_state.is_running(), c"old_state.IsRunning()");
        // Resume all threads waiting for the GC.
        self.collection_barrier.resume_threads_awaiting_collection(requested_gc_kind::MAJOR);
    }

    pub unsafe fn garbage_collection_epilogue(&self, collector: GarbageCollector) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::HEAP_EPILOGUE);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::HEAP_EPILOGUE);
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(self.tracer(), ScopeId::HEAP_EPILOGUE, ThreadKind::Main));
        self.isolate.counters().alive_after_last_gc().set(self.size_of_objects() as i32);
        if self.committed_memory() > 0 {
            self.isolate.counters().external_fragmentation_total().add_sample(rt::f64_to_i32(
                1e02 - self.size_of_objects() as f64 * 100.0 / self.committed_memory() as f64,
            ));
            self.isolate
                .counters()
                .heap_sample_total_committed()
                .add_sample((self.committed_memory() / KB as usize) as i32);
            self.isolate.counters().heap_sample_total_used().add_sample((self.size_of_objects() / KB as usize) as i32);
        }
        self.m().last_gc_time = self.monotonically_increasing_time_in_ms();
    }
}

impl GCCallbacksScope {
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        self.m().heap = heap;
        self.heap.m().gc_callbacks_depth = self.heap.gc_callbacks_depth.wrapping_add(1);
    }

    pub unsafe fn destroy(&self) { self.heap.m().gc_callbacks_depth = self.heap.gc_callbacks_depth.wrapping_sub(1); }

    pub unsafe fn check_reenter(&self) -> bool { self.heap.gc_callbacks_depth == 1 }
}

impl Heap {
    /// Invoked when GC was requested via the stack guard.
    pub unsafe fn handle_gc_request(&self) {
        if self.is_stressing_scavenge() && self.stress_scavenge_observer.has_requested_gc() {
            self.collect_garbage(
                AllocationSpace::NEW_SPACE,
                GarbageCollectionReason::Testing,
                NO_GC_CALLBACK_FLAGS,
                PerformHeapLimitCheck::new(true),
                PerformIneffectiveMarkCompactCheck::new(true),
            );
            self.stress_scavenge_observer.requested_gc_done();
        } else if self.high_memory_pressure() {
            self.check_memory_pressure();
        } else if self.collection_requested() {
            self.perform_requested_gc(self.main_thread_local_heap);
        } else if self.incremental_marking().major_collection_requested() {
            self.collect_all_garbage(
                self.current_gc_flags,
                GarbageCollectionReason::FinalizeMarkingViaStackGuard,
                self.current_gc_callback_flags,
                PerformHeapLimitCheck::new(true),
            );
        } else if self.minor_mark_sweep_collector().gc_finalization_requsted() {
            self.collect_garbage(
                AllocationSpace::NEW_SPACE,
                GarbageCollectionReason::FinalizeConcurrentMinorMS,
                NO_GC_CALLBACK_FLAGS,
                PerformHeapLimitCheck::new(true),
                PerformIneffectiveMarkCompactCheck::new(true),
            );
        }
    }
}

pub unsafe fn minor_ms_concurrent_marking_trigger(heap: Ptr<Heap>) -> usize {
    let young_capacity: usize = if FlagValues::STICKY_MARK_BITS.to_value() {
        // TODO(333906585): Adjust parameters.
        heap.sticky_space().capacity().wrapping_sub(heap.sticky_space().old_objects_size())
    } else {
        heap.new_space().total_capacity()
    };
    young_capacity.wrapping_mul(V8_FLAGS.minor_ms_concurrent_marking_trigger.to_value() as usize) / 100
}

impl Heap {
    pub unsafe fn start_minor_ms_concurrent_marking_if_needed(&self) {
        if self.incremental_marking().is_marking() {
            return;
        }
        if V8_FLAGS.concurrent_minor_ms_marking.to_value()
            && !self.is_tearing_down()
            && self.incremental_marking().can_and_should_be_started()
            && !V8_FLAGS.gc_global.to_value()
        {
            let usable_capacity: usize;
            let new_space_size: usize;
            if FlagValues::STICKY_MARK_BITS.to_value() {
                // TODO(333906585): Adjust parameters.
                usable_capacity = self.sticky_space().capacity().wrapping_sub(self.sticky_space().old_objects_size());
                new_space_size = self.sticky_space().young_objects_size();
            } else {
                usable_capacity = self.paged_new_space().paged_space_mut().usable_capacity();
                new_space_size = self.new_space().size();
            }
            if usable_capacity
                >= V8_FLAGS.minor_ms_min_new_space_capacity_for_concurrent_marking_mb.to_value().wrapping_mul(MB as u32)
                    as usize
                && new_space_size >= minor_ms_concurrent_marking_trigger(self.p())
                && self.should_use_background_threads()
            {
                self.start_incremental_marking(
                    GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
                    GarbageCollectionReason::Task,
                    NO_GC_CALLBACK_FLAGS,
                    GarbageCollector::MINOR_MARK_SWEEPER,
                    c"missing reason".p(),
                );
                // Schedule a task for finalizing the GC if needed.
                self.minor_gc_job().try_schedule_task();
            }
        }
    }

    pub unsafe fn collect_all_garbage(
        &self,
        gc_flags: GCFlags,
        gc_reason: GarbageCollectionReason,
        gc_callback_flags: GCCallbackFlags,
        check_heap_limit_reached: PerformHeapLimitCheck,
    ) {
        self.m().current_gc_flags = gc_flags;
        self.collect_garbage(
            AllocationSpace::OLD_SPACE,
            gc_reason,
            gc_callback_flags,
            check_heap_limit_reached,
            PerformIneffectiveMarkCompactCheck::new(true),
        );
        // DCHECK_EQ(GCFlags(GCFlag::kNoFlags), current_gc_flags);
    }
}

/// Frees caches when under memory pressure. The method assumes that callsites
/// are close to crashing and will very aggressively free memory.
pub unsafe fn free_caches_on_memory_pressure(isolate: Ptr<Isolate>, gc_reason: GarbageCollectionReason) {
    isolate.abort_concurrent_optimization(BlockingBehavior::DontBlock);
    isolate.clear_serializer_data();
    isolate.compilation_cache().clear();
    // TODO(ishell): consider trimming number to string caches to initial size.

    // These GC types signal almost crashing state and should result in purging
    // all caches somehow possible.
    let emergency_or_memory_pressure_gc =
        matches!(gc_reason, GarbageCollectionReason::LastResort | GarbageCollectionReason::MemoryPressure);
    let memory_pool = IsolateGroup::current().memory_pool();
    if !memory_pool.is_null() {
        if emergency_or_memory_pressure_gc {
            memory_pool.release_all_immediately();
        } else {
            memory_pool.release_immediately(isolate);
        }
    }
    if emergency_or_memory_pressure_gc && V8_FLAGS.flush_liftoff_code.to_value() {
        get_wasm_engine().flush_liftoff_code();
    }
}

impl Heap {
    pub unsafe fn collect_all_available_garbage(&self, gc_reason: GarbageCollectionReason) {
        // Min and max number of attempts for GC. The method will continue with more
        // GCs until the root set is stable.
        // Stop background threads from running/allocating until all individual GCs
        // triggered by this function are done.
        rt::object!(
            safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                self.isolate(),
                GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
            )
        );
        self.collection_barrier.stop_time_to_collection_timer(requested_gc_kind::LAST_RESORT);
        // Returns the number of roots. We assume stack layout is stable but global
        // roots could change between GCs due to finalizers and weak callbacks.
        let num_roots = move || -> usize {
            let mut js_roots: usize = 0;
            js_roots = js_roots.wrapping_add(self.isolate().global_handles().handles_count());
            js_roots = js_roots.wrapping_add(self.isolate().eternal_handles().handles_count());
            let mut cpp_roots: usize = 0;
            let cpp_heap = CppHeap::from(self.cpp_heap);
            cpp_roots = cpp_roots.wrapping_add(cpp_heap.get_strong_persistent_region().nodes_in_use());
            cpp_roots = cpp_roots.wrapping_add(cpp_heap.get_strong_cross_thread_persistent_region().nodes_in_use());
            js_roots.wrapping_add(cpp_roots)
        };
        if matches!(gc_reason, GarbageCollectionReason::LastResort) {
            self.invoke_near_heap_limit_callback();
        }
        free_caches_on_memory_pressure(self.isolate(), gc_reason);
        let gc_flags = GCFlags::from_flag_gc_flag(GCFlag::ReduceMemoryFootprint);
        let mut gc_callback_flags = GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE;
        if matches!(gc_reason, GarbageCollectionReason::LastResort | GarbageCollectionReason::ExternalMemoryPressure) {
            gc_flags.bitor_assign(GCFlag::LastResort);
            gc_callback_flags = gc_callback_flags | GC_CALLBACK_FLAG_LAST_RESORT;
        }
        if matches!(gc_reason, GarbageCollectionReason::LowMemoryNotification) {
            gc_flags.bitor_assign(GCFlag::Forced);
        }
        for attempt in 0..MAX_NUMBER_OF_ATTEMPTS {
            let roots_before: usize = num_roots();
            self.m().current_gc_flags = gc_flags;
            self.collect_garbage(
                AllocationSpace::OLD_SPACE,
                gc_reason,
                gc_callback_flags,
                PerformHeapLimitCheck::new(false),
                PerformIneffectiveMarkCompactCheck::new(false),
            );
            // DCHECK_EQ(GCFlags(GCFlag::kNoFlags), current_gc_flags);
            // As long as we are at or above the heap limit, we need another GC to
            // survive check_heap_limit_reached() after the loop.
            if self.reached_heap_limit() {
                continue;
            }
            if roots_before == num_roots() && attempt + 1 >= MIN_NUMBER_OF_ATTEMPTS {
                break;
            }
        }
        self.check_heap_limit_reached();
        self.check_ineffective_mark_compact(
            self.old_generation_consumed_bytes(),
            self.global_consumed_bytes(),
            self.tracer().average_mark_compact_mutator_utilization(),
        );
        self.complete_array_buffer_sweeping();
        if matches!(gc_reason, GarbageCollectionReason::LastResort)
            && V8_FLAGS.heap_snapshot_on_oom.to_value()
            && !self.isolate().has_active_deserializer()
        {
            self.heap_profiler()
                .write_snapshot_to_disk_after_gc(HeapProfiler::get_default_heap_snapshot_options_for_testing_usage());
        }
        self.collection_barrier.resume_threads_awaiting_collection(requested_gc_kind::LAST_RESORT);
    }
}

/// Min and max number of attempts for GC. The method will continue with more
/// GCs until the root set is stable.
pub const MAX_NUMBER_OF_ATTEMPTS: i32 = 7;

pub const MIN_NUMBER_OF_ATTEMPTS: i32 = 2;

impl Heap {
    pub unsafe fn precise_collect_all_garbage(
        &self,
        gc_flags: GCFlags,
        gc_reason: GarbageCollectionReason,
        gc_callback_flags: GCCallbackFlags,
    ) {
        self.finalize_incremental_marking_atomically_if_running(gc_reason);
        self.collect_all_garbage(gc_flags, gc_reason, gc_callback_flags, PerformHeapLimitCheck::new(true));
    }

    pub unsafe fn external_memory_hard_limit(&self) -> usize {
        self.limits().external_memory_low_since_last_gc().wrapping_add(self.limits().max_old_generation_size() / 2)
    }

    pub unsafe fn external_memory_limit_for_interrupt(&self) -> usize {
        self.limits().external_memory_limit_for_interrupt()
    }

    pub unsafe fn external_memory_soft_limit(&self) -> usize {
        self.limits().external_memory_low_since_last_gc().wrapping_add(EXTERNAL_ALLOCATION_SOFT_LIMIT)
    }
}

impl DevToolsTraceEventScope {
    pub unsafe fn construct(&self, heap: Ptr<Heap>, event_name: Ptr<i8>, event_type: Ptr<i8>) {
        self.m().heap = heap;
        self.m().event_name = event_name;
    }

    pub unsafe fn destroy(&self) {}
}

pub unsafe fn invoke_external_callbacks(isolate: Ptr<Isolate>, callback: impl Fn() + Copy) {
    // DCHECK(!AllowJavascriptExecution::is_allowed(isolate));
    // DCHECK(!AllowJSObjectModification::is_allowed(isolate));
    // Temporary override any embedder stack state as callbacks may create
    // their own state on the stack and recursively trigger GC.
    rt::object!(
        embedder_scope = EmbedderStackStateScope::construct(
            isolate.heap_mut(),
            EmbedderStackStateOrigin::ExplicitInvocation,
            EmbedderStackState::MayContainHeapPointers
        )
    );
    let _callback_state = rt::scoped(VMState::<{ StateTag::EXTERNAL as u16 }>::new(isolate));
    callback();
}

impl Heap {
    pub unsafe fn collect_garbage(
        &self,
        space: AllocationSpace,
        gc_reason: GarbageCollectionReason,
        gc_callback_flags: GCCallbackFlags,
        perform_heap_limit_check: PerformHeapLimitCheck,
        check_ineffective_mark_compact: PerformIneffectiveMarkCompactCheck,
    ) {
        check!(self.isolate.is_on_central_stack(), c"isolate_->IsOnCentralStack()");
        // Any handles that are created during GC (eg during API callbacks)
        // should be in a fresh handle scope that is torn down before the GC
        // terminates. We don't really want new handles to appear during GC,
        // but some APIs require it - they should at least be short lived.
        rt::dcheck!(Isolate::try_get_current() == self.isolate);
        rt::dcheck!(matches!(self.resize_new_space_mode, ResizeNewSpaceMode::None));
        if !self.deserialization_complete {
            // During isolate initialization heap always grows. GC is only requested
            // if a new page allocation fails. In such a case we should crash with
            // an out-of-memory instead of performing GC because the prologue/epilogue
            // callbacks may see objects that are not yet deserialized.
            check!(self.always_allocate(), c"always_allocate()");
            self.fatal_process_out_of_memory(c"GC during deserialization".p());
        }
        // collect_garbage consists of three parts:
        // 1. The prologue part which may execute callbacks. These callbacks may
        // allocate and trigger another garbage collection.
        // 2. The main garbage collection phase.
        // 3. The epilogue part which may execute callbacks. These callbacks may
        // allocate and trigger another garbage collection

        // Part 1: Invoke all callbacks which should happen before the actual garbage
        // collection is triggered. Note that these callbacks may trigger another
        // garbage collection since they may allocate.

        // JS execution and object modifications are not allowed during GC or in any
        // of the embedder callbacks triggered below: first-pass weak callbacks
        // (GlobalHandles::invoke_first_pass_weak_callbacks), second-pass phantom
        // callbacks (post_garbage_collection_processing), GC prologue and epilogue
        // callbacks (v8::Isolate::GCCallback), and CppHeap pre-finalizers and object
        // finalizers (C++ destructors).
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(self.isolate()));
        rt::object!(no_js_object_modification = DisallowJSObjectModification::construct_with_isolate(self.isolate()));
        // Some custom flushing (currently: flush_bytecode_from_sfi) can create
        // fresh TrustedPointerTableEntries during GC. These must not be affected
        // by an active TrustedPointerPublishingScope, so disable any such scope.
        rt::object!(no_trusted_pointer_tracking = DisableTrustedPointerPublishingScope::construct(self.isolate()));
        // DCHECK(AllowGarbageCollection::is_allowed());
        let mut collector_reason: Ptr<i8> = Ptr::null();
        let collector = self.select_garbage_collector(space, gc_reason, collector_reason.p());
        self.m().current_or_last_garbage_collector = collector;
        // DCHECK_IMPLIES(v8_flags.minor_ms && is_young_generation_collector(collector), !should_reduce_memory());
        if matches!(collector, GarbageCollector::MARK_COMPACTOR) && self.incremental_marking().is_minor_marking() {
            let gc_flags = self.current_gc_flags;
            // Minor GCs should not be memory reducing.
            self.current_gc_flags.bitand_assign_flags(bitnot(GCFlag::ReduceMemoryFootprint));
            self.collect_garbage(
                AllocationSpace::NEW_SPACE,
                GarbageCollectionReason::FinalizeMinorMSForMajorGC,
                NO_GC_CALLBACK_FLAGS,
                PerformHeapLimitCheck::new(true),
                PerformIneffectiveMarkCompactCheck::new(true),
            );
            self.m().current_gc_flags = gc_flags;
        }
        let gc_type = get_gc_type_from_garbage_collector(collector);
        // Prologue callbacks. These callbacks may trigger GC themselves and thus
        // cannot be related exactly to garbage collection cycles.
        //
        // GCTracer scopes are managed by callees.
        invoke_external_callbacks(self.isolate(), move || {
            // Ensure that all pending phantom callbacks are invoked.
            self.isolate().global_handles().invoke_second_pass_phantom_callbacks();
            // Prologue callbacks registered with Heap.
            self.call_gc_prologue_callbacks(gc_type, gc_callback_flags, ScopeId::HEAP_EXTERNAL_PROLOGUE);
        });
        // The main garbage collection phase.
        //
        // We need a stack marker at the top of all entry points to allow
        // deterministic passes over the stack. E.g., a verifier that should only
        // find a subset of references of the marker.
        //
        // TODO(chromium:1056170): Consider adding a component that keeps track
        // of relevant GC stack regions where interesting pointers can be found.
        self.stack_mut().set_marker_if_needed_and_callback(rt::function_ref!(move || {
            let committed_memory_before: usize = if matches!(collector, GarbageCollector::MARK_COMPACTOR) { self.committed_old_generation_memory() } else { 0 };
            self.tracer().start_observable_pause(TimeTicks::now());
            let _state = rt::scoped(VMState::<{ StateTag::GC as u16 }>::new(self.isolate()));
            rt::object!(devtools_trace_event_scope = DevToolsTraceEventScope::construct(self.p(), (if Self::is_young_generation_collector(collector) { Ptr::new(rt::literal(b"MinorGC\0")) } else { Ptr::new(rt::literal(b"MajorGC\0")) }).cast(), to_string_garbage_collection_reason(gc_reason)));
            self.garbage_collection_prologue(gc_reason, gc_callback_flags);
            {
                rt::local!(record_gc_phases_info = RecordGCPhasesInfo::construct(self.p(), collector, gc_reason));
                rt::scoped!(OptionalTimedHistogramScope, histogram_timer_scope = OptionalTimedHistogramScope::new());
                rt::scoped!(OptionalOptionalTimedHistogramScope, histogram_timer_priority_scope = OptionalOptionalTimedHistogramScope::new());
                if !record_gc_phases_info.type_timer().is_null() {
                    histogram_timer_scope.emplace(Ptr::to(&mut record_gc_phases_info.type_timer()), self.isolate.p());
                }
                if !record_gc_phases_info.type_priority_timer().is_null() {
                    histogram_timer_priority_scope.emplace_with_3_args::<Ptr<Ptr<Isolate>>, OptionalTimedHistogramScopeMode, TimedHistogram, Ptr<Isolate>, OptionalTimedHistogramScopeMode, TimedHistogram>(Ptr::to(&mut record_gc_phases_info.type_priority_timer()), self.isolate.p(), Ptr::to(&mut OptionalTimedHistogramScopeMode::TAKE_TIME));
                }
                self.perform_garbage_collection(collector, gc_reason, collector_reason);
                // Clear flags describing the current GC now that the current GC is
                // complete. Do this before garbage_collection_epilogue() since that could
                // trigger another unforced GC.
                self.m().is_current_gc_forced = false;
                self.m().is_current_gc_for_heap_profiler = false;
                if matches!(collector, GarbageCollector::MARK_COMPACTOR | GarbageCollector::SCAVENGER) {
                    self.tracer().record_gc_phases_histograms(record_gc_phases_info.mode());
                }
                if matches!(collector, GarbageCollector::MARK_COMPACTOR | GarbageCollector::MINOR_MARK_SWEEPER) {
                    CppHeap::from(self.cpp_heap()).finish_atomic_sweeping_if_running();
                }
            }
            self.garbage_collection_epilogue(collector);
            if matches!(collector, GarbageCollector::MARK_COMPACTOR) && V8_FLAGS.track_detached_contexts.to_value() {
                self.isolate().check_detached_contexts_after_gc();
            }
            if matches!(collector, GarbageCollector::MARK_COMPACTOR) {
                if !eq_unique_ptr(self.memory_reducer, Ptr::null()) {
                    self.memory_reducer.notify_mark_compact(committed_memory_before);
                }
                if self.old_generation_size_of_objects() < self.initial_max_old_generation_size_threshold {
                    self.limits().maybe_reset_maximum_sizes(self.physical_memory());
                }
            }
            self.tracer().stop_atomic_pause();
            self.tracer().stop_observable_pause(collector, TimeTicks::now());
            // Young generation cycles finish atomically. It is important that
            // stop_observable_pause, and stop_cycle are called in this
            // order; the latter may replace the current event with that of an
            // interrupted full cycle.
            if Self::is_young_generation_collector(collector) {
                self.tracer().stop_young_cycle_if_finished();
            } else {
                self.tracer().stop_full_cycle_if_finished();
            }
            self.recompute_limits(collector);
            if V8_FLAGS.prepare_pages.to_value() && !self.should_reduce_memory() {
                self.memory_allocator_mut().prepare_pages();
            }
        }));
        if self.is_loading_initialized() && !self.is_loading() {
            self.notify_loading_ended(LeaveHeapState::ReachedTimeout);
        }
        if self.is_input_handling_initialized() && !self.is_input_handling() {
            self.notify_input_handling_ended(LeaveHeapState::ReachedTimeout);
        }
        // Epilogue callbacks. These callbacks may trigger GC themselves and thus
        // cannot be related exactly to garbage collection cycles.
        //
        // GCTracer scopes are managed by callees.
        invoke_external_callbacks(self.isolate(), move || {
            // Epilogue callbacks registered with Heap.
            self.call_gc_epilogue_callbacks(gc_type, gc_callback_flags, ScopeId::HEAP_EXTERNAL_EPILOGUE);
            self.isolate().global_handles().post_garbage_collection_processing(gc_callback_flags);
        });
        if matches!(collector, GarbageCollector::MARK_COMPACTOR) {
            if (gc_callback_flags & (GC_CALLBACK_FLAG_FORCED | GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE)) as i32
                != 0
            {
                self.isolate().count_usage(UseCounterFeature::ForcedGC);
            }
            if V8_FLAGS.heap_snapshot_on_gc.to_value() >= 0 {
                let gc_counter_filter = V8_FLAGS.heap_snapshot_on_gc.to_value() as usize;
                if !self.isolate().has_active_deserializer()
                    && (gc_counter_filter == 0 || gc_counter_filter == self.ms_count as usize)
                {
                    self.heap_profiler().write_snapshot_to_disk_after_gc(
                        HeapProfiler::get_default_heap_snapshot_options_for_testing_usage(),
                    );
                }
            }
        } else {
            // Start incremental marking for the next cycle. We do this only for
            // minor GCs to avoid a loop where mark-compact causes another mark-compact.
            self.start_incremental_marking_if_allocation_limit_is_reached(
                self.main_thread_local_heap(),
                self.gc_flags_for_incremental_marking(),
                GC_CALLBACK_SCHEDULE_IDLE_GARBAGE_COLLECTION,
            );
            if V8_FLAGS.minor_ms.to_value() && !matches!(gc_reason, GarbageCollectionReason::FinalizeMinorMSForMajorGC)
            {
                self.start_minor_ms_concurrent_marking_if_needed();
            }
        }
        if *perform_heap_limit_check.to_ref() {
            self.check_heap_limit_reached();
        }
        if matches!(collector, GarbageCollector::MARK_COMPACTOR) {
            if *check_ineffective_mark_compact.to_ref() {
                self.check_ineffective_mark_compact(
                    self.old_generation_consumed_bytes(),
                    self.global_consumed_bytes(),
                    self.tracer().average_mark_compact_mutator_utilization(),
                );
            }
            self.m().current_gc_flags = GCFlags::from_flag_gc_flag(GCFlag::NoFlags);
        }
    }

    pub unsafe fn reached_heap_limit(&self) -> bool {
        !self.can_expand_old_generation(0)
            || (V8_FLAGS.enforce_global_heap_limit.to_value()
                && self.global_consumed_bytes() >= self.limits().max_global_memory_size())
    }

    pub unsafe fn has_consecutive_ineffective_mark_compact(&self) -> bool {
        self.consecutive_ineffective_mark_compacts.load(MEMORY_ORDER_RELAXED) > 0
    }

    pub unsafe fn check_heap_limit_reached(&self) {
        rt::dcheck!(self.is_main_thread());
        if self.reached_heap_limit() {
            self.invoke_near_heap_limit_callback();
            if self.reached_heap_limit() {
                if V8_FLAGS.heap_snapshot_on_oom.to_value() && !self.isolate().has_active_deserializer() {
                    self.heap_profiler().write_snapshot_to_disk_after_gc(
                        HeapProfiler::get_default_heap_snapshot_options_for_testing_usage(),
                    );
                }
                self.fatal_process_out_of_memory(c"Reached heap limit".p());
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskOnContextDispose {
    pub base: CancelableTask,
    pub isolate: Ptr<Isolate>,
    pub stack_state: EmbedderStackState,
    pub id: usize,
    pub gc_count: GCEpoch,
    pub creation_time: TimeTicks,
}

rt::derives!(TaskOnContextDispose, base: CancelableTask);

impl TaskOnContextDispose {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TaskOnContextDisposeVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTask::destroy(self); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn try_post_job(heap: Ptr<Heap>, id: usize, gc_count: GCEpoch) {
        rt::scoped!(shared_ptr<TaskRunner>, task_runner = heap.get_foreground_task_runner(TaskPriority::UserVisible));
        let non_nestable_tasks_enabled = task_runner.dyn_non_nestable_tasks_enabled();
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, task = make_unique_task_on_context_dispose(heap.isolate(), if non_nestable_tasks_enabled { EmbedderStackState::NoHeapPointers } else { EmbedderStackState::MayContainHeapPointers }, id, gc_count));
        if non_nestable_tasks_enabled {
            task_runner.post_non_nestable_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_task_on_context_dispose(task.p()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_145_VALUE.p() }),
            );
        } else {
            task_runner.post_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_task_on_context_dispose(task.p()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_286_VALUE.p() }),
            );
        }
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        stack_state: EmbedderStackState,
        id: usize,
        gc_count: GCEpoch,
    ) {
        CancelableTask::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(TASK_ON_CONTEXT_DISPOSE_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(TASK_ON_CONTEXT_DISPOSE_VTABLE, 1));
        self.m().isolate = isolate;
        self.m().stack_state = stack_state;
        self.m().id = id;
        self.m().gc_count = gc_count;
        self.m().creation_time = TimeTicks::now();
    }

    #[inline]
    pub unsafe fn run_internal(&self) {
        // If the GC epoch doesn't match anymore, a GC was already triggered since
        // notify_context_disposed(). In this case we just bail out.
        let is_same_epoch = eq_2(self.isolate.heap_mut().gc_count(), self.gc_count);
        if is_same_epoch {
            self.try_run_minor_gc();
        } else if V8_FLAGS.trace_context_disposal.to_value() {
            self.isolate.print_with_timestamp(
                c"[context-disposal task] epochs do not match, not starting any action.".p(),
                rt::va!(),
            );
        }
    }

    #[inline]
    pub unsafe fn try_run_minor_gc(&self) {
        // We bail out for a young gen below 1MB to avoid executing GC
        // when the mutator is not actually active.
        // Use a small limit here to not postpone other work too much. We only
        // trigger the GC when the estimated GC time is below this limit.
        // Do not trigger Minor GC if marking is running. This would finalize it.
        if self.isolate.heap_mut().incremental_marking().is_marking() {
            if V8_FLAGS.trace_context_disposal.to_value() {
                self.isolate.print_with_timestamp(c"[context-disposal task] marking already running\n".p(), rt::va!());
            }
            return;
        }
        let heap = self.isolate.heap_mut();
        let young_gen_gc_speed = heap
            .tracer()
            .young_generation_speed_in_bytes_per_millisecond(YoungGenerationSpeedMode::UpToAndIncludingAtomicPause);
        if !young_gen_gc_speed.to_bool() {
            return;
        }
        let young_gen_bytes = heap.young_generation_size_of_objects();
        let young_gen_estimate = TimeDelta::from_milliseconds_d(young_gen_bytes as f64 / *young_gen_gc_speed.deref());
        let run_young_gen_gc =
            lt_strong_ordering_2(young_gen_estimate.cmp(IDLE_LIMIT), CmpUnspecifiedParam { _empty: 0 })
                && young_gen_bytes > MIN_YOUN_GEN_SIZE;
        if V8_FLAGS.trace_context_disposal.to_value() {
            self.isolate.print_with_timestamp(c"[context-disposal task] young generation size: %zuKB (min: %zuKB), GC speed: %fKB/ms, estimated time: %fms%s\n".p(), rt::va!(young_gen_bytes / KB as usize, (1 * MB) as usize / KB as usize, *young_gen_gc_speed.deref() / KB as f64, young_gen_estimate.in_milliseconds_f(), if run_young_gen_gc { c", performing young gen GC".p() } else { c", not starting young gen GC".p() }));
        }
        if run_young_gen_gc {
            rt::object!(
                scope = EmbedderStackStateScope::construct(
                    heap,
                    EmbedderStackStateOrigin::ImplicitThroughTask,
                    self.stack_state
                )
            );
            heap.collect_garbage(
                AllocationSpace::NEW_SPACE,
                GarbageCollectionReason::IdleContextDisposal,
                NO_GC_CALLBACK_FLAGS,
                PerformHeapLimitCheck::new(true),
                PerformIneffectiveMarkCompactCheck::new(true),
            );
        }
    }
}

/// We bail out for a young gen below 1MB to avoid executing GC
/// when the mutator is not actually active.
pub const MIN_YOUN_GEN_SIZE: usize = (1 * MB) as usize;

/// Use a small limit here to not postpone other work too much. We only
/// trigger the GC when the estimated GC time is below this limit.
pub const IDLE_LIMIT: TimeDelta = TimeDelta { delta: 5000 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskOnContextDisposeVtable {
    pub destroy: unsafe fn(*mut TaskOnContextDispose),
    pub delete: unsafe fn(*mut TaskOnContextDispose),
    pub run: unsafe fn(*mut TaskOnContextDispose),
    pub run_internal: unsafe fn(*mut TaskOnContextDispose),
}

#[cfg(not(feature = "libv8.so"))]
pub static TASK_ON_CONTEXT_DISPOSE_VTABLE: rt::Const<(rt::VTable<TaskOnContextDisposeVtable>, rt::VTable<TaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: TaskOnContextDisposeVtable {
                destroy: |p0| unsafe { (*p0).destroy() },
                delete: |p0| unsafe {
                    (*p0).destroy();
                    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
                },
                run: |p0| unsafe { Ptr::new(p0 as *mut CancelableTask).run() },
                run_internal: |p0| unsafe { (*p0).run_internal() },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(TaskOnContextDispose, base.base_task) as isize),
            type_info: ptr::null(),
            slots: TaskVtable {
                destroy: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(TaskOnContextDispose, base.base_task))
                        .cast::<TaskOnContextDispose>()
                        .destroy()
                },
                delete: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(TaskOnContextDispose, base.base_task))
                        .cast::<TaskOnContextDispose>()
                        .destroy();
                    rt::operator_delete(
                        Ptr::new(p0 as *mut u8)
                            .sub(offset_of!(TaskOnContextDispose, base.base_task))
                            .cast::<rt::c_void>(),
                    );
                },
                run: |p0| unsafe {
                    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
                },
            },
        },
    ));

impl Heap {
    pub unsafe fn notify_context_disposed(&self, has_dependent_context: bool) -> i32 {
        // The survival rate of the disposed context is not indicative of the
        // survival rate of the next one.
        self.m().high_young_generation_survival_rate = false;
        if !has_dependent_context {
            self.tracer().reset_survival_events();
            if !self.initial_size_overwritten {
                rt::dcheck!(!self.initial_size_overwritten || !self.configured);
                self.limits().reset_allocation_limit();
            }
            if self.memory_reducer.to_bool() {
                self.memory_reducer.notify_possible_garbage();
            }
        } else if V8_FLAGS.idle_gc_on_context_disposal.to_value() && !FlagValues::SINGLE_GENERATION.to_value() {
            rt::dcheck!(!self.new_space().is_null());
            let id = self.notify_context_disposed_counter;
            self.m().notify_context_disposed_counter = id.wrapping_add(1);
            TaskOnContextDispose::try_post_job(self.p(), id, self.gc_count());
        }
        if !self.isolate().context().base.is_null() {
            self.remove_dirty_finalization_registries_on_context(self.isolate().raw_native_context());
            self.isolate().raw_native_context().set_retained_maps(TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_heap(self.p()).empty_weak_array_list().base.base.base,
            ));
        }
        self.m().contexts_disposed = self.contexts_disposed.wrapping_add(1);
        self.contexts_disposed
    }

    pub unsafe fn start_incremental_marking(
        &self,
        gc_flags: GCFlags,
        gc_reason: GarbageCollectionReason,
        gc_callback_flags: GCCallbackFlags,
        collector: GarbageCollector,
        reason: Ptr<i8>,
    ) {
        rt::dcheck!(self.incremental_marking().is_stopped());
        rt::dcheck!(self.isolate() == Isolate::try_get_current());
        if self.gc_callbacks_depth > 0 {
            // Do not start incremental marking while invoking GC callbacks.
            // Heap::collect_garbage already decided which GC is going to be
            // invoked. In case it chose a young-gen GC, starting an incremental
            // full GC during callbacks would break the separate GC phases
            // guarantee.
            return;
        }
        // Completing sweeping below may trigger embedder CppHeap object finalizers
        // (C++ destructors, via finish_sweeping_if_running / finish_sweeping_if_out_of_work),
        // and incremental_marking()->Start() triggers embedder GC prologue and
        // epilogue callbacks.
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(self.isolate()));
        rt::object!(no_js_object_modification = DisallowJSObjectModification::construct_with_isolate(self.isolate()));
        if Self::is_young_generation_collector(collector) {
            self.complete_sweeping_young(CompleteSweepingReason::StartMinorMarking);
        } else {
            // Sweeping needs to be completed such that markbits are all cleared before
            // starting marking again.
            self.complete_sweeping_full(CompleteSweepingReason::StartMajorMarking);
        }
        rt::scoped!(OptionalSafepointScope, safepoint_scope = OptionalSafepointScope::new());
        safepoint_scope.emplace_ptr::<_, GlobalSafepointForSharedSpaceIsolateTag>(
            Ptr::to(&mut self.isolate()),
            GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE_STATIC.p(),
        );
        rt::object!(
            vector<Ptr<Isolate>, allocator<Ptr<Isolate>>>,
            paused_clients = self.pause_concurrent_threads_in_clients(collector)
        );
        // Now that sweeping is completed, we can start the next full GC cycle.
        self.tracer().start_cycle(collector, gc_reason, Ptr::null(), GCTracerMarkingType::Incremental);
        self.m().current_gc_flags = gc_flags;
        self.m().current_gc_callback_flags = gc_callback_flags;
        self.incremental_marking().start(collector, gc_reason, reason);
        if matches!(collector, GarbageCollector::MARK_COMPACTOR) {
            // During loading we might overshoot the limit by a large amount. Ensure
            // allocation limits are at least at or above current sizes to not finalize
            // incremental marking prematurely.
            self.ensure_minimum_remaining_allocation_limit(0);
        }
        if self.isolate().is_shared_space_isolate() {
            for client in rt::values(paused_clients.begin_mut().__i, paused_clients.end_mut().__i) {
                client.heap_mut().concurrent_marking().resume();
            }
            // DCHECK(paused_clients.empty());
        }
    }

    pub unsafe fn complete_array_buffer_sweeping(&self) {
        if self.array_buffer_sweeper().sweeping_in_progress() {
            let mut scope_id = ScopeId::MC_INCREMENTAL;
            match self.tracer().get_current_collector() {
                GarbageCollector::MINOR_MARK_SWEEPER => {
                    scope_id = ScopeId::MINOR_MS_COMPLETE_SWEEP_ARRAY_BUFFERS;
                }
                GarbageCollector::SCAVENGER => {
                    scope_id = ScopeId::SCAVENGER_COMPLETE_SWEEP_ARRAY_BUFFERS;
                }
                GarbageCollector::MARK_COMPACTOR => {
                    scope_id = ScopeId::MC_COMPLETE_SWEEP_ARRAY_BUFFERS;
                }
            }
            let _gc_tracer_scope =
                rt::scoped(GCTracerScope::with_thread_kind(self.tracer(), scope_id, ThreadKind::Main));
            self.array_buffer_sweeper().ensure_finished();
        }
    }

    pub unsafe fn complete_sweeping_full(&self, reason: CompleteSweepingReason) {
        self.ensure_sweeping_completed(SweepingForcedFinalizationMode::UnifiedHeap, reason);
        rt::dcheck!(!self.sweeping_in_progress());
        rt::dcheck!(!HeapBase::sweeper_mut(&*CppHeap::from(self.cpp_heap())).is_sweeping_in_progress());
        // DCHECK(!tracer()->is_sweeping_in_progress());
    }

    pub unsafe fn start_incremental_marking_on_interrupt(&self) {
        self.start_incremental_marking_if_allocation_limit_is_reached(
            self.main_thread_local_heap(),
            self.gc_flags_for_incremental_marking(),
            GC_CALLBACK_SCHEDULE_IDLE_GARBAGE_COLLECTION,
        );
    }

    pub unsafe fn start_incremental_marking_if_allocation_limit_is_reached(
        &self,
        local_heap: Ptr<LocalHeap>,
        gc_flags: GCFlags,
        gc_callback_flags: GCCallbackFlags,
    ) {
        if self.incremental_marking().is_stopped() && self.incremental_marking().can_and_should_be_started() {
            let pair { first: limit, second: reason } = self.incremental_marking_limit_reached();
            match limit {
                IncrementalMarkingLimit::HardLimit => {
                    if local_heap.is_main_thread_for(self.p()) {
                        self.start_incremental_marking(
                            gc_flags,
                            if self.old_generation_space_available() <= self.new_space_target_capacity() {
                                GarbageCollectionReason::AllocationLimit
                            } else {
                                GarbageCollectionReason::GlobalAllocationLimit
                            },
                            gc_callback_flags,
                            GarbageCollector::MARK_COMPACTOR,
                            reason,
                        );
                    } else {
                        let _access = rt::scoped(ExecutionAccess::new(self.isolate()));
                        self.isolate().stack_guard().request_start_incremental_marking();
                        let job = self.incremental_marking().incremental_marking_job();
                        if !job.is_null() {
                            job.schedule_task();
                        }
                    }
                }
                IncrementalMarkingLimit::SoftLimit => {
                    let job = self.incremental_marking().incremental_marking_job();
                    if !job.is_null() {
                        job.schedule_task();
                    }
                }
                IncrementalMarkingLimit::FallbackForEmbedderLimit => {
                    // This is a fallback case where no appropriate limits have been
                    // configured yet.
                    if local_heap.is_main_thread_for(self.p()) && !self.memory_reducer().is_null() {
                        self.memory_reducer().notify_possible_garbage();
                    }
                }
                IncrementalMarkingLimit::NoLimit => {}
            }
        }
    }
}

pub unsafe fn copy_or_move_range_impl_compressed_maybe_object_slot(
    heap: Ptr<Heap>,
    dst_object: TaggedHeapObject,
    dst_slot: CompressedMaybeObjectSlot,
    src_slot: CompressedMaybeObjectSlot,
    len: i32,
    mode: WriteBarrierMode,
    atomic_op: impl Fn(CompressedMaybeObjectSlot, CompressedMaybeObjectSlot, CompressedMaybeObjectSlot, u32) + Copy,
    non_atomic_op: impl Fn(CompressedMaybeObjectSlot, CompressedMaybeObjectSlot, u32) + Copy,
) {
    // DCHECK_GT(len, 0);
    // DCHECK_NE(dst_object->map(), ReadOnlyRoots(heap).fixed_cow_array_map());
    let dst_chunk = MemoryChunk::from_heap_object_heap_object(dst_object);
    // Young generation object with marking being off, we can use plain memcopy
    // without write barriers.
    if !dst_chunk.pointers_from_here_are_interesting() {
        non_atomic_op(dst_slot, src_slot, len as u32);
        return;
    }
    let dst_end = dst_slot.add(len as u32);
    // Falling through here means either old generation object or marking being
    // on.
    // DCHECK_IMPLIES(heap->sweeper()->is_iterating_promoted_pages(), v8_flags.minor_ms);
    // Ensure that checking is_marking() flag on the page is enough.
    // DCHECK_IMPLIES(!dst_chunk->is_marking(), !heap->incremental_marking()->is_marking());
    if V8_FLAGS.concurrent_marking.to_value() && dst_chunk.is_marking() {
        atomic_op(dst_slot, dst_end, src_slot, len as u32);
    } else if V8_FLAGS.minor_ms.to_value() && heap.sweeper().is_iterating_promoted_pages() {
        atomic_op(dst_slot, dst_end, src_slot, len as u32);
    } else {
        non_atomic_op(dst_slot, src_slot, len as u32);
    }
    if matches!(mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
        return;
    }
    WriteBarrier::for_range(heap, dst_object, dst_slot, dst_end);
}

pub unsafe fn copy_or_move_range_impl_compressed_maybe_object_slot_2(
    heap: Ptr<Heap>,
    dst_object: TaggedHeapObject,
    dst_slot: CompressedMaybeObjectSlot,
    src_slot: CompressedMaybeObjectSlot,
    len: i32,
    mode: WriteBarrierMode,
    atomic_op: impl Fn(CompressedMaybeObjectSlot, CompressedMaybeObjectSlot, CompressedMaybeObjectSlot, i32) + Copy,
    non_atomic_op: impl Fn(CompressedMaybeObjectSlot, CompressedMaybeObjectSlot, u32) + Copy,
) {
    // DCHECK_GT(len, 0);
    // DCHECK_NE(dst_object->map(), ReadOnlyRoots(heap).fixed_cow_array_map());
    let dst_chunk = MemoryChunk::from_heap_object_heap_object(dst_object);
    // Young generation object with marking being off, we can use plain memcopy
    // without write barriers.
    if !dst_chunk.pointers_from_here_are_interesting() {
        non_atomic_op(dst_slot, src_slot, len as u32);
        return;
    }
    let dst_end = dst_slot.add(len as u32);
    // Falling through here means either old generation object or marking being
    // on.
    // DCHECK_IMPLIES(heap->sweeper()->is_iterating_promoted_pages(), v8_flags.minor_ms);
    // Ensure that checking is_marking() flag on the page is enough.
    // DCHECK_IMPLIES(!dst_chunk->is_marking(), !heap->incremental_marking()->is_marking());
    if V8_FLAGS.concurrent_marking.to_value() && dst_chunk.is_marking() {
        atomic_op(dst_slot, dst_end, src_slot, len);
    } else if V8_FLAGS.minor_ms.to_value() && heap.sweeper().is_iterating_promoted_pages() {
        atomic_op(dst_slot, dst_end, src_slot, len);
    } else {
        non_atomic_op(dst_slot, src_slot, len as u32);
    }
    if matches!(mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
        return;
    }
    WriteBarrier::for_range(heap, dst_object, dst_slot, dst_end);
}

pub unsafe fn copy_or_move_range_impl_compressed_object_slot(
    heap: Ptr<Heap>,
    dst_object: TaggedHeapObject,
    dst_slot: CompressedObjectSlot,
    src_slot: CompressedObjectSlot,
    len: i32,
    mode: WriteBarrierMode,
    atomic_op: impl Fn(CompressedObjectSlot, CompressedObjectSlot, CompressedObjectSlot, u32) + Copy,
    non_atomic_op: impl Fn(CompressedObjectSlot, CompressedObjectSlot, u32) + Copy,
) {
    // DCHECK_GT(len, 0);
    // DCHECK_NE(dst_object->map(), ReadOnlyRoots(heap).fixed_cow_array_map());
    let dst_chunk = MemoryChunk::from_heap_object_heap_object(dst_object);
    // Young generation object with marking being off, we can use plain memcopy
    // without write barriers.
    if !dst_chunk.pointers_from_here_are_interesting() {
        non_atomic_op(dst_slot, src_slot, len as u32);
        return;
    }
    let dst_end = dst_slot.add(len as u32);
    // Falling through here means either old generation object or marking being
    // on.
    // DCHECK_IMPLIES(heap->sweeper()->is_iterating_promoted_pages(), v8_flags.minor_ms);
    // Ensure that checking is_marking() flag on the page is enough.
    // DCHECK_IMPLIES(!dst_chunk->is_marking(), !heap->incremental_marking()->is_marking());
    if V8_FLAGS.concurrent_marking.to_value() && dst_chunk.is_marking() {
        atomic_op(dst_slot, dst_end, src_slot, len as u32);
    } else if V8_FLAGS.minor_ms.to_value() && heap.sweeper().is_iterating_promoted_pages() {
        atomic_op(dst_slot, dst_end, src_slot, len as u32);
    } else {
        non_atomic_op(dst_slot, src_slot, len as u32);
    }
    if matches!(mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
        return;
    }
    WriteBarrier::for_range(heap, dst_object, dst_slot, dst_end);
}

pub unsafe fn copy_or_move_range_impl_compressed_object_slot_2(
    heap: Ptr<Heap>,
    dst_object: TaggedHeapObject,
    dst_slot: CompressedObjectSlot,
    src_slot: CompressedObjectSlot,
    len: i32,
    mode: WriteBarrierMode,
    atomic_op: impl Fn(CompressedObjectSlot, CompressedObjectSlot, CompressedObjectSlot, i32) + Copy,
    non_atomic_op: impl Fn(CompressedObjectSlot, CompressedObjectSlot, u32) + Copy,
) {
    // DCHECK_GT(len, 0);
    // DCHECK_NE(dst_object->map(), ReadOnlyRoots(heap).fixed_cow_array_map());
    let dst_chunk = MemoryChunk::from_heap_object_heap_object(dst_object);
    // Young generation object with marking being off, we can use plain memcopy
    // without write barriers.
    if !dst_chunk.pointers_from_here_are_interesting() {
        non_atomic_op(dst_slot, src_slot, len as u32);
        return;
    }
    let dst_end = dst_slot.add(len as u32);
    // Falling through here means either old generation object or marking being
    // on.
    // DCHECK_IMPLIES(heap->sweeper()->is_iterating_promoted_pages(), v8_flags.minor_ms);
    // Ensure that checking is_marking() flag on the page is enough.
    // DCHECK_IMPLIES(!dst_chunk->is_marking(), !heap->incremental_marking()->is_marking());
    if V8_FLAGS.concurrent_marking.to_value() && dst_chunk.is_marking() {
        atomic_op(dst_slot, dst_end, src_slot, len);
    } else if V8_FLAGS.minor_ms.to_value() && heap.sweeper().is_iterating_promoted_pages() {
        atomic_op(dst_slot, dst_end, src_slot, len);
    } else {
        non_atomic_op(dst_slot, src_slot, len as u32);
    }
    if matches!(mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
        return;
    }
    WriteBarrier::for_range(heap, dst_object, dst_slot, dst_end);
}

impl Heap {
    /// Move `len` tagged elements from `src_slot` to `dst_slot` of `dst_object`.
    /// The source and destination memory ranges can overlap.
    pub unsafe fn move_range_compressed_maybe_object_slot(
        &self,
        dst_object: TaggedHeapObject,
        dst_slot: CompressedMaybeObjectSlot,
        src_slot: CompressedMaybeObjectSlot,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        // Ensure no range overflow.
        // DCHECK(dst_slot < TSlot(dst_slot + len));
        // DCHECK(src_slot < src_slot + len);
        let atomic_callback =
            |dst_slot: CompressedMaybeObjectSlot,
             dst_end: CompressedMaybeObjectSlot,
             src_slot: CompressedMaybeObjectSlot,
             len: u32| {
                if dst_slot.lt(src_slot.base) {
                    // Copy tagged values forward using relaxed load/stores that do not
                    // involve value decompression.
                    let atomic_dst_end = AtomicSlot::from_compressed_maybe_object_slot(dst_end);
                    let dst = AtomicSlot::from_compressed_maybe_object_slot(dst_slot);
                    let src = AtomicSlot::from_compressed_maybe_object_slot(src_slot);
                    while dst.lt(atomic_dst_end.base) {
                        Ptr::to(&mut dst.deref()).assign(src.deref());
                        dst.inc::<{ SLOT_DATA_SIZE_U32 }>();
                        src.inc::<{ SLOT_DATA_SIZE_U32 }>();
                    }
                } else {
                    // Copy tagged values backwards using relaxed load/stores that do not
                    // involve value decompression.
                    let atomic_dst_begin = AtomicSlot::from_compressed_maybe_object_slot(dst_slot);
                    let dst = AtomicSlot::from_compressed_maybe_object_slot(
                        (*Ptr::to(&mut dst_slot.add(len))).sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(1),
                    );
                    let src = AtomicSlot::from_compressed_maybe_object_slot(
                        (*Ptr::to(&mut src_slot.add(len))).sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(1),
                    );
                    while dst.ge(atomic_dst_begin.base) {
                        Ptr::to(&mut dst.deref()).assign(src.deref());
                        dst.dec::<{ SLOT_DATA_SIZE_U32 }>();
                        src.dec::<{ SLOT_DATA_SIZE_U32 }>();
                    }
                }
            };
        let non_atomic_callback =
            |dst_slot: CompressedMaybeObjectSlot, src_slot: CompressedMaybeObjectSlot, len: u32| {
                mem_move(dst_slot.to_void_ptr(), src_slot.to_void_ptr(), len.wrapping_mul(TAGGED_SIZE as u32) as usize);
            };
        copy_or_move_range_impl_compressed_maybe_object_slot(
            self.p(),
            dst_object,
            dst_slot,
            src_slot,
            len as i32,
            mode,
            atomic_callback,
            non_atomic_callback,
        );
    }

    pub unsafe fn move_range_compressed_object_slot(
        &self,
        dst_object: TaggedHeapObject,
        dst_slot: CompressedObjectSlot,
        src_slot: CompressedObjectSlot,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        // Ensure no range overflow.
        // DCHECK(dst_slot < TSlot(dst_slot + len));
        // DCHECK(src_slot < src_slot + len);
        let atomic_callback = |dst_slot: CompressedObjectSlot,
                               dst_end: CompressedObjectSlot,
                               src_slot: CompressedObjectSlot,
                               len: u32| {
            if dst_slot.lt(src_slot.base) {
                // Copy tagged values forward using relaxed load/stores that do not
                // involve value decompression.
                let atomic_dst_end = AtomicSlot::from_compressed_object_slot(dst_end);
                let dst = AtomicSlot::from_compressed_object_slot(dst_slot);
                let src = AtomicSlot::from_compressed_object_slot(src_slot);
                while dst.lt(atomic_dst_end.base) {
                    Ptr::to(&mut dst.deref()).assign(src.deref());
                    dst.inc::<{ SLOT_DATA_SIZE_U32 }>();
                    src.inc::<{ SLOT_DATA_SIZE_U32 }>();
                }
            } else {
                // Copy tagged values backwards using relaxed load/stores that do not
                // involve value decompression.
                let atomic_dst_begin = AtomicSlot::from_compressed_object_slot(dst_slot);
                let dst =
                    AtomicSlot::from_compressed_object_slot(
                        (*Ptr::to(&mut dst_slot.add(len))).sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(1),
                    );
                let src =
                    AtomicSlot::from_compressed_object_slot(
                        (*Ptr::to(&mut src_slot.add(len))).sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(1),
                    );
                while dst.ge(atomic_dst_begin.base) {
                    Ptr::to(&mut dst.deref()).assign(src.deref());
                    dst.dec::<{ SLOT_DATA_SIZE_U32 }>();
                    src.dec::<{ SLOT_DATA_SIZE_U32 }>();
                }
            }
        };
        let non_atomic_callback = |dst_slot: CompressedObjectSlot, src_slot: CompressedObjectSlot, len: u32| {
            mem_move(dst_slot.to_void_ptr(), src_slot.to_void_ptr(), len.wrapping_mul(TAGGED_SIZE as u32) as usize);
        };
        copy_or_move_range_impl_compressed_object_slot(
            self.p(),
            dst_object,
            dst_slot,
            src_slot,
            len as i32,
            mode,
            atomic_callback,
            non_atomic_callback,
        );
    }

    /// Copy `len` tagged elements from `src_slot` to `dst_slot` of `dst_object`.
    /// The source and destination memory ranges must not overlap.
    pub unsafe fn copy_range_compressed_maybe_object_slot(
        &self,
        dst_object: TaggedHeapObject,
        dst_slot: CompressedMaybeObjectSlot,
        src_slot: CompressedMaybeObjectSlot,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        // Ensure ranges do not overlap.
        // DCHECK(TSlot(dst_slot + len) <= src_slot || (src_slot + len) <= dst_slot);
        let atomic_callback = |dst_slot: CompressedMaybeObjectSlot,
                               dst_end: CompressedMaybeObjectSlot,
                               src_slot: CompressedMaybeObjectSlot,
                               len: i32| {
            let atomic_dst_end = AtomicSlot::from_compressed_maybe_object_slot(dst_end);
            let dst = AtomicSlot::from_compressed_maybe_object_slot(dst_slot);
            let src = AtomicSlot::from_compressed_maybe_object_slot(src_slot);
            while dst.lt(atomic_dst_end.base) {
                Ptr::to(&mut dst.deref()).assign(src.deref());
                dst.inc::<{ SLOT_DATA_SIZE_U32 }>();
                src.inc::<{ SLOT_DATA_SIZE_U32 }>();
            }
        };
        let non_atomic_callback =
            |dst_slot: CompressedMaybeObjectSlot, src_slot: CompressedMaybeObjectSlot, len: u32| {
                mem_copy(dst_slot.to_void_ptr(), src_slot.to_void_ptr(), len.wrapping_mul(TAGGED_SIZE as u32) as usize);
            };
        copy_or_move_range_impl_compressed_maybe_object_slot_2(
            self.p(),
            dst_object,
            dst_slot,
            src_slot,
            len as i32,
            mode,
            atomic_callback,
            non_atomic_callback,
        );
    }

    pub unsafe fn copy_range_compressed_object_slot(
        &self,
        dst_object: TaggedHeapObject,
        dst_slot: CompressedObjectSlot,
        src_slot: CompressedObjectSlot,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        // Ensure ranges do not overlap.
        // DCHECK(TSlot(dst_slot + len) <= src_slot || (src_slot + len) <= dst_slot);
        let atomic_callback = |dst_slot: CompressedObjectSlot,
                               dst_end: CompressedObjectSlot,
                               src_slot: CompressedObjectSlot,
                               len: i32| {
            let atomic_dst_end = AtomicSlot::from_compressed_object_slot(dst_end);
            let dst = AtomicSlot::from_compressed_object_slot(dst_slot);
            let src = AtomicSlot::from_compressed_object_slot(src_slot);
            while dst.lt(atomic_dst_end.base) {
                Ptr::to(&mut dst.deref()).assign(src.deref());
                dst.inc::<{ SLOT_DATA_SIZE_U32 }>();
                src.inc::<{ SLOT_DATA_SIZE_U32 }>();
            }
        };
        let non_atomic_callback = |dst_slot: CompressedObjectSlot, src_slot: CompressedObjectSlot, len: u32| {
            mem_copy(dst_slot.to_void_ptr(), src_slot.to_void_ptr(), len.wrapping_mul(TAGGED_SIZE as u32) as usize);
        };
        copy_or_move_range_impl_compressed_object_slot_2(
            self.p(),
            dst_object,
            dst_slot,
            src_slot,
            len as i32,
            mode,
            atomic_callback,
            non_atomic_callback,
        );
    }

    pub unsafe fn collection_requested(&self) -> bool { self.collection_barrier.requested_gc().has_value() }

    pub unsafe fn restore_heap_limit(&self, heap_limit: usize) {
        // Do not set the limit lower than the live size + some slack.
        let min_limit = self.size_of_objects().wrapping_add(self.size_of_objects() / 4);
        self.limits().set_maximum_sizes(
            self.limits().max_old_generation_size().min(heap_limit.max(min_limit)),
            self.physical_memory(),
        );
    }

    pub unsafe fn collect_garbage_with_retry(
        &self,
        local_heap: Ptr<LocalHeap>,
        space: AllocationSpace,
        gc_reason: GarbageCollectionReason,
    ) {
        let mut allocation_type = AllocationType::Young;
        match space {
            AllocationSpace::SHARED_SPACE => {
                allocation_type = AllocationType::SharedOld;
            }
            AllocationSpace::NEW_SPACE => {
                allocation_type = AllocationType::Young;
            }
            _ => {
                allocation_type = AllocationType::Old;
            }
        }
        IGNORE_STATIC.p().assign(Ptr::to(&mut local_heap.allocator().retry_custom_allocate(
            rt::function_ref!(|| -> bool {
                // retry_custom_allocate() already checks heap limits before calling
                // the allocate function.
                true
            }),
            allocation_type,
            gc_reason,
        )));
    }

    /// Performs GC after background allocation failure.
    pub unsafe fn perform_requested_gc(&self, local_heap: Ptr<LocalHeap>) {
        check!(local_heap.is_main_thread(), c"local_heap->is_main_thread()");
        let requested_gc = self.collection_barrier.requested_gc();
        if !requested_gc.to_bool() {
            return;
        }
        if *requested_gc.deref_mut() == requested_gc_kind::MAJOR {
            self.collect_all_garbage(
                self.current_gc_flags,
                GarbageCollectionReason::BackgroundAllocationFailure,
                NO_GC_CALLBACK_FLAGS,
                PerformHeapLimitCheck::new(true),
            );
        } else {
            self.collect_all_available_garbage(GarbageCollectionReason::LastResort);
        }
    }

    pub unsafe fn update_survival_statistics(&self, start_new_space_size: i32) {
        if start_new_space_size == 0 {
            return;
        }
        self.m().promotion_ratio = self.promoted_objects_size as f64 / start_new_space_size as f64 * 1e02;
        if self.previous_new_space_surviving_object_size > 0 {
            self.m().promotion_rate =
                self.promoted_objects_size as f64 / self.previous_new_space_surviving_object_size as f64 * 1e02;
        } else {
            self.m().promotion_rate = 0.0;
        }
        self.m().new_space_surviving_rate =
            self.new_space_surviving_object_size as f64 / start_new_space_size as f64 * 1e02;
        let survival_rate = self.promotion_ratio + self.new_space_surviving_rate;
        self.tracer().add_survival_ratio(survival_rate);
    }

    /// Records whether the scavenge that just finished had a high survival rate
    /// based on the bytes that survived in regular (non-large) young pages. Needs
    /// to be invoked after the scavenge but before the young generation is
    /// resized.
    pub unsafe fn update_high_young_generation_survival_rate(&self, survived_bytes: usize) {
        // Survivors are compared against the young generation capacity instead of
        // the young generation size at the start of the GC. Thus, a high survival
        // rate also implies that the young generation was mostly full.
        let threshold =
            self.new_space.capacity().wrapping_mul(V8_FLAGS.scavenger_high_survival_threshold.to_value() as usize)
                / 100;
        self.m().high_young_generation_survival_rate = survived_bytes > 0 && survived_bytes >= threshold;
    }

    /// Returns true if the young generation should grow earlier and faster than
    /// usual because of a high survival rate (see --scavenger-fast-growth).
    pub unsafe fn should_grow_young_generation_fast(&self) -> bool {
        // Only applies to resizing right after a scavenge, as the survival rate is
        // only computed for scavenges.
        V8_FLAGS.scavenger_fast_growth.to_value()
            && matches!(self.current_or_last_garbage_collector, GarbageCollector::SCAVENGER)
            && self.has_high_young_generation_survival_rate()
            && !self.should_optimize_for_memory_usage()
    }
}

pub unsafe fn collector_scope_id(collector: GarbageCollector) -> ScopeId {
    match collector {
        GarbageCollector::MARK_COMPACTOR => ScopeId::MARK_COMPACTOR,
        GarbageCollector::MINOR_MARK_SWEEPER => ScopeId::MINOR_MARK_SWEEPER,
        GarbageCollector::SCAVENGER => ScopeId::SCAVENGER,
    }
}

pub unsafe fn clear_stub_caches(isolate: Ptr<Isolate>) {
    isolate.load_stub_cache().clear();
    isolate.store_stub_cache().clear();
    isolate.define_own_stub_cache().clear();
    isolate.has_stub_cache().clear();
    if isolate.is_shared_space_isolate() {
        isolate.global_safepoint().iterate_client_isolates(|client: Ptr<Isolate>| {
            client.load_stub_cache().clear();
            client.store_stub_cache().clear();
            client.define_own_stub_cache().clear();
            client.has_stub_cache().clear();
            // It can hold shared maps and names, too. mark_compact_prologue() clears
            // only that of the isolate that collects.
            client.descriptor_lookup_cache().clear();
        });
    }
}

impl Heap {
    /// Performs garbage collection in a safepoint.
    pub unsafe fn perform_garbage_collection(
        &self,
        collector: GarbageCollector,
        gc_reason: GarbageCollectionReason,
        collector_reason: Ptr<i8>,
    ) {
        if Self::is_young_generation_collector(collector) {
            if FlagValues::STICKY_MARK_BITS.to_value() {
                rt::dcheck!(matches!(collector, GarbageCollector::MINOR_MARK_SWEEPER));
                // TODO(333906585): It's not necessary to complete full sweeping here.
                // Make sure that only the OLD_SPACE is swept.
                self.complete_sweeping_full(CompleteSweepingReason::MinorGC);
            } else {
                self.complete_sweeping_young(CompleteSweepingReason::MinorGC);
                if FlagValues::VERIFY_HEAP.to_value() {
                    // If heap verification is enabled, we want to ensure that sweeping is
                    // completed here, as it will be triggered from Heap::verify anyway.
                    // In this way, sweeping finalization is accounted to the corresponding
                    // full GC cycle.
                    self.complete_sweeping_full(CompleteSweepingReason::Testing);
                }
            }
        } else if !self.incremental_marking().is_major_marking() {
            rt::dcheck!(matches!(collector, GarbageCollector::MARK_COMPACTOR));
            self.complete_sweeping_full(CompleteSweepingReason::MajorGC);
        }
        let atomic_pause_start_time = TimeTicks::now();
        rt::scoped!(OptionalSafepointScope, safepoint_scope = OptionalSafepointScope::new());
        safepoint_scope.emplace_ptr::<_, GlobalSafepointForSharedSpaceIsolateTag>(
            Ptr::to(&mut self.isolate()),
            GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE_STATIC.p(),
        );
        if !self.incremental_marking.is_marking() || matches!(collector, GarbageCollector::SCAVENGER) {
            self.tracer().start_cycle(collector, gc_reason, collector_reason, GCTracerMarkingType::Atomic);
        }
        self.tracer().start_atomic_pause();
        if (!Self::is_young_generation_collector(collector) || V8_FLAGS.minor_ms.to_value())
            && self.incremental_marking.is_marking()
        {
            // DCHECK_IMPLIES(Heap::is_young_generation_collector(collector), incremental_marking->is_minor_marking());
            self.tracer().update_current_event(gc_reason, collector_reason);
        }
        // DCHECK(tracer()->IsConsistentWithCollector(collector));
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(self.tracer(), collector_scope_id(collector), ThreadKind::Main));
        self.collection_barrier.stop_time_to_collection_timer(requested_gc_kind::MAJOR);
        rt::object!(
            vector<Ptr<Isolate>, allocator<Ptr<Isolate>>>,
            paused_clients = self.pause_concurrent_threads_in_clients(collector)
        );
        if V8_FLAGS.empty_shared_heap.to_value() {
            self.verify_empty_shared_heap();
        }
        self.free_linear_allocation_areas();
        if !self.incremental_marking.is_marking() {
            self.young_pending_allocations.reset_version();
        }
        self.tracer().start_in_safepoint(atomic_pause_start_time);
        self.garbage_collection_prologue_in_safepoint(collector);
        self.perform_heap_verification();
        let start_young_generation_size = self.new_space_size().wrapping_add(if !self.new_lo_space().is_null() {
            self.new_lo_space().size_of_objects()
        } else {
            0
        });
        // Make sure allocation observers are disabled until the new new space
        // capacity is set in the epilogue.
        rt::object!(pause_observers = PauseAllocationObserversScope::construct(self.p()));
        if matches!(collector, GarbageCollector::MARK_COMPACTOR) {
            self.mark_compact();
        } else if matches!(collector, GarbageCollector::MINOR_MARK_SWEEPER) {
            self.minor_mark_sweep();
        } else {
            rt::dcheck!(matches!(collector, GarbageCollector::SCAVENGER));
            self.scavenge();
        }
        self.update_survival_statistics(start_young_generation_size as i32);
        if !self.initial_size_overwritten && self.tracer().survival_events_recorded() {
            let _guard = rt::scoped(MutexGuard::new(self.old_space().mutex()));
            self.limits().shrink_allocation_limit_if_not_configured(
                self.old_generation_consumed_bytes(),
                self.global_consumed_bytes(),
            );
        }
        self.isolate.counters().objs_since_last_young().set(0);
        self.isolate.eternal_handles().post_garbage_collection_processing();
        // Update relocatables.
        Relocatable::post_garbage_collection_processing(self.isolate);
        if self.isolate.is_shared_space_isolate() {
            // Allows handle derefs for all threads/isolates from this thread.
            self.isolate().global_safepoint().iterate_client_isolates(|client: Ptr<Isolate>| {
                Relocatable::post_garbage_collection_processing(client);
            });
        }
        // First round weak callbacks are not supposed to allocate and trigger
        // nested GCs.
        self.isolate.global_handles().invoke_first_pass_weak_callbacks();
        if matches!(collector, GarbageCollector::MARK_COMPACTOR | GarbageCollector::MINOR_MARK_SWEEPER) {
            // TraceEpilogue may trigger operations that invalidate global handles. It
            // has to be called *after* all other operations that potentially touch
            // and reset global handles. It is also still part of the main garbage
            // collection pause and thus needs to be called *before* any operation
            // that can potentially trigger recursive garbage collections.
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::HEAP_EMBEDDER_TRACING_EPILOGUE);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::HEAP_EMBEDDER_TRACING_EPILOGUE);
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                self.tracer(),
                ScopeId::HEAP_EMBEDDER_TRACING_EPILOGUE,
                ThreadKind::Main,
            ));
            CppHeap::from(self.cpp_heap()).compact_and_sweep();
        }
        if matches!(collector, GarbageCollector::MARK_COMPACTOR) {
            clear_stub_caches(self.isolate());
        }
        self.perform_heap_verification();
        self.garbage_collection_epilogue_in_safepoint(collector);
        let atomic_pause_end_time = TimeTicks::now();
        self.tracer().stop_in_safepoint(atomic_pause_end_time);
        self.resume_concurrent_threads_in_clients(Ptr::to(&mut rt::scoped(vector::new_move(paused_clients)).0));
        // After every full GC the old generation allocation limit should be
        // configured.
        rt::dcheck!(!!Self::is_young_generation_collector(collector) || !self.limits().using_initial_limit());
    }

    pub unsafe fn perform_heap_verification(&self) {
        if self.isolate().is_shared_space_isolate() {
            // Allow handle creation for client isolates even if they are parked. This
            // is because some object verification methods create handles.
            self.isolate().global_safepoint().iterate_client_isolates_2(|client: Ptr<Isolate>| {});
        }
    }

    pub unsafe fn verify_empty_shared_heap(&self) {
        // DCHECK(v8_flags.empty_shared_heap);
        if self.isolate().has_shared_space() {
            check_eq_3!(
                self.shared_allocation_space().size_of_objects(),
                0,
                c"shared_allocation_space()->SizeOfObjects() == 0"
            );
            check_eq_3!(
                self.shared_lo_allocation_space().size_of_objects(),
                0,
                c"shared_lo_allocation_space()->SizeOfObjects() == 0"
            );
            check_eq_3!(
                self.shared_trusted_allocation_space().size_of_objects(),
                0,
                c"shared_trusted_allocation_space()->SizeOfObjects() == 0"
            );
            check_eq_3!(
                self.shared_trusted_lo_allocation_space().size_of_objects(),
                0,
                c"shared_trusted_lo_allocation_space()->SizeOfObjects() == 0"
            );
        }
    }

    pub unsafe fn pause_concurrent_threads_in_clients(
        &self,
        ret: Ptr<vector<Ptr<Isolate>, allocator<Ptr<Isolate>>>>,
        collector: GarbageCollector,
    ) {
        *ret.m() = vector::new();
        let _paused_clients = rt::guard(ret);
        if self.isolate().is_shared_space_isolate() {
            self.isolate().global_safepoint().iterate_client_isolates(move |client: Ptr<Isolate>| {
                check!(client.heap_mut().deserialization_complete(), c"client->heap()->deserialization_complete()");
                if V8_FLAGS.concurrent_marking.to_value() && client.heap_mut().concurrent_marking().pause() {
                    ret.push_back_copy(client);
                }
                if matches!(collector, GarbageCollector::MARK_COMPACTOR) {
                    let client_sweeper = client.heap_mut().sweeper();
                    client_sweeper.contribute_and_wait_for_promoted_pages_iteration();
                }
            });
        }
        core::mem::forget(_paused_clients);
    }

    pub unsafe fn resume_concurrent_threads_in_clients(
        &self,
        paused_clients: Ptr<vector<Ptr<Isolate>, allocator<Ptr<Isolate>>>>,
    ) {
        if self.isolate().is_shared_space_isolate() {
            for client in rt::values(paused_clients.begin_mut().__i, paused_clients.end_mut().__i) {
                client.heap_mut().concurrent_marking().resume();
            }
            // DCHECK(paused_clients.empty());
        }
    }

    pub unsafe fn collect_garbage_shared(
        &self,
        local_heap: Ptr<LocalHeap>,
        gc_reason: GarbageCollectionReason,
    ) -> bool {
        rt::dcheck!(self.isolate().has_shared_space());
        if !self.deserialization_complete {
            check!(self.always_allocate(), c"always_allocate()");
            self.fatal_process_out_of_memory(c"GC during deserialization".p());
        }
        let shared_space_isolate = self.isolate().shared_space_isolate();
        if shared_space_isolate == self.isolate() && local_heap.is_main_thread() {
            shared_space_isolate.heap_mut().collect_all_garbage(
                self.current_gc_flags,
                gc_reason,
                self.current_gc_callback_flags,
                PerformHeapLimitCheck::new(true),
            );
            true
        } else {
            shared_space_isolate
                .heap_mut()
                .trigger_and_wait_for_gc_from_background_thread(local_heap, requested_gc_kind::MAJOR)
        }
    }

    pub unsafe fn trigger_and_wait_for_gc_from_background_thread(
        &self,
        local_heap: Ptr<LocalHeap>,
        kind: RequestedGCKind,
    ) -> bool {
        rt::dcheck!(local_heap.is_running());
        if !self.deserialization_complete {
            check!(self.always_allocate(), c"always_allocate()");
            self.fatal_process_out_of_memory(c"GC during deserialization".p());
        }
        if !self.collection_barrier.try_request_gc(kind) {
            return false;
        }
        let old_state = self.main_thread_local_heap().state.set_collection_requested();
        if old_state.is_running() {
            let performed_gc = self.collection_barrier.await_collection_background(local_heap, kind);
            performed_gc
        } else {
            false
        }
    }

    pub unsafe fn complete_sweeping_young(&self, reason: CompleteSweepingReason) {
        // DCHECK(!v8_flags.sticky_mark_bits);
        // If sweeping is in progress and there are no sweeper tasks running, finish
        // the sweeping here, to avoid having to pause and resume during the young
        // generation GC.
        self.finish_sweeping_if_out_of_work(reason);
        self.ensure_young_sweeping_completed();
        // Always complete sweeping if young generation is enabled.
        let iheap = CppHeap::from(self.cpp_heap());
        if iheap.generational_gc_supported() {
            iheap.finish_sweeping_if_running();
        }
    }

    /// Ensures that sweeping is finished for that object's page.
    pub unsafe fn ensure_sweeping_completed_for_object(&self, object: TaggedHeapObject) {
        if !self.sweeping_in_progress() {
            return;
        }
        let chunk = MemoryChunk::from_heap_object_heap_object(object);
        if chunk.in_read_only_space() {
            return;
        }
        let mutable_page = sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(chunk.metadata());
        if mutable_page.sweeping_done() {
            return;
        }
        // sweeping_done() is always true for large pages.
        rt::dcheck!(!BasePage::is_large(&*mutable_page));
        let page = sbx_cast_ptr::<NormalPage, _, CastTraitsNormalPage>(mutable_page);
        self.sweeper().ensure_page_is_swept(page);
    }

    pub unsafe fn recompute_limits(&self, collector: GarbageCollector) {
        if matches!(collector, GarbageCollector::MARK_COMPACTOR) {
            let new_limits = self.limits().update_allocation_limits(
                self.current_heap_growing_mode(),
                Ptr::to(&mut HeapLimitBounds {
                    minimum_old_generation_allocation_limit: 0,
                    maximum_old_generation_allocation_limit: usize::MAX,
                    minimum_global_allocation_limit: 0,
                    maximum_global_allocation_limit: usize::MAX,
                }),
                c"RecomputeLimitsAfterMajorGC".p(),
            );
            if V8_FLAGS.memory_balancer.to_value() {
                // Now recompute the new allocation limit.
                self.mb.recompute_limits(
                    new_limits.global_allocation_limit.wrapping_sub(new_limits.old_generation_allocation_limit),
                    TimeTicks::now(),
                );
            }
        } else if V8_FLAGS.scavenger_updates_allocation_limit.to_value()
            && Self::is_young_generation_collector(collector)
            && self.has_low_young_generation_allocation_rate()
            && !self.limits().using_initial_limit()
        {
            self.limits().update_allocation_limits(
                self.current_heap_growing_mode(),
                Ptr::to(&mut self.limits().at_most_current_limits()),
                c"RecomputeLimitsAfterMinorGC".p(),
            );
        }
    }

    pub unsafe fn call_gc_prologue_callbacks(&self, gc_type: GCType, flags: GCCallbackFlags, scope_id: ScopeId) {
        if self.gc_prologue_callbacks.is_empty() {
            return;
        }
        rt::object!(scope = GCCallbacksScope::construct(self.p()));
        if scope.check_reenter() {
            rt::dcheck!(!matches!(scope_id, ScopeId::MC_SWEEP));
            rt::dcheck!(!matches!(scope_id, ScopeId::MC_BACKGROUND_SWEEPING));
            let _gc_tracer_scope =
                rt::scoped(GCTracerScope::with_thread_kind(self.tracer(), scope_id, ThreadKind::Main));
            let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
            self.gc_prologue_callbacks.invoke(gc_type, flags);
        }
    }

    pub unsafe fn call_gc_epilogue_callbacks(&self, gc_type: GCType, flags: GCCallbackFlags, scope_id: ScopeId) {
        if self.gc_epilogue_callbacks.is_empty() {
            return;
        }
        rt::object!(scope = GCCallbacksScope::construct(self.p()));
        if scope.check_reenter() {
            rt::dcheck!(!matches!(scope_id, ScopeId::MC_SWEEP));
            rt::dcheck!(!matches!(scope_id, ScopeId::MC_BACKGROUND_SWEEPING));
            let _gc_tracer_scope =
                rt::scoped(GCTracerScope::with_thread_kind(self.tracer(), scope_id, ThreadKind::Main));
            let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
            self.gc_epilogue_callbacks.invoke(gc_type, flags);
        }
    }

    /// Performs a major collection in the whole heap.
    pub unsafe fn mark_compact(&self) {
        self.set_gc_state(HeapState::MARK_COMPACT);
        self.isolate.logger().code_moving_gc_event();
        self.update_old_generation_allocation_counter();
        let external_memory_before_gc = self.allocated_external_memory_since_mark_compact();
        self.mark_compact_collector().prepare();
        self.m().ms_count = self.ms_count.wrapping_add(1);
        self.m().contexts_disposed = 0;
        let young_objects_size = self.new_space_size();
        self.mark_compact_prologue();
        self.mark_compact_collector().collect_garbage();
        self.mark_compact_epilogue();
        // The survival rate of earlier scavenges is only indicative of the next one if
        // most young objects survived this GC, too.
        if self.promoted_objects_size
            < young_objects_size.wrapping_mul(V8_FLAGS.scavenger_high_survival_threshold.to_value() as usize) / 100
        {
            self.m().high_young_generation_survival_rate = false;
        }
        // This should be updated before post_garbage_collection_processing, which
        // can cause another GC. Take into account the objects promoted during
        // GC.
        self.m().old_generation_allocation_counter_at_last_gc =
            self.old_generation_allocation_counter_at_last_gc.wrapping_add(self.promoted_objects_size);
        self.m().external_allocation_counter_at_last_gc =
            self.external_allocation_counter_at_last_gc.wrapping_add(external_memory_before_gc);
        self.limits().update_consumed_after_gc();
    }

    /// Performs a minor collection of just the young generation.
    pub unsafe fn minor_mark_sweep(&self) {
        // DCHECK(v8_flags.minor_ms);
        let _cmp = matches!(self.gc_state(), HeapState::NOT_IN_GC);
        rt::check!(_cmp, v8_fatal, c"NOT_IN_GC == gc_state()");
        rt::dcheck!(self.use_new_space());
        rt::dcheck!(!self.incremental_marking().is_major_marking());
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MINOR_MS);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MINOR_MS);
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(self.tracer(), ScopeId::MINOR_MS, ThreadKind::Main));
        self.set_gc_state(HeapState::MINOR_MARK_SWEEP);
        self.minor_mark_sweep_collector.collect_garbage();
        self.set_gc_state(HeapState::NOT_IN_GC);
    }

    pub unsafe fn mark_compact_epilogue(&self) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_EPILOGUE);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_EPILOGUE);
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(self.tracer(), ScopeId::MC_EPILOGUE, ThreadKind::Main));
        self.set_gc_state(HeapState::NOT_IN_GC);
        self.isolate.counters().objs_since_last_full().set(0);
    }

    /// Code to be run before and after mark-compact.
    pub unsafe fn mark_compact_prologue(&self) {
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_PROLOGUE);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_PROLOGUE);
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(self.tracer(), ScopeId::MC_PROLOGUE, ThreadKind::Main));
        self.isolate.descriptor_lookup_cache().clear();
        ShortStringCache::clear(self.isolate);
        ResultsCache::clear(self.string_split_cache());
        ResultsCache::clear(self.regexp_split_cache());
        ResultsCache::clear(self.regexp_multiple_cache());
        ResultsCacheMatchGlobalAtom::clear(self.p());
        // Flush the number to string caches.
        self.smi_string_cache().clear();
        self.double_string_cache().clear();
    }

    /// Performs a minor collection in new generation.
    pub unsafe fn scavenge(&self) {
        rt::dcheck!(!self.new_space().is_null());
        rt::dcheck!(!self.incremental_marking().is_marking());
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_SCAVENGE);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_SCAVENGE);
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(self.tracer(), ScopeId::SCAVENGER_SCAVENGE, ThreadKind::Main));
        self.set_gc_state(HeapState::SCAVENGE);
        // Implements Cheney's copying algorithm
        self.scavenger_collector.collect_garbage();
        self.set_gc_state(HeapState::NOT_IN_GC);
    }
}

impl ExternalStringTable {
    pub unsafe fn contains(&self, string: Tagged<String>) -> bool {
        for i in 0..self.old_strings.size() {
            if (*self.old_strings.index_mut(i)).eq(string.base.base) {
                return true;
            }
        }
        false
    }

    pub unsafe fn verify(&self) {}

    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        if !self.old_strings.empty() {
            v.visit_root_pointers(
                Root::ExternalStringsTable,
                Ptr::null(),
                FullObjectSlot::with_object(self.old_strings.data_mut()),
                FullObjectSlot::with_object(self.old_strings.data_mut().add(self.old_strings.size())),
            );
        }
    }

    pub unsafe fn update_references(&self, updater_func: Option<unsafe fn(*mut Heap, usize) -> Tagged<String>>) {
        if !self.old_strings.empty() {
            let start = FullObjectSlot::with_object(self.old_strings.data_mut());
            let end = FullObjectSlot::with_object(self.old_strings.data_mut().add(self.old_strings.size()));
            let p = start;
            while p.lt(end.base) {
                let a = TaggedObject::from_tagged_impl(
                    rt::known(updater_func)(self.heap.raw(), rt::same_bytes(p)).base.base,
                );
                p.store(a);
                p.inc::<{ SLOT_DATA_SIZE_USIZE }>();
            }
        }
    }
}

impl Heap {
    pub unsafe fn process_all_weak_references(&self, retainer: Ptr<WeakObjectRetainer>) {
        self.process_native_contexts(retainer);
        self.process_dirty_js_finalization_registries(retainer);
    }

    pub unsafe fn process_native_contexts(&self, retainer: Ptr<WeakObjectRetainer>) {
        let head = visit_weak_list::<Context, { SLOT_OFFSET_CONTEXT }, WeakListVisitorContext>(
            self.p(),
            self.native_contexts_list(),
            retainer,
        );
        // Update the head of the list of contexts.
        self.set_native_contexts_list(head);
    }

    pub unsafe fn process_dirty_js_finalization_registries(&self, retainer: Ptr<WeakObjectRetainer>) {
        let head = visit_weak_list::<
            JSFinalizationRegistry,
            { SLOT_OFFSET_JS_FINALIZATION_REGISTRY },
            WeakListVisitorJSFinalizationRegistry,
        >(self.p(), self.dirty_js_finalization_registries_list(), retainer);
        self.set_dirty_js_finalization_registries_list(head);
        // If the list is empty, set the tail to undefined. Otherwise the tail is set
        // by WeakListVisitor<JSFinalizationRegistry>::VisitLiveObject.
        if is_undefined_object(head) {
            self.set_dirty_js_finalization_registries_list_tail(head);
        }
    }

    pub unsafe fn process_weak_list_roots(&self, retainer: Ptr<WeakObjectRetainer>) {
        self.set_native_contexts_list(retainer.retain_as(self.native_contexts_list()));
        self.set_dirty_js_finalization_registries_list(
            retainer.retain_as(self.dirty_js_finalization_registries_list()),
        );
        self.set_dirty_js_finalization_registries_list_tail(
            retainer.retain_as(self.dirty_js_finalization_registries_list_tail()),
        );
    }

    pub unsafe fn add_to_weak_native_context_list(&self, context: Tagged<Context>) {
        rt::dcheck!(is_native_context_heap_object(context.base));
        rt::dcheck!(LocalHeap::current().is_main_thread());
        context.set_no_cell(
            ContextField::NEXT_CONTEXT_LINK as i32,
            self.native_contexts_list(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.set_native_contexts_list(TaggedObject::from_tagged_impl(context.base.base));
    }
}

const _: () =
    assert!((offset_of!(FixedDoubleArray, flexible_array_member_data) as i32 as isize & (DOUBLE_ALIGNMENT - 1)) == 0);

// TODO(ishell, v8:8875): When pointer compression is enabled the HEADER_SIZE
// is only TAGGED_SIZE aligned but we can keep using unaligned access since
// both x64 and arm64 architectures (where pointer compression supported)
// allow unaligned access to doubles.
const _: () = assert!((offset_of!(ByteArray, flexible_array_member_data) as i32 & (TAGGED_SIZE - 1)) == 0);

impl Heap {
    /// Returns the size of the initial area of a code-range, which is marked
    /// writable and reserved to contain unwind information.
    pub unsafe fn get_code_range_reserved_area_size() -> usize { CodeRange::get_writable_reserved_area_size() }

    pub unsafe fn precede_with_filler(&self, object: TaggedHeapObject, filler_size: i32) -> TaggedHeapObject {
        self.create_filler_object_at(
            object.address(),
            filler_size,
            ClearFreedMemoryMode::new(false),
            optional_2::new(),
        );
        HeapObject::from_address(object.address().wrapping_add(filler_size as usize))
    }

    pub unsafe fn precede_with_filler_background(
        &self,
        object: TaggedHeapObject,
        filler_size: i32,
    ) -> TaggedHeapObject {
        {
            let mut t = rt::room!(WritableFreeSpace);
            self.create_filler_object_at_background({
                WritableFreeSpace::for_non_executable_memory(t.p(), object.address(), filler_size as usize);
                t.p()
            });
        }
        HeapObject::from_address(object.address().wrapping_add(filler_size as usize))
    }

    /// Creates a filler object if needed for alignment and returns a heap object
    /// immediately after it. If any space is left after the returned object,
    /// another filler object is created so the over allocated memory is iterable.
    pub unsafe fn align_with_filler_background(
        &self,
        mut object: TaggedHeapObject,
        object_size: i32,
        allocation_size: i32,
        alignment: AllocationAlignment,
    ) -> TaggedHeapObject {
        let filler_size = allocation_size.wrapping_sub(object_size);
        rt::dcheck!(0 < filler_size);
        let pre_filler = MainAllocator::get_fill_to_align(object.address(), alignment);
        if pre_filler != 0 {
            object = self.precede_with_filler_background(object, pre_filler);
        }
        rt::dcheck!(0 <= filler_size.wrapping_sub(pre_filler));
        let post_filler = filler_size.wrapping_sub(pre_filler);
        if post_filler != 0 {
            let mut t = rt::room!(WritableFreeSpace);
            self.create_filler_object_at_background({
                WritableFreeSpace::for_non_executable_memory(
                    t.p(),
                    object.address().wrapping_add(object_size as usize),
                    post_filler as usize,
                );
                t.p()
            });
        }
        object
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn allocate_external_backing_store(
        &self,
        allocate: Ptr<function_2<usize, *mut rt::c_void>>,
        mut byte_length: usize,
    ) -> Ptr<rt::c_void> {
        let max = self.isolate().array_buffer_allocator().dyn_max_allocation_size();
        rt::dcheck!(max <= JSArrayBuffer::MAX_BYTE_LENGTH);
        if byte_length > max {
            return Ptr::null();
        }
        if !self.always_allocate() && !self.new_space().is_null() {
            let new_space_backing_store_bytes = self.young_external_memory_bytes();
            if !self.incremental_marking().is_major_marking()
                && new_space_backing_store_bytes
                    >= 2usize.wrapping_mul(Self::default_max_semi_space_size(self.physical_memory()))
                && new_space_backing_store_bytes >= byte_length
            {
                // Performing a young generation GC amortizes over the allocated backing
                // store bytes and may free enough external bytes for this allocation.
                self.collect_garbage(
                    AllocationSpace::NEW_SPACE,
                    GarbageCollectionReason::ExternalMemoryPressure,
                    NO_GC_CALLBACK_FLAGS,
                    PerformHeapLimitCheck::new(true),
                    PerformIneffectiveMarkCompactCheck::new(true),
                );
            }
        }
        let mut result = allocate.call_2::<_, Ptr<rt::c_void>>(byte_length);
        if !result.is_null() || self.always_allocate() {
            return result;
        }
        IGNORE_STATIC.p().assign(Ptr::to(&mut self.allocator().retry_custom_allocate(
            FunctionRef::new(Ptr::to(&mut AllocateExternalBackingStoreClosure {
                result: result.p(),
                allocate,
                byte_length: byte_length.p(),
            })),
            AllocationType::Old,
            GarbageCollectionReason::AllocationFailure,
        )));
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateExternalBackingStoreClosure {
    pub result: Ptr<Ptr<rt::c_void>>,
    pub allocate: Ptr<function_2<usize, *mut rt::c_void>>,
    pub byte_length: Ptr<usize>,
}

impl AllocateExternalBackingStoreClosure {
    #[inline]
    pub unsafe fn call(&self) -> Ptr<rt::c_void> {
        let p = self.result;
        *p.m() = self.allocate.call_2::<_, Ptr<rt::c_void>>(*self.byte_length);
        *p
    }
}

impl Heap {
    pub unsafe fn young_external_memory_bytes(&self) -> usize { self.array_buffer_sweeper().young_bytes() }

    /// Extends the allocation limits (only if necessary) such that they are at
    /// least at or above the current consumed bytes.
    pub unsafe fn ensure_minimum_remaining_allocation_limit(&self, at_least_remaining: usize) {
        let _guard = rt::scoped(MutexGuard::new(self.old_space().mutex()));
        if self.old_generation_space_available() > at_least_remaining
            && self.global_space_available() > HeapLimits::global_memory_size_from_v8_size(at_least_remaining)
        {
            return;
        }
        // At least with ArrayBufferExtensions, external memory could overflow size_t
        // on 32-bit. Use a saturated cast here to defend against this.
        let mut new_old_generation_allocation_limit =
            saturated_cast::<
                usize,
                _,
                { SATURATE_FAST_OP_IS_SUPPORTED_2 },
                SaturateFastOp<usize, usize>,
                DstRangeRelationToSrcRangeImpl_2<usize, { IntegerRepresentation::Unsigned as i32 }>,
            >(self.old_generation_consumed_bytes().wrapping_add(at_least_remaining))
            .max(self.limits().old_generation_allocation_limit());
        // We need to clamp the new limit between the allowed minimum and maximum
        // value. We do not currently cap allocated external memory, so the global
        // bytes counter could legitimately be larger than the maximum allowed limit.
        new_old_generation_allocation_limit = *clamp(
            new_old_generation_allocation_limit.p(),
            Ptr::to(&mut self.limits().min_old_generation_size()),
            Ptr::to(&mut self.limits().max_old_generation_size()),
        );
        let mut new_global_allocation_limit = self
            .global_consumed_bytes()
            .wrapping_add(HeapLimits::global_memory_size_from_v8_size(at_least_remaining))
            .max(self.limits().global_allocation_limit());
        new_global_allocation_limit = *clamp(
            new_global_allocation_limit.p(),
            Ptr::to(&mut self.limits().min_global_memory_size()),
            Ptr::to(&mut self.limits().max_global_memory_size()),
        );
        self.limits().set_allocation_limit(
            new_old_generation_allocation_limit,
            new_global_allocation_limit,
            c"EnsureMinimumRemainingAllocationLimit".p(),
        );
    }
}

pub unsafe fn create_filler_object_at_impl(
    free_space: Ptr<WritableFreeSpace>,
    heap: Ptr<Heap>,
    clear_memory_mode: ClearFreedMemoryMode,
) {
    let size = free_space.size();
    if size == 0 {
        return;
    }
    rt::dcheck!(!false || is_aligned_usize_isize(free_space.address(), OBJECT_ALIGNMENT8_GB_HEAP));
    rt::dcheck!(!false || is_aligned_i32_isize(size, OBJECT_ALIGNMENT8_GB_HEAP));
    // TODO(v8:13070): Filler sizes are irrelevant for 8GB+ heaps. Adding them
    // should be avoided in this mode.
    let roots = ReadOnlyRoots::from_heap(heap);
    if size == TAGGED_SIZE {
        HeapObject::set_filler_map(free_space, Tagged::from_tagged_read_only(roots.unchecked_one_pointer_filler_map()));
        // Ensure the filler map is properly initialized.
        rt::dcheck!(is_map_heap_object(HeapObject::from_address(free_space.address()).arrow().map().base));
    } else if size == 2 * TAGGED_SIZE {
        HeapObject::set_filler_map(free_space, Tagged::from_tagged_read_only(roots.unchecked_two_pointer_filler_map()));
        if *clear_memory_mode.to_ref() {
            free_space.clear_tagged::<4>((size / TAGGED_SIZE - 1) as usize);
        }
        // Ensure the filler map is properly initialized.
        rt::dcheck!(is_map_heap_object(HeapObject::from_address(free_space.address()).arrow().map().base));
    } else {
        rt::dcheck!(size > 2 * TAGGED_SIZE);
        HeapObject::set_filler_map(free_space, Tagged::from_tagged_read_only(roots.unchecked_free_space_map()));
        FreeSpace::set_size(free_space, size, RELAXED_STORE);
        if *clear_memory_mode.to_ref() {
            free_space.clear_tagged::<8>((size / TAGGED_SIZE - 2) as usize);
        }
        // During bootstrapping we need to create a free space object before its
        // map is initialized. In this case we cannot access the map yet, as it
        // might be null, or not set up properly yet.
        // DCHECK_IMPLIES(roots.is_initialized(RootIndex::FreeSpaceMap),
        //     is_map(HeapObject::FromAddress(free_space.address())->map()));
    }
}

impl Heap {
    /// Initialize a filler object at a specific address. Unlike
    /// `create_filler_object_at` this method will not perform slot verification since
    /// this would race on background threads.
    pub unsafe fn create_filler_object_at_background(&self, free_space: Ptr<WritableFreeSpace>) {
        // TODO(leszeks): Verify that no slots need to be recorded.
        // Do not verify whether slots are cleared here: the concurrent thread is not
        // allowed to access the main thread's remembered set.
        self.create_filler_object_at_raw(
            free_space,
            ClearFreedMemoryMode::new(false),
            ClearRecordedSlots::new(false),
            StrongAlias::new(false),
        );
    }

    pub unsafe fn create_filler_object_at(
        &self,
        addr: usize,
        size: i32,
        clear_memory_mode: ClearFreedMemoryMode,
        allocation_type: optional_2<AllocationType>,
    ) {
        if size == 0 {
            return;
        }
        let non_code_space = (allocation_type.has_value()
            && !matches!(*allocation_type.value_mut(), AllocationType::Code))
            || !MemoryChunk::from_address(addr).metadata_with_isolate_mut(self.isolate()).is_executable();
        if non_code_space {
            rt::local!(mut free_space = WritableFreeSpace::for_non_executable_memory(addr, size as usize));
            self.create_filler_object_at_raw(
                free_space.p(),
                clear_memory_mode,
                ClearRecordedSlots::new(false),
                StrongAlias::new(true),
            );
            return;
        }
        rt::object!(jit_page = WritableJitPage::construct(addr, size as usize));
        rt::local!(WritableFreeSpace, mut free_space = jit_page.free_range(addr, size as usize));
        self.create_filler_object_at_raw(
            free_space.p(),
            clear_memory_mode,
            ClearRecordedSlots::new(false),
            StrongAlias::new(true),
        );
    }

    /// Creates a filler object in the specified memory area. This method is the
    /// internal method used by all CreateFillerObjectAtXXX-methods.
    pub unsafe fn create_filler_object_at_raw(
        &self,
        free_space: Ptr<WritableFreeSpace>,
        clear_memory_mode: ClearFreedMemoryMode,
        clear_slots_mode: ClearRecordedSlots,
        verify_no_slots_recorded: StrongAlias<VerifyNoSlotsRecordedTag, bool>,
    ) {
        // TODO(mlippautz): It would be nice to DCHECK that we never call this
        // with {addr} pointing into large object space; however we currently do,
        // see, e.g., Factory::new_filler_object and in many tests.
        let size = free_space.size() as usize;
        if size == 0 {
            return;
        }
        create_filler_object_at_impl(free_space, self.p(), clear_memory_mode);
        let addr = free_space.address();
        if *clear_slots_mode.to_ref() {
            self.clear_recorded_slot_range(addr, addr.wrapping_add(size), SlotClearingMode::CheckSweeping);
        } else if *verify_no_slots_recorded.to_ref() {
        }
    }

    pub unsafe fn can_move_object_start(&self, object: TaggedHeapObject) -> bool {
        if !V8_FLAGS.move_object_start.to_value() {
            return false;
        }
        // Sampling heap profiler may have a reference to the object.
        if self.heap_profiler().is_sampling_allocations() {
            return false;
        }
        if HeapLayout::in_any_large_space(object) {
            return false;
        }
        // Compilation jobs may have references to the object.
        if self.isolate().concurrent_recompilation_enabled()
            && self.isolate().optimizing_compile_dispatcher().has_jobs()
        {
            return false;
        }
        // Concurrent marking does not support moving object starts without snapshot
        // protocol.
        //
        // TODO(v8:13726): This can be improved via concurrently reading the contents
        // in the marker at the cost of some complexity.
        if self.incremental_marking().is_marking() {
            return false;
        }
        // Concurrent sweeper does not support moving object starts. It assumes that
        // markbits (black regions) and object starts are matching up.
        if !MutablePage::from_heap_object(self.isolate(), object).sweeping_done() {
            return false;
        }
        true
    }

    pub unsafe fn is_immovable(&self, object: TaggedHeapObject) -> bool {
        let metadata = MemoryChunk::from_heap_object_heap_object(object).metadata_with_isolate_mut(self.isolate());
        metadata.never_evacuate() || metadata.is_large()
    }
}

pub unsafe fn may_contain_recorded_slots(object: TaggedHeapObject) -> bool {
    // New space object do not have recorded slots.
    if HeapLayout::in_young_generation_heap_object(object) {
        return false;
    }
    // Allowlist objects that definitely do not have pointers.
    if is_byte_array_heap_object(object) || is_fixed_double_array_heap_object(object) {
        return false;
    }
    // Conservatively return true for other objects.
    true
}

impl Heap {
    /// This event is triggered after object is moved to a new place.
    pub unsafe fn on_move_event(&self, source: TaggedHeapObject, target: TaggedHeapObject, size_in_bytes: i32) {
        if self.heap_profiler().is_tracking_object_moves() {
            self.heap_profiler().object_move_event(
                source.address(),
                target.address(),
                size_in_bytes,
                /* is_embedder_object= */ false,
            );
        }
        for tracker in rt::each(self.allocation_trackers.begin_mut().__i, self.allocation_trackers.end_mut().__i) {
            (*tracker).dyn_move_event(source.address(), target.address(), size_in_bytes);
        }
        if is_shared_function_info_heap_object(target) {
            let logger = self.isolate.v8_file_logger();
            if logger.is_listening_to_code_events() {
                logger.shared_function_info_move_event(source.address(), target.address());
            }
        } else if is_native_context_heap_object(target) {
            if !self.isolate.current_embedder_state().is_null() {
                self.isolate.current_embedder_state().on_move_event(source.address(), target.address());
            }
            self.isolate.logger().native_context_move_event(source.address(), target.address());
        } else if is_map_heap_object(target) {
            log!(
                self.isolate,
                map_move_event(
                    cast::<Map, HeapObject, _, Tagged<Map>>(source),
                    cast::<Map, HeapObject, _, Tagged<Map>>(target)
                )
            );
        }
    }

    pub unsafe fn left_trim_fixed_array(
        &self,
        object: Tagged<FixedArrayBase>,
        elements_to_trim: u32,
    ) -> Tagged<FixedArrayBase> {
        if elements_to_trim == 0 {
            // This simplifies reasoning in the rest of the function.
            return object;
        }
        check!(!object.base.is_null(), c"!object.is_null()");
        rt::dcheck!(self.can_move_object_start(object.base));
        // Add custom visitor to concurrent marker if new left-trimmable type
        // is added.
        rt::dcheck!(is_fixed_array_heap_object(object.base) || is_fixed_double_array_heap_object(object.base));
        let element_size: i32 = if is_fixed_array_heap_object(object.base) { TAGGED_SIZE } else { DOUBLE_SIZE };
        let bytes_to_trim = elements_to_trim.wrapping_mul(element_size as u32);
        let map = object.map();
        // For now this trick is only applied to fixed arrays which may be in new
        // space or old space. In a large object space the object's start must
        // coincide with chunk and thus the trick is just not applicable.
        rt::dcheck!(!HeapLayout::in_any_large_space(object.base));
        // DCHECK(object->map() != ReadOnlyRoots(this).fixed_cow_array_map());
        const { assert!(offset_of!(FixedArrayBase, base.map) == 0) };
        const { assert!(offset_of!(FixedArrayBase, length) == TAGGED_SIZE as usize) };
        const { assert!(size_of::<FixedArrayBase>() == (2 * TAGGED_SIZE) as usize) };
        let len = *Ptr::to(&mut object.ulength()).value_move();
        rt::dcheck!(elements_to_trim <= len);
        // Calculate location of new array start.
        let old_start = object.base.address();
        let new_start = old_start.wrapping_add(bytes_to_trim as usize);
        let clear_recorded_slots: ClearRecordedSlots = if may_contain_recorded_slots(object.base) {
            ClearRecordedSlots::new(true)
        } else {
            ClearRecordedSlots::new(false)
        };
        // Technically in new space this write might be omitted (except for
        // debug mode which iterates through the heap), but to play safer
        // we still do it.
        {
            let mut t = rt::room!(WritableFreeSpace);
            self.create_filler_object_at_raw(
                {
                    WritableFreeSpace::for_non_executable_memory(t.p(), old_start, bytes_to_trim as usize);
                    t.p()
                },
                ClearFreedMemoryMode::new(true),
                clear_recorded_slots,
                StrongAlias::new(true),
            );
        }
        // The length field of FixedArray is a uint32, therefore we need to ensure
        // that its new location is not in any of the remembered sets.
        let new_header_end = new_start.wrapping_add((2 * TAGGED_SIZE) as usize);
        if *clear_recorded_slots.to_ref() {
            self.clear_recorded_slot_range(new_start, new_header_end, SlotClearingMode::Unconditional);
        }
        // Initialize header of the trimmed array. Since left trimming is only
        // performed on pages which are not concurrently swept creating a filler
        // object does not require synchronization.
        <TaggedField<Object>>::relaxed_store_i32(
            object.base,
            bytes_to_trim as i32,
            TaggedObject::with_usize(MapWord::from_map(map).ptr()),
        );
        relaxed_store_i32(
            Ptr::new(
                object
                    .ptr()
                    .wrapping_add(bytes_to_trim as usize)
                    .wrapping_add(TAGGED_SIZE as usize)
                    .wrapping_sub(HEAP_OBJECT_TAG as usize) as *mut i32,
            )
            .raw(),
            len.wrapping_sub(elements_to_trim) as i32,
        );
        let new_object =
            cast::<FixedArrayBase, HeapObject, _, Tagged<FixedArrayBase>>(HeapObject::from_address(new_start));
        if self.isolate().log_object_relocation() {
            // Notify the heap profiler of change in object layout.
            self.on_move_event(object.base, new_object.base, new_object.size());
        }
        new_object
    }

    /// Trim the given array from the right.
    pub unsafe fn right_trim_array<Array: Copy, T: Copy, U: Copy, V: Copy>(
        &self,
        object: Tagged<Array>,
        new_capacity_raw: u32,
        old_capacity_raw: u32,
    ) where
        T: OffsetOfDataStart,
        TaggedArrayBase<T, U, V>: CapacityField,
    {
        let new_capacity = new_capacity_raw as i32;
        let old_capacity = old_capacity_raw as i32;
        // DCHECK_EQ(old_capacity_raw, object->capacity().value());
        // DCHECK_LT(new_capacity, old_capacity);
        // DCHECK_GE(new_capacity, 0);
        let bytes_to_trim = old_capacity.wrapping_sub(new_capacity).wrapping_mul(ELEMENT_SIZE);
        // Calculate location of new array end.
        let old_size = TaggedArrayBase::<T, U, V>::size_for(old_capacity);
        // DCHECK_EQ(object->allocated_size(), old_size);
        let old_end = object.base.address().wrapping_add(old_size as usize);
        let new_end = old_end.wrapping_sub(bytes_to_trim as usize);
        let clear_slots = may_contain_recorded_slots(object.base);
        // Technically in new space this write might be omitted (except for debug
        // mode which iterates through the heap), but to play safer we still do it.
        // We do not create a filler for objects in a large object space.
        if !HeapLayout::in_any_large_space(object.base) {
            self.notify_object_size_change(
                object.base,
                old_size,
                old_size.wrapping_sub(bytes_to_trim),
                if clear_slots { ClearRecordedSlots::new(true) } else { ClearRecordedSlots::new(false) },
            );
            if !FlagValues::BLACK_ALLOCATED_PAGES.to_value() {
                let filler = HeapObject::from_address(new_end);
                // Clear the mark bits of the black area that belongs now to the filler.
                // This is an optimization. The sweeper will release black fillers anyway.
                if self.incremental_marking().black_allocation() && self.marking_state().is_marked(filler) {
                    let page = NormalPage::from_address(new_end);
                    page.marking_bitmap_mut().clear_range::<{ AccessMode::ATOMIC as i32 }>(
                        MarkingBitmap::address_to_index(new_end),
                        MarkingBitmap::limit_address_to_index(new_end.wrapping_add(bytes_to_trim as usize)),
                    );
                }
            }
        } else if clear_slots {
            // Large objects are not swept, so it is not necessary to clear the
            // recorded slot.
            relaxed_memset_tagged_compressed_object_slot(
                CompressedObjectSlot::new(new_end).base,
                TaggedUnion::from_tagged_object(TaggedObject::with_usize(CLEARED_FREE_MEMORY_VALUE)),
                old_end.wrapping_sub(new_end) / TAGGED_SIZE as usize,
            );
        }
        // Initialize header of the trimmed array. We are storing the new capacity
        // using release store after creating a filler for the left-over space to
        // avoid races with the sweeper thread.
        object
            .arrow()
            .cast::<TaggedArrayBase<T, U, V>>()
            .set_capacity_with_release_store_tag(new_capacity as u32, RELEASE_STORE);
        // Notify the heap object allocation tracker of change in object layout. The
        // array may not be moved during GC, and size has to be adjusted nevertheless.
        for tracker in rt::each(self.allocation_trackers.begin_mut().__i, self.allocation_trackers.end_mut().__i) {
            (*tracker).dyn_update_object_size_event(
                object.base.address(),
                TaggedArrayBase::<T, U, V>::size_for(new_capacity),
            );
        }
    }

    pub unsafe fn right_trim_array_2<Array: Copy, const N: i32, T: Copy>(
        &self,
        object: Tagged<Array>,
        new_capacity_raw: u32,
        old_capacity_raw: u32,
    ) where
        PrimitiveArrayBase<Array, T>: SizeFor,
    {
        let new_capacity = new_capacity_raw as i32;
        let old_capacity = old_capacity_raw as i32;
        // DCHECK_EQ(old_capacity_raw, object->capacity().value());
        // DCHECK_LT(new_capacity, old_capacity);
        // DCHECK_GE(new_capacity, 0);
        let bytes_to_trim = old_capacity.wrapping_sub(new_capacity).wrapping_mul(N);
        // Calculate location of new array end.
        let old_size = <PrimitiveArrayBase<Array, T> as SizeFor>::size_for(old_capacity);
        // DCHECK_EQ(object->allocated_size(), old_size);
        let old_end = object.base.address().wrapping_add(old_size as usize);
        let new_end = old_end.wrapping_sub(bytes_to_trim as usize);
        let clear_slots = may_contain_recorded_slots(object.base);
        // Technically in new space this write might be omitted (except for debug
        // mode which iterates through the heap), but to play safer we still do it.
        // We do not create a filler for objects in a large object space.
        if !HeapLayout::in_any_large_space(object.base) {
            self.notify_object_size_change(
                object.base,
                old_size,
                old_size.wrapping_sub(bytes_to_trim),
                if clear_slots { ClearRecordedSlots::new(true) } else { ClearRecordedSlots::new(false) },
            );
            if !FlagValues::BLACK_ALLOCATED_PAGES.to_value() {
                let filler = HeapObject::from_address(new_end);
                // Clear the mark bits of the black area that belongs now to the filler.
                // This is an optimization. The sweeper will release black fillers anyway.
                if self.incremental_marking().black_allocation() && self.marking_state().is_marked(filler) {
                    let page = NormalPage::from_address(new_end);
                    page.marking_bitmap_mut().clear_range::<{ AccessMode::ATOMIC as i32 }>(
                        MarkingBitmap::address_to_index(new_end),
                        MarkingBitmap::limit_address_to_index(new_end.wrapping_add(bytes_to_trim as usize)),
                    );
                }
            }
        } else if clear_slots {
            // Large objects are not swept, so it is not necessary to clear the
            // recorded slot.
            relaxed_memset_tagged_compressed_object_slot(
                CompressedObjectSlot::new(new_end).base,
                TaggedUnion::from_tagged_object(TaggedObject::with_usize(CLEARED_FREE_MEMORY_VALUE)),
                old_end.wrapping_sub(new_end) / TAGGED_SIZE as usize,
            );
        }
        // Initialize header of the trimmed array. We are storing the new capacity
        // using release store after creating a filler for the left-over space to
        // avoid races with the sweeper thread.
        object.arrow().cast::<PrimitiveArrayBase<Array, T>>().set_capacity(new_capacity as u32, RELEASE_STORE);
        // Notify the heap object allocation tracker of change in object layout. The
        // array may not be moved during GC, and size has to be adjusted nevertheless.
        for tracker in rt::each(self.allocation_trackers.begin_mut().__i, self.allocation_trackers.end_mut().__i) {
            (*tracker).dyn_update_object_size_event(
                object.base.address(),
                <PrimitiveArrayBase<Array, T> as SizeFor>::size_for(new_capacity),
            );
        }
    }
}

pub trait SizeFor: Sized {
    unsafe fn size_for(length: i32) -> i32;
}

impl Heap {
    pub unsafe fn make_heap_iterable(&self, reason: CompleteSweepingReason) {
        self.ensure_sweeping_completed(SweepingForcedFinalizationMode::V8Only, reason);
        self.make_linear_allocation_areas_iterable();
    }

    /// Make all LABs of all threads iterable.
    pub unsafe fn make_linear_allocation_areas_iterable(&self) {
        self.allocator().make_linear_allocation_areas_iterable();
        self.safepoint().iterate_local_heaps(|local_heap: Ptr<LocalHeap>| {
            local_heap.make_linear_allocation_areas_iterable();
        });
        if self.isolate().is_shared_space_isolate() {
            self.isolate().global_safepoint().iterate_client_isolates(|client: Ptr<Isolate>| {
                client.heap_mut().make_linear_allocation_areas_iterable();
            });
        }
    }

    pub unsafe fn free_linear_allocation_areas(&self) {
        self.free_main_thread_linear_allocation_areas();
        self.safepoint().iterate_local_heaps(|local_heap: Ptr<LocalHeap>| {
            local_heap.free_linear_allocation_areas();
        });
        if self.isolate().is_shared_space_isolate() {
            self.isolate().global_safepoint().iterate_client_isolates(|client: Ptr<Isolate>| {
                client.heap_mut().free_linear_allocation_areas();
            });
        }
    }

    pub unsafe fn free_main_thread_linear_allocation_areas(&self) { self.allocator().free_linear_allocation_areas(); }

    /// Enables/Disables black allocation in shared LABs when not using black
    /// allocated pages.
    pub unsafe fn mark_shared_linear_allocation_areas_black(&self) {
        // DCHECK(!v8_flags.black_allocated_pages);
        self.allocator().mark_shared_linear_allocation_areas_black();
        self.main_thread_local_heap().mark_shared_linear_allocation_areas_black();
        self.safepoint().iterate_local_heaps(|local_heap: Ptr<LocalHeap>| {
            local_heap.mark_shared_linear_allocation_areas_black();
        });
    }

    /// Free shared LABs and reset freelists.
    pub unsafe fn free_shared_linear_allocation_areas_and_reset_free_lists(&self) {
        // DCHECK(v8_flags.black_allocated_pages);
        self.allocator().free_shared_linear_allocation_areas_and_reset_free_lists();
        self.main_thread_local_heap().free_shared_linear_allocation_areas_and_reset_free_lists();
        self.safepoint().iterate_local_heaps(|local_heap: Ptr<LocalHeap>| {
            local_heap.free_shared_linear_allocation_areas_and_reset_free_lists();
        });
    }

    pub unsafe fn unmark(&self) {
        // DCHECK(v8_flags.sticky_mark_bits);
        rt::dcheck!(self.new_space().is_null());
        let unmark_space = UnmarkClosure { _empty: 0 };
        unmark_space.call_2(self.old_space());
        unmark_space.call(self.lo_space());
        if self.isolate().is_shared_space_isolate() {
            unmark_space.call_2(self.shared_space());
            unmark_space.call(self.shared_lo_space());
        }
        {
            let _scope = rt::scoped(RwxMemoryWriteScope::new(c"For writing flags.".p()));
            unmark_space.call_2(self.code_space());
            unmark_space.call(self.code_lo_space());
        }
        unmark_space.call_2(self.trusted_space());
        unmark_space.call(self.trusted_lo_space());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmarkClosure {
    pub _empty: u8,
}

impl UnmarkClosure {
    #[inline]
    pub unsafe fn call<space_auto: Copy>(&self, space: Ptr<space_auto>) {
        let begin = space.cast::<LargeObjectSpace>().begin_mut();
        let end = space.cast::<LargeObjectSpace>().end_mut();
        while begin.ne(end) {
            let page = begin.deref();
            page.marking_bitmap_mut().clear_non_atomic();
            page.set_major_gc_in_progress();
            page.set_live_bytes(0);
            begin.inc_large_page();
        }
    }

    #[inline]
    pub unsafe fn call_2<space_auto: Copy>(&self, space: Ptr<space_auto>) {
        let begin = space.cast::<PagedSpaceBase>().begin_mut();
        let end = space.cast::<PagedSpaceBase>().end_mut();
        while begin.ne(end) {
            let page = begin.deref();
            page.marking_bitmap_mut().clear_non_atomic();
            page.set_major_gc_in_progress();
            page.set_live_bytes(0);
            begin.inc_normal_page();
        }
    }
}

impl Heap {
    pub unsafe fn deactivate_major_gc_in_progress_flag(&self) {
        // DCHECK(v8_flags.sticky_mark_bits);
        rt::dcheck!(self.new_space().is_null());
        let deactivate_space = DeactivateMajorGCInProgressFlagClosure { _empty: 0 };
        deactivate_space.call_2(self.old_space());
        deactivate_space.call(self.lo_space());
        {
            let _scope = rt::scoped(RwxMemoryWriteScope::new(c"For writing flags.".p()));
            deactivate_space.call_2(self.code_space());
            deactivate_space.call(self.code_lo_space());
        }
        if self.isolate().is_shared_space_isolate() {
            deactivate_space.call_2(self.shared_space());
            deactivate_space.call(self.shared_lo_space());
        }
        deactivate_space.call_2(self.trusted_space());
        deactivate_space.call(self.trusted_lo_space());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeactivateMajorGCInProgressFlagClosure {
    pub _empty: u8,
}

impl DeactivateMajorGCInProgressFlagClosure {
    #[inline]
    pub unsafe fn call<space_auto: Copy>(&self, space: Ptr<space_auto>) {
        let begin = space.cast::<LargeObjectSpace>().begin_mut();
        let end = space.cast::<LargeObjectSpace>().end_mut();
        while begin.ne(end) {
            let metadata = begin.deref();
            metadata.reset_major_gc_in_progress();
            begin.inc_large_page();
        }
    }

    #[inline]
    pub unsafe fn call_2<space_auto: Copy>(&self, space: Ptr<space_auto>) {
        let begin = space.cast::<PagedSpaceBase>().begin_mut();
        let end = space.cast::<PagedSpaceBase>().end_mut();
        while begin.ne(end) {
            let metadata = begin.deref();
            metadata.reset_major_gc_in_progress();
            begin.inc_normal_page();
        }
    }
}

pub unsafe fn compute_mutator_utilization_impl(mutator_speed: f64, mut gc_speed: optional_2<f64>) -> f64 {
    let conservative_gc_speed_in_bytes_per_millisecond: f64 = 2e05;
    if !gc_speed.to_bool() {
        gc_speed = optional_2::from_value_2(conservative_gc_speed_in_bytes_per_millisecond);
    }
    // Derivation:
    // mutator_utilization = mutator_time / (mutator_time + gc_time)
    // mutator_time = 1 / mutator_speed
    // gc_time = 1 / gc_speed
    // mutator_utilization = (1 / mutator_speed) /
    //                       (1 / mutator_speed + 1 / gc_speed)
    // mutator_utilization = gc_speed / (mutator_speed + gc_speed)
    *gc_speed.deref_mut() / (mutator_speed + *gc_speed.deref_mut())
}

impl Heap {
    pub unsafe fn compute_mutator_utilization(
        &self,
        tag: Ptr<i8>,
        mutator_speed: f64,
        gc_speed: optional_2<f64>,
    ) -> f64 {
        let result = compute_mutator_utilization_impl(mutator_speed, gc_speed);
        if V8_FLAGS.trace_mutator_utilization.to_value() {
            self.isolate().print_with_timestamp(
                c"%s mutator utilization = %.3f (mutator_speed=%.f, gc_speed=%.f)\n".p(),
                rt::va!(tag, result, mutator_speed, gc_speed.value_or_2(Ptr::to(&mut 0))),
            );
        }
        result
    }

    pub unsafe fn has_low_young_generation_allocation_rate(&self) -> bool {
        let mu = self.compute_mutator_utilization(
            c"Young generation".p(),
            self.tracer().new_space_allocation_throughput_in_bytes_per_millisecond(),
            self.tracer().young_generation_speed_in_bytes_per_millisecond(YoungGenerationSpeedMode::OnlyAtomicPause),
        );
        let high_mutator_utilization: f64 = 0.993;
        mu > high_mutator_utilization
    }

    pub unsafe fn has_low_old_generation_allocation_rate(&self) -> bool {
        let mu = self.compute_mutator_utilization(
            c"Old generation".p(),
            self.tracer().old_generation_allocation_throughput_in_bytes_per_millisecond(),
            self.tracer().old_generation_speed_in_bytes_per_millisecond(),
        );
        let high_mutator_utilization: f64 = 0.993;
        mu > high_mutator_utilization
    }

    pub unsafe fn has_low_embedder_allocation_rate(&self) -> bool {
        let mu = self.compute_mutator_utilization(
            c"Embedder".p(),
            self.tracer().embedder_allocation_throughput_in_bytes_per_millisecond(),
            self.tracer().embedder_speed_in_bytes_per_millisecond(),
        );
        let high_mutator_utilization: f64 = 0.993;
        mu > high_mutator_utilization
    }

    pub unsafe fn has_low_allocation_rate(&self) -> bool {
        self.has_low_young_generation_allocation_rate()
            && self.has_low_old_generation_allocation_rate()
            && self.has_low_embedder_allocation_rate()
    }

    pub unsafe fn old_generation_space_available(&self) -> usize {
        let bytes = self.old_generation_consumed_bytes();
        if self.limits().old_generation_allocation_limit() <= bytes {
            return 0;
        }
        self.limits().old_generation_allocation_limit().wrapping_sub(bytes)
    }

    pub unsafe fn global_space_available(&self) -> usize {
        let global_size = self.global_consumed_bytes();
        let global_limit = self.limits().global_allocation_limit();
        if global_size < global_limit { global_limit.wrapping_sub(global_size) } else { 0 }
    }

    pub unsafe fn is_ineffective_mark_compact(
        &self,
        old_generation_size: usize,
        global_size: usize,
        mutator_utilization: f64,
    ) -> bool {
        let mut high_heap_ratio = old_generation_size as f64
            >= V8_FLAGS.ineffective_gc_size_threshold.to_value() * self.limits().max_old_generation_size() as f64;
        if V8_FLAGS.enforce_global_heap_limit.to_value() {
            high_heap_ratio |= global_size as f64
                >= V8_FLAGS.ineffective_gc_size_threshold.to_value() * self.limits().max_global_memory_size() as f64;
        }
        high_heap_ratio && mutator_utilization < V8_FLAGS.ineffective_gc_mutator_utilization_threshold.to_value()
    }
}

pub const MAX_CONSECUTIVE_INEFFECTIVE_MARK_COMPACTS: i32 = 4;

impl Heap {
    pub unsafe fn check_ineffective_mark_compact(
        &self,
        old_generation_size: usize,
        global_size: usize,
        mutator_utilization: f64,
    ) {
        if !V8_FLAGS.detect_ineffective_gcs_near_heap_limit.to_value() {
            return;
        }
        if !self.is_ineffective_mark_compact(old_generation_size, global_size, mutator_utilization) {
            self.consecutive_ineffective_mark_compacts.assign(0);
            return;
        }
        if self.consecutive_ineffective_mark_compacts.inc() == MAX_CONSECUTIVE_INEFFECTIVE_MARK_COMPACTS {
            if self.invoke_near_heap_limit_callback() {
                // The callback increased the heap limit.
                self.consecutive_ineffective_mark_compacts.assign(0);
                return;
            }
            if V8_FLAGS.heap_snapshot_on_oom.to_value() && !self.isolate().has_active_deserializer() {
                self.heap_profiler().write_snapshot_to_disk_after_gc(
                    HeapProfiler::get_default_heap_snapshot_options_for_testing_usage(),
                );
            }
            self.fatal_process_out_of_memory(c"Ineffective mark-compacts near heap limit".p());
        }
    }

    pub unsafe fn has_high_fragmentation(&self) -> bool {
        let used = self.old_generation_size_of_objects();
        let committed = self.committed_old_generation_memory();
        // Background thread allocation could result in committed memory being less
        // than used memory in some situations.
        if committed < used {
            return false;
        }
        let slack = (16 * MB) as usize;
        // Fragmentation is high if committed > 2 * used + MEASURE_SLACK.
        // Rewrite the expression to avoid overflow.
        committed.wrapping_sub(used) > used.wrapping_add(slack)
    }

    pub unsafe fn should_optimize_for_memory_usage(&self) -> bool {
        let old_generation_slack = self.limits().max_old_generation_size() / 8;
        matches!(self.isolate().priority(), IsolatePriority::BestEffort)
            || self.isolate().memory_saver_mode_enabled()
            || self.high_memory_pressure()
            || !self.can_expand_old_generation(old_generation_slack)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActivateMemoryReducerTask {
    pub base: CancelableTask,
    pub heap: Ptr<Heap>,
}

rt::derives!(ActivateMemoryReducerTask, base: CancelableTask);

impl ActivateMemoryReducerTask {
    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        CancelableTask::construct(self, heap.isolate());
        self.m().vptr = Ptr::new(rt::table!(ACTIVATE_MEMORY_REDUCER_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(ACTIVATE_MEMORY_REDUCER_TASK_VTABLE, 1));
        self.m().heap = heap;
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ActivateMemoryReducerTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTask::destroy(self); }

    /// v8::internal::CancelableTask overrides.
    #[inline]
    pub unsafe fn run_internal(&self) { self.heap.activate_memory_reducer_if_needed_on_main_thread(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActivateMemoryReducerTaskVtable {
    pub destroy: unsafe fn(*mut ActivateMemoryReducerTask),
    pub delete: unsafe fn(*mut ActivateMemoryReducerTask),
    pub run: unsafe fn(*mut ActivateMemoryReducerTask),
    pub run_internal: unsafe fn(*mut ActivateMemoryReducerTask),
}

#[cfg(not(feature = "libv8.so"))]
pub static ACTIVATE_MEMORY_REDUCER_TASK_VTABLE: rt::Const<(
    rt::VTable<ActivateMemoryReducerTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ActivateMemoryReducerTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { Ptr::new(p0 as *mut CancelableTask).run() },
            run_internal: |p0| unsafe { (*p0).run_internal() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ActivateMemoryReducerTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ActivateMemoryReducerTask, base.base_task))
                    .cast::<ActivateMemoryReducerTask>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ActivateMemoryReducerTask, base.base_task))
                    .cast::<ActivateMemoryReducerTask>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(ActivateMemoryReducerTask, base.base_task))
                        .cast::<rt::c_void>(),
                );
            },
            run: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
            },
        },
    },
));

impl Heap {
    pub unsafe fn activate_memory_reducer_if_needed(&self) {
        if eq_unique_ptr(self.memory_reducer, Ptr::null()) {
            return;
        }
        // This method may be called from any thread. Post a task to run it on the
        // isolate's main thread to avoid synchronization.
        self.task_runner.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_activate_memory_reducer_task(Ptr::to(
                &mut rt::scoped(make_unique_activate_memory_reducer_task(self.p())).0,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_624_VALUE.p() }),
        );
    }

    pub unsafe fn activate_memory_reducer_if_needed_on_main_thread(&self) {
        // Only trigger this if we are still backgrounded.
        if !self.isolate().is_backgrounded() {
            return;
        }
        // Activate memory reducer when switching to background if
        // - there was no mark compact since the start.
        // - the committed memory can be potentially reduced.
        // 2 pages for the old, code, and map space + 1 page for new space.
        let min_committed_memory: i32 = 7 * NormalPage::PAGE_SIZE;
        if V8_FLAGS.memory_reducer_limit_based.to_value()
            || (self.ms_count == 0 && self.committed_memory() > min_committed_memory as usize)
        {
            self.memory_reducer.notify_possible_garbage();
        }
    }

    pub unsafe fn should_resize_new_space(&self) -> ResizeNewSpaceMode {
        if self.should_reduce_memory() {
            return if V8_FLAGS.predictable.to_value() { ResizeNewSpaceMode::None } else { ResizeNewSpaceMode::Shrink };
        }
        let allocation_throughput = self.tracer.allocation_throughput_in_bytes_per_millisecond();
        let should_shrink = !V8_FLAGS.predictable.to_value()
            && allocation_throughput != 0.0
            && allocation_throughput < LOW_ALLOCATION_THROUGHPUT as f64;
        // With a high survival rate, a single scavenge cannot reach the default
        // growing threshold as the young generation capacity excludes page headers.
        // Grow right away in this case to avoid scavenging repeatedly a young
        // generation that is too small for the live objects.
        let should_grow = self.new_space.total_capacity() < self.new_space.maximum_capacity()
            && (self.should_grow_young_generation_fast()
                || self.survived_since_last_expansion > self.new_space.total_capacity());
        if should_grow {
            self.m().survived_since_last_expansion = 0;
        }
        if should_grow == should_shrink {
            return ResizeNewSpaceMode::None;
        }
        if should_grow { ResizeNewSpaceMode::Grow } else { ResizeNewSpaceMode::Shrink }
    }
}

pub const LOW_ALLOCATION_THROUGHPUT: usize = 1000;

pub unsafe fn compute_reduced_new_space_size(new_space: Ptr<NewSpace>) -> usize {
    let new_capacity = new_space.minimum_capacity().max(2usize.wrapping_mul(new_space.size()));
    let rounded_new_capacity = round_up_usize(new_capacity, NormalPage::PAGE_SIZE as isize);
    rt::dcheck!(new_space.total_capacity() <= new_space.maximum_capacity());
    new_space.total_capacity().min(rounded_new_capacity)
}

impl Heap {
    pub unsafe fn start_resize_new_space(&self) {
        rt::dcheck!(matches!(self.resize_new_space_mode, ResizeNewSpaceMode::None));
        // DCHECK(v8_flags.minor_ms);
        self.m().resize_new_space_mode = self.should_resize_new_space();
        if matches!(self.resize_new_space_mode, ResizeNewSpaceMode::Shrink) {
            let reduced_capacity = compute_reduced_new_space_size(self.new_space());
            self.paged_new_space().start_shrinking(reduced_capacity);
        }
    }

    pub unsafe fn resize_new_space(&self) {
        // DCHECK_IMPLIES(!v8_flags.minor_ms, resize_new_space_mode == ResizeNewSpaceMode::kNone);
        let mode: ResizeNewSpaceMode =
            if V8_FLAGS.minor_ms.to_value() { self.resize_new_space_mode } else { self.should_resize_new_space() };
        self.m().resize_new_space_mode = ResizeNewSpaceMode::None;
        match mode {
            ResizeNewSpaceMode::Shrink => {
                self.reduce_new_space_size();
            }
            ResizeNewSpaceMode::Grow => {
                self.expand_new_space_size();
            }
            ResizeNewSpaceMode::None => {}
        }
    }

    pub unsafe fn reduce_new_space_size_for_testing(&self) { self.reduce_new_space_size(); }

    pub unsafe fn expand_new_space_size_for_testing(&self) { self.expand_new_space_size(); }

    pub unsafe fn expand_new_space_size(&self) {
        // Grow the size of new space if there is room to grow, and enough data
        // has survived scavenge since the last expansion.
        let mut growth_factor = V8_FLAGS.semi_space_growth_factor.to_value() as usize;
        if self.should_grow_young_generation_fast() {
            growth_factor = growth_factor.wrapping_mul(2);
        }
        let suggested_capacity = growth_factor.wrapping_mul(self.new_space.total_capacity());
        let chosen_capacity = suggested_capacity.min(self.new_space.maximum_capacity());
        rt::dcheck!(is_aligned_usize_i32(chosen_capacity, NormalPage::PAGE_SIZE));
        if chosen_capacity > self.new_space.total_capacity() {
            self.new_space.grow(chosen_capacity);
            self.new_lo_space().set_capacity(self.new_space().total_capacity());
        }
    }

    pub unsafe fn reduce_new_space_size(&self) {
        // Shrinking indicates a low allocation rate or memory reduction. The
        // survival rate of earlier scavenges is not indicative anymore.
        self.m().high_young_generation_survival_rate = false;
        if !V8_FLAGS.minor_ms.to_value() {
            let reduced_capacity = compute_reduced_new_space_size(self.new_space());
            self.semi_space_new_space().shrink(reduced_capacity);
        } else {
            // MinorMS starts shrinking new space as part of sweeping.
            self.paged_new_space().finish_shrinking();
        }
        self.new_lo_space.set_capacity(self.new_space().total_capacity());
    }

    pub unsafe fn new_space_size(&self) -> usize {
        if FlagValues::STICKY_MARK_BITS.to_value() {
            return self.sticky_space().young_objects_size();
        }
        if !self.new_space().is_null() { self.new_space().size() } else { 0 }
    }

    pub unsafe fn new_space_capacity(&self) -> usize {
        if FlagValues::STICKY_MARK_BITS.to_value() {
            return self.sticky_space().capacity().wrapping_sub(self.sticky_space().young_objects_size());
        }
        if !self.new_space().is_null() { self.new_space().capacity() } else { 0 }
    }

    pub unsafe fn new_space_target_capacity(&self) -> usize {
        if FlagValues::STICKY_MARK_BITS.to_value() {
            // TODO(333906585): Adjust target capacity for new sticky-space.
            return self.sticky_space().capacity().wrapping_sub(self.sticky_space().young_objects_size());
        }
        if !self.new_space().is_null() { self.new_space().total_capacity() } else { 0 }
    }

    pub unsafe fn finalize_incremental_marking_atomically(&self, gc_reason: GarbageCollectionReason) {
        rt::dcheck!(!self.incremental_marking().is_stopped());
        self.collect_all_garbage(
            self.current_gc_flags,
            gc_reason,
            self.current_gc_callback_flags,
            PerformHeapLimitCheck::new(true),
        );
    }

    pub unsafe fn finalize_incremental_marking_atomically_if_running(&self, gc_reason: GarbageCollectionReason) {
        if !self.incremental_marking().is_stopped() {
            self.finalize_incremental_marking_atomically(gc_reason);
        }
    }

    pub unsafe fn invoke_incremental_marking_prologue_callbacks(&self) {
        let _state = rt::scoped(VMState::<{ StateTag::EXTERNAL as u16 }>::new(self.isolate));
        self.call_gc_prologue_callbacks(
            GC_TYPE_INCREMENTAL_MARKING,
            NO_GC_CALLBACK_FLAGS,
            ScopeId::MC_INCREMENTAL_EXTERNAL_PROLOGUE,
        );
    }

    pub unsafe fn invoke_incremental_marking_epilogue_callbacks(&self) {
        let _state = rt::scoped(VMState::<{ StateTag::EXTERNAL as u16 }>::new(self.isolate));
        self.call_gc_epilogue_callbacks(
            GC_TYPE_INCREMENTAL_MARKING,
            NO_GC_CALLBACK_FLAGS,
            ScopeId::MC_INCREMENTAL_EXTERNAL_EPILOGUE,
        );
    }
}

rt::thread_local! { pub static PENDING_LAYOUT_CHANGE_OBJECT_ADDRESS: usize; }

/// Invalidates slots for external and CppHeap pointers. These are pointers in
/// tables that can get compacted/evacuated and thus have to maintain information
/// about whether a slot is valid. Note that it's fine to overwrite slots with
/// new valid handles. Invalidaton is only necessary when the object
/// representation changes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerSlotInvalidator {
    pub base: HeapVisitor<ExternalPointerSlotInvalidator>,
    pub isolate: Ptr<Isolate>,
    pub target: TaggedHeapObject,
    pub num_invalidated_slots: i32,
}

rt::derives!(ExternalPointerSlotInvalidator, base: HeapVisitor<ExternalPointerSlotInvalidator>);

impl ExternalPointerSlotInvalidator {
    #[inline]
    pub unsafe fn destroy(&self) { HeapVisitor::<Self>::destroy(self); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let mut this = Self {
            base: HeapVisitor::<Self>::from_isolate_external_pointer_slot_invalidator(isolate),
            isolate,
            target: TaggedHeapObject::new(),
            num_invalidated_slots: 0,
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(EXTERNAL_POINTER_SLOT_INVALIDATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_pointers(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(&self, host: Tagged<Code>, slot: InstructionStreamSlot) {}

    #[inline]
    pub unsafe fn visit_map_pointer(&self, host: TaggedHeapObject) {}

    #[inline]
    pub unsafe fn visit_external_pointer(&self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        // DCHECK_EQ(target, host);
        let space = Ptr::to(&mut IsolateForSandbox::from_isolate(self.isolate))
            .get_external_pointer_table_space_for(slot.tag_range(), host.address());
        space.notify_external_pointer_field_invalidated(slot.address(), slot.tag_range());
        self.m().num_invalidated_slots = self.num_invalidated_slots.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn visit_cpp_heap_pointer(&self, host: TaggedHeapObject, slot: CppHeapPointerSlot) {
        // DCHECK_EQ(target, host);
        let space = self.isolate.heap_mut().cpp_heap_pointer_space();
        space.notify_cpp_heap_pointer_field_invalidated(slot.address());
        self.m().num_invalidated_slots = self.num_invalidated_slots.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn visit(&self, target: TaggedHeapObject) -> i32 {
        self.m().target = target;
        self.m().num_invalidated_slots = 0;
        HeapVisitor::<Self>::visit(self, target);
        self.num_invalidated_slots
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerSlotInvalidatorVtable {
    pub destroy: unsafe fn(*mut ExternalPointerSlotInvalidator),
    pub delete: unsafe fn(*mut ExternalPointerSlotInvalidator),
    pub visit_pointers: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, usize),
    pub visit_trusted_pointer_table_entry: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut ExternalPointerSlotInvalidator, usize),
}

pub static EXTERNAL_POINTER_SLOT_INVALIDATOR_VTABLE: rt::Const<(rt::VTable<ExternalPointerSlotInvalidatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ExternalPointerSlotInvalidatorVtable {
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
            visit_code_target: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_code_target(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2))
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
            visit_map_pointer: |p0, p1| unsafe { (*p0).visit_map_pointer(rt::same_bytes(p1)) },
        },
    },));

impl Heap {
    /// The runtime uses this function to notify potentially unsafe object layout
    /// changes that require special synchronization with the concurrent marker.
    /// By default recorded slots in the object are invalidated. Pass
    /// InvalidateRecordedSlots{false} if this is not necessary or to perform this
    /// manually.
    /// If the object contains external pointer slots, then these need to be
    /// invalidated as well if a GC marker may have observed them previously. To
    /// do this, pass HasExternalPointerSlots::Yes.
    pub unsafe fn notify_object_layout_change(
        &self,
        object: TaggedHeapObject,
        p2: Ptr<DisallowGarbageCollection>,
        invalidate_recorded_slots: InvalidateRecordedSlots,
        invalidate_external_pointer_slots: InvalidateExternalPointerSlots,
        new_size: i32,
    ) {
        if *invalidate_recorded_slots.to_ref() {
            let may_contain_recorded_slots = self::may_contain_recorded_slots(object);
            let page = MutablePage::from_heap_object(self.isolate(), object);
            // Do not remove the recorded slot in the map word as this one can never be
            // invalidated.
            let clear_range_start = object.address().wrapping_add(TAGGED_SIZE as usize);
            // Only slots in the range of the new object size (which is potentially
            // smaller than the original one) can be invalidated. Clearing of recorded
            // slots up to the original object size even conflicts with concurrent
            // sweeping.
            let clear_range_end = object.address().wrapping_add(new_size as usize);
            if self.incremental_marking().is_marking() {
                ObjectLock::lock(self.isolate(), object);
                rt::dcheck!(*PENDING_LAYOUT_CHANGE_OBJECT_ADDRESS.p() == NULL_ADDRESS);
                *PENDING_LAYOUT_CHANGE_OBJECT_ADDRESS.p().m() = object.address();
                // Concurrent markers that don't take the lock have to see this before any
                // change of the object, see is_layout_changing().
                self.object_with_changing_layout.store(object.address(), MEMORY_ORDER_RELEASE);
                atomic_thread_fence(MEMORY_ORDER_RELEASE);
                if may_contain_recorded_slots && self.incremental_marking().is_compacting() {
                    RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::remove_range(
                        page,
                        clear_range_start,
                        clear_range_end,
                        EmptyBucketMode::KEEP_EMPTY_BUCKETS,
                    );
                }
            }
            if may_contain_recorded_slots {
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::remove_range(
                    page,
                    clear_range_start,
                    clear_range_end,
                    EmptyBucketMode::KEEP_EMPTY_BUCKETS,
                );
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::remove_range(
                    page,
                    clear_range_start,
                    clear_range_end,
                    EmptyBucketMode::KEEP_EMPTY_BUCKETS,
                );
                RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::remove_range(
                    page,
                    clear_range_start,
                    clear_range_end,
                    EmptyBucketMode::KEEP_EMPTY_BUCKETS,
                );
            }
            rt::dcheck!(!BasePage::is_trusted(&*page));
        }
        // During pointer table compaction, the external and cpp heap pointer tables
        // record addresses of fields that index into the pointer tables. As
        // such, they need to be informed when such a field is invalidated.
        if eq(invalidate_external_pointer_slots, InvalidateExternalPointerSlots::new(true)) {
            // Currently, the only time this function receives
            // InvalidateExternalPointerSlots{true} is when an external string
            // transitions to a thin string.
            rt::dcheck!(is_string_heap_object(object));
            let slot_invalidator = ExternalPointerSlotInvalidator::new(self.isolate());
            slot_invalidator.visit(object);
            // DCHECK_GT(num_invalidated_slots, 0);
            // During concurrent marking for a minor GC, the heap also builds up a
            // RememberedSet of external pointer field locations, and uses that set to
            // evacuate external pointer table entries when promoting objects.  Here we
            // would need to invalidate that set too; until we do, assert that
            // notify_object_layout_change is never called on young objects.
            check!(!HeapLayout::in_young_generation_heap_object(object), c"!HeapLayout::InYoungGeneration(object)");
        }
    }

    pub unsafe fn notify_object_layout_change_done(object: TaggedHeapObject) {
        if *PENDING_LAYOUT_CHANGE_OBJECT_ADDRESS.p() != NULL_ADDRESS {
            rt::dcheck!(*PENDING_LAYOUT_CHANGE_OBJECT_ADDRESS.p() == object.address());
            let isolate = Isolate::Current();
            isolate.heap_mut().object_with_changing_layout.store(NULL_ADDRESS, MEMORY_ORDER_RELEASE);
            ObjectLock::unlock(isolate, object);
            *PENDING_LAYOUT_CHANGE_OBJECT_ADDRESS.p().m() = NULL_ADDRESS;
        }
    }

    /// The runtime uses this function to inform the GC of object size changes. The
    /// GC will fill this area with a filler object and might clear recorded slots
    /// in that area.
    pub unsafe fn notify_object_size_change(
        &self,
        object: TaggedHeapObject,
        mut old_size: i32,
        mut new_size: i32,
        clear_recorded_slots: ClearRecordedSlots,
    ) {
        old_size = old_size;
        new_size = new_size;
        rt::dcheck!(new_size <= old_size);
        rt::dcheck!(!HeapLayout::in_any_large_space(object));
        if new_size == old_size {
            return;
        }
        let current = LocalHeap::try_get_current();
        rt::dcheck!(!current.is_null() || matches!(self.gc_state(), HeapState::MARK_COMPACT));
        let is_non_main_thread = !current.is_null() && !current.is_main_thread();
        // DCHECK_IMPLIES(is_non_main_thread, !clear_recorded_slots);
        let verify_no_slots_recorded: StrongAlias<VerifyNoSlotsRecordedTag, bool> = if !is_non_main_thread {
            StrongAlias::<VerifyNoSlotsRecordedTag, bool>::new(true)
        } else {
            StrongAlias::<VerifyNoSlotsRecordedTag, bool>::new(false)
        };
        let clear_memory_mode = ClearFreedMemoryMode::new(false);
        let filler = object.address().wrapping_add(new_size as usize);
        let filler_size = old_size.wrapping_sub(new_size);
        let mut t = rt::room!(WritableFreeSpace);
        self.create_filler_object_at_raw(
            {
                WritableFreeSpace::for_non_executable_memory(t.p(), filler, filler_size as usize);
                t.p()
            },
            clear_memory_mode,
            clear_recorded_slots,
            verify_no_slots_recorded,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn monotonically_increasing_time_in_ms(&self) -> f64 {
        V8::get_current_platform().monotonically_increasing_time() * TimeConstants::MILLISECONDS_PER_SECOND as f64
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPressureInterruptTask {
    pub base: CancelableTask,
    pub heap: Ptr<Heap>,
}

rt::derives!(MemoryPressureInterruptTask, base: CancelableTask);

impl MemoryPressureInterruptTask {
    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        CancelableTask::construct(self, heap.isolate());
        self.m().vptr = Ptr::new(rt::table!(MEMORY_PRESSURE_INTERRUPT_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(MEMORY_PRESSURE_INTERRUPT_TASK_VTABLE, 1));
        self.m().heap = heap;
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<MemoryPressureInterruptTaskVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTask::destroy(self); }

    /// v8::internal::CancelableTask overrides.
    #[inline]
    pub unsafe fn run_internal(&self) { self.heap.check_memory_pressure(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPressureInterruptTaskVtable {
    pub destroy: unsafe fn(*mut MemoryPressureInterruptTask),
    pub delete: unsafe fn(*mut MemoryPressureInterruptTask),
    pub run: unsafe fn(*mut MemoryPressureInterruptTask),
    pub run_internal: unsafe fn(*mut MemoryPressureInterruptTask),
}

#[cfg(not(feature = "libv8.so"))]
pub static MEMORY_PRESSURE_INTERRUPT_TASK_VTABLE: rt::Const<(
    rt::VTable<MemoryPressureInterruptTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MemoryPressureInterruptTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { Ptr::new(p0 as *mut CancelableTask).run() },
            run_internal: |p0| unsafe { (*p0).run_internal() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MemoryPressureInterruptTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MemoryPressureInterruptTask, base.base_task))
                    .cast::<MemoryPressureInterruptTask>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MemoryPressureInterruptTask, base.base_task))
                    .cast::<MemoryPressureInterruptTask>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MemoryPressureInterruptTask, base.base_task))
                        .cast::<rt::c_void>(),
                );
            },
            run: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
            },
        },
    },
));

impl Heap {
    pub unsafe fn check_memory_pressure(&self) {
        if self.high_memory_pressure() {
            free_caches_on_memory_pressure(self.isolate(), GarbageCollectionReason::MemoryPressure);
        }
        // Reset the memory pressure level to avoid recursive GCs triggered by
        // check_memory_pressure from AdjustAmountOfExternalMemory called by
        // the finalizers.
        let memory_pressure_level =
            AtomicBaseFalse::<MemoryPressureLevel, __cxx_atomic_base_impl<MemoryPressureLevel>>::exchange(
                &self.memory_pressure_level,
                MemoryPressureLevel::None,
                MEMORY_ORDER_RELAXED,
            );
        if matches!(memory_pressure_level, MemoryPressureLevel::Critical) {
            self.collect_garbage_on_memory_pressure();
        } else if matches!(memory_pressure_level, MemoryPressureLevel::Moderate) {
            if V8_FLAGS.incremental_marking.to_value() && self.incremental_marking().is_stopped() {
                self.start_incremental_marking(
                    GCFlags::from_flag_gc_flag(GCFlag::ReduceMemoryFootprint),
                    GarbageCollectionReason::MemoryPressure,
                    NO_GC_CALLBACK_FLAGS,
                    GarbageCollector::MARK_COMPACTOR,
                    c"missing reason".p(),
                );
            }
        }
    }

    pub unsafe fn collect_garbage_on_memory_pressure(&self) {
        let garbage_threshold_in_bytes: i32 = 8 * MB;
        let garbage_threshold_as_fraction_of_total_memory: f64 = 0.1;
        // This constant is the maximum response time in RAIL performance model.
        let max_memory_pressure_pause_ms: f64 = 1e02;
        let gc_reason = GarbageCollectionReason::MemoryPressure;
        let start = self.monotonically_increasing_time_in_ms();
        self.collect_all_garbage(
            GCFlags::from_flag_gc_flag(GCFlag::ReduceMemoryFootprint),
            gc_reason,
            GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE,
            PerformHeapLimitCheck::new(true),
        );
        self.complete_array_buffer_sweeping();
        let end = self.monotonically_increasing_time_in_ms();
        // Estimate how much memory we can free.
        let potential_garbage =
            self.committed_memory().wrapping_sub(self.size_of_objects()).wrapping_add(self.external_memory()) as isize;
        // If we can potentially free large amount of memory, then start GC right
        // away instead of waiting for memory reducer.
        if potential_garbage >= garbage_threshold_in_bytes as isize
            && potential_garbage as f64
                >= self.committed_memory() as f64 * garbage_threshold_as_fraction_of_total_memory
        {
            // If we spent less than half of the time budget, then perform full GC
            // Otherwise, start incremental marking.
            if end - start < max_memory_pressure_pause_ms / 2.0 {
                self.collect_all_garbage(
                    GCFlags::from_flag_gc_flag(GCFlag::ReduceMemoryFootprint),
                    gc_reason,
                    GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE,
                    PerformHeapLimitCheck::new(true),
                );
            } else if V8_FLAGS.incremental_marking.to_value() && self.incremental_marking().is_stopped() {
                self.start_incremental_marking(
                    GCFlags::from_flag_gc_flag(GCFlag::ReduceMemoryFootprint),
                    gc_reason,
                    NO_GC_CALLBACK_FLAGS,
                    GarbageCollector::MARK_COMPACTOR,
                    c"missing reason".p(),
                );
            }
        }
    }

    pub unsafe fn memory_pressure_notification(&self, level_: MemoryPressureLevel, is_isolate_locked: bool) {
        let previous = AtomicBaseFalse::<MemoryPressureLevel, __cxx_atomic_base_impl<MemoryPressureLevel>>::exchange(
            &self.memory_pressure_level,
            level_,
            MEMORY_ORDER_RELAXED,
        );
        if (!matches!(previous, MemoryPressureLevel::Critical) && matches!(level_, MemoryPressureLevel::Critical))
            || (matches!(previous, MemoryPressureLevel::None) && matches!(level_, MemoryPressureLevel::Moderate))
        {
            if is_isolate_locked {
                self.check_memory_pressure();
            } else {
                let _access = rt::scoped(ExecutionAccess::new(self.isolate()));
                self.isolate().stack_guard().request_gc();
                self.task_runner.post_task(
                    unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_memory_pressure_interrupt_task(Ptr::to(
                        &mut rt::scoped(make_unique_memory_pressure_interrupt_task(self.p())).0,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_461_VALUE.p() }),
                );
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn add_near_heap_limit_callback(
        &self,
        callback: Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>,
        data: Ptr<rt::c_void>,
    ) {
        let max_callbacks: usize = 100;
        check_lt!(
            self.near_heap_limit_callbacks.size(),
            max_callbacks,
            c"near_heap_limit_callbacks_.size() < kMaxCallbacks"
        );
        for callback_data in
            rt::values(self.near_heap_limit_callbacks.begin_mut().__i, self.near_heap_limit_callbacks.end_mut().__i)
        {
            let _cmp = cmp_ne_impl_fn(callback_data.first, callback);
            rt::check!(_cmp, v8_fatal, c"callback_data.first != callback");
        }
        self.near_heap_limit_callbacks.push_back_move(make_pair::<
            Ptr<Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>>,
            Ptr<Ptr<rt::c_void>>,
            Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>,
            _,
            Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>,
            Ptr<rt::c_void>,
        >(callback, data));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn remove_near_heap_limit_callback(
        &self,
        callback: Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>,
        heap_limit: usize,
    ) {
        let mut i: usize = 0;
        while i < self.near_heap_limit_callbacks.size() {
            if rt::fn_address(self.near_heap_limit_callbacks.index_mut(i).first) == rt::fn_address(callback) {
                self.near_heap_limit_callbacks
                    .erase_pair(__wrap_iter::from_ptr(self.near_heap_limit_callbacks.begin_mut().add(i as isize)));
                if heap_limit != 0 {
                    self.restore_heap_limit(heap_limit);
                }
                return;
            }
            i += 1;
        }
        unreachable!()
    }

    pub unsafe fn append_array_buffer_extension(&self, extension: Ptr<ArrayBufferExtension>) {
        // ArrayBufferSweeper is managing all counters and updating Heap counters.
        self.array_buffer_sweeper.append(extension);
    }

    pub unsafe fn resize_array_buffer_extension(&self, extension: Ptr<ArrayBufferExtension>, delta: isize) {
        // ArrayBufferSweeper is managing all counters and updating Heap counters.
        self.array_buffer_sweeper.resize(extension, delta);
    }

    pub unsafe fn detach_array_buffer_extension(&self, extension: Ptr<ArrayBufferExtension>) {
        // ArrayBufferSweeper is managing all counters and updating Heap counters.
        self.array_buffer_sweeper.detach(extension);
    }

    pub unsafe fn account_marked_array_buffer_extension(&self, bytes: usize) {
        self.array_buffer_sweeper.account_marked_extension(bytes);
    }

    pub unsafe fn automatically_restore_initial_heap_limit(&self, threshold_percent: f64) {
        self.m().initial_max_old_generation_size_threshold =
            rt::f64_to_usize(self.limits().initial_max_old_generation_size() as f64 * threshold_percent);
    }

    pub unsafe fn invoke_near_heap_limit_callback(&self) -> bool {
        check!(self.is_main_thread(), c"IsMainThread()");
        if !self.near_heap_limit_callbacks.empty() {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::HEAP_EXTERNAL_NEAR_HEAP_LIMIT);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::HEAP_EXTERNAL_NEAR_HEAP_LIMIT);
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.tracer(),
                ScopeId::HEAP_EXTERNAL_NEAR_HEAP_LIMIT,
                ThreadKind::Main,
            ));
            let _callback_state = rt::scoped(VMState::<{ StateTag::EXTERNAL as u16 }>::new(self.isolate()));
            let _scope = rt::scoped(HandleScope::new(self.isolate()));
            let callback = self.near_heap_limit_callbacks.back_mut().first;
            let data = self.near_heap_limit_callbacks.back_mut().second;
            let heap_limit: usize = rt::known(callback)(
                data.raw(),
                self.limits().max_old_generation_size(),
                self.limits().initial_max_old_generation_size(),
            );
            if heap_limit > self.limits().max_old_generation_size() {
                self.limits().set_maximum_sizes(
                    heap_limit.min(Self::ALLOCATOR_LIMIT_ON_MAX_OLD_GENERATION_SIZE),
                    self.physical_memory(),
                );
                return true;
            }
        }
        false
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn measure_memory(
        &self,
        mut delegate: unique_ptr<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>>,
        execution: MeasureMemoryExecution,
    ) -> bool {
        let _delegate = rt::guard(delegate.p());
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::object!(VectorNativeContext, contexts = self.find_all_native_contexts());
        rt::scoped!(VectorNativeContext, to_measure = VectorNativeContext::new());
        for current in rt::each(contexts.begin_mut().__i, contexts.end_mut().__i) {
            if delegate.should_measure(Utils::to_local::<NativeContext, _, v8_context::Context>(*current)) {
                to_measure.push_back_copy(*current);
            }
        }
        self.memory_measurement.enqueue_request(unique_ptr::new_move(delegate.p()), execution, to_measure.p())
    }

    pub unsafe fn create_default_measure_memory_delegate(
        &self,
        context: Local<v8_context::Context>,
        promise: Local<PromiseResolver>,
        mode: MeasureMemoryMode,
    ) -> unique_ptr<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>> {
        MemoryMeasurement::default_delegate(self.isolate.cast(), context, promise, mode)
    }

    // ===========================================================================
    // Code statistics.
    // ==========================================================
    // ===========================================================================

    /// Collect code (Code and BytecodeArray objects) statistics.
    pub unsafe fn collect_code_statistics(&self) {
        rt::object!(
            safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                self.isolate(),
                GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
            )
        );
        self.make_heap_iterable(CompleteSweepingReason::CollectCodeStatistics);
        CodeStatistics::reset_code_and_metadata_statistics(self.isolate());
        // We do not look for code in new space, or map space.  If code
        // somehow ends up in those spaces, we would miss it here.
        CodeStatistics::collect_code_statistics(self.code_space.cast(), self.isolate());
        CodeStatistics::collect_code_statistics(self.old_space.cast(), self.isolate());
        CodeStatistics::collect_code_statistics_old_large_object_space(self.code_lo_space.cast(), self.isolate());
        CodeStatistics::collect_code_statistics(self.trusted_space.cast(), self.isolate());
        CodeStatistics::collect_code_statistics_old_large_object_space(self.trusted_lo_space.cast(), self.isolate());
    }

    pub unsafe fn contains(&self, value: TaggedHeapObject) -> bool {
        if HeapLayout::in_read_only_space(value) {
            return false;
        }
        if HeapLayout::in_writable_shared_space(value) && !self.isolate().is_shared_space_isolate() {
            return false;
        }
        check!(self.has_been_set_up(), c"HasBeenSetUp()");
        // Must be somewhere on the heap.
        check!(
            !self.memory_allocator().is_outside_allocated_space(value.address()),
            c"!memory_allocator()->IsOutsideAllocatedSpace(value.address())"
        );
        let space =
            MemoryChunk::from_heap_object_heap_object(value).metadata_with_isolate_mut(self.isolate()).owner_identity();
        match space {
            AllocationSpace::NEW_SPACE => self.new_space.contains(value),
            AllocationSpace::OLD_SPACE => self.old_space.contains(TaggedObject::from_tagged_impl(value.base)),
            AllocationSpace::CODE_SPACE => self.code_space.contains(TaggedObject::from_tagged_impl(value.base)),
            AllocationSpace::SHARED_SPACE => self.shared_space.contains(TaggedObject::from_tagged_impl(value.base)),
            AllocationSpace::TRUSTED_SPACE => self.trusted_space.contains(TaggedObject::from_tagged_impl(value.base)),
            AllocationSpace::SHARED_TRUSTED_SPACE => {
                self.shared_trusted_space.contains(TaggedObject::from_tagged_impl(value.base))
            }
            AllocationSpace::LO_SPACE => self.lo_space.contains(value),
            AllocationSpace::CODE_LO_SPACE => self.code_lo_space.contains(value),
            AllocationSpace::NEW_LO_SPACE => self.new_lo_space.contains(value),
            AllocationSpace::SHARED_LO_SPACE => self.shared_lo_space.contains(value),
            AllocationSpace::SHARED_TRUSTED_LO_SPACE => self.shared_trusted_lo_space.contains(value),
            AllocationSpace::TRUSTED_LO_SPACE => self.trusted_lo_space.contains(value),
            AllocationSpace::RO_SPACE => unreachable!(),
        }
    }

    pub unsafe fn contains_code(&self, value: TaggedHeapObject) -> bool {
        // TODO(v8:11880): support external code space.
        if self
            .memory_allocator()
            .is_outside_allocated_space_with_executable(value.address(), Executability::EXECUTABLE)
        {
            return false;
        }
        self.has_been_set_up()
            && (self.code_space.contains(TaggedObject::from_tagged_impl(value.base))
                || self.code_lo_space.contains(value))
    }

    pub unsafe fn shared_heap_contains(&self, value: TaggedHeapObject) -> bool {
        if !self.shared_allocation_space.is_null() {
            if self.shared_allocation_space.contains(TaggedObject::from_tagged_impl(value.base)) {
                return true;
            }
            if self.shared_lo_allocation_space.contains(value) {
                return true;
            }
            if self.shared_trusted_allocation_space.contains(TaggedObject::from_tagged_impl(value.base)) {
                return true;
            }
            if self.shared_trusted_lo_allocation_space.contains(value) {
                return true;
            }
        }
        false
    }

    pub unsafe fn must_be_in_shared_old_space(&self, value: TaggedHeapObject) -> bool {
        if self.isolate().owns_string_tables() {
            return false;
        }
        if ReadOnlyHeap::contains_heap_object(value) {
            return false;
        }
        if HeapLayout::in_young_generation_heap_object(value) {
            return false;
        }
        if is_external_string_heap_object(value) {
            return false;
        }
        if is_internalized_string_heap_object(value) {
            return true;
        }
        false
    }

    pub unsafe fn in_space(&self, value: TaggedHeapObject, space: AllocationSpace) -> bool {
        if self.memory_allocator().is_outside_allocated_space_with_executable(
            value.address(),
            if is_any_code_space(space) { Executability::EXECUTABLE } else { Executability::NOT_EXECUTABLE },
        ) {
            return false;
        }
        if !self.has_been_set_up() {
            return false;
        }
        match space {
            AllocationSpace::NEW_SPACE => self.new_space.contains(value),
            AllocationSpace::OLD_SPACE => self.old_space.contains(TaggedObject::from_tagged_impl(value.base)),
            AllocationSpace::CODE_SPACE => self.code_space.contains(TaggedObject::from_tagged_impl(value.base)),
            AllocationSpace::SHARED_SPACE => self.shared_space.contains(TaggedObject::from_tagged_impl(value.base)),
            AllocationSpace::TRUSTED_SPACE => self.trusted_space.contains(TaggedObject::from_tagged_impl(value.base)),
            AllocationSpace::SHARED_TRUSTED_SPACE => {
                self.shared_trusted_space.contains(TaggedObject::from_tagged_impl(value.base))
            }
            AllocationSpace::LO_SPACE => self.lo_space.contains(value),
            AllocationSpace::CODE_LO_SPACE => self.code_lo_space.contains(value),
            AllocationSpace::NEW_LO_SPACE => self.new_lo_space.contains(value),
            AllocationSpace::SHARED_LO_SPACE => self.shared_lo_space.contains(value),
            AllocationSpace::SHARED_TRUSTED_LO_SPACE => self.shared_trusted_lo_space.contains(value),
            AllocationSpace::TRUSTED_LO_SPACE => self.trusted_lo_space.contains(value),
            AllocationSpace::RO_SPACE => ReadOnlyHeap::contains_heap_object(value),
        }
    }

    pub unsafe fn in_space_slow(&self, addr: usize, space: AllocationSpace) -> bool {
        if self.memory_allocator().is_outside_allocated_space_with_executable(
            addr,
            if is_any_code_space(space) { Executability::EXECUTABLE } else { Executability::NOT_EXECUTABLE },
        ) {
            return false;
        }
        if !self.has_been_set_up() {
            return false;
        }
        match space {
            AllocationSpace::NEW_SPACE => self.new_space.contains_slow(addr),
            AllocationSpace::OLD_SPACE => self.old_space.contains_slow(addr),
            AllocationSpace::CODE_SPACE => self.code_space.contains_slow(addr),
            AllocationSpace::SHARED_SPACE => self.shared_space.contains_slow(addr),
            AllocationSpace::TRUSTED_SPACE => self.trusted_space.contains_slow(addr),
            AllocationSpace::SHARED_TRUSTED_SPACE => self.shared_trusted_space.contains_slow(addr),
            AllocationSpace::LO_SPACE => self.lo_space.contains_slow(addr),
            AllocationSpace::CODE_LO_SPACE => self.code_lo_space.contains_slow(addr),
            AllocationSpace::NEW_LO_SPACE => self.new_lo_space.contains_slow(addr),
            AllocationSpace::SHARED_LO_SPACE => self.shared_lo_space.contains_slow(addr),
            AllocationSpace::SHARED_TRUSTED_LO_SPACE => self.shared_trusted_lo_space.contains_slow(addr),
            AllocationSpace::TRUSTED_LO_SPACE => self.trusted_lo_space.contains_slow(addr),
            AllocationSpace::RO_SPACE => self.read_only_space.contains_slow(addr),
        }
    }

    pub unsafe fn can_reference_heap_object(&self, obj: TaggedHeapObject) -> bool {
        let chunk = MemoryChunk::from_heap_object_heap_object(obj);
        // Objects in read-only space are allowed to be used in any isolate.
        if chunk.in_read_only_space() {
            return true;
        }
        // `heap()` below is not necessarily `this` as the object may be on a shared
        // page.
        let metadata = chunk.metadata_with_isolate_mut(self.isolate());
        let obj_heap = metadata.heap();
        let expected_heap: Ptr<Self> =
            if metadata.is_writable_shared() { self.isolate().shared_space_isolate().heap_mut() } else { self.p() };
        obj_heap == expected_heap
    }

    /// Iterates over weak string tables.
    pub unsafe fn iterate_weak_roots(&self, v: Ptr<RootVisitor>, options: EnumSet<SkipRoot>) {
        // DCHECK(!options.contains(SkipRoot::Weak));
        if !options.contains(SkipRoot::Unserializable) {
            // Isolate::topmost_script_having_context_address is treated weakly.
            v.dyn_visit_root_pointer(
                Root::WeakRoots,
                Ptr::null(),
                FullObjectSlot::with_object(self.isolate().topmost_script_having_context_address().base.base.p()),
            );
            // enqueue_microtask cache: weak so the GC can clear it if the
            // NativeContext becomes unreachable.
            v.dyn_visit_root_pointer(
                Root::WeakRoots,
                Ptr::null(),
                FullObjectSlot::with_ptr(self.isolate().current_microtask_native_context_address()),
            );
        }
        if !options.contains(SkipRoot::OldGeneration)
            && !options.contains(SkipRoot::Unserializable)
            && self.isolate().owns_string_tables()
        {
            // Do not visit for the following reasons.
            // - Serialization, since the string table is custom serialized.
            // - If we are skipping old generation, since all internalized strings
            //   are in old space.
            // - If the string table is shared and this is not the shared heap,
            //   since all internalized strings are in the shared heap.
            self.isolate().string_table().iterate_elements(v);
        }
        v.dyn_synchronize(SyncTag::StringTable);
        if !options.contains(SkipRoot::ExternalStringTable) && !options.contains(SkipRoot::Unserializable) {
            // Scavenge collections have special processing for this.
            // Do not visit for serialization, since the external string table will
            // be populated from scratch upon deserialization.
            self.external_string_table.iterate(v);
        }
        v.dyn_synchronize(SyncTag::ExternalStringsTable);
    }

    /// Iterates over entries in the smi roots list.  Only interesting to the
    /// serializer/deserializer, since GC does not care about smis.
    pub unsafe fn iterate_smi_roots(&self, v: Ptr<RootVisitor>) {
        // Acquire execution access since we are going to read stack limit values.
        let _access = rt::scoped(ExecutionAccess::new(self.isolate()));
        v.visit_root_pointers(
            Root::SmiRootList,
            Ptr::null(),
            self.roots_table().smi_roots_begin(),
            self.roots_table().smi_roots_end(),
        );
        v.dyn_synchronize(SyncTag::SmiRootList);
    }
}

impl ClearStaleLeftTrimmedPointerVisitor {
    #[inline]
    pub unsafe fn clear_left_trimmed_or_forward(&self, root: Root, description: Ptr<i8>, p: FullObjectSlot) {
        if !is_heap_object(p.deref()) {
            return;
        }
        if self.is_left_trimmed(p) {
            // Overwrite stale slots with decompressed Smi 0 (the upper 32-bit point
            // into the cage). This ensures we remain in the sandbox for stores like
            // `base + index * 8`. If base would be 0 here, we could write to an address
            // outside the sandbox (address 0 to 32GB). If base is the
            // cage base instead, the store can't escape the 1 TB sandbox.
            p.store(TaggedObject::with_usize(V8HeapCompressionScheme::decompress_tagged(Smi::zero().ptr() as u32)));
        } else {
            self.visitor.dyn_visit_root_pointer(root, description, p);
        }
    }
}

pub unsafe fn is_interesting_object_start(map_word: MapWord) -> bool {
    // Scavenge tasks may run concurrently to this function and therefore
    // could introduce forwarding pointers at any moment. This is the reason
    // why we pass the Map from the MapWord to
    // InstanceTypeChecker::is_free_space_or_filler.
    map_word.is_forwarding_address() || !is_free_space_or_filler(map_word.to_map())
}

impl ClearStaleLeftTrimmedPointerVisitor {
    #[inline]
    pub unsafe fn is_left_trimmed(&self, p: FullObjectSlot) -> bool {
        let mut current = TaggedHeapObject::new();
        if !try_cast::<
            HeapObject,
            Object,
            _,
            _,
            CastTraitsImpl<HeapObject>,
            CastTraitsHeapObject,
            (),
            _,
            CastTraitsHeapObject,
            (),
            _,
            _,
            _,
            _,
        >(p.deref(), current.p())
        {
            return false;
        }
        if is_inaccessible(current) {
            return false;
        }
        // Using MapWord instead of `current` directly defends against concurrent
        // Scavenge tasks installing forward pointers on `current`.
        let map_word = current.map_word(RELAXED_LOAD);
        if !is_interesting_object_start(map_word) { true } else { false }
    }

    pub unsafe fn construct(&self, heap: Ptr<Heap>, visitor: Ptr<RootVisitor>) {
        *self.p().cast::<RootVisitor>().m() = RootVisitor::new();
        self.m().vptr = Ptr::new(rt::table!(CLEAR_STALE_LEFT_TRIMMED_POINTER_VISITOR_VTABLE));
        self.m().heap = heap;
        self.m().visitor = visitor;
        self.m().cage_base = PtrComprCageBase::from_isolate(heap.isolate());
    }

    pub unsafe fn visit_root_pointer(&self, root: Root, description: Ptr<i8>, p: FullObjectSlot) {
        self.clear_left_trimmed_or_forward(root, description, p);
    }

    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let p = start;
        while p.lt(end.base) {
            self.clear_left_trimmed_or_forward(root, description, p);
            p.inc::<{ SLOT_DATA_SIZE_USIZE }>();
        }
    }

    pub unsafe fn visit_running_code(&self, code_slot: FullObjectSlot, istream_or_smi_zero_slot: FullObjectSlot) {
        // Directly forward to actual visitor here. Code objects and instruction
        // stream will not be left-trimmed.
        rt::dcheck!(!self.is_left_trimmed(code_slot));
        rt::dcheck!(!self.is_left_trimmed(istream_or_smi_zero_slot));
        self.visitor.dyn_visit_running_code(code_slot, istream_or_smi_zero_slot);
    }
}

impl Heap {
    // None of these methods iterate over the read-only roots. To do this use
    // ReadOnlyRoots::iterate. Read-only root iteration is not necessary for
    // garbage collection and is usually only performed as part of
    // (de)serialization or heap verification.

    /// Iterates over the strong roots and the weak roots.
    pub unsafe fn iterate_roots(&self, v: Ptr<RootVisitor>, options: EnumSet<SkipRoot>, roots_mode: IterateRootsMode) {
        v.visit_root_pointers(
            Root::StrongRootList,
            Ptr::null(),
            self.roots_table().strong_roots_begin(),
            self.roots_table().strong_roots_end(),
        );
        v.dyn_synchronize(SyncTag::StrongRootList);
        self.isolate.bootstrapper().iterate(v);
        v.dyn_synchronize(SyncTag::Bootstrapper);
        Relocatable::iterate_isolate(self.isolate, v);
        v.dyn_synchronize(SyncTag::Relocatable);
        self.isolate.debug().iterate(v);
        v.dyn_synchronize(SyncTag::Debug);
        self.isolate.compilation_cache().iterate(v);
        v.dyn_synchronize(SyncTag::CompilationCache);
        let first_builtin = TaggedObject::with_usize(*self.isolate.builtin_table().add(0));
        // Prior to ReadOnlyPromotion, builtins may be on the mutable heap.
        let skip_iterate_builtins = options.contains(SkipRoot::OldGeneration)
            || (Builtins::kCodeObjectsAreInROSpace
                && options.contains(SkipRoot::ReadOnlyBuiltins)
                && is_heap_object(first_builtin)
                && HeapLayout::in_read_only_space(cast::<HeapObject, Object, _, _>(first_builtin)));
        if !skip_iterate_builtins {
            self.iterate_builtins(v);
            v.dyn_synchronize(SyncTag::Builtins);
        }
        // Iterate over pointers being held by inactive threads.
        self.isolate.thread_manager().iterate(v);
        v.dyn_synchronize(SyncTag::ThreadManager);
        // Visitors in this block only run when not serializing. These include:
        //
        // - Thread-local and stack.
        // - Handles.
        // - Microtasks.
        // - The startup object cache.
        //
        // When creating real startup snapshot, these areas are expected to be empty.
        // It is also possible to create a snapshot of a *running* isolate for testing
        // purposes. In this case, these areas are likely not empty and will simply be
        // skipped.
        //
        // The general guideline for adding visitors to this section vs. adding them
        // above is that non-transient heap state is always visited, transient heap
        // state is visited only when not serializing.
        if !options.contains(SkipRoot::Unserializable) {
            if !options.contains(SkipRoot::TracedHandles) {
                // Young GCs always skip traced handles and visit them manually.
                // DCHECK(!options.contains(SkipRoot::OldGeneration));
                self.isolate.traced_handles().iterate(v);
            }
            if !options.contains(SkipRoot::GlobalHandles) {
                // Young GCs always skip global handles and visit them manually.
                // DCHECK(!options.contains(SkipRoot::OldGeneration));
                if options.contains(SkipRoot::Weak) {
                    self.isolate.global_handles().iterate_strong_roots(v);
                } else {
                    self.isolate.global_handles().iterate_all_roots(v);
                }
            }
            v.dyn_synchronize(SyncTag::GlobalHandles);
            if !options.contains(SkipRoot::Stack) {
                rt::local!(left_trim_visitor = ClearStaleLeftTrimmedPointerVisitor::construct(self.p(), v));
                self.iterate_stack_roots(left_trim_visitor.cast());
                if !options.contains(SkipRoot::ConservativeStack) {
                    self.iterate_conservative_stack_roots(v, roots_mode);
                }
                v.dyn_synchronize(SyncTag::StackRoots);
            }
            // Iterate over main thread handles in handle scopes.
            if !options.contains(SkipRoot::MainThreadHandles) {
                // Clear main thread handles with stale references to left-trimmed
                // objects. The GC would crash on such stale references.
                rt::local!(left_trim_visitor = ClearStaleLeftTrimmedPointerVisitor::construct(self.p(), v));
                self.isolate.handle_scope_implementer().iterate(left_trim_visitor.cast());
            }
            // Iterate local handles for all local heaps.
            self.safepoint.iterate(v);
            // Iterates all persistent handles.
            self.isolate.persistent_handles_list().iterate(v, self.isolate);
            v.dyn_synchronize(SyncTag::HandleScope);
            if options.contains(SkipRoot::OldGeneration) {
                self.isolate.eternal_handles().iterate_young_roots(v);
            } else {
                self.isolate.eternal_handles().iterate_all_roots(v);
            }
            v.dyn_synchronize(SyncTag::EternalHandles);
            // Iterate over pending Microtasks stored in MicrotaskQueues.
            let range = self.isolate.microtask_queues();
            for weak_ptr in rt::each(range.begin().__i, range.end().__i) {
                if weak_ptr.to_bool() {
                    weak_ptr.iterate_microtasks(v);
                }
            }
            v.dyn_synchronize(SyncTag::MicroTasks);
            // Iterate over other strong roots (currently only identity maps and
            // deoptimization entries).
            let mut current = self.strong_roots_head;
            while !current.is_null() {
                v.visit_root_pointers(Root::StrongRoots, current.label, current.start, current.end);
                current = current.next;
            }
            v.dyn_synchronize(SyncTag::StrongRoots);
            for provider in
                rt::values(self.global_gc_roots_providers.begin_mut(), self.global_gc_roots_providers.end_mut())
            {
                provider.iterate(v);
            }
            v.dyn_synchronize(SyncTag::StrongRoots);
            // Iterate over the startup and shared heap object caches unless
            // serializing or deserializing.
            SerializerDeserializer::iterate_startup_object_cache(self.isolate, v);
            v.dyn_synchronize(SyncTag::StartupObjectCache);
            // Iterate over shared heap object cache when the isolate owns this data
            // structure. Isolates which own the shared heap object cache are:
            //   * All isolates when not using --shared-string-table.
            //   * Shared space/main isolate with --shared-string-table.
            //
            // Isolates which do not own the shared heap object cache should not iterate
            // it.
            if self.isolate.owns_string_tables() {
                SerializerDeserializer::iterate_shared_heap_object_cache(self.isolate, v);
                v.dyn_synchronize(SyncTag::SharedHeapObjectCache);
            }
        }
        if !options.contains(SkipRoot::Weak) {
            self.iterate_weak_roots(v, options);
        }
    }

    pub unsafe fn iterate_roots_including_clients(&self, v: Ptr<RootVisitor>, options: EnumSet<SkipRoot>) {
        self.iterate_roots(v, options, IterateRootsMode::MainIsolate);
        if self.isolate().is_shared_space_isolate() {
            let mut client_root_visitor = ClientRootVisitor::new(v);
            self.isolate().global_safepoint().iterate_client_isolates({
                let v = client_root_visitor.p();
                move |client: Ptr<Isolate>| {
                    client.heap_mut().iterate_roots(v.cast(), options, IterateRootsMode::ClientIsolate);
                }
            });
        }
    }

    pub unsafe fn iterate_builtins(&self, v: Ptr<RootVisitor>) {
        let builtins = self.isolate().builtins();
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            let name = Builtins::name(builtin);
            v.dyn_visit_root_pointer(Root::Builtins, name, builtins.builtin_slot(builtin));
            inc(builtin.p());
        }
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLastTier0 {
            v.dyn_visit_root_pointer(Root::Builtins, Builtins::name(builtin), builtins.builtin_tier0_slot(builtin));
            inc(builtin.p());
        }
        // The entry table doesn't need to be updated since all builtins are embedded.
        const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
    }

    pub unsafe fn iterate_stack_roots(&self, v: Ptr<RootVisitor>) { self.isolate.iterate(v); }

    pub unsafe fn iterate_conservative_stack_roots(
        &self,
        root_visitor: Ptr<RootVisitor>,
        roots_mode: IterateRootsMode,
    ) {
        let stack_scan_mode = self.conservative_stack_scanning_mode_for_major_gc();
        if matches!(stack_scan_mode, StackScanMode::None) || !self.is_gc_with_stack() {
            return;
        }
        // In case of a shared GC, we're interested in the main isolate for CSS.
        let main_isolate: Ptr<Isolate> = if matches!(roots_mode, IterateRootsMode::ClientIsolate) {
            self.isolate().shared_space_isolate()
        } else {
            self.isolate()
        };
        let mut stack_visitor = ConservativeStackVisitor::new(main_isolate, root_visitor);
        self.iterate_conservative_stack_roots_stack_visitor(stack_visitor.base.base.p(), stack_scan_mode);
    }

    pub unsafe fn iterate_conservative_stack_roots_stack_visitor(
        &self,
        stack_visitor: Ptr<StackVisitor>,
        stack_scan_mode: StackScanMode,
    ) {
        rt::dcheck!(self.is_gc_with_stack());
        rt::dcheck!(!matches!(stack_scan_mode, StackScanMode::None));
        if matches!(stack_scan_mode, StackScanMode::Selective) {
            rt::dcheck!(self.is_gc_with_main_thread_stack());
            // DCHECK(selective_stack_scan_start_address.has_value());
            self.stack_mut().iterate_pointers_from_address_until_marker(
                stack_visitor,
                *self.selective_stack_scan_start_address.value_mut(),
            );
            return;
        }
        rt::dcheck!(matches!(stack_scan_mode, StackScanMode::Full));
        if self.is_gc_with_main_thread_stack() {
            self.stack_mut().iterate_pointers_until_marker(stack_visitor);
        }
        self.stack_mut().iterate_background_stacks(stack_visitor);
    }

    pub unsafe fn iterate_roots_for_precise_pinning(&self, visitor: Ptr<RootVisitor>) {
        self.iterate_stack_roots(visitor);
        self.isolate().handle_scope_implementer().iterate(visitor);
    }

    pub unsafe fn heap_limit_multiplier(physical_memory: usize) -> usize {
        // The heap limit needs to be computed based on the system pointer size
        // because we want a pointer-compressed heap to have larger limit than
        // an ordinary 32-bit which that is constrained by 2GB virtual address space.
        (SYSTEM_POINTER_SIZE / 4) as usize
    }

    pub unsafe fn default_initial_old_generation_size(physical_memory: usize) -> usize {
        ((256 * MB) as usize).wrapping_mul(Self::heap_limit_multiplier(physical_memory))
    }

    pub unsafe fn default_min_semi_space_size() -> usize {
        round_up_value_i32(512 * KB, NormalPage::PAGE_SIZE as isize) as usize
    }

    pub unsafe fn default_max_semi_space_size(physical_memory: usize) -> usize {
        if V8_FLAGS.minor_ms.to_value() {
            return round_up_usize(MINOR_MS_MAX_CAPACITY, NormalPage::PAGE_SIZE as isize);
        }
        // Compute default max semi space size for Scavenger.
        let max_semi_space_size = SCAVENGER_DEFAULT_MAX_CAPACITY;
        round_up_usize(max_semi_space_size, NormalPage::PAGE_SIZE as isize)
    }
}

pub const MINOR_MS_MAX_CAPACITY: usize = (72 * MB) as usize;

/// Compute default max semi space size for Scavenger.
pub const SCAVENGER_DEFAULT_MAX_CAPACITY: usize = (32 * MB) as usize;

impl Heap {
    pub unsafe fn heap_size_to_semi_space_ratio(physical_memory: usize) -> usize {
        // The ratio is determined so that we hit default_max_semi_space_size()
        // at about `heap_size = 256MB`, which corresponds to
        // `physical_memory = 1GB`.
        if V8_FLAGS.minor_ms.to_value() {
            // default_max_semi_space_size() = 72MB would give a ratio of 3.55
            return 4;
        }
        // default_max_semi_space_size() = 32MB
        32
    }

    // ===========================================================================
    // Initialization. ===========================================================
    // ===========================================================================

    pub unsafe fn configure_heap(&self, constraints: Ptr<ResourceConstraints>, cpp_heap: Ptr<v8_cppgc::CppHeap>) {
        check!(!self.configured, c"!configured_");
        self.m().physical_memory = constraints.physical_memory_size_in_bytes();
        // Initialize max_semi_space_size.
        self.m().max_semi_space_size = Self::default_max_semi_space_size(constraints.physical_memory_size_in_bytes());
        if constraints.max_young_generation_size_in_bytes() > 0 {
            self.m().max_semi_space_size =
                Self::semi_space_size_from_young_generation_size(constraints.max_young_generation_size_in_bytes());
        }
        if V8_FLAGS.max_semi_space_size.to_value() > 0 {
            self.m().max_semi_space_size = V8_FLAGS.max_semi_space_size.to_value().wrapping_mul(MB as usize);
        } else if V8_FLAGS.max_heap_size.to_value() > 0 {
            let max_heap_size = V8_FLAGS.max_heap_size.to_value().wrapping_mul(MB as usize);
            let mut young_generation_size: usize = 0;
            let mut old_generation_size: usize = 0;
            if V8_FLAGS.max_old_space_size.to_value() > 0 {
                old_generation_size = V8_FLAGS.max_old_space_size.to_value().wrapping_mul(MB as usize);
                young_generation_size = if max_heap_size > old_generation_size {
                    max_heap_size.wrapping_sub(old_generation_size)
                } else {
                    0
                };
            } else {
                Self::generation_sizes_from_heap_size(
                    constraints.physical_memory_size_in_bytes(),
                    max_heap_size,
                    young_generation_size.p(),
                    old_generation_size.p(),
                );
            }
            self.m().max_semi_space_size = Self::semi_space_size_from_young_generation_size(young_generation_size);
        }
        if V8_FLAGS.stress_compaction.to_value() {
            // This will cause more frequent GCs when stressing.
            self.m().max_semi_space_size = MB as usize;
        }
        if !V8_FLAGS.minor_ms.to_value() {
            // TODO(dinfuehr): Rounding to a power of 2 is technically no longer
            // needed but yields best performance on Pixel2.
            self.m().max_semi_space_size = bit_ceil(self.max_semi_space_size);
        }
        self.m().max_semi_space_size =
            *max(self.max_semi_space_size.p(), Ptr::to(&mut Self::default_min_semi_space_size()));
        self.m().max_semi_space_size = round_down_262144(self.max_semi_space_size);
        // Check that the semi space size doesn't exceed the max possible size of
        // the heap. In Scavenger, 2 semi space are needed so semi space should not
        // exceed half the max heap size.
        let max_possible_semi_space_size =
            MAX_POSSIBLE_HEAP_SIZE / if V8_FLAGS.minor_ms.to_value() { 1i32 } else { 2i32 } as usize;
        self.m().max_semi_space_size = self.max_semi_space_size.min(max_possible_semi_space_size);
        if !(V8_FLAGS.max_heap_size.to_value() == 0
            || V8_FLAGS.max_semi_space_size.to_value() == 0
            || V8_FLAGS.max_old_space_size.to_value() == 0)
        {
            fatal_no_security_impact(
                c"v8_flags.max_heap_size == 0 || v8_flags.max_semi_space_size == 0 || v8_flags.max_old_space_size == 0"
                    .p(),
                rt::va!(),
            );
        }
        // Initialize min_semispace_size.
        self.m().min_semi_space_size = Self::default_min_semi_space_size();
        if !V8_FLAGS.optimize_for_size.to_value() {
            // Start with at least 1*MB semi-space on machines with a lot of memory.
            self.m().min_semi_space_size = self.min_semi_space_size.max((1 * MB) as usize);
        }
        rt::dcheck!(self.min_semi_space_size >= Self::default_min_semi_space_size());
        if V8_FLAGS.min_semi_space_size.to_value() > 0 {
            self.m().min_semi_space_size = V8_FLAGS.min_semi_space_size.to_value().wrapping_mul(MB as usize);
        }
        self.m().min_semi_space_size = self.min_semi_space_size.min(self.max_semi_space_size);
        self.m().min_semi_space_size = round_down_262144(self.min_semi_space_size);
        // Initialize initial_semispace_size.
        self.m().initial_semispace_size = self.min_semi_space_size;
        if constraints.initial_young_generation_size_in_bytes() > 0 {
            self.m().initial_semispace_size =
                Self::semi_space_size_from_young_generation_size(constraints.initial_young_generation_size_in_bytes());
        }
        if V8_FLAGS.initial_heap_size.to_value() > 0 {
            let mut young_generation: usize = 0;
            let mut old_generation: usize = 0;
            Self::generation_sizes_from_heap_size(
                constraints.physical_memory_size_in_bytes(),
                V8_FLAGS.initial_heap_size.to_value().wrapping_mul(MB as usize),
                young_generation.p(),
                old_generation.p(),
            );
            self.m().initial_semispace_size = Self::semi_space_size_from_young_generation_size(young_generation);
        }
        self.m().initial_semispace_size = self.initial_semispace_size.min(self.max_semi_space_size);
        self.m().initial_semispace_size = self.initial_semispace_size.max(self.min_semi_space_size);
        self.m().initial_semispace_size = round_down_262144(self.initial_semispace_size);
        rt::dcheck!(self.min_semi_space_size <= self.initial_semispace_size);
        rt::dcheck!(self.initial_semispace_size <= self.max_semi_space_size);
        if V8_FLAGS.lazy_new_space_shrinking.to_value() {
            self.m().initial_semispace_size = self.max_semi_space_size;
        }
        // Initialize max_old_generation_size and max_global_memory.
        let mut max_old_generation_size: usize = 700 * (SYSTEM_POINTER_SIZE / 4) as usize * MB as usize;
        if constraints.max_old_generation_size_in_bytes() > 0 {
            max_old_generation_size = constraints.max_old_generation_size_in_bytes();
        }
        if V8_FLAGS.max_old_space_size.to_value() > 0 {
            max_old_generation_size = V8_FLAGS.max_old_space_size.to_value().wrapping_mul(MB as usize);
        } else if V8_FLAGS.max_heap_size.to_value() > 0 {
            let max_heap_size = V8_FLAGS.max_heap_size.to_value().wrapping_mul(MB as usize);
            let mut young_generation_size = Self::young_generation_size_from_semi_space_size(self.max_semi_space_size);
            max_old_generation_size = if max_heap_size > young_generation_size {
                max_heap_size.wrapping_sub(young_generation_size)
            } else {
                0
            };
        }
        max_old_generation_size = *clamp(
            max_old_generation_size.p(),
            Ptr::to(&mut Self::min_old_generation_size()),
            ALLOCATOR_LIMIT_ON_MAX_OLD_GENERATION_SIZE_STATIC.p(),
        );
        max_old_generation_size = round_down_262144(max_old_generation_size);
        // Initialize initial_old_space_size.
        let mut initial_old_generation_size: optional_2<usize> = 'at_once: {
            if V8_FLAGS.initial_old_space_size.to_value() > 0 {
                break 'at_once optional_2::from_value(
                    V8_FLAGS.initial_old_space_size.to_value().wrapping_mul(MB as usize),
                );
            }
            if V8_FLAGS.initial_heap_size.to_value() > 0 {
                let initial_heap_size = V8_FLAGS.initial_heap_size.to_value().wrapping_mul(MB as usize);
                let mut young_generation_size =
                    Self::young_generation_size_from_semi_space_size(self.initial_semispace_size);
                break 'at_once optional_2::<usize>::from_value(if initial_heap_size > young_generation_size {
                    initial_heap_size.wrapping_sub(young_generation_size)
                } else {
                    0
                });
            }
            optional_2::<usize>::from_nullopt_t(NULLOPT)
        };
        if initial_old_generation_size.has_value() {
            self.m().initial_size_overwritten = true;
        } else if V8_FLAGS.preconfigured_old_space_size.to_value() > 0 {
            self.m().initial_size_overwritten = true;
            initial_old_generation_size =
                optional_2::from_value(V8_FLAGS.preconfigured_old_space_size.to_value().wrapping_mul(MB as usize));
            self.m().preconfigured_old_generation_size = true;
        } else {
            initial_old_generation_size = optional_2::from_value(Self::default_initial_old_generation_size(
                constraints.physical_memory_size_in_bytes(),
            ));
            if constraints.initial_old_generation_size_in_bytes() > 0 {
                initial_old_generation_size =
                    optional_2::from_value(constraints.initial_old_generation_size_in_bytes());
            }
        }
        initial_old_generation_size =
            optional_2::from_value_2((*initial_old_generation_size.deref_mut()).min(max_old_generation_size / 2));
        initial_old_generation_size =
            optional_2::from_value(round_down_262144(*initial_old_generation_size.deref_mut()));
        self.limits.reset_ptr({
            let p = rt::operator_new(size_of::<HeapLimits>()).cast::<HeapLimits>();
            p.construct(self.p(), constraints, max_old_generation_size, *initial_old_generation_size.deref_mut());
            p
        });
        if self.initial_size_overwritten && !self.preconfigured_old_generation_size {
            // If the embedder pre-configures the initial old generation size,
            // then allow V8 to skip full GCs below that threshold.
            self.limits().set_minimum_sizes(
                *initial_old_generation_size.deref_mut(),
                constraints.physical_memory_size_in_bytes(),
            );
        }
        // We rely on being able to allocate new arrays in paged spaces.
        // DCHECK(MAX_REGULAR_HEAP_OBJECT_SIZE >= (JSArray::HEADER_SIZE +
        //     FixedArray::SizeFor(JSArray::INITIAL_MAX_FAST_ELEMENT_ARRAY)));
        self.m().code_range_size = constraints.code_range_size_in_bytes();
        self.heap_profiler.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_heap_profiler(self.p())).0));
        self.attach_cpp_heap(cpp_heap);
        self.owning_cpp_heap.reset::<(), (), (), ()>(CppHeap::from(cpp_heap));
        let stack_start_marker = CppHeap::from(cpp_heap).stack_start_marker();
        if stack_start_marker.to_bool() {
            self.m().stack_start_marker = stack_start_marker.arrow_mut().stack_start();
        }
        self.set_stack_start();
        self.m().configured = true;
    }
}

pub const MAX_POSSIBLE_HEAP_SIZE: usize = PTR_COMPR_CAGE_RESERVATION_SIZE;

impl Heap {
    pub unsafe fn add_to_ring_buffer(&self, string: Ptr<i8>) {
        let first_part: usize =
            rt::strlen(string).min((Self::TRACE_RING_BUFFER_SIZE as usize).wrapping_sub(self.ring_buffer_end));
        rt::memcpy(
            self.trace_ring_buffer.p().cast::<i8>().add(self.ring_buffer_end).cast::<rt::c_void>(),
            string.cast::<rt::c_void>(),
            first_part,
        );
        self.m().ring_buffer_end = self.ring_buffer_end.wrapping_add(first_part);
        if first_part < rt::strlen(string) {
            self.m().ring_buffer_full = true;
            let second_part: usize = rt::strlen(string).wrapping_sub(first_part);
            rt::memcpy(
                self.trace_ring_buffer.p().cast::<rt::c_void>(),
                string.add(first_part).cast::<rt::c_void>(),
                second_part,
            );
            self.m().ring_buffer_end = second_part;
        }
    }

    pub unsafe fn get_from_ring_buffer(&self, buffer: Ptr<i8>) {
        let mut copied: usize = 0;
        if self.ring_buffer_full {
            copied = (Self::TRACE_RING_BUFFER_SIZE as usize).wrapping_sub(self.ring_buffer_end);
            rt::memcpy(
                buffer.cast::<rt::c_void>(),
                self.trace_ring_buffer.p().cast::<i8>().add(self.ring_buffer_end).cast::<rt::c_void>(),
                copied,
            );
        }
        rt::memcpy(
            buffer.add(copied).cast::<rt::c_void>(),
            self.trace_ring_buffer.p().cast::<rt::c_void>(),
            self.ring_buffer_end,
        );
    }

    pub unsafe fn configure_heap_default(&self) {
        let constraints = ResourceConstraints::new();
        let cpp_heap = Ptr::to(
            &mut rt::scoped(v8_cppgc::CppHeap::create(
                V8::get_current_platform(),
                Ptr::to(
                    &mut rt::scoped(CppHeapCreateParams::new(Ptr::to(&mut rt::scoped(VectorCustomSpaceBase::new()).0)))
                        .0,
                ),
            ))
            .0,
        )
        .release();
        self.configure_heap(constraints.p(), cpp_heap);
    }
}

pub unsafe fn record_stats_for_cage(cage: Ptr<VirtualMemoryCage>, stats: Ptr<CageStats>) {
    stats.m().start = HexAddress::new(cage.base());
    stats.m().size = ByteSize::new(cage.size());
    let allocator_stats = cage.page_allocator().record_stats();
    stats.m().free_size = ByteSize::from_copy(allocator_stats.free_size);
    stats.m().largest_free_region = ByteSize::from_copy(allocator_stats.largest_free_region);
    stats.m().last_allocation_status = allocator_stats.allocation_status;
}

impl Heap {
    pub unsafe fn record_stats(&self, stats: Ptr<HeapStats>) {
        stats.m().start_marker = HeapStats::START_MARKER as isize;
        stats.m().end_marker = HeapStats::END_MARKER as isize;
        stats.m().ro_space_size = ByteSize::new(self.read_only_space.size());
        stats.m().ro_space_capacity = ByteSize::new(self.read_only_space.capacity());
        stats.m().new_space_size = ByteSize::new(self.new_space_size());
        stats.m().new_space_capacity = ByteSize::new(self.new_space_capacity());
        stats.m().old_space_size = ByteSize::new(self.old_space.size_of_objects());
        stats.m().old_space_capacity = ByteSize::new(self.old_space.capacity());
        stats.m().code_space_size = ByteSize::new(self.code_space.size_of_objects());
        stats.m().code_space_capacity = ByteSize::new(self.code_space.capacity());
        stats.m().map_space_size = ByteSize::new(0);
        stats.m().map_space_capacity = ByteSize::new(0);
        stats.m().lo_space_size = ByteSize::new(self.lo_space.size());
        stats.m().code_lo_space_size = ByteSize::new(self.code_lo_space.size());
        self.isolate.global_handles().record_stats(stats);
        let memory_allocator_size = self.memory_allocator_mut().size();
        stats.m().memory_allocator_size = ByteSize::from_copy(memory_allocator_size);
        stats.m().memory_allocator_capacity =
            ByteSize::new(memory_allocator_size.wrapping_add(self.memory_allocator_mut().available()));
        stats.m().isolate_count = self.isolate.isolate_group().get_isolate_count();
        stats.m().native_context_count = self.number_of_native_contexts();
        stats.m().last_os_error = OS::get_last_error() as usize;
        let allocator_memory = self
            .isolate
            .allocator()
            .get_current_memory_usage()
            .wrapping_add(self.isolate.string_table().get_current_memory_usage());
        stats.m().malloced_memory = ByteSize::from_copy(allocator_memory);
        stats.m().is_main_isolate = self.isolate.isolate_group().main_isolate() == self.isolate;
        record_stats_for_cage(self.isolate.isolate_group().get_ptr_compr_cage(), stats.main_cage.p());
        record_stats_for_cage(self.isolate.isolate_group().get_trusted_ptr_compr_cage(), stats.trusted_cage.p());
        let code_cage = self.isolate.isolate_group().get_code_range();
        if !code_cage.is_null() {
            record_stats_for_cage(code_cage.cast(), stats.code_cage.p());
        }
        stats.m().malloced_memory = ByteSize::new(
            (*stats.malloced_memory.value_mut()).wrapping_add(get_wasm_engine().allocator().get_current_memory_usage()),
        );
        stats.m().malloced_peak_memory = ByteSize::new(self.isolate.allocator().get_max_memory_usage());
        self.get_from_ring_buffer(stats.last_few_messages.p().cast());
    }

    pub unsafe fn old_generation_size_of_objects(&self) -> usize {
        let mut total: usize = 0;
        if FlagValues::STICKY_MARK_BITS.to_value() {
            total = total.wrapping_add(self.sticky_space().old_objects_size());
        } else {
            total = total.wrapping_add(self.old_space().size_of_objects());
        }
        total = total.wrapping_add(self.lo_space().size_of_objects());
        total = total.wrapping_add(self.code_space().size_of_objects());
        total = total.wrapping_add(self.code_lo_space().size_of_objects());
        if !self.shared_space().is_null() {
            total = total.wrapping_add(self.shared_space().size_of_objects());
        }
        if !self.shared_lo_space().is_null() {
            total = total.wrapping_add(self.shared_lo_space().size_of_objects());
        }
        total = total.wrapping_add(self.trusted_space().size_of_objects());
        total = total.wrapping_add(self.trusted_lo_space().size_of_objects());
        total
    }

    pub unsafe fn report_stats_as_crash_keys(&self, heap_stats: Ptr<HeapStats>) {
        if !self.isolate().has_crash_key_string_callbacks() {
            return;
        }
        let isolate = self.isolate();
        let mut add_crash_key = OverloadReportStatsAsCrashKeysClosure::new(
            HeapReportStatsAsCrashKeysClosure { isolate },
            HeapReportStatsAsCrashKeysClosure_2 { isolate },
            HeapReportStatsAsCrashKeysClosure_3 { isolate },
            HeapReportStatsAsCrashKeysClosure_4 { isolate },
            HeapReportStatsAsCrashKeysClosure_5 { isolate },
            HeapReportStatsAsCrashKeysClosure_6 { isolate },
            HeapReportStatsAsCrashKeysClosure_7 { _empty: 0 },
        );
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_61 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_43 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.ro_space_size.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_59 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_18 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.ro_space_capacity.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_58 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_49 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.new_space_size.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_41 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_40 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.new_space_capacity.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_19 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_65 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.old_space_size.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_21 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_56 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.old_space_capacity.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_26 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_25 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.code_space_size.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_11 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_12 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.code_space_capacity.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_42 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_29 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.map_space_size.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_9 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_30 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.map_space_capacity.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_20 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_16 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.lo_space_size.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_52 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_13 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.code_lo_space_size.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_33 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_24 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.global_handle_count.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_17 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_10 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.weak_global_handle_count.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_51 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_35 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.pending_global_handle_count.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_38 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_28 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.near_death_global_handle_count.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_36 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_15 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.free_global_handle_count.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_45 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_37 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.memory_allocator_size.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_60 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_46 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.memory_allocator_capacity.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_23 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_32 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.malloced_memory.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_34 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_57 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.malloced_peak_memory.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_27 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_63 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.isolate_count.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_64 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_44 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.native_context_count.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_50 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_39 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.last_os_error.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_8 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_14 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.is_main_isolate.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_47 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_53 { add_crash_key: add_crash_key.p() },
        );
        visitor.call(heap_stats.main_cage.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_48 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_31 { add_crash_key: add_crash_key.p() },
        );
        visitor.call(heap_stats.trusted_cage.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_62 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_22 { add_crash_key: add_crash_key.p() },
        );
        visitor.call(heap_stats.code_cage.p());
        let visitor = Overload255::new(
            HeapReportStatsAsCrashKeysClosure_55 { add_crash_key: add_crash_key.p() },
            HeapReportStatsAsCrashKeysClosure_54 { add_crash_key: add_crash_key.p() },
        );
        visitor.base_closure_.call(heap_stats.last_few_messages.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure {
    pub isolate: Ptr<Isolate>,
}

impl HeapReportStatsAsCrashKeysClosure {
    #[inline]
    pub unsafe fn call(&self, name: Ptr<i8>, value: Ptr<ByteSize>) {
        let buffer_size: usize = 32;
        rt::local!(buffer, [i8; 32]);
        let bytes = *value.value();
        let len: usize = if bytes >= MB as usize {
            rt::snprintf(buffer.cast::<i8>(), buffer_size, c"%.2fMB".p(), rt::va!(bytes as f64 / MB as f64)) as usize
        } else if bytes >= KB as usize {
            rt::snprintf(buffer.cast::<i8>(), buffer_size, c"%.2fKB".p(), rt::va!(bytes as f64 / KB as f64)) as usize
        } else {
            rt::snprintf(buffer.cast::<i8>(), buffer_size, c"%zuB".p(), rt::va!(bytes)) as usize
        };
        self.isolate.add_crash_key_string(name, CrashKeySize::Size32, string_view::with_value(buffer.cast(), len));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_2 {
    pub isolate: Ptr<Isolate>,
}

impl HeapReportStatsAsCrashKeysClosure_2 {
    #[inline]
    pub unsafe fn call(&self, name: Ptr<i8>, value: usize) {
        let buffer_size: usize = 32;
        rt::local!(buffer, [i8; 32]);
        let len = rt::snprintf(buffer.cast::<i8>(), buffer_size, c"%zu".p(), rt::va!(value)) as usize;
        self.isolate.add_crash_key_string(name, CrashKeySize::Size32, string_view::with_value(buffer.cast(), len));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_3 {
    pub isolate: Ptr<Isolate>,
}

impl HeapReportStatsAsCrashKeysClosure_3 {
    #[inline]
    pub unsafe fn call(&self, name: Ptr<i8>, value: Ptr<HexAddress>) {
        let buffer_size: usize = 32;
        rt::local!(buffer, [i8; 32]);
        let len = rt::snprintf(buffer.cast::<i8>(), buffer_size, c"0x%zx".p(), rt::va!(*(*value).deref())) as usize;
        self.isolate.add_crash_key_string(name, CrashKeySize::Size32, string_view::with_value(buffer.cast(), len));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_4 {
    pub isolate: Ptr<Isolate>,
}

impl HeapReportStatsAsCrashKeysClosure_4 {
    #[inline]
    pub unsafe fn call(&self, name: Ptr<i8>, value: Ptr<[i8; 513]>) {
        let value_view = string_view::with_value(value.cast(), rt::strlen(value.cast::<i8>()));
        self.isolate.add_crash_key_string(name, CrashKeySize::Size1024, value_view);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_5 {
    pub isolate: Ptr<Isolate>,
}

impl HeapReportStatsAsCrashKeysClosure_5 {
    #[inline]
    pub unsafe fn call(&self, name: Ptr<i8>, value: bool) {
        self.isolate.add_crash_key_string(
            name,
            CrashKeySize::Size32,
            if value { string_view::of(c"true") } else { string_view::of(c"false") },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_6 {
    pub isolate: Ptr<Isolate>,
}

impl HeapReportStatsAsCrashKeysClosure_6 {
    #[inline]
    pub unsafe fn call(&self, name: Ptr<i8>, value: BoundedPageAllocatorAllocationStatus) {
        self.isolate.add_crash_key_string(
            name,
            CrashKeySize::Size64,
            string_view::from_value(bounded_page_allocator::to_string(value)),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_8 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_9 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_10 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_11 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_12 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_13 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_14 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_15 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_16 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_17 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_18 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_19 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_20 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_21 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_22 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_23 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_24 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_25 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_26 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_27 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_28 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_29 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_30 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_31 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_32 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_33 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_34 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_35 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_36 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_37 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_38 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_39 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_40 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_41 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_42 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_43 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_44 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_45 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_46 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_47 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_48 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_49 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_50 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_51 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_52 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_53 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_54 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_55 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_56 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_57 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_58 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_59 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_60 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_61 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_62 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_63 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_64 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_65 {
    pub add_crash_key: Ptr<OverloadReportStatsAsCrashKeysClosure>,
}

impl HeapReportStatsAsCrashKeysClosure_62 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<CageStats>) {
        self.add_crash_key.base_closure__.call(CRASH_KEY_CODE_CAGE_START.p().data(), value.start.p());
        HeapReportStatsAsCrashKeysClosure::call(
            &*self.add_crash_key,
            CRASH_KEY_CODE_CAGE_SIZE.p().data(),
            value.size.p(),
        );
        HeapReportStatsAsCrashKeysClosure::call(
            &*self.add_crash_key,
            CRASH_KEY_CODE_CAGE_FREE_SIZE.p().data(),
            value.free_size.p(),
        );
        HeapReportStatsAsCrashKeysClosure::call(
            &*self.add_crash_key,
            CRASH_KEY_CODE_CAGE_LARGEST_FREE_REGION.p().data(),
            value.largest_free_region.p(),
        );
        self.add_crash_key
            .base_closure_____
            .call(CRASH_KEY_CODE_CAGE_LAST_ALLOC_STATUS.p().data(), value.last_allocation_status);
    }
}

impl HeapReportStatsAsCrashKeysClosure_48 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<CageStats>) {
        self.add_crash_key.base_closure__.call(CRASH_KEY_TRUSTED_CAGE_START.p().data(), value.start.p());
        HeapReportStatsAsCrashKeysClosure::call(
            &*self.add_crash_key,
            CRASH_KEY_TRUSTED_CAGE_SIZE.p().data(),
            value.size.p(),
        );
        HeapReportStatsAsCrashKeysClosure::call(
            &*self.add_crash_key,
            CRASH_KEY_TRUSTED_CAGE_FREE_SIZE.p().data(),
            value.free_size.p(),
        );
        HeapReportStatsAsCrashKeysClosure::call(
            &*self.add_crash_key,
            CRASH_KEY_TRUSTED_CAGE_LARGEST_FREE_REGION.p().data(),
            value.largest_free_region.p(),
        );
        self.add_crash_key
            .base_closure_____
            .call(CRASH_KEY_TRUSTED_CAGE_LAST_ALLOC_STATUS.p().data(), value.last_allocation_status);
    }
}

impl HeapReportStatsAsCrashKeysClosure_47 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<CageStats>) {
        self.add_crash_key.base_closure__.call(CRASH_KEY_MAIN_CAGE_START.p().data(), value.start.p());
        HeapReportStatsAsCrashKeysClosure::call(
            &*self.add_crash_key,
            CRASH_KEY_MAIN_CAGE_SIZE.p().data(),
            value.size.p(),
        );
        HeapReportStatsAsCrashKeysClosure::call(
            &*self.add_crash_key,
            CRASH_KEY_MAIN_CAGE_FREE_SIZE.p().data(),
            value.free_size.p(),
        );
        HeapReportStatsAsCrashKeysClosure::call(
            &*self.add_crash_key,
            CRASH_KEY_MAIN_CAGE_LARGEST_FREE_REGION.p().data(),
            value.largest_free_region.p(),
        );
        self.add_crash_key
            .base_closure_____
            .call(CRASH_KEY_MAIN_CAGE_LAST_ALLOC_STATUS.p().data(), value.last_allocation_status);
    }
}

impl HeapReportStatsAsCrashKeysClosure_14 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<bool>) {
        self.add_crash_key.base_closure____.call(CRASH_KEY_IS_MAIN_ISOLATE.p().data(), *value);
    }
}

impl HeapReportStatsAsCrashKeysClosure_54 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<[i8; 513]>) {
        self.add_crash_key.base_closure___.call(CRASH_KEY_LAST_FEW_MESSAGES.p().data(), value);
    }
}

impl HeapReportStatsAsCrashKeysClosure_28 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<usize>) {
        self.add_crash_key.base_closure_.call(CRASH_KEY_NEAR_DEATH_GLOBAL_HANDLE_COUNT.p().data(), *value);
    }
}

impl HeapReportStatsAsCrashKeysClosure_63 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<usize>) {
        self.add_crash_key.base_closure_.call(CRASH_KEY_ISOLATE_COUNT.p().data(), *value);
    }
}

impl HeapReportStatsAsCrashKeysClosure_35 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<usize>) {
        self.add_crash_key.base_closure_.call(CRASH_KEY_PENDING_GLOBAL_HANDLE_COUNT.p().data(), *value);
    }
}

impl HeapReportStatsAsCrashKeysClosure_15 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<usize>) {
        self.add_crash_key.base_closure_.call(CRASH_KEY_FREE_GLOBAL_HANDLE_COUNT.p().data(), *value);
    }
}

impl HeapReportStatsAsCrashKeysClosure_44 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<usize>) {
        self.add_crash_key.base_closure_.call(CRASH_KEY_NATIVE_CONTEXT_COUNT.p().data(), *value);
    }
}

impl HeapReportStatsAsCrashKeysClosure_39 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<usize>) {
        self.add_crash_key.base_closure_.call(CRASH_KEY_LAST_OS_ERROR.p().data(), *value);
    }
}

impl HeapReportStatsAsCrashKeysClosure_24 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<usize>) {
        self.add_crash_key.base_closure_.call(CRASH_KEY_GLOBAL_HANDLE_COUNT.p().data(), *value);
    }
}

impl HeapReportStatsAsCrashKeysClosure_10 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<usize>) {
        self.add_crash_key.base_closure_.call(CRASH_KEY_WEAK_GLOBAL_HANDLE_COUNT.p().data(), *value);
    }
}

impl HeapReportStatsAsCrashKeysClosure_25 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<ByteSize>) {
        HeapReportStatsAsCrashKeysClosure::call(&*self.add_crash_key, CRASH_KEY_CODE_SPACE_SIZE.p().data(), value);
    }
}

impl HeapReportStatsAsCrashKeysClosure_30 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<ByteSize>) {
        HeapReportStatsAsCrashKeysClosure::call(&*self.add_crash_key, CRASH_KEY_MAP_SPACE_CAPACITY.p().data(), value);
    }
}

impl HeapReportStatsAsCrashKeysClosure_57 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<ByteSize>) {
        HeapReportStatsAsCrashKeysClosure::call(&*self.add_crash_key, CRASH_KEY_MALLOCED_PEAK_MEMORY.p().data(), value);
    }
}

impl HeapReportStatsAsCrashKeysClosure_29 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<ByteSize>) {
        HeapReportStatsAsCrashKeysClosure::call(&*self.add_crash_key, CRASH_KEY_MAP_SPACE_SIZE.p().data(), value);
    }
}

impl HeapReportStatsAsCrashKeysClosure_56 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<ByteSize>) {
        HeapReportStatsAsCrashKeysClosure::call(&*self.add_crash_key, CRASH_KEY_OLD_SPACE_CAPACITY.p().data(), value);
    }
}

impl HeapReportStatsAsCrashKeysClosure_40 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<ByteSize>) {
        HeapReportStatsAsCrashKeysClosure::call(&*self.add_crash_key, CRASH_KEY_NEW_SPACE_CAPACITY.p().data(), value);
    }
}

impl HeapReportStatsAsCrashKeysClosure_43 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<ByteSize>) {
        HeapReportStatsAsCrashKeysClosure::call(&*self.add_crash_key, CRASH_KEY_RO_SPACE_SIZE.p().data(), value);
    }
}

impl HeapReportStatsAsCrashKeysClosure_16 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<ByteSize>) {
        HeapReportStatsAsCrashKeysClosure::call(&*self.add_crash_key, CRASH_KEY_LO_SPACE_SIZE.p().data(), value);
    }
}

impl HeapReportStatsAsCrashKeysClosure_46 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<ByteSize>) {
        HeapReportStatsAsCrashKeysClosure::call(
            &*self.add_crash_key,
            CRASH_KEY_MEMORY_ALLOCATOR_CAPACITY.p().data(),
            value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_12 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<ByteSize>) {
        HeapReportStatsAsCrashKeysClosure::call(&*self.add_crash_key, CRASH_KEY_CODE_SPACE_CAPACITY.p().data(), value);
    }
}

impl HeapReportStatsAsCrashKeysClosure_18 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<ByteSize>) {
        HeapReportStatsAsCrashKeysClosure::call(&*self.add_crash_key, CRASH_KEY_RO_SPACE_CAPACITY.p().data(), value);
    }
}

impl HeapReportStatsAsCrashKeysClosure_37 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<ByteSize>) {
        HeapReportStatsAsCrashKeysClosure::call(
            &*self.add_crash_key,
            CRASH_KEY_MEMORY_ALLOCATOR_SIZE.p().data(),
            value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_13 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<ByteSize>) {
        HeapReportStatsAsCrashKeysClosure::call(&*self.add_crash_key, CRASH_KEY_CODE_LO_SPACE_SIZE.p().data(), value);
    }
}

impl HeapReportStatsAsCrashKeysClosure_65 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<ByteSize>) {
        HeapReportStatsAsCrashKeysClosure::call(&*self.add_crash_key, CRASH_KEY_OLD_SPACE_SIZE.p().data(), value);
    }
}

impl HeapReportStatsAsCrashKeysClosure_49 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<ByteSize>) {
        HeapReportStatsAsCrashKeysClosure::call(&*self.add_crash_key, CRASH_KEY_NEW_SPACE_SIZE.p().data(), value);
    }
}

impl HeapReportStatsAsCrashKeysClosure_32 {
    #[inline]
    pub unsafe fn call(&self, value: Ptr<ByteSize>) {
        HeapReportStatsAsCrashKeysClosure::call(&*self.add_crash_key, CRASH_KEY_MALLOCED_MEMORY.p().data(), value);
    }
}

pub static CRASH_KEY_CODE_CAGE_FREE_SIZE: rt::Const<array<i8, 27>> =
    rt::Const::new(array::<i8, 27> { __elems: rt::chars(b"v8-oom-code-cage-free-size") });

pub static CRASH_KEY_CODE_CAGE_LARGEST_FREE_REGION: rt::Const<array<i8, 37>> =
    rt::Const::new(array::<i8, 37> { __elems: rt::chars(b"v8-oom-code-cage-largest-free-region") });

pub static CRASH_KEY_CODE_CAGE_LAST_ALLOC_STATUS: rt::Const<array<i8, 35>> =
    rt::Const::new(array::<i8, 35> { __elems: rt::chars(b"v8-oom-code-cage-last-alloc-status") });

pub static CRASH_KEY_CODE_CAGE_SIZE: rt::Const<array<i8, 22>> =
    rt::Const::new(array::<i8, 22> { __elems: rt::chars(b"v8-oom-code-cage-size") });

pub static CRASH_KEY_CODE_CAGE_START: rt::Const<array<i8, 23>> =
    rt::Const::new(array::<i8, 23> { __elems: rt::chars(b"v8-oom-code-cage-start") });

pub static CRASH_KEY_CODE_LO_SPACE_SIZE: rt::Const<array<i8, 26>> =
    rt::Const::new(array::<i8, 26> { __elems: rt::chars(b"v8-oom-code-lo-space-size") });

pub static CRASH_KEY_CODE_SPACE_CAPACITY: rt::Const<array<i8, 27>> =
    rt::Const::new(array::<i8, 27> { __elems: rt::chars(b"v8-oom-code-space-capacity") });

pub static CRASH_KEY_CODE_SPACE_SIZE: rt::Const<array<i8, 23>> =
    rt::Const::new(array::<i8, 23> { __elems: rt::chars(b"v8-oom-code-space-size") });

pub static CRASH_KEY_FREE_GLOBAL_HANDLE_COUNT: rt::Const<array<i8, 32>> =
    rt::Const::new(array::<i8, 32> { __elems: rt::chars(b"v8-oom-free-global-handle-count") });

pub static CRASH_KEY_GLOBAL_HANDLE_COUNT: rt::Const<array<i8, 27>> =
    rt::Const::new(array::<i8, 27> { __elems: rt::chars(b"v8-oom-global-handle-count") });

pub static CRASH_KEY_IS_MAIN_ISOLATE: rt::Const<array<i8, 23>> =
    rt::Const::new(array::<i8, 23> { __elems: rt::chars(b"v8-oom-is-main-isolate") });

pub static CRASH_KEY_ISOLATE_COUNT: rt::Const<array<i8, 21>> =
    rt::Const::new(array::<i8, 21> { __elems: rt::chars(b"v8-oom-isolate-count") });

pub static CRASH_KEY_LAST_FEW_MESSAGES: rt::Const<array<i8, 25>> =
    rt::Const::new(array::<i8, 25> { __elems: rt::chars(b"v8-oom-last-few-messages") });

pub static CRASH_KEY_LAST_OS_ERROR: rt::Const<array<i8, 21>> =
    rt::Const::new(array::<i8, 21> { __elems: rt::chars(b"v8-oom-last-os-error") });

pub static CRASH_KEY_LO_SPACE_SIZE: rt::Const<array<i8, 21>> =
    rt::Const::new(array::<i8, 21> { __elems: rt::chars(b"v8-oom-lo-space-size") });

pub static CRASH_KEY_MAIN_CAGE_FREE_SIZE: rt::Const<array<i8, 27>> =
    rt::Const::new(array::<i8, 27> { __elems: rt::chars(b"v8-oom-main-cage-free-size") });

pub static CRASH_KEY_MAIN_CAGE_LARGEST_FREE_REGION: rt::Const<array<i8, 37>> =
    rt::Const::new(array::<i8, 37> { __elems: rt::chars(b"v8-oom-main-cage-largest-free-region") });

pub static CRASH_KEY_MAIN_CAGE_LAST_ALLOC_STATUS: rt::Const<array<i8, 35>> =
    rt::Const::new(array::<i8, 35> { __elems: rt::chars(b"v8-oom-main-cage-last-alloc-status") });

pub static CRASH_KEY_MAIN_CAGE_SIZE: rt::Const<array<i8, 22>> =
    rt::Const::new(array::<i8, 22> { __elems: rt::chars(b"v8-oom-main-cage-size") });

pub static CRASH_KEY_MAIN_CAGE_START: rt::Const<array<i8, 23>> =
    rt::Const::new(array::<i8, 23> { __elems: rt::chars(b"v8-oom-main-cage-start") });

pub static CRASH_KEY_MALLOCED_MEMORY: rt::Const<array<i8, 23>> =
    rt::Const::new(array::<i8, 23> { __elems: rt::chars(b"v8-oom-malloced-memory") });

pub static CRASH_KEY_MALLOCED_PEAK_MEMORY: rt::Const<array<i8, 28>> =
    rt::Const::new(array::<i8, 28> { __elems: rt::chars(b"v8-oom-malloced-peak-memory") });

pub static CRASH_KEY_MAP_SPACE_CAPACITY: rt::Const<array<i8, 26>> =
    rt::Const::new(array::<i8, 26> { __elems: rt::chars(b"v8-oom-map-space-capacity") });

pub static CRASH_KEY_MAP_SPACE_SIZE: rt::Const<array<i8, 22>> =
    rt::Const::new(array::<i8, 22> { __elems: rt::chars(b"v8-oom-map-space-size") });

pub static CRASH_KEY_MEMORY_ALLOCATOR_CAPACITY: rt::Const<array<i8, 33>> =
    rt::Const::new(array::<i8, 33> { __elems: rt::chars(b"v8-oom-memory-allocator-capacity") });

pub static CRASH_KEY_MEMORY_ALLOCATOR_SIZE: rt::Const<array<i8, 29>> =
    rt::Const::new(array::<i8, 29> { __elems: rt::chars(b"v8-oom-memory-allocator-size") });

pub static CRASH_KEY_NATIVE_CONTEXT_COUNT: rt::Const<array<i8, 28>> =
    rt::Const::new(array::<i8, 28> { __elems: rt::chars(b"v8-oom-native-context-count") });

pub static CRASH_KEY_NEAR_DEATH_GLOBAL_HANDLE_COUNT: rt::Const<array<i8, 38>> =
    rt::Const::new(array::<i8, 38> { __elems: rt::chars(b"v8-oom-near-death-global-handle-count") });

pub static CRASH_KEY_NEW_SPACE_CAPACITY: rt::Const<array<i8, 26>> =
    rt::Const::new(array::<i8, 26> { __elems: rt::chars(b"v8-oom-new-space-capacity") });

pub static CRASH_KEY_NEW_SPACE_SIZE: rt::Const<array<i8, 22>> =
    rt::Const::new(array::<i8, 22> { __elems: rt::chars(b"v8-oom-new-space-size") });

pub static CRASH_KEY_OLD_SPACE_CAPACITY: rt::Const<array<i8, 26>> =
    rt::Const::new(array::<i8, 26> { __elems: rt::chars(b"v8-oom-old-space-capacity") });

pub static CRASH_KEY_OLD_SPACE_SIZE: rt::Const<array<i8, 22>> =
    rt::Const::new(array::<i8, 22> { __elems: rt::chars(b"v8-oom-old-space-size") });

pub static CRASH_KEY_PENDING_GLOBAL_HANDLE_COUNT: rt::Const<array<i8, 35>> =
    rt::Const::new(array::<i8, 35> { __elems: rt::chars(b"v8-oom-pending-global-handle-count") });

pub static CRASH_KEY_RO_SPACE_CAPACITY: rt::Const<array<i8, 25>> =
    rt::Const::new(array::<i8, 25> { __elems: rt::chars(b"v8-oom-ro-space-capacity") });

pub static CRASH_KEY_RO_SPACE_SIZE: rt::Const<array<i8, 21>> =
    rt::Const::new(array::<i8, 21> { __elems: rt::chars(b"v8-oom-ro-space-size") });

pub static CRASH_KEY_TRUSTED_CAGE_FREE_SIZE: rt::Const<array<i8, 30>> =
    rt::Const::new(array::<i8, 30> { __elems: rt::chars(b"v8-oom-trusted-cage-free-size") });

pub static CRASH_KEY_TRUSTED_CAGE_LARGEST_FREE_REGION: rt::Const<array<i8, 40>> =
    rt::Const::new(array::<i8, 40> { __elems: rt::chars(b"v8-oom-trusted-cage-largest-free-region") });

pub static CRASH_KEY_TRUSTED_CAGE_LAST_ALLOC_STATUS: rt::Const<array<i8, 38>> =
    rt::Const::new(array::<i8, 38> { __elems: rt::chars(b"v8-oom-trusted-cage-last-alloc-status") });

pub static CRASH_KEY_TRUSTED_CAGE_SIZE: rt::Const<array<i8, 25>> =
    rt::Const::new(array::<i8, 25> { __elems: rt::chars(b"v8-oom-trusted-cage-size") });

pub static CRASH_KEY_TRUSTED_CAGE_START: rt::Const<array<i8, 26>> =
    rt::Const::new(array::<i8, 26> { __elems: rt::chars(b"v8-oom-trusted-cage-start") });

pub static CRASH_KEY_WEAK_GLOBAL_HANDLE_COUNT: rt::Const<array<i8, 32>> =
    rt::Const::new(array::<i8, 32> { __elems: rt::chars(b"v8-oom-weak-global-handle-count") });

impl Heap {
    pub unsafe fn old_generation_wasted_bytes(&self) -> usize {
        let spaces = PagedSpaceIterator::new(self.p());
        let mut total: usize = 0;
        let mut space = spaces.next();
        while !space.is_null() {
            total = total.wrapping_add(space.waste());
            space = spaces.next();
        }
        total
    }

    pub unsafe fn old_generation_consumed_bytes(&self) -> usize {
        self.old_generation_size_of_objects().wrapping_add(self.old_generation_wasted_bytes())
    }

    pub unsafe fn young_generation_size_of_objects(&self) -> usize {
        rt::dcheck!(!self.new_space().is_null());
        rt::dcheck!(!self.new_lo_space().is_null());
        if FlagValues::STICKY_MARK_BITS.to_value() {
            return self.sticky_space().young_objects_size().wrapping_add(self.new_lo_space().size_of_objects());
        }
        rt::dcheck!(!self.new_lo_space().is_null());
        self.new_space().dyn_size_of_objects().wrapping_add(self.new_lo_space().size_of_objects())
    }

    // DCHECK_NOT_NULL(new_space());
    // DCHECK(v8_flags.minor_ms);
    pub unsafe fn young_generation_wasted_bytes(&self) -> usize { self.paged_new_space().paged_space_mut().waste() }

    pub unsafe fn young_generation_consumed_bytes(&self) -> usize {
        if self.new_space().is_null() {
            return 0;
        }
        rt::dcheck!(!self.new_lo_space().is_null());
        if V8_FLAGS.minor_ms.to_value() {
            return self.young_generation_size_of_objects().wrapping_add(self.young_generation_wasted_bytes());
        }
        // When using Scavenger, memory is compacted. Thus wasted space is always 0.
        // The diff between `new_space()->size_of_objects()` and
        // `new_space()->current_capacity_safe()` is less than one page. Using capacity
        // here is also easier for concurrency since this method is reachable from
        // background old allocations.
        self.semi_space_new_space().current_capacity_safe().wrapping_add(self.new_lo_space().size_of_objects())
    }

    pub unsafe fn embedder_size_of_objects(&self) -> usize { CppHeap::from(self.cpp_heap).used_size() }

    pub unsafe fn global_size_of_objects(&self) -> usize {
        self.old_generation_size_of_objects()
            .wrapping_add(self.embedder_size_of_objects())
            .wrapping_add(self.external_memory())
    }

    pub unsafe fn global_wasted_bytes(&self) -> usize { self.old_generation_wasted_bytes() }

    pub unsafe fn global_consumed_bytes(&self) -> usize {
        saturated_cast::<
            _,
            _,
            { SATURATE_FAST_OP_IS_SUPPORTED_2 },
            SaturateFastOp<usize, usize>,
            DstRangeRelationToSrcRangeImpl_2<usize, { IntegerRepresentation::Unsigned as i32 }>,
        >(self.global_size_of_objects().wrapping_add(self.global_wasted_bytes()))
    }

    pub unsafe fn old_generation_allocation_limit_for_testing(&self) -> usize {
        self.limits().old_generation_allocation_limit()
    }

    pub unsafe fn global_allocation_limit_for_testing(&self) -> usize { self.limits().global_allocation_limit() }

    pub unsafe fn allocated_external_memory_since_mark_compact(&self) -> usize {
        let total_bytes = self.external_memory_total.load(MEMORY_ORDER_RELAXED);
        let low_since_mark_compact_bytes = self.limits().external_memory_low_since_last_gc();
        if total_bytes <= low_since_mark_compact_bytes {
            return 0;
        }
        total_bytes.wrapping_sub(low_since_mark_compact_bytes)
    }

    /// We allow incremental marking to overshoot the V8 and global allocation
    /// limit for performance reasons. If the overshoot is too large then we are
    /// more eager to finalize incremental marking.
    pub unsafe fn allocation_limit_overshot_by_large_margin(&self) -> bool {
        let mut old_generation_consumed = self.old_generation_consumed_bytes();
        if self.incremental_marking().is_major_marking() {
            // No interleaved GCs, so we count young gen as part of old gen.
            old_generation_consumed = old_generation_consumed.wrapping_add(self.young_generation_consumed_bytes());
        }
        let global_consumed = self.global_consumed_bytes();
        let old_generation_limit = self.limits().old_generation_allocation_limit();
        let global_limit = self.limits().global_allocation_limit();
        // Bail out if the V8 and global sizes are still below their respective
        // limits.
        if old_generation_consumed < old_generation_limit && global_consumed < global_limit {
            return false;
        }
        let old_generation_overshoot: usize = if old_generation_limit < old_generation_consumed {
            old_generation_consumed.wrapping_sub(old_generation_limit)
        } else {
            0
        };
        let global_overshoot: usize =
            if global_limit < global_consumed { global_consumed.wrapping_sub(global_limit) } else { 0 };
        old_generation_overshoot >= self.limits().old_generation_overshoot_margin()
            || global_overshoot >= self.limits().global_overshoot_margin()
    }
}

pub unsafe fn get_fixed_margin_for_input_handling_bytes() -> usize {
    // DCHECK(v8_flags.optimize_for_input_handling);
    let fixed_margin: i32 = rt::clamp(V8_FLAGS.fixed_margin_for_input_handling.to_value(), 0i32, 64i32);
    fixed_margin.wrapping_mul(MB) as usize
}

impl Heap {
    /// While handling input, we allow allocations to overshoot the limits by a
    /// fixed margin, to decrease the chances of running a GC during that window.
    pub unsafe fn allocation_limit_overshot_by_fixed_margin(&self, overshoot_margin: usize) -> bool {
        let mut old_generation_size = self.old_generation_consumed_bytes();
        if self.incremental_marking().is_major_marking() {
            // No interleaved GCs, so we count young gen as part of old gen.
            old_generation_size = old_generation_size.wrapping_add(self.young_generation_consumed_bytes());
        }
        let old_gen_limit = self.limits().old_generation_allocation_limit();
        if old_generation_size > old_gen_limit.wrapping_add(overshoot_margin) {
            return true;
        }
        if self.global_consumed_bytes() > self.limits().global_allocation_limit().wrapping_add(overshoot_margin) {
            return true;
        }
        false
    }

    pub unsafe fn should_optimize_for_load_time(&self) -> bool {
        self.is_loading() && !self.allocation_limit_overshot_by_large_margin()
    }

    pub unsafe fn should_optimize_for_input_handling_responsiveness(&self) -> bool {
        if !V8_FLAGS.optimize_for_input_handling.to_value() {
            return false;
        }
        // TODO(crbug.com/444705203): The current implementation of input mode tracks
        // our state, regardless of if the flag is enabled or not. This is to allow us
        // to add metrics. If we end up not needing this for metrics, consider
        // simplifying the state here.
        self.is_input_handling()
            && !(self.allocation_limit_overshot_by_fixed_margin(get_fixed_margin_for_input_handling_bytes())
                || self.allocation_limit_overshot_by_large_margin())
    }
}

impl GCHintState {
    pub unsafe fn is_initialized(&self) -> bool {
        let start_time = self.start_time_ms.load(MEMORY_ORDER_RELAXED);
        start_time != Self::INACTIVE
    }

    pub unsafe fn is_active(&self, heap: Ptr<Heap>) -> bool {
        let start_time = self.start_time_ms.load(MEMORY_ORDER_RELAXED);
        start_time != Self::INACTIVE && heap.monotonically_increasing_time_in_ms() < start_time + self.max_time()
    }
}

impl Heap {
    pub unsafe fn is_loading(&self) -> bool { self.loading_state.is_active(self.p()) }

    pub unsafe fn is_input_handling(&self) -> bool { self.input_handling_state.is_active(self.p()) }

    pub unsafe fn is_loading_initialized(&self) -> bool { self.loading_state.is_initialized() }

    pub unsafe fn is_input_handling_initialized(&self) -> bool { self.input_handling_state.is_initialized() }

    /// This predicate is called when an old generation space cannot allocated from
    /// the free list and is about to add a new page. Returning false will cause a
    /// major GC. It happens when the old generation allocation limit is reached and
    /// - either we need to optimize for memory usage,
    /// - or the incremental marking is not in progress and we cannot start it.
    pub unsafe fn should_expand_old_generation_on_slow_allocation(
        &self,
        local_heap: Ptr<LocalHeap>,
        origin: AllocationOrigin,
    ) -> bool {
        if self.always_allocate() {
            return true;
        }
        if self.old_generation_space_available() > 0 && self.global_space_available() > 0 {
            return true;
        }
        // We reached the old generation or global allocation limit.

        // Allocations in the GC should always succeed if possible.
        if matches!(origin, AllocationOrigin::GC) {
            return true;
        }
        // Background threads need to be allowed to allocate without GC after teardown
        // was initiated.
        if matches!(self.gc_state(), HeapState::TEAR_DOWN) {
            return true;
        }
        // Allocations need to succeed during isolate deserialization. With shared
        // heap allocations, a client isolate may perform shared heap allocations
        // during isolate deserialization as well.
        if !self.deserialization_complete() || !local_heap.heap().deserialization_complete() {
            return true;
        }
        // Make it more likely that retry of allocations succeeds.
        if local_heap.is_retry_of_failed_allocation() {
            return true;
        }
        // Background thread requested GC, allocation should fail
        if self.collection_requested() {
            return false;
        }
        if self.should_optimize_for_load_time() {
            return true;
        }
        if self.should_optimize_for_input_handling_responsiveness() {
            return true;
        }
        if self.incremental_marking().is_major_marking() && self.allocation_limit_overshot_by_large_margin() {
            return false;
        }
        if self.incremental_marking().is_stopped() {
            let limit = self.incremental_marking_limit_reached().first;
            if matches!(limit, IncrementalMarkingLimit::NoLimit) {
                // We cannot start incremental marking.
                return false;
            }
        }
        true
    }

    /// This predicate is called when an young generation space cannot allocated
    /// from the free list and is about to add a new page. Returning false will
    /// cause a GC.
    pub unsafe fn should_expand_young_generation_on_slow_allocation(&self, allocation_size: usize) -> bool {
        rt::dcheck!(self.deserialization_complete());
        if self.always_allocate() {
            return true;
        }
        if matches!(self.gc_state(), HeapState::TEAR_DOWN) {
            return true;
        }
        if !self.can_promote_young_and_expand_old_generation(allocation_size) {
            // Assuming all of new space is alive, doing a full GC and promoting all
            // objects should still succeed. Don't let new space grow if it means it
            // will exceed the available size of old space.
            return false;
        }
        if self.incremental_marking().is_major_marking() && !self.allocation_limit_overshot_by_large_margin() {
            // Allocate a new page during full GC incremental marking to avoid
            // prematurely finalizing the incremental GC. Once the full GC is over, new
            // space will be empty and capacity will be reset.
            return true;
        }
        false
    }

    pub unsafe fn is_new_space_allowed_to_grow_above_target_capacity(&self) -> bool {
        self.always_allocate()
            || matches!(self.gc_state(), HeapState::TEAR_DOWN)
            || self.incremental_marking().is_marking()
    }

    pub unsafe fn current_heap_growing_mode(&self) -> HeapGrowingMode {
        if self.should_reduce_memory() || V8_FLAGS.stress_compaction.to_value() {
            return HeapGrowingMode::Minimal;
        }
        if self.should_optimize_for_memory_usage() {
            return HeapGrowingMode::Conservative;
        }
        if !self.memory_reducer().is_null() && self.memory_reducer().should_grow_heap_slowly() {
            return HeapGrowingMode::Slow;
        }
        HeapGrowingMode::Default
    }
}

pub unsafe fn percent_to_limit(size_at_gc: usize, size_now: usize, limit: usize) -> f64 {
    if size_now < size_at_gc {
        return 0.0;
    }
    if size_now > limit {
        return 100.0;
    }
    let current_bytes = size_now.wrapping_sub(size_at_gc);
    let total_bytes = limit.wrapping_sub(size_at_gc);
    rt::dcheck!(current_bytes <= total_bytes);
    current_bytes as f64 * 1e02 / total_bytes as f64
}

impl Heap {
    pub unsafe fn percent_to_old_generation_limit(&self) -> f64 {
        percent_to_limit(
            self.limits().old_generation_consumed_bytes_at_last_gc(),
            self.old_generation_consumed_bytes(),
            self.limits().old_generation_allocation_limit(),
        )
    }

    pub unsafe fn percent_to_global_memory_limit(&self) -> f64 {
        percent_to_limit(
            self.limits().global_consumed_bytes_at_last_gc(),
            self.global_consumed_bytes(),
            self.limits().global_allocation_limit(),
        )
    }

    /// - NoLimit means that either incremental marking is disabled or it is too
    /// early to start incremental marking.
    /// - SoftLimit means that incremental marking should be started soon.
    /// - HardLimit means that incremental marking should be started immediately.
    /// - FallbackForEmbedderLimit means that incremental marking should be
    /// started as soon as the embedder does not allocate with high throughput
    /// anymore.
    pub unsafe fn incremental_marking_limit_reached(&self) -> pair<IncrementalMarkingLimit, Ptr<i8>> {
        // InstructionStream using an AlwaysAllocateScope assumes that the GC state
        // does not change; that implies that no marking steps must be performed.
        if !self.incremental_marking().can_and_should_be_started() || self.always_allocate() {
            // Incremental marking is disabled or it is too early to start.
            return make_pair::<IncrementalMarkingLimit, Ptr<[i8; 16]>, _, Ptr<[i8; 16]>, _, _>(
                IncrementalMarkingLimit::NoLimit,
                Ptr::new(rt::literal(b"always allocate\0")),
            );
        }
        if V8_FLAGS.stress_incremental_marking.to_value() {
            return make_pair::<IncrementalMarkingLimit, Ptr<[i8; 27]>, _, Ptr<[i8; 27]>, _, _>(
                IncrementalMarkingLimit::HardLimit,
                Ptr::new(rt::literal(b"stress incremental marking\0")),
            );
        }
        if self.incremental_marking().is_below_activation_thresholds() {
            // Incremental marking is disabled or it is too early to start.
            return make_pair::<IncrementalMarkingLimit, Ptr<[i8; 27]>, _, Ptr<[i8; 27]>, _, _>(
                IncrementalMarkingLimit::NoLimit,
                Ptr::new(rt::literal(b"below activation threshold\0")),
            );
        }
        if self.should_stress_compaction() || self.high_memory_pressure() {
            // If there is high memory pressure or stress testing is enabled, then
            // start marking immediately.
            return make_pair::<IncrementalMarkingLimit, Ptr<[i8; 21]>, _, Ptr<[i8; 21]>, _, _>(
                IncrementalMarkingLimit::HardLimit,
                Ptr::new(rt::literal(b"high memory pressure\0")),
            );
        }
        if V8_FLAGS.stress_marking.to_value() > 0 {
            let current_percent: i32 =
                rt::f64_to_i32(rt::max(self.percent_to_old_generation_limit(), self.percent_to_global_memory_limit()));
            if current_percent > 0 {
                if V8_FLAGS.trace_stress_marking.to_value() {
                    self.isolate().print_with_timestamp(
                        c"[IncrementalMarking] %d%% of the memory limit reached\n".p(),
                        rt::va!(current_percent),
                    );
                }
                if V8_FLAGS.fuzzer_gc_analysis.to_value() {
                    // Skips values >=100% since they already trigger marking.
                    if current_percent < 100 {
                        let mut max_marking_limit_reached = self.max_marking_limit_reached.load(MEMORY_ORDER_RELAXED);
                        while current_percent as f64 > max_marking_limit_reached {
                            self.max_marking_limit_reached.compare_exchange_weak(
                                max_marking_limit_reached.p(),
                                current_percent as f64,
                                MEMORY_ORDER_RELAXED,
                            );
                        }
                    }
                } else if current_percent >= self.stress_marking_percentage {
                    return make_pair::<IncrementalMarkingLimit, Ptr<[i8; 26]>, _, Ptr<[i8; 26]>, _, _>(
                        IncrementalMarkingLimit::HardLimit,
                        Ptr::new(rt::literal(b"stress marking percentage\0")),
                    );
                }
            }
        }
        if V8_FLAGS.incremental_marking_soft_trigger.to_value() > 0
            || V8_FLAGS.incremental_marking_hard_trigger.to_value() > 0
        {
            let current_percent: i32 =
                rt::f64_to_i32(rt::max(self.percent_to_old_generation_limit(), self.percent_to_global_memory_limit()));
            if current_percent > V8_FLAGS.incremental_marking_hard_trigger.to_value()
                && V8_FLAGS.incremental_marking_hard_trigger.to_value() > 0
            {
                return make_pair::<IncrementalMarkingLimit, Ptr<[i8; 13]>, _, Ptr<[i8; 13]>, _, _>(
                    IncrementalMarkingLimit::HardLimit,
                    Ptr::new(rt::literal(b"hard trigger\0")),
                );
            }
            if current_percent > V8_FLAGS.incremental_marking_soft_trigger.to_value()
                && V8_FLAGS.incremental_marking_soft_trigger.to_value() > 0
            {
                return make_pair::<IncrementalMarkingLimit, Ptr<[i8; 13]>, _, Ptr<[i8; 13]>, _, _>(
                    IncrementalMarkingLimit::SoftLimit,
                    Ptr::new(rt::literal(b"soft trigger\0")),
                );
            }
            return make_pair::<IncrementalMarkingLimit, Ptr<[i8; 14]>, _, Ptr<[i8; 14]>, _, _>(
                IncrementalMarkingLimit::NoLimit,
                Ptr::new(rt::literal(b"not triggered\0")),
            );
        }
        self.tracer().record_gc_size_counters();
        let old_generation_space_available = self.old_generation_space_available();
        let global_memory_available = self.global_space_available();
        let new_space_target_capacity = self.new_space_target_capacity();
        if old_generation_space_available > new_space_target_capacity
            && global_memory_available > new_space_target_capacity
        {
            if eq_2(self.gc_count, INITIAL_GC_EPOCH)
                && self.limits().using_initial_limit()
                && !V8_FLAGS.memory_reducer_limit_based.to_value()
            {
                // At this point the embedder memory is above the activation
                // threshold. No GC happened so far and it's thus unlikely to get a
                // configured heap any time soon. Start a memory reducer in this case
                // which will wait until the allocation rate is low to trigger garbage
                // collection.
                return make_pair::<IncrementalMarkingLimit, Ptr<[i8; 28]>, _, Ptr<[i8; 28]>, _, _>(
                    IncrementalMarkingLimit::FallbackForEmbedderLimit,
                    Ptr::new(rt::literal(b"fallback for embedder limit\0")),
                );
            }
            return make_pair::<IncrementalMarkingLimit, Ptr<[i8; 23]>, _, Ptr<[i8; 23]>, _, _>(
                IncrementalMarkingLimit::NoLimit,
                Ptr::new(rt::literal(b"enough space available\0")),
            );
        }
        if self.should_optimize_for_memory_usage() {
            return make_pair::<IncrementalMarkingLimit, Ptr<[i8; 20]>, _, Ptr<[i8; 20]>, _, _>(
                IncrementalMarkingLimit::HardLimit,
                Ptr::new(rt::literal(b"optimize for memory\0")),
            );
        }
        if self.should_optimize_for_load_time() {
            return make_pair::<IncrementalMarkingLimit, Ptr<[i8; 23]>, _, Ptr<[i8; 23]>, _, _>(
                IncrementalMarkingLimit::NoLimit,
                Ptr::new(rt::literal(b"optimize for load time\0")),
            );
        }
        if self.should_optimize_for_input_handling_responsiveness() {
            return make_pair::<IncrementalMarkingLimit, Ptr<[i8; 43]>, _, Ptr<[i8; 43]>, _, _>(
                IncrementalMarkingLimit::NoLimit,
                Ptr::new(rt::literal(b"optimize for input handling responsiveness\0")),
            );
        }
        if old_generation_space_available == 0 {
            return make_pair::<IncrementalMarkingLimit, Ptr<[i8; 40]>, _, Ptr<[i8; 40]>, _, _>(
                IncrementalMarkingLimit::HardLimit,
                Ptr::new(rt::literal(b"old generation allocation limit reached\0")),
            );
        }
        if global_memory_available == 0 {
            return make_pair::<IncrementalMarkingLimit, Ptr<[i8; 32]>, _, Ptr<[i8; 32]>, _, _>(
                IncrementalMarkingLimit::HardLimit,
                Ptr::new(rt::literal(b"global allocation limit reached\0")),
            );
        }
        if global_memory_available > new_space_target_capacity {
            make_pair::<IncrementalMarkingLimit, Ptr<[i8; 44]>, _, Ptr<[i8; 44]>, IncrementalMarkingLimit, Ptr<i8>>(
                IncrementalMarkingLimit::SoftLimit,
                Ptr::new(rt::literal(b"approaching old generation allocation limit\0")),
            )
        } else {
            make_pair::<IncrementalMarkingLimit, Ptr<[i8; 36]>, _, Ptr<[i8; 36]>, IncrementalMarkingLimit, Ptr<i8>>(
                IncrementalMarkingLimit::SoftLimit,
                Ptr::new(rt::literal(b"approaching global allocation limit\0")),
            )
        }
    }

    pub unsafe fn should_stress_compaction(&self) -> bool {
        V8_FLAGS.stress_compaction.to_value() && (*self.gc_count.value() & 1) != 0
    }

    pub unsafe fn enable_inline_allocation(&self) {
        self.m().inline_allocation_enabled = true;
        self.heap_allocator.update_bump_allocators();
    }

    pub unsafe fn disable_inline_allocation(&self) {
        self.m().inline_allocation_enabled = false;
        self.heap_allocator.update_bump_allocators();
        self.free_main_thread_linear_allocation_areas();
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Prepares the heap, setting up for deserialization.
    pub unsafe fn set_up(&self, main_thread_local_heap: Ptr<LocalHeap>) {
        rt::dcheck!(self.main_thread_local_heap.is_null());
        rt::dcheck!(self.heap_allocator.is_null());
        self.m().main_thread_local_heap = main_thread_local_heap;
        self.m().heap_allocator = main_thread_local_heap.heap_allocator.p();
        rt::dcheck!(!self.heap_allocator.is_null());
        self.young_pending_allocations
            .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_young_pending_allocations(self.p())).0));
        // Set the stack start for the main thread that sets up the heap.
        self.set_stack_start();
        self.heap_allocator.update_allocation_timeout();
        // Initialize heap spaces and initial maps and objects.
        //
        // If the heap is not yet configured (e.g. through the API), configure it.
        // Configuration is based on the flags new-space-size (really the semispace
        // size) and old-space-size if set or the initial values of semispace_size
        // and old_generation_size otherwise.
        if !self.configured {
            self.configure_heap_default();
        }
        self.m().mmap_region_base = get_random_mmap_addr().raw() as usize & !Self::MMAP_REGION_MASK;
        let code_page_allocator: Ptr<PageAllocator> = if self.isolate.requires_code_range() || self.code_range_size != 0
        {
            let requested_size: usize =
                if self.code_range_size == 0 { MAXIMAL_CODE_RANGE_SIZE } else { self.code_range_size };
            // When a target requires the code range feature, we put all code objects in
            // a contiguous range of virtual address space, so that they can call each
            // other with near calls.

            // When pointer compression is enabled, isolates in the same group share the
            // same CodeRange, owned by the IsolateGroup.
            self.m().code_range = self.isolate.isolate_group().ensure_code_range(requested_size);
            if V8_FLAGS.log.to_value() {
                self.isolate.v8_file_logger().new_event(
                    c"CodeRange".p(),
                    Ptr::new(self.code_range.reservation().address() as *mut rt::c_void),
                    self.code_range_size,
                );
            }
            self.isolate.add_code_range(
                self.code_range.reservation().region().begin(),
                self.code_range.reservation().region().size(),
            );
            self.code_range.page_allocator().cast()
        } else {
            self.isolate.page_allocator()
        };
        let trusted_page_allocator =
            self.isolate.isolate_group().get_trusted_ptr_compr_cage().page_allocator().cast::<PageAllocator>();
        self.task_runner.assign_move(Ptr::to(
            &mut rt::scoped(V8::get_current_platform().get_foreground_task_runner(self.isolate().cast())).0,
        ));
        self.collection_barrier.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<CollectionBarrier>()).cast::<CollectionBarrier>();
            p.construct(self.p(), shared_ptr::new_copy(self.task_runner));
            p
        });
        // Set up memory allocator.
        self.memory_allocator.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<MemoryAllocator>()).cast::<MemoryAllocator>();
            p.construct(
                self.isolate,
                code_page_allocator,
                trusted_page_allocator,
                self.isolate.isolate_group().memory_pool(),
                self.max_reserved(),
            );
            p
        });
        self.sweeper.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<Sweeper>()).cast::<Sweeper>();
            p.construct(self.p());
            p
        });
        self.mark_compact_collector.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<MarkCompactCollector>()).cast::<MarkCompactCollector>();
            p.construct(self.p());
            p
        });
        self.scavenger_collector.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<ScavengerCollector>()).cast::<ScavengerCollector>();
            p.construct(self.p());
            p
        });
        self.minor_mark_sweep_collector.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<MinorMarkSweepCollector>()).cast::<MinorMarkSweepCollector>();
            p.construct(self.p());
            p
        });
        self.ephemeron_remembered_set.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<EphemeronRememberedSet>()).cast::<EphemeronRememberedSet>();
            *p.m() = rt::zeroed!(EphemeronRememberedSet);
            p.construct();
            p
        });
        self.incremental_marking.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<IncrementalMarking>()).cast::<IncrementalMarking>();
            p.construct(self.p(), self.mark_compact_collector.weak_objects());
            p
        });
        if V8_FLAGS.concurrent_marking.to_value() || V8_FLAGS.parallel_marking.to_value() {
            self.concurrent_marking.reset::<(), (), (), ()>({
                let p = rt::operator_new(size_of::<ConcurrentMarking>()).cast::<ConcurrentMarking>();
                p.construct(self.p(), self.mark_compact_collector.weak_objects());
                p
            });
        } else {
            self.concurrent_marking.reset::<(), (), (), ()>({
                let p = rt::operator_new(size_of::<ConcurrentMarking>()).cast::<ConcurrentMarking>();
                p.construct(self.p(), Ptr::null());
                p
            });
        }
        // Set up layout tracing callback.
        if V8_FLAGS.trace_gc_heap_layout.to_value() {
            let mut gc_type = GC_TYPE_MARK_SWEEP_COMPACT;
            if !V8_FLAGS.trace_gc_heap_layout_ignore_minor_gc.to_value() {
                gc_type = gc_type | GC_TYPE_SCAVENGE | GC_TYPE_MINOR_MARK_SWEEP;
            }
            self.add_gc_prologue_callback(
                Some(HeapLayoutTracer::gc_prologue_print_heap_layout_plain),
                gc_type,
                Ptr::null(),
            );
            self.add_gc_epilogue_callback(
                Some(HeapLayoutTracer::gc_epilogue_print_heap_layout_plain),
                gc_type,
                Ptr::null(),
            );
        }
    }

    /// Sets read-only heap and space.
    pub unsafe fn set_up_from_read_only_heap(&self, ro_heap: Ptr<ReadOnlyHeap>) {
        rt::dcheck!(!ro_heap.is_null());
        rt::dcheck!(!!self.read_only_space.is_null() || self.read_only_space == ro_heap.read_only_space());
        // DCHECK_NULL(space[RO_SPACE].get());
        self.m().read_only_space = ro_heap.read_only_space();
        self.heap_allocator.set_read_only_space(self.read_only_space);
    }

    pub unsafe fn replace_read_only_space(&self, space: Ptr<SharedReadOnlySpace>) {
        if !self.read_only_space.is_null() {
            self.read_only_space.dyn_tear_down(self.memory_allocator_mut());
            if !self.read_only_space.is_null() {
                self.read_only_space.delete();
            }
        }
        self.m().read_only_space = space.cast();
        self.heap_allocator.set_read_only_space(self.read_only_space);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressConcurrentAllocationTask {
    pub base: CancelableTask,
    pub isolate: Ptr<Isolate>,
}

rt::derives!(StressConcurrentAllocationTask, base: CancelableTask);

impl StressConcurrentAllocationTask {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<StressConcurrentAllocationTaskVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTask::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        CancelableTask::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(STRESS_CONCURRENT_ALLOCATION_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(STRESS_CONCURRENT_ALLOCATION_TASK_VTABLE, 1));
        self.m().isolate = isolate;
    }

    #[inline]
    pub unsafe fn run_internal(&self) {
        let heap = self.isolate.heap_mut();
        rt::object!(
            local_heap = LocalHeap::construct(
                heap,
                ThreadKind::Background,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        let num_iterations: i32 = 2000;
        let small_object_size: i32 = 10 * TAGGED_SIZE;
        let medium_object_size: i32 = 8 * KB;
        let large_object_size: i32 = 262128;
        for _ in 0..num_iterations {
            // Isolate tear down started, stop allocation...
            if matches!(heap.gc_state(), HeapState::TEAR_DOWN) {
                return;
            }
            let mut result = local_heap.allocate_raw(
                small_object_size,
                AllocationType::Old,
                AllocationOrigin::Runtime,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            );
            if !result.is_failure() {
                let mut t = rt::room!(WritableFreeSpace);
                heap.create_filler_object_at_background({
                    WritableFreeSpace::for_non_executable_memory(
                        t.p(),
                        result.to_address(),
                        small_object_size as usize,
                    );
                    t.p()
                });
            } else {
                heap.trigger_and_wait_for_gc_from_background_thread(local_heap, requested_gc_kind::MAJOR);
            }
            result = local_heap.allocate_raw(
                medium_object_size,
                AllocationType::Old,
                AllocationOrigin::Runtime,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            );
            if !result.is_failure() {
                let mut t = rt::room!(WritableFreeSpace);
                heap.create_filler_object_at_background({
                    WritableFreeSpace::for_non_executable_memory(
                        t.p(),
                        result.to_address(),
                        medium_object_size as usize,
                    );
                    t.p()
                });
            } else {
                heap.trigger_and_wait_for_gc_from_background_thread(local_heap, requested_gc_kind::MAJOR);
            }
            result = local_heap.allocate_raw(
                large_object_size,
                AllocationType::Old,
                AllocationOrigin::Runtime,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            );
            if !result.is_failure() {
                let mut t = rt::room!(WritableFreeSpace);
                heap.create_filler_object_at_background({
                    WritableFreeSpace::for_non_executable_memory(
                        t.p(),
                        result.to_address(),
                        large_object_size as usize,
                    );
                    t.p()
                });
            } else {
                heap.trigger_and_wait_for_gc_from_background_thread(local_heap, requested_gc_kind::MAJOR);
            }
            local_heap.safepoint();
        }
        Self::schedule(self.isolate);
    }

    /// Schedules task on background thread
    #[inline]
    pub unsafe fn schedule(isolate: Ptr<Isolate>) {
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, task = make_unique_stress_concurrent_allocation_task(isolate));
        let delay_in_seconds: f64 = 0.1;
        V8::get_current_platform().post_delayed_task_on_worker_thread(
            TaskPriority::UserVisible,
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_stress_concurrent_allocation_task(task.p()),
            delay_in_seconds,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_850_VALUE.p() }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressConcurrentAllocationTaskVtable {
    pub destroy: unsafe fn(*mut StressConcurrentAllocationTask),
    pub delete: unsafe fn(*mut StressConcurrentAllocationTask),
    pub run: unsafe fn(*mut StressConcurrentAllocationTask),
    pub run_internal: unsafe fn(*mut StressConcurrentAllocationTask),
}

#[cfg(not(feature = "libv8.so"))]
pub static STRESS_CONCURRENT_ALLOCATION_TASK_VTABLE: rt::Const<(
    rt::VTable<StressConcurrentAllocationTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StressConcurrentAllocationTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { Ptr::new(p0 as *mut CancelableTask).run() },
            run_internal: |p0| unsafe { (*p0).run_internal() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(StressConcurrentAllocationTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(StressConcurrentAllocationTask, base.base_task))
                    .cast::<StressConcurrentAllocationTask>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(StressConcurrentAllocationTask, base.base_task))
                    .cast::<StressConcurrentAllocationTask>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(StressConcurrentAllocationTask, base.base_task))
                        .cast::<rt::c_void>(),
                );
            },
            run: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressConcurrentAllocationObserver {
    pub base: AllocationObserver,
    pub heap: Ptr<Heap>,
}

rt::derives!(StressConcurrentAllocationObserver, base: AllocationObserver);

impl StressConcurrentAllocationObserver {
    #[inline]
    pub unsafe fn destroy(&self) { AllocationObserver::destroy(self); }

    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>) -> Self {
        let mut this = Self { base: AllocationObserver::new(1024), heap };
        this.vptr = Ptr::new(rt::table!(STRESS_CONCURRENT_ALLOCATION_OBSERVER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn step(&self, bytes_allocated: i32, p2: usize, p3: usize) {
        rt::dcheck!(self.heap.deserialization_complete());
        if V8_FLAGS.stress_concurrent_allocation.to_value() {
            // Only schedule task if --stress-concurrent-allocation is enabled. This
            // allows tests to disable flag even when Isolate was already initialized.
            StressConcurrentAllocationTask::schedule(self.heap.isolate());
        }
        self.heap.remove_allocation_observers_from_all_spaces(self.p().cast(), self.p().cast());
        self.heap.m().need_to_remove_stress_concurrent_allocation_observer = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressConcurrentAllocationObserverVtable {
    pub destroy: unsafe fn(*mut StressConcurrentAllocationObserver),
    pub delete: unsafe fn(*mut StressConcurrentAllocationObserver),
    pub step: unsafe fn(*mut StressConcurrentAllocationObserver, i32, usize, usize),
    pub get_next_step_size: unsafe fn(*mut StressConcurrentAllocationObserver) -> isize,
}

pub static STRESS_CONCURRENT_ALLOCATION_OBSERVER_VTABLE: rt::Const<(
    rt::VTable<StressConcurrentAllocationObserverVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StressConcurrentAllocationObserverVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        step: |p0, p1, p2, p3| unsafe { (*p0).step(p1, p2, p3) },
        get_next_step_size: |p0| unsafe { Ptr::new(p0 as *mut AllocationObserver).get_next_step_size() },
    },
},));

pub unsafe fn return_null() -> usize { 0 }

impl Heap {
    #[cfg(not(feature = "libv8.so"))]
    /// Sets up the heap memory without creating any objects.
    pub unsafe fn set_up_spaces(&self) {
        // Ensure SetUpFromReadOnlySpace has been ran.
        rt::dcheck!(!self.read_only_space.is_null());
        if FlagValues::STICKY_MARK_BITS.to_value() {
            self.space[AllocationSpace::OLD_SPACE as usize]
                .assign(Ptr::to(&mut rt::scoped(make_unique_sticky_space(self.p())).0));
            self.m().old_space = self.space[AllocationSpace::OLD_SPACE as usize].get().cast();
        } else {
            self.space[AllocationSpace::OLD_SPACE as usize]
                .assign(Ptr::to(&mut rt::scoped(make_unique_old_space(self.p())).0));
            self.m().old_space = self.space[AllocationSpace::OLD_SPACE as usize].get().cast();
        }
        if !FlagValues::SINGLE_GENERATION.to_value() {
            if !FlagValues::STICKY_MARK_BITS.to_value() {
                if V8_FLAGS.minor_ms.to_value() {
                    self.space[AllocationSpace::NEW_SPACE as usize].assign(Ptr::to(
                        &mut rt::scoped(make_unique_paged_new_space(
                            self.p(),
                            self.initial_semispace_size,
                            self.min_semi_space_size,
                            self.max_semi_space_size,
                        ))
                        .0,
                    ));
                } else {
                    self.space[AllocationSpace::NEW_SPACE as usize].assign(Ptr::to(
                        &mut rt::scoped(make_unique_semi_space_new_space(
                            self.p(),
                            self.initial_semispace_size,
                            self.min_semi_space_size,
                            self.max_semi_space_size,
                        ))
                        .0,
                    ));
                }
                self.m().new_space = self.space[AllocationSpace::NEW_SPACE as usize].get().cast();
            }
            self.space[AllocationSpace::NEW_LO_SPACE as usize].assign(Ptr::to(
                &mut rt::scoped(make_unique_new_large_object_space(self.p(), self.new_space_capacity())).0,
            ));
            self.m().new_lo_space = self.space[AllocationSpace::NEW_LO_SPACE as usize].get().cast();
        }
        self.space[AllocationSpace::CODE_SPACE as usize]
            .assign(Ptr::to(&mut rt::scoped(make_unique_code_space(self.p())).0));
        self.m().code_space = self.space[AllocationSpace::CODE_SPACE as usize].get().cast();
        self.space[AllocationSpace::LO_SPACE as usize]
            .assign(Ptr::to(&mut rt::scoped(make_unique_old_large_object_space(self.p())).0));
        self.m().lo_space = self.space[AllocationSpace::LO_SPACE as usize].get().cast();
        self.space[AllocationSpace::CODE_LO_SPACE as usize]
            .assign(Ptr::to(&mut rt::scoped(make_unique_code_large_object_space(self.p())).0));
        self.m().code_lo_space = self.space[AllocationSpace::CODE_LO_SPACE as usize].get().cast();
        self.space[AllocationSpace::TRUSTED_SPACE as usize]
            .assign(Ptr::to(&mut rt::scoped(make_unique_trusted_space(self.p())).0));
        self.m().trusted_space = self.space[AllocationSpace::TRUSTED_SPACE as usize].get().cast();
        self.space[AllocationSpace::TRUSTED_LO_SPACE as usize]
            .assign(Ptr::to(&mut rt::scoped(make_unique_trusted_large_object_space(self.p())).0));
        self.m().trusted_lo_space = self.space[AllocationSpace::TRUSTED_LO_SPACE as usize].get().cast();
        if self.isolate().is_shared_space_isolate() {
            // DCHECK(!v8_flags.sticky_mark_bits);
            self.space[AllocationSpace::SHARED_SPACE as usize]
                .assign(Ptr::to(&mut rt::scoped(make_unique_shared_space(self.p())).0));
            self.m().shared_space = self.space[AllocationSpace::SHARED_SPACE as usize].get().cast();
            self.space[AllocationSpace::SHARED_LO_SPACE as usize]
                .assign(Ptr::to(&mut rt::scoped(make_unique_shared_large_object_space(self.p())).0));
            self.m().shared_lo_space = self.space[AllocationSpace::SHARED_LO_SPACE as usize].get().cast();
            self.space[AllocationSpace::SHARED_TRUSTED_SPACE as usize]
                .assign(Ptr::to(&mut rt::scoped(make_unique_shared_trusted_space(self.p())).0));
            self.m().shared_trusted_space = self.space[AllocationSpace::SHARED_TRUSTED_SPACE as usize].get().cast();
            self.space[AllocationSpace::SHARED_TRUSTED_LO_SPACE as usize]
                .assign(Ptr::to(&mut rt::scoped(make_unique_shared_trusted_large_object_space(self.p())).0));
            self.m().shared_trusted_lo_space =
                self.space[AllocationSpace::SHARED_TRUSTED_LO_SPACE as usize].get().cast();
        }
        if self.isolate().has_shared_space() {
            let heap = self.isolate().shared_space_isolate().heap_mut();
            self.m().shared_allocation_space = heap.shared_space.cast();
            self.m().shared_lo_allocation_space = heap.shared_lo_space.cast();
            self.m().shared_trusted_allocation_space = heap.shared_trusted_space;
            self.m().shared_trusted_lo_allocation_space = heap.shared_trusted_lo_space;
        }
        self.main_thread_local_heap().set_up_main_thread();
        let startup_time = TimeTicks::now();
        self.tracer.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<GCTracer>()).cast::<GCTracer>();
            p.construct(self.p(), startup_time, GarbageCollectionReason::Unknown);
            p
        });
        self.array_buffer_sweeper.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<ArrayBufferSweeper>()).cast::<ArrayBufferSweeper>();
            p.construct(self.p());
            p
        });
        self.memory_measurement.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<MemoryMeasurement>()).cast::<MemoryMeasurement>();
            p.construct(self.isolate());
            p
        });
        if V8_FLAGS.memory_reducer.to_value() {
            self.memory_reducer
                .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(MemoryReducerBase::create(self.p())).0));
        }
        if TracingFlags::is_gc_stats_enabled() {
            self.live_object_stats.reset::<(), (), (), ()>({
                let p = rt::operator_new(size_of::<ObjectStats>()).cast::<ObjectStats>();
                p.construct(self.p());
                p
            });
            self.dead_object_stats.reset::<(), (), (), ()>({
                let p = rt::operator_new(size_of::<ObjectStats>()).cast::<ObjectStats>();
                p.construct(self.p());
                p
            });
        }
        if AllocationTrackerForDebugging::is_needed() {
            self.allocation_tracker_for_debugging.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique_allocation_tracker_for_debugging(self.p())).0,
            ));
        }
        log!(self.isolate, int_ptr_t_event(c"heap-capacity".p(), self.capacity() as isize));
        log!(self.isolate, int_ptr_t_event(c"heap-available".p(), self.available() as isize));
        self.set_get_externally_allocated_memory_in_bytes_callback(Some(return_null));
        if !self.new_space().is_null() || FlagValues::STICKY_MARK_BITS.to_value() {
            self.minor_gc_job.reset::<(), (), (), ()>({
                let p = rt::operator_new(size_of::<MinorGCJob>()).cast::<MinorGCJob>();
                p.construct(self.p());
                p
            });
        }
        if V8_FLAGS.stress_marking.to_value() > 0 {
            self.m().stress_marking_percentage = self.next_stress_marking_limit();
        }
        if self.is_stressing_scavenge() {
            let p = rt::operator_new(size_of::<StressScavengeObserver>()).cast::<StressScavengeObserver>();
            p.construct(self.p());
            self.m().stress_scavenge_observer = p;
            self.allocator().new_space_allocator().add_allocation_observer(self.stress_scavenge_observer.cast());
        }
        if V8_FLAGS.memory_balancer.to_value() {
            self.mb.reset_ptr({
                let p = rt::operator_new(size_of::<MemoryBalancer>()).cast::<MemoryBalancer>();
                p.construct(self.p(), startup_time);
                p
            });
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_foreground_task_runner(&self, priority: TaskPriority) -> shared_ptr<TaskRunner> {
        V8::get_current_platform().get_foreground_task_runner_with_priority(self.isolate().cast(), priority)
    }

    /// Invoked once for the process from V8::Initialize.
    pub unsafe fn initialize_once_per_process() {
        HeapAllocator::initialize_once_per_process();
        MemoryAllocator::initialize_once_per_process();
        if V8_FLAGS.predictable.to_value() {
            WorklistBase::enforce_predictable_order();
        }
    }

    pub unsafe fn print_max_marking_limit_reached(&self) {
        printf(
            c"\n### Maximum marking limit reached = %.02lf\n".p(),
            rt::va!(self.max_marking_limit_reached.load(MEMORY_ORDER_RELAXED)),
        );
    }

    pub unsafe fn print_max_new_space_size_reached(&self) {
        printf(
            c"\n### Maximum new space size reached = %.02lf\n".p(),
            rt::va!(self.stress_scavenge_observer.max_new_space_size_reached()),
        );
    }

    pub unsafe fn next_stress_marking_limit(&self) -> i32 {
        self.isolate().fuzzer_rng().next_int_with_max(V8_FLAGS.stress_marking.to_value().wrapping_add(1) as i32)
    }

    /// Notifies the heap that is ok to start marking or other activities that
    /// should not happen during deserialization.
    pub unsafe fn notify_deserialization_complete(&self) {
        // There are no concurrent/background threads yet.
        self.safepoint().assert_main_thread_is_only_thread();
        self.free_main_thread_linear_allocation_areas();
        if V8_FLAGS.stress_concurrent_allocation.to_value() {
            self.stress_concurrent_allocation_observer.reset::<(), (), (), ()>(
                rt::new_at(
                    rt::operator_new(size_of::<StressConcurrentAllocationObserver>())
                        .cast::<StressConcurrentAllocationObserver>(),
                    StressConcurrentAllocationObserver::new(self.p()),
                )
                .cast(),
            );
            self.add_allocation_observers_to_all_spaces(
                self.stress_concurrent_allocation_observer.get(),
                self.stress_concurrent_allocation_observer.get(),
            );
            self.m().need_to_remove_stress_concurrent_allocation_observer = true;
        }
        // Deserialization will never create objects in new space.
        rt::dcheck!(self.new_space().is_null() || self.new_space().cast::<BaseSpace>().size() == 0);
        rt::dcheck!(self.new_lo_space().is_null() || self.new_lo_space().size() == 0);
        self.m().deserialization_complete = true;
    }

    pub unsafe fn notify_bootstrap_complete(&self) {
        // This function is invoked for each native context creation. We are
        // interested only in the first native context.
        if self.old_generation_capacity_after_bootstrap == 0 {
            self.m().old_generation_capacity_after_bootstrap = self.old_generation_capacity();
        }
    }

    pub unsafe fn notify_old_generation_expansion(
        &self,
        local_heap: Ptr<LocalHeap>,
        space: AllocationSpace,
        chunk_metadata: Ptr<MutablePage>,
        notification_origin: OldGenerationExpansionNotificationOrigin,
    ) {
        // Pages created during bootstrapping may contain immortal immovable objects.
        if !self.deserialization_complete() {
            rt::dcheck!(!matches!(BaseSpace::identity(&*chunk_metadata.owner()), AllocationSpace::NEW_SPACE));
            chunk_metadata.mark_never_evacuate();
        }
        if is_any_code_space(space) {
            self.isolate().add_code_memory_chunk(chunk_metadata);
        }
        // Don't notify MemoryReducer when calling from client heap as otherwise not
        // thread safe.
        let memory_reducer_activation_threshold = (1 * MB) as usize;
        if local_heap.is_main_thread_for(self.p())
            && !self.memory_reducer().is_null()
            && self.old_generation_capacity_after_bootstrap != 0
            && self.ms_count == 0
            && self.old_generation_capacity()
                >= self.old_generation_capacity_after_bootstrap.wrapping_add(memory_reducer_activation_threshold)
            && matches!(notification_origin, OldGenerationExpansionNotificationOrigin::FromSameHeap)
            && V8_FLAGS.memory_reducer_for_small_heaps.to_value()
        {
            self.memory_reducer().notify_possible_garbage();
        }
    }

    pub unsafe fn set_embedder_roots_handler(&self, handler: Ptr<EmbedderRootsHandler>) {
        self.m().embedder_roots_handler = handler;
    }

    pub unsafe fn get_embedder_roots_handler(&self) -> Ptr<EmbedderRootsHandler> { self.embedder_roots_handler }

    pub unsafe fn attach_cpp_heap(&self, cpp_heap: Ptr<v8_cppgc::CppHeap>) {
        // Only a single CppHeap can be attached at a time.
        check!(!self.owning_cpp_heap.to_bool(), c"!owning_cpp_heap_");
        rt::check!(
            self.incremental_marking().is_null() || !self.incremental_marking().is_marking(),
            v8_fatal,
            c"incremental_marking() implies !incremental_marking()->IsMarking()"
        );
        CppHeap::from(cpp_heap).attach_isolate(self.isolate());
        self.m().cpp_heap = cpp_heap;
    }

    /// Returns the isolate that the CppHeap which allocated the cppgc object
    /// `object` is attached to, or null once it's detached (e.g. in its final GC
    /// during the isolate's teardown).
    pub unsafe fn isolate_for_cpp_heap_finalizers(object: Ptr<rt::c_void>) -> Ptr<Isolate> {
        let cpp_heap = BasePageHandle::from_payload(object)
            .heap_handle()
            .cast::<u8>()
            .sub(offset_of!(CppHeap, base_heap_base.base_heap_handle))
            .cast::<CppHeap>();
        cpp_heap.isolate()
    }

    pub unsafe fn overridden_stack_state(&self) -> optional_2<EmbedderStackState> {
        if !self.embedder_stack_state_origin.to_bool() {
            return optional_2::new();
        }
        optional_2::from_value_2(self.embedder_stack_state)
    }

    pub unsafe fn set_stack_start(&self) {
        // If no main thread local heap has been set up (we're still in the
        // deserialization process), we don't need to set the stack start.
        if self.main_thread_local_heap.is_null() {
            return;
        }
        let actual_stack_start = Stack::get_effective_stack_start().to_void_ptr();
        let check_for_tls = self.should_check_for_tls_on_stack();
        // Because of v8::Locker an isolate might be migrated between threads. In such
        // situations the provided stack start marker should only be used on the right
        // thread.
        if !self.stack_start_marker.is_null()
            && actual_stack_start >= self.stack_start_marker
            && self.stack_start_marker.raw() as usize >= get_current_stack_position()
        {
            self.stack_mut().set_stack_start(self.stack_start_marker, check_for_tls);
        } else {
            self.stack_mut().set_stack_start(actual_stack_start, check_for_tls);
        }
    }

    pub unsafe fn stack_mut(&self) -> Ptr<stack::Stack> {
        check_not_null!(self.main_thread_local_heap, c"(main_thread_local_heap_) != nullptr");
        self.main_thread_local_heap.stack.p()
    }

    pub unsafe fn stack(&self) -> Ptr<stack::Stack> {
        check_not_null!(self.main_thread_local_heap, c"(main_thread_local_heap_) != nullptr");
        self.main_thread_local_heap.stack.p()
    }

    pub unsafe fn should_check_for_tls_on_stack(&self) -> bool {
        let cpp_heap = CppHeap::from(self.cpp_heap);
        if !cpp_heap.is_null() {
            return cpp_heap.should_check_for_tls_on_stack();
        }
        true
    }

    /// Sets the tear_down state, so no new GC tasks get posted.
    pub unsafe fn start_tear_down(&self) {
        // This may invoke a GC in case marking is running to get us into a
        // well-defined state for tear down.
        CppHeap::from(self.cpp_heap).start_detaching_isolate();
        // Stressing incremental marking should make it likely to force a GC here with
        // a CppHeap present. Stress compaction serves as a more deterministic way to
        // trigger such a GC.
        if V8_FLAGS.stress_compaction.to_value() {
            self.collect_garbage(
                AllocationSpace::OLD_SPACE,
                GarbageCollectionReason::Testing,
                NO_GC_CALLBACK_FLAGS,
                PerformHeapLimitCheck::new(true),
                PerformIneffectiveMarkCompactCheck::new(true),
            );
        }
        // the heap during teardown.
        self.complete_sweeping_full(CompleteSweepingReason::TearDown);
        if V8_FLAGS.concurrent_marking.to_value() {
            self.concurrent_marking().pause();
        }
        self.set_gc_state(HeapState::TEAR_DOWN);
        // Background threads may allocate and block until GC is performed. However
        // this might never happen when the main thread tries to quit and doesn't
        // process the event queue anymore. Avoid this deadlock by allowing all
        // allocations after tear down was requested to make sure all background
        // threads finish.
        self.collection_barrier.notify_shutdown_requested();
        // Main thread isn't going to allocate anymore.
        self.main_thread_local_heap().free_linear_allocation_areas();
        self.free_main_thread_linear_allocation_areas();
    }

    /// Destroys all data that might require the shared heap.
    pub unsafe fn tear_down_with_shared_heap(&self) {
        rt::dcheck!(matches!(self.gc_state(), HeapState::TEAR_DOWN));
        // Assert that there are no background threads left and no executable memory
        // chunks are unprotected.
        self.safepoint().assert_main_thread_is_only_thread();
        // Now that all threads are stopped, verify the heap before tearing down the
        // heap/isolate.
        // Might use the external pointer which might be in the shared heap.
        self.external_string_table.tear_down();
        // Publish shared object worklist for the main thread if incremental marking
        // is enabled for the shared heap.
        self.main_thread_local_heap().marking_barrier().publish_shared_if_needed();
    }

    /// Destroys all memory allocated by the heap.
    pub unsafe fn tear_down(&self) {
        rt::dcheck!(matches!(self.gc_state(), HeapState::TEAR_DOWN));
        // Assert that there are no background threads left and no executable memory
        // chunks are unprotected.
        self.safepoint().assert_main_thread_is_only_thread();
        rt::dcheck!(self.concurrent_marking().is_stopped());
        // It's too late for Heap::verify() here, as parts of the Isolate are
        // already gone by the time this is called.

        if V8_FLAGS.fuzzer_gc_analysis.to_value() {
            if V8_FLAGS.stress_marking.to_value() > 0 {
                self.print_max_marking_limit_reached();
            }
            if self.is_stressing_scavenge() {
                self.print_max_new_space_size_reached();
            }
        }
        CppHeap::from(self.cpp_heap).detach_isolate();
        self.m().cpp_heap = Ptr::null();
        self.isolate
            .run_release_cpp_heap_callback(unique_ptr::from_unique_ptr_2::<_, HeapBase>(self.owning_cpp_heap.p()));
        self.minor_gc_job.reset::<(), (), (), ()>(Ptr::null());
        if self.need_to_remove_stress_concurrent_allocation_observer {
            self.remove_allocation_observers_from_all_spaces(
                self.stress_concurrent_allocation_observer.get(),
                self.stress_concurrent_allocation_observer.get(),
            );
        }
        self.stress_concurrent_allocation_observer.reset::<(), (), (), ()>(Ptr::null());
        if self.is_stressing_scavenge() {
            self.allocator().new_space_allocator().remove_allocation_observer(self.stress_scavenge_observer.cast());
            if !self.stress_scavenge_observer.is_null() {
                self.stress_scavenge_observer.delete();
            }
            self.m().stress_scavenge_observer = Ptr::null();
        }
        if self.mark_compact_collector.to_bool() {
            self.mark_compact_collector.tear_down();
            self.mark_compact_collector.reset::<(), (), (), ()>(Ptr::null());
        }
        if self.minor_mark_sweep_collector.to_bool() {
            self.minor_mark_sweep_collector.tear_down();
            self.minor_mark_sweep_collector.reset::<(), (), (), ()>(Ptr::null());
        }
        self.sweeper.tear_down();
        self.sweeper.reset::<(), (), (), ()>(Ptr::null());
        self.scavenger_collector.reset::<(), (), (), ()>(Ptr::null());
        self.array_buffer_sweeper.reset::<(), (), (), ()>(Ptr::null());
        self.incremental_marking.reset::<(), (), (), ()>(Ptr::null());
        self.concurrent_marking.reset::<(), (), (), ()>(Ptr::null());
        self.memory_measurement.reset::<(), (), (), ()>(Ptr::null());
        self.allocation_tracker_for_debugging.reset::<(), (), (), ()>(Ptr::null());
        self.ephemeron_remembered_set.reset::<(), (), (), ()>(Ptr::null());
        if !eq_unique_ptr(self.memory_reducer, Ptr::null()) {
            self.memory_reducer.reset::<(), (), (), ()>(Ptr::null());
        }
        self.live_object_stats.reset::<(), (), (), ()>(Ptr::null());
        self.dead_object_stats.reset::<(), (), (), ()>(Ptr::null());
        self.m().embedder_roots_handler = Ptr::null();
        self.tracer.reset::<(), (), (), ()>(Ptr::null());
        let mut i = AllocationSpace::FIRST_MUTABLE_SPACE as i32;
        while i <= AllocationSpace::LAST_MUTABLE_SPACE as i32 {
            self.space
                .p()
                .cast::<unique_ptr<Space, default_delete<Space>>>()
                .offset(i as isize)
                .reset::<(), (), (), ()>(Ptr::null());
            i += 1;
        }
        self.m().read_only_space = Ptr::null();
        self.memory_allocator_mut().tear_down();
        let mut next: Ptr<StrongRootsEntry> = Ptr::null();
        let mut current = self.strong_roots_head;
        while !current.is_null() {
            next = current.next;
            if !current.is_null() {
                rt::operator_delete(current.cast::<rt::c_void>());
            }
            current = next;
        }
        self.m().strong_roots_head = Ptr::null();
        self.memory_allocator.reset::<(), (), (), ()>(Ptr::null());
        self.limits.reset_ptr(Ptr::null());
        self.heap_profiler.reset::<(), (), (), ()>(Ptr::null());
    }

    pub unsafe fn is_free_space_valid(&self, object: Ptr<FreeSpace>) -> bool {
        let free_space_map = self.isolate().root(RootIndex::FreeSpaceMap);
        {
            rt::check!(
                !self.deserialization_complete() || object.map_slot().contains_map_value(free_space_map.ptr()),
                v8_fatal,
                c"!deserialization_complete() || object->map_slot().contains_map_value(free_space_map.ptr())"
            );
        }
        let _cmp = cmp_le_impl_lhs_i32::<usize>(
            offset_of!(FreeSpace, next) + TAGGED_SIZE as usize,
            object.size_with_relaxed_load_tag(RELAXED_LOAD),
        );
        rt::check!(_cmp, v8_fatal, c"__builtin_offsetof(FreeSpace, next_) + kTaggedSize <= object->size(kRelaxedLoad)");
        true
    }

    // ===========================================================================
    // Prologue/epilogue callback methods.========================================
    // ===========================================================================

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn add_gc_prologue_callback(
        &self,
        callback: Option<unsafe fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        gc_type: GCType,
        data: Ptr<rt::c_void>,
    ) {
        self.gc_prologue_callbacks.add(callback, self.isolate().cast(), gc_type, data);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn remove_gc_prologue_callback(
        &self,
        callback: Option<unsafe fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        self.gc_prologue_callbacks.remove(callback, data);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn add_gc_epilogue_callback(
        &self,
        callback: Option<unsafe fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        gc_type: GCType,
        data: Ptr<rt::c_void>,
    ) {
        self.gc_epilogue_callbacks.add(callback, self.isolate().cast(), gc_type, data);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn remove_gc_epilogue_callback(
        &self,
        callback: Option<unsafe fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        self.gc_epilogue_callbacks.remove(callback, data);
    }

    pub unsafe fn add_global_gc_roots_provider(&self, provider: Ptr<GCRootsProvider>) {
        let _guard = rt::scoped(MutexGuard::new(self.global_gc_roots_providers_mutex.p()));
        self.global_gc_roots_providers.push_back(provider);
    }

    pub unsafe fn remove_global_gc_roots_provider(&self, provider: Ptr<GCRootsProvider>) {
        let _guard = rt::scoped(MutexGuard::new(self.global_gc_roots_providers_mutex.p()));
        let it = find::<_, _, *mut GCRootsProvider>(
            self.global_gc_roots_providers.begin_mut(),
            self.global_gc_roots_providers.end_mut(),
            provider.p(),
        );
        // DCHECK_NE(it, global_gc_roots_providers.end());
        *it.m() = *self.global_gc_roots_providers.back_mut();
        self.global_gc_roots_providers.pop_back(1);
    }
}

pub unsafe fn compact_weak_array_list(
    heap: Ptr<Heap>,
    array: Handle_2<WeakArrayList>,
    allocation: AllocationType,
) -> Handle_2<WeakArrayList> {
    let array_len = *Ptr::to(&mut array.length()).value_move();
    if array_len == 0 {
        return array;
    }
    let new_length = array.count_live_weak_references();
    if new_length == array_len {
        return array;
    }
    let new_array = WeakArrayList::ensure_space(
        heap.isolate(),
        Handle_2::from_handle_read_only(handle::<_, Handle<ReadOnly<WeakArrayList>>>(
            ReadOnlyRoots::from_heap(heap).empty_weak_array_list(),
            heap.isolate(),
        )),
        new_length,
        allocation,
    );
    // Allocation might have caused GC and turned some of the elements into
    // cleared weak heap objects. Count the number of live references again and
    // fill in the new array.
    let mut copy_to: u32 = 0;
    for i in 0..array_len {
        let element = array.get(i);
        if element.is_cleared_weak() {
            continue;
        }
        new_array.set_maybe_object(copy_to, element, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        copy_to = copy_to.wrapping_add(1);
    }
    new_array.set_length(copy_to);
    new_array
}

impl Heap {
    pub unsafe fn compact_weak_array_lists(&self) {
        // Find known PrototypeUsers and compact them.
        rt::scoped!(VectorPrototypeInfo, prototype_infos = VectorPrototypeInfo::new());
        {
            rt::object!(iterator = HeapObjectIterator::construct(self.p(), HeapObjectsFiltering::NoFiltering));
            let mut o = iterator.next();
            while !o.is_null() {
                if is_prototype_info_heap_object(o) {
                    let prototype_info = cast::<PrototypeInfo, HeapObject, _, Tagged<PrototypeInfo>>(o);
                    if is_weak_array_list(prototype_info.prototype_users().base) {
                        prototype_infos.emplace_back_with_arg::<Handle_2<PrototypeInfo>, _>(handle::<
                            _,
                            Handle_2<PrototypeInfo>,
                        >(
                            prototype_info,
                            self.isolate(),
                        ));
                    }
                }
                o = iterator.next();
            }
        }
        for prototype_info in rt::each(prototype_infos.begin_mut().__i, prototype_infos.end_mut().__i) {
            let array = <DirectHandle<WeakArrayList>>::with_object(
                cast::<WeakArrayList, Union<Smi, WeakArrayList>, _, Tagged<WeakArrayList>>(
                    prototype_info.prototype_users(),
                ),
                self.isolate(),
            );
            // DCHECK(in_old_space(*array) || *array == ReadOnlyRoots(this).empty_weak_array_list());
            let new_array = PrototypeUsers::compact(
                array,
                self.p(),
                Some(JSObject::prototype_registry_compaction_callback_plain),
                AllocationType::Old,
            );
            prototype_info
                .set_prototype_users(TaggedUnion::from_tagged(new_array), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        // Find known WeakArrayLists and compact them.
        let mut scripts = Handle_2::with_object(self.script_list(), self.isolate());
        // DCHECK(in_old_space(*scripts));
        scripts = compact_weak_array_list(self.p(), scripts, AllocationType::Old);
        self.set_script_list(scripts.deref());
    }

    pub unsafe fn add_retained_maps(&self, context: DirectHandle<NativeContext>, maps: Vector<Handle_2<Map>>) {
        let mut number_of_new_maps: u32 = 0;
        for at_1 in rt::each(maps.begin(), maps.end()) {
            let map = <DirectHandle<Map>>::from_handle(*at_1);
            // DCHECK(!HeapLayout::in_any_shared_space(*map));
            if !map.is_in_retained_map_list() {
                number_of_new_maps = number_of_new_maps.wrapping_add(1);
            }
        }
        if number_of_new_maps == 0 {
            return;
        }
        let mut array = Handle_2::with_object(
            cast::<WeakArrayList, Object, _, Tagged<WeakArrayList>>(context.retained_maps()),
            self.isolate(),
        );
        let array_len = *Ptr::to(&mut array.length()).value_move();
        let array_cap = *Ptr::to(&mut array.capacity()).value_move();
        let new_maps_size = number_of_new_maps.wrapping_mul(Self::RETAIN_MAP_ENTRY_SIZE as u32);
        if array_len.wrapping_add(new_maps_size) > array_cap {
            self.compact_retained_maps(array.deref());
        }
        let mut cur_length = *Ptr::to(&mut array.length()).value_move();
        array = WeakArrayList::ensure_space(
            self.isolate(),
            array,
            cur_length.wrapping_add(new_maps_size),
            AllocationType::Young,
        );
        if array.deref().base.base.ne(context.retained_maps().base) {
            context.set_retained_maps(TaggedObject::from_tagged_impl(array.deref().base.base));
        }
        let raw_array = array.deref();
        for at_2 in rt::each(maps.begin(), maps.end()) {
            let map = <DirectHandle<Map>>::from_handle(*at_2);
            if map.is_in_retained_map_list() {
                continue;
            }
            raw_array.set_maybe_object(
                cur_length,
                TaggedUnion::from_tagged_weak(make_weak(map.deref())),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            raw_array.set(cur_length.wrapping_add(1), Smi::from_int(V8_FLAGS.retain_maps_for_n_gc.to_value()));
            cur_length = cur_length.wrapping_add(Self::RETAIN_MAP_ENTRY_SIZE as u32);
            raw_array.set_length(cur_length);
            map.set_is_in_retained_map_list(true);
        }
    }

    pub unsafe fn compact_retained_maps(&self, retained_maps: Tagged<WeakArrayList>) {
        let length = *Ptr::to(&mut retained_maps.length()).value_move();
        let mut new_length: u32 = 0;
        // This loop compacts the array by removing cleared weak cells.
        let mut i: u32 = 0;
        while i < length {
            'next: {
                let maybe_object = retained_maps.get(i);
                if maybe_object.is_cleared_weak() {
                    break 'next;
                }
                rt::dcheck!(maybe_object.base.is_weak_weak());
                let age = retained_maps.get(i + 1);
                rt::dcheck!(is_smi(age.base));
                if i != new_length {
                    retained_maps.set_maybe_object(new_length, maybe_object, WriteBarrierMode::UPDATE_WRITE_BARRIER);
                    retained_maps.set_maybe_object(
                        new_length.wrapping_add(1),
                        age,
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
                new_length = new_length.wrapping_add(Self::RETAIN_MAP_ENTRY_SIZE as u32);
            }
            i = i.wrapping_add(Self::RETAIN_MAP_ENTRY_SIZE as u32);
        }
        let undefined = ReadOnlyRoots::from_heap(self.p()).undefined_value().base.base;
        for i in new_length..length {
            retained_maps.set_maybe_object(i, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object(undefined), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        if new_length != length {
            retained_maps.set_length(new_length);
        }
    }

    pub unsafe fn fatal_process_out_of_memory(&self, location: Ptr<i8>) -> ! {
        V8::fatal_process_out_of_memory(self.isolate(), location, HEAP_OOM.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckHandleCountVisitor {
    pub base: RootVisitor,
    pub handle_count: isize,
}

rt::derives!(CheckHandleCountVisitor, base: RootVisitor);

impl CheckHandleCountVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: RootVisitor::new(), handle_count: 0 };
        this.vptr = Ptr::new(rt::table!(CHECK_HANDLE_COUNT_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CHECK_HANDLE_COUNT_VISITOR_VTABLE));
        let _cmp = HandleScope::CHECK_HANDLE_THRESHOLD as isize > self.handle_count;
        rt::check!(_cmp, v8_fatal, c"HandleScope::kCheckHandleThreshold > handle_count_");
        RootVisitor::destroy(self);
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        self.m().handle_count = self.handle_count.wrapping_add(end.sub(start.base) as isize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckHandleCountVisitorVtable {
    pub destroy: unsafe fn(*mut CheckHandleCountVisitor),
    pub delete: unsafe fn(*mut CheckHandleCountVisitor),
    pub visit_root_pointers: unsafe fn(*mut CheckHandleCountVisitor, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut CheckHandleCountVisitor, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut CheckHandleCountVisitor, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut CheckHandleCountVisitor, usize, usize),
    pub synchronize: unsafe fn(*mut CheckHandleCountVisitor, u32),
    pub collector: unsafe fn(*const CheckHandleCountVisitor) -> i32,
}

impl rt::Destroy for CheckHandleCountVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut CheckHandleCountVisitor) { CheckHandleCountVisitor::destroy(&*this) }
}

pub static CHECK_HANDLE_COUNT_VISITOR_VTABLE: rt::Const<(rt::VTable<CheckHandleCountVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CheckHandleCountVisitorVtable {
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

impl Heap {
    pub unsafe fn check_handle_count(&self) {
        rt::scoped!(CheckHandleCountVisitor, v = CheckHandleCountVisitor::new());
        self.isolate.handle_scope_implementer().iterate(v.p().cast());
    }

    pub unsafe fn insert_into_remembered_set_from_code(chunk: Ptr<MutablePage>, slot_offset: usize) -> i32 {
        // This is called during runtime by a builtin, therefore it is run in the main
        // thread.
        rt::dcheck!(LocalHeap::current().is_main_thread());
        RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::insert::<
            { AccessMode::NON_ATOMIC as i32 },
            { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
            0,
        >(chunk, slot_offset);
        0
    }

    pub unsafe fn verify_skipped_write_barrier(object: usize, value: usize) { unreachable!() }

    pub unsafe fn verify_skipped_trusted_write_barrier(object: usize) { unreachable!() }

    pub unsafe fn clear_recorded_slot_range(&self, start: usize, end: usize, mode: SlotClearingMode) {
        let chunk = MemoryChunk::from_address(start);
        rt::dcheck!(!chunk.is_large_page());
        if !chunk.in_young_generation() {
            let page = sbx_cast_ptr::<NormalPage, _, CastTraitsNormalPage>(chunk.metadata());
            // This method will be invoked on objects in shared space for
            // internalization and string forwarding during GC.
            rt::dcheck!(
                matches!(BasePage::owner_identity(&*page), AllocationSpace::OLD_SPACE)
                    || matches!(BasePage::owner_identity(&*page), AllocationSpace::TRUSTED_SPACE)
                    || matches!(BasePage::owner_identity(&*page), AllocationSpace::SHARED_SPACE)
            );
            if matches!(mode, SlotClearingMode::Unconditional) || !page.sweeping_done() {
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::remove_range(
                    page.cast(),
                    start,
                    end,
                    EmptyBucketMode::KEEP_EMPTY_BUCKETS,
                );
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::remove_range(
                    page.cast(),
                    start,
                    end,
                    EmptyBucketMode::KEEP_EMPTY_BUCKETS,
                );
                RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::remove_range(
                    page.cast(),
                    start,
                    end,
                    EmptyBucketMode::KEEP_EMPTY_BUCKETS,
                );
            }
        }
    }
}

impl PagedSpaceIterator {
    pub unsafe fn next(&self) -> Ptr<PagedSpace> {
        rt::dcheck!(self.counter >= AllocationSpace::FIRST_GROWABLE_PAGED_SPACE as i32);
        while self.counter <= AllocationSpace::LAST_GROWABLE_PAGED_SPACE as i32 {
            let space = self.heap.paged_space({
                let v = self.counter;
                self.m().counter = v.wrapping_add(1);
                v
            });
            if !space.is_null() {
                return space;
            }
        }
        Ptr::null()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectsFilter {
    pub vptr: Ptr<rt::Table>,
}

impl HeapObjectsFilter {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(HEAP_OBJECTS_FILTER_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<HeapObjectsFilterVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectsFilterVtable {
    pub destroy: unsafe fn(*mut HeapObjectsFilter),
    pub delete: unsafe fn(*mut HeapObjectsFilter),
    pub skip_object: unsafe fn(*mut HeapObjectsFilter, usize) -> bool,
}

pub static HEAP_OBJECTS_FILTER_VTABLE: rt::Const<(rt::VTable<HeapObjectsFilterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HeapObjectsFilterVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            skip_object: |p0, p1| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnreachableObjectsFilter {
    pub base: HeapObjectsFilter,
    pub heap: Ptr<Heap>,
    pub reachable: UnorderedMapHeapObject,
}

rt::derives!(UnreachableObjectsFilter, base: HeapObjectsFilter);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitor {
    pub base_object_visitor_with_cage_bases: ObjectVisitorWithCageBases,
    pub base_root_visitor: RootVisitor,
    pub filter: Ptr<UnreachableObjectsFilter>,
    pub marking_stack: vector<TaggedHeapObject, allocator<TaggedHeapObject>>,
}

rt::derives!(MarkingVisitor, base_object_visitor_with_cage_bases: ObjectVisitorWithCageBases);

impl MarkingVisitor {
    #[inline]
    pub unsafe fn new(filter: Ptr<UnreachableObjectsFilter>) -> Self {
        let mut this = Self {
            base_object_visitor_with_cage_bases: ObjectVisitorWithCageBases::from_heap(filter.heap),
            base_root_visitor: RootVisitor::new(),
            filter,
            marking_stack: vector::new(),
        };
        this.vptr = Ptr::new(rt::table!(MARKING_VISITOR_VTABLE));
        this.base_root_visitor.vptr = Ptr::new(rt::table!(MARKING_VISITOR_VTABLE, 1));
        this
    }

    #[inline]
    pub unsafe fn visit_map_pointer(&self, object: TaggedHeapObject) {
        self.mark_heap_object(unchecked_cast_2::<_, Tagged<Map>>(object.map()).base);
    }

    #[inline]
    pub unsafe fn visit_pointers(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        self.mark_pointers_impl_compressed_object_slot(start, end);
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        self.mark_pointers_impl_compressed_maybe_object_slot(start, end);
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(&self, host: Tagged<Code>, slot: InstructionStreamSlot) {
        let maybe_code = slot.base.load_with_cage_base(self.code_cage_base());
        let mut heap_object = TaggedHeapObject::new();
        if maybe_code.get_heap_object_with_result_strong(heap_object.p()) {
            self.mark_heap_object(heap_object);
        }
    }

    #[inline]
    pub unsafe fn visit_code_target(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        let target = InstructionStream::from_target_address(rinfo.target_address());
        self.mark_heap_object(target.base);
    }

    #[inline]
    pub unsafe fn visit_embedded_pointer(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        self.mark_heap_object(rinfo.target_object());
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        self.mark_pointers_impl_full_object_slot(start, end);
    }

    #[inline]
    pub unsafe fn visit_compressed_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        self.mark_pointers_impl_off_heap_object_slot(start, end);
    }

    #[inline]
    pub unsafe fn transitive_closure(&self) {
        while !self.marking_stack.empty() {
            let obj = *self.marking_stack.back_mut();
            self.marking_stack.pop_back();
            visit_object(self.filter.heap.isolate(), obj, self.base.p());
        }
    }

    #[inline(always)]
    pub unsafe fn mark_pointers_impl_compressed_maybe_object_slot(
        &self,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        // Treat weak references as strong.
        let mut p = start;
        while p.lt(end.base) {
            let object = p.load_with_cage_base(self.cage_base());
            let mut heap_object = TaggedHeapObject::new();
            if object.get_heap_object_with_result_weak(heap_object.p()) {
                self.mark_heap_object(heap_object);
            }
            p.inc::<{ SLOT_DATA_SIZE_U32 }>();
        }
    }

    #[inline(always)]
    pub unsafe fn mark_pointers_impl_compressed_object_slot(
        &self,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        // Treat weak references as strong.
        let mut p = start;
        while p.lt(end.base) {
            let object = p.load_with_cage_base(self.cage_base());
            let mut heap_object = TaggedHeapObject::new();
            if object.get_heap_object_with_result_strong(heap_object.p()) {
                self.mark_heap_object(heap_object);
            }
            p.inc::<{ SLOT_DATA_SIZE_U32 }>();
        }
    }

    #[inline(always)]
    pub unsafe fn mark_pointers_impl_full_object_slot(&self, start: FullObjectSlot, end: FullObjectSlot) {
        // Treat weak references as strong.
        let mut p = start;
        while p.lt(end.base) {
            let object = p.load_with_cage_base(self.cage_base());
            let mut heap_object = TaggedHeapObject::new();
            if object.get_heap_object_with_result_strong(heap_object.p()) {
                self.mark_heap_object(heap_object);
            }
            p.inc::<{ SLOT_DATA_SIZE_USIZE }>();
        }
    }

    #[inline(always)]
    pub unsafe fn mark_pointers_impl_off_heap_object_slot(&self, start: OffHeapObjectSlot, end: OffHeapObjectSlot) {
        // Treat weak references as strong.
        let mut p = start;
        while p.base.base.lt(end.base.base) {
            let object = p.base.load_with_cage_base(self.cage_base());
            let mut heap_object = TaggedHeapObject::new();
            if object.get_heap_object_with_result_strong(heap_object.p()) {
                self.mark_heap_object(heap_object);
            }
            SlotBase::<OffHeapObjectSlot, u32, 4>::inc::<{ SLOT_DATA_SIZE_U32 }>(&p);
        }
    }

    #[inline(always)]
    pub unsafe fn mark_heap_object(&self, heap_object: TaggedHeapObject) {
        if is_inaccessible(heap_object) {
            return;
        }
        if self.filter.mark_as_reachable(heap_object) {
            self.marking_stack.push_back_copy(heap_object);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorVtable {
    pub destroy: unsafe fn(*mut MarkingVisitor),
    pub delete: unsafe fn(*mut MarkingVisitor),
    pub visit_pointers: unsafe fn(*mut MarkingVisitor, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut MarkingVisitor, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut MarkingVisitor, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut MarkingVisitor, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut MarkingVisitor, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut MarkingVisitor, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut MarkingVisitor, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut MarkingVisitor, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut MarkingVisitor, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut MarkingVisitor, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut MarkingVisitor, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut MarkingVisitor, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut MarkingVisitor, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut MarkingVisitor, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut MarkingVisitor, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut MarkingVisitor, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut MarkingVisitor, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut MarkingVisitor, usize, usize),
    pub visit_trusted_pointer_table_entry: unsafe fn(*mut MarkingVisitor, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut MarkingVisitor, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut MarkingVisitor, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut MarkingVisitor, usize),
    pub visit_root_pointers: unsafe fn(*mut MarkingVisitor, i32, *const i8, usize, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut MarkingVisitor, i32, *const i8, usize, usize),
}

impl rt::Destroy for MarkingVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut MarkingVisitor) { MarkingVisitor::destroy(&*this) }
}

impl UnreachableObjectsFilter {
    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        *self.p().cast::<HeapObjectsFilter>().m() = HeapObjectsFilter::new();
        self.m().vptr = Ptr::new(rt::table!(UNREACHABLE_OBJECTS_FILTER_VTABLE));
        self.m().heap = heap;
        self.m().reachable = UnorderedMapHeapObject::new();
        self.mark_reachable_objects();
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<UnreachableObjectsFilterVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(UNREACHABLE_OBJECTS_FILTER_VTABLE));
        self.reachable.destroy();
        HeapObjectsFilter::destroy(self);
    }

    #[inline]
    pub unsafe fn skip_object(&self, object: TaggedHeapObject) -> bool {
        // Space object iterators should skip free space or filler objects.
        rt::dcheck!(!heap_object::is_free_space_or_filler(object));
        // If the bucket corresponding to the object's chunk does not exist, or the
        // object is not found in the bucket, return true.
        let chunk = BasePage::from_heap_object_isolate(self.heap.isolate(), object);
        let it = self.reachable.find_mut_2(chunk.p());
        if unordered_map::eq(it, self.reachable.end_mut()) {
            return true;
        }
        !it.second.contains(object.p())
    }

    #[inline]
    pub unsafe fn mark_as_reachable(&self, object: TaggedHeapObject) -> bool {
        // If the bucket corresponding to the object's chunk does not exist, then
        // create an empty bucket.
        let mut chunk = BasePage::from_heap_object_isolate(self.heap.isolate(), object);
        let mut it = self.reachable.find_mut_2(chunk.p());
        if unordered_map::eq(it, self.reachable.end_mut()) {
            it = self
                .reachable
                .emplace_unique_ptr::<Ptr<BasePage>>(
                    chunk.p(),
                    Ptr::to(
                        &mut rt::scoped(make_unique::<
                            _,
                            unique_ptr<UnorderedSetHeapObject, default_delete<UnorderedSetHeapObject>>,
                        >(UnorderedSetHeapObject::new()))
                        .0,
                    ),
                )
                .first;
        }
        // Insert the object if not present; return whether it was indeed inserted.
        it.second.insert_copy(object.p()).second
    }
}

impl MarkingVisitor {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MARKING_VISITOR_VTABLE));
        self.m().base_root_visitor.vptr = Ptr::new(rt::table!(MARKING_VISITOR_VTABLE, 1));
        self.marking_stack.destroy();
        self.base_root_visitor.destroy();
        ObjectVisitorWithCageBases::destroy(self);
    }
}

pub static MARKING_VISITOR_VTABLE: rt::Const<(rt::VTable<MarkingVisitorVtable>, rt::VTable<RootVisitorVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: MarkingVisitorVtable {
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
                    Ptr::new(p0 as *mut ObjectVisitor)
                        .visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
                },
                visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                    Ptr::new(p0 as *mut ObjectVisitor)
                        .visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
                },
                visit_map_pointer: |p0, p1| unsafe { (*p0).visit_map_pointer(rt::same_bytes(p1)) },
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
            offset_to_top: -(offset_of!(MarkingVisitor, base_root_visitor) as isize),
            type_info: ptr::null(),
            slots: RootVisitorVtable {
                destroy: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MarkingVisitor, base_root_visitor))
                        .cast::<MarkingVisitor>()
                        .destroy()
                },
                delete: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MarkingVisitor, base_root_visitor))
                        .cast::<MarkingVisitor>()
                        .destroy();
                    rt::operator_delete(
                        Ptr::new(p0 as *mut u8).sub(offset_of!(MarkingVisitor, base_root_visitor)).cast::<rt::c_void>(),
                    );
                },
                visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MarkingVisitor, base_root_visitor))
                        .cast::<MarkingVisitor>()
                        .visit_root_pointers(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3), rt::same_bytes(p4))
                },
                visit_root_pointer: |p0, p1, p2, p3| unsafe {
                    (*p0).visit_root_pointer(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3))
                },
                visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MarkingVisitor, base_root_visitor))
                        .cast::<MarkingVisitor>()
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

impl UnreachableObjectsFilter {
    #[inline]
    pub unsafe fn mark_reachable_objects(&self) {
        rt::scoped!(MarkingVisitor, visitor = MarkingVisitor::new(self.p()));
        self.heap.stack_mut().set_marker_if_needed_and_callback(rt::function_ref!({
            let visitor = visitor.p();
            move || {
                self.heap.iterate_roots(
                    visitor.base_root_visitor.p(),
                    <EnumSet<SkipRoot>>::new(),
                    IterateRootsMode::MainIsolate,
                );
            }
        }));
        visitor.transitive_closure();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnreachableObjectsFilterVtable {
    pub destroy: unsafe fn(*mut UnreachableObjectsFilter),
    pub delete: unsafe fn(*mut UnreachableObjectsFilter),
    pub skip_object: unsafe fn(*mut UnreachableObjectsFilter, usize) -> bool,
}

pub static UNREACHABLE_OBJECTS_FILTER_VTABLE: rt::Const<(rt::VTable<UnreachableObjectsFilterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UnreachableObjectsFilterVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            skip_object: |p0, p1| unsafe { (*p0).skip_object(rt::same_bytes(p1)) },
        },
    },));

impl HeapObjectIterator {
    pub unsafe fn construct(&self, heap: Ptr<Heap>, filtering: HeapObjectsFiltering) {
        self.construct_with_safepoint_scope_or_nullptr(
            heap,
            {
                let p = rt::operator_new(size_of::<SafepointScope>()).cast::<SafepointScope>();
                p.construct_global_safepoint_for_shared_space_isolate_tag(
                    heap.isolate(),
                    GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE,
                );
                p
            },
            filtering,
        );
    }

    /// .. when already in a SafepointScope:
    pub unsafe fn construct_with_safepoint_scope(
        &self,
        heap: Ptr<Heap>,
        safepoint_scope: Ptr<SafepointScope>,
        filtering: HeapObjectsFiltering,
    ) {
        self.construct_with_safepoint_scope_or_nullptr(heap, Ptr::null(), filtering);
    }

    pub unsafe fn construct_with_safepoint_scope_or_nullptr(
        &self,
        heap: Ptr<Heap>,
        safepoint_scope_or_nullptr: Ptr<SafepointScope>,
        filtering: HeapObjectsFiltering,
    ) {
        self.m().heap = heap;
        self.m().safepoint_scope =
            unique_ptr::<SafepointScope, default_delete<SafepointScope>>::with_ptr(safepoint_scope_or_nullptr);
        self.m().filter = unique_ptr::<HeapObjectsFilter, default_delete<HeapObjectsFilter>>::new();
        self.space_iterator.construct(self.heap);
        self.m().object_iterator = unique_ptr::<ObjectIterator, default_delete<ObjectIterator>>::new();
        self.heap.make_heap_iterable(CompleteSweepingReason::HeapObjectIterator);
        match filtering {
            HeapObjectsFiltering::FilterUnreachable => {
                self.filter.assign(Ptr::to(&mut rt::scoped(make_unique_unreachable_objects_filter(self.heap)).0));
            }
            _ => {}
        }
        // Start the iteration.
        check!(self.space_iterator.has_next(), c"space_iterator_.HasNext()");
        self.object_iterator.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(self.space_iterator.next().get_object_iterator(self.heap)).0,
        ));
    }

    pub unsafe fn destroy(&self) {
        self.object_iterator.destroy::<(), (), (), ()>();
        self.space_iterator.destroy();
        self.filter.destroy::<(), (), (), ()>();
        self.safepoint_scope.destroy::<(), (), (), ()>();
    }

    pub unsafe fn next(&self) -> TaggedHeapObject {
        if !self.filter.to_bool() {
            return self.next_object();
        }
        let mut obj = self.next_object();
        while !obj.is_null() && self.filter.arrow().cast::<UnreachableObjectsFilter>().skip_object(obj) {
            obj = self.next_object();
        }
        obj
    }

    pub unsafe fn next_object(&self) -> TaggedHeapObject {
        // No iterator means we are done.
        if !self.object_iterator.to_bool() {
            return TaggedHeapObject::new();
        }
        let mut obj = self.object_iterator.next();
        // If the current iterator has more objects we are fine.
        if !obj.is_null() {
            return obj;
        }
        // Go though the spaces looking for one that has objects.
        while self.space_iterator.has_next() {
            self.object_iterator.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(self.space_iterator.next().get_object_iterator(self.heap)).0,
            ));
            obj = self.object_iterator.next();
            if !obj.is_null() {
                return obj;
            }
        }
        // Done with the last space.
        self.object_iterator.reset::<(), (), (), ()>(Ptr::null());
        TaggedHeapObject::new()
    }
}

impl Heap {
    pub unsafe fn update_total_gc_time(&self, duration: TimeDelta) { self.total_gc_time_ms.add_assign(duration); }

    pub unsafe fn get_external_strin_bytes_for_testing(&self) -> usize { self.external_string_table.get_bytes() }
}

impl ExternalStringTable {
    /// Restores internal invariant and gets rid of collected strings. Must be
    /// called after each Iterate*() that modified the strings.
    pub unsafe fn clean_up(&self) {
        let mut last: usize = 0;
        let mut bytes: usize = 0;
        let mut i: usize = 0;
        while i < self.old_strings.size() {
            'next: {
                let o = TaggedObject::from_tagged_impl(*self.old_strings.index_mut(i));
                if is_the_hole_object(o) {
                    break 'next;
                }
                // The real external string is already in one of these vectors and was or
                // will be processed. Re-processing it will add a duplicate to the vector.
                if is_thin_string(o) {
                    break 'next;
                }
                rt::dcheck!(is_external_string(o));
                rt::dcheck!(!HeapLayout::in_young_generation(o));
                *self.old_strings.index_mut(last).m() = o.base;
                last = last.wrapping_add(1);
                bytes =
                    bytes.wrapping_add(cast::<ExternalString, Object, _, Tagged<ExternalString>>(o).length() as usize);
            }
            i += 1;
        }
        self.old_strings.resize(last);
        self.m().bytes = bytes;
        if FlagValues::VERIFY_HEAP.to_value() {
            self.verify();
        }
    }

    /// Finalize all registered external strings and clear tables.
    pub unsafe fn tear_down(&self) {
        // The resources must be unaccounted while the isolate is alive, which the
        // resource wrapper finalizers can't guarantee: the CppHeap may outlive it.
        // TODO(crbug.com/562847435): Find a better solution.
        let mut i: usize = 0;
        while i < self.old_strings.size() {
            'next: {
                let o = TaggedObject::from_tagged_impl(*self.old_strings.index_mut(i));
                // Dont finalize thin strings.
                if is_thin_string(o) {
                    break 'next;
                }
                let wrapper =
                    cast::<ExternalString, Object, _, Tagged<ExternalString>>(o).resource_wrapper(self.heap.isolate());
                if !wrapper.is_null() {
                    wrapper.dispose_resource();
                }
            }
            i += 1;
        }
        self.old_strings.clear();
    }
}

impl Heap {
    /// The pages of the old generation that may have slots with pointers to the
    /// young generation. A page is added together with its first set of such slots,
    /// so that a scavenge doesn't have to look at all pages of the old generation.
    pub unsafe fn add_old_to_new_page(&self, page: Ptr<MutablePage>) {
        // The page may still belong to the new space if it gets promoted as a whole at
        // the end of this GC.
        let _guard = rt::scoped(MutexGuard::new(self.old_to_new_pages_mutex.p()));
        if page.old_to_new_pages_index() != MutablePage::NOT_IN_OLD_TO_NEW_PAGES {
            return;
        }
        page.set_old_to_new_pages_index(self.old_to_new_pages.size());
        self.old_to_new_pages.push_back_copy(page);
    }

    pub unsafe fn remove_old_to_new_page(&self, page: Ptr<MutablePage>) {
        let _guard = rt::scoped(MutexGuard::new(self.old_to_new_pages_mutex.p()));
        let index = page.old_to_new_pages_index();
        if index == MutablePage::NOT_IN_OLD_TO_NEW_PAGES {
            return;
        }
        // DCHECK_EQ(page, old_to_new_pages[index]);
        let last = *self.old_to_new_pages.back_mut();
        *self.old_to_new_pages.index_mut(index).m() = last;
        last.set_old_to_new_pages_index(index);
        self.old_to_new_pages.pop_back();
        page.set_old_to_new_pages_index(MutablePage::NOT_IN_OLD_TO_NEW_PAGES);
    }

    /// Returns the pages with such slots and forgets all others.
    pub unsafe fn get_old_to_new_pages(&self, ret: Ptr<vector<Ptr<MutablePage>, allocator<Ptr<MutablePage>>>>) {
        let _guard = rt::scoped(MutexGuard::new(self.old_to_new_pages_mutex.p()));
        let mut count: usize = 0;
        for page in rt::values(self.old_to_new_pages.begin_mut().__i, self.old_to_new_pages.end_mut().__i) {
            if !page.slot_set::<{ RememberedSetType::OLD_TO_NEW as u32 }>().is_null()
                || !page.typed_slot_set::<{ RememberedSetType::OLD_TO_NEW as u32 }>().is_null()
                || !page.slot_set::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>().is_null()
            {
                page.set_old_to_new_pages_index(count);
                *self
                    .old_to_new_pages
                    .index_mut({
                        let v = count;
                        count = v.wrapping_add(1);
                        v
                    })
                    .m() = page;
            } else {
                page.set_old_to_new_pages_index(MutablePage::NOT_IN_OLD_TO_NEW_PAGES);
            }
        }
        self.old_to_new_pages.resize(count);
        *ret.m() = vector::new_copy(self.old_to_new_pages.p());
    }

    /// For post mortem debugging.
    pub unsafe fn remember_unmapped_page(&self, mut page: usize, compacted: bool) {
        // Tag the page pointer to make it findable in the dump file.
        if compacted {
            page ^= (0xC1EAD & (NormalPage::PAGE_SIZE - 1)) as usize; // Cleared.
        } else {
            page ^= (0x1D1ED & (NormalPage::PAGE_SIZE - 1)) as usize; // I died.
        }
        *self.remembered_unmapped_pages.p().cast::<usize>().offset(self.remembered_unmapped_pages_index as isize).m() =
            page;
        self.m().remembered_unmapped_pages_index = self.remembered_unmapped_pages_index.wrapping_add(1);
        self.m().remembered_unmapped_pages_index %= Self::REMEMBERED_UNMAPPED_PAGES;
    }

    pub unsafe fn update_external_memory(&self, delta: isize) -> usize {
        let total_before = self.external_memory_total.fetch_add(delta as usize, MEMORY_ORDER_RELAXED);
        check_ge!(total_before as isize, delta.wrapping_neg(), c"static_cast<int64_t>(total_before) >= -delta");
        let total_after = total_before.wrapping_add(delta as usize);
        let low_since_mark_compact = self.limits().external_memory_low_since_last_gc();
        if total_after < low_since_mark_compact {
            self.limits().update_external_memory_low_since_last_gc(total_after);
        }
        if delta <= 0 {
            return total_after;
        }
        // Only load the current LocalHeap for allocations (delta > 0). This is
        // because GC worker threads (which don't have a LocalHeap) can free external
        // memory.
        let local_heap = LocalHeap::current();
        // update_external_memory() can only be called from the same isolate except for
        // the shared space isolate.
        rt::dcheck!(LocalHeap::current().heap() == self.p() || self.isolate().is_shared_space_isolate());
        let space: AllocationSpace =
            if self.p() == local_heap.heap() { AllocationSpace::OLD_SPACE } else { AllocationSpace::SHARED_SPACE };
        if self.reached_heap_limit() {
            self.collect_garbage_with_retry(local_heap, space, GarbageCollectionReason::ExternalMemoryPressure);
        } else if total_after > self.external_memory_limit_for_interrupt() {
            self.limits().update_external_memory_limit_for_interrupt(self.external_memory());
            let gc_callback_flags_for_external_memory =
                GC_CALLBACK_FLAG_SYNCHRONOUS_PHANTOM_CALLBACK_PROCESSING | GC_CALLBACK_FLAG_COLLECT_ALL_EXTERNAL_MEMORY;
            self.start_incremental_marking_if_allocation_limit_is_reached(
                local_heap,
                self.gc_flags_for_incremental_marking(),
                gc_callback_flags_for_external_memory,
            );
            if self.incremental_marking().is_major_marking() && self.allocation_limit_overshot_by_large_margin() {
                self.collect_garbage_with_retry(local_heap, space, GarbageCollectionReason::ExternalMemoryPressure);
            }
        }
        total_after
    }

    pub unsafe fn backing_store_bytes(&self) -> usize {
        self.external_string_table.get_bytes().wrapping_add(self.array_buffer_sweeper.get_bytes())
    }

    pub unsafe fn register_strong_roots(
        &self,
        label: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) -> Ptr<StrongRootsEntry> {
        // We're either on the main thread, or in a background thread with an active
        // local heap.
        rt::dcheck!(LocalHeap::current().is_running());
        let _guard = rt::scoped(MutexGuard::new(self.strong_roots_mutex.p()));
        let entry = rt::new_at(
            rt::operator_new(size_of::<StrongRootsEntry>()).cast::<StrongRootsEntry>(),
            StrongRootsEntry::new(label),
        );
        entry.m().start = start;
        entry.m().end = end;
        entry.m().prev = Ptr::null();
        entry.m().next = self.strong_roots_head;
        if !self.strong_roots_head.is_null() {
            rt::dcheck!(self.strong_roots_head.prev.is_null());
            self.strong_roots_head.m().prev = entry;
        }
        self.m().strong_roots_head = entry;
        entry
    }

    pub unsafe fn update_strong_roots(&self, entry: Ptr<StrongRootsEntry>, start: FullObjectSlot, end: FullObjectSlot) {
        entry.m().start = start;
        entry.m().end = end;
    }

    pub unsafe fn unregister_strong_roots(&self, entry: Ptr<StrongRootsEntry>) {
        // We're either on the main thread, or in a background thread with an active
        // local heap.
        rt::dcheck!(matches!(self.gc_state(), HeapState::MARK_COMPACT) || LocalHeap::current().is_running());
        let _guard = rt::scoped(MutexGuard::new(self.strong_roots_mutex.p()));
        let prev = entry.prev;
        let next = entry.next;
        if !prev.is_null() {
            prev.m().next = next;
        }
        if !next.is_null() {
            next.m().prev = prev;
        }
        if self.strong_roots_head == entry {
            rt::dcheck!(prev.is_null());
            self.m().strong_roots_head = next;
        }
        if !entry.is_null() {
            rt::operator_delete(entry.cast::<rt::c_void>());
        }
    }

    pub unsafe fn set_builtins_constants_table_2(&self, cache: Tagged<FixedArray>) {
        self.set_builtins_constants_table(cache);
    }

    pub unsafe fn set_detached_contexts_2(&self, detached_contexts: Tagged<WeakArrayList>) {
        self.set_detached_contexts(detached_contexts);
    }

    pub unsafe fn has_dirty_js_finalization_registries(&self) -> bool {
        !is_undefined_object(self.dirty_js_finalization_registries_list())
    }

    pub unsafe fn post_finalization_registry_cleanup_task_if_needed(&self) {
        // Only one cleanup task is posted at a time.
        if !self.has_dirty_js_finalization_registries() || self.is_finalization_registry_cleanup_task_posted {
            return;
        }
        rt::scoped!(unique_ptr<FinalizationRegistryCleanupTask, default_delete<FinalizationRegistryCleanupTask>>, task = make_unique_finalization_registry_cleanup_task(self.p()));
        self.task_runner.post_non_nestable_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_finalization_registry_cleanup_task(task.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_634_VALUE.p() }),
        );
        self.m().is_finalization_registry_cleanup_task_posted = true;
    }

    pub unsafe fn enqueue_dirty_js_finalization_registry(
        &self,
        finalization_registry: Tagged<JSFinalizationRegistry>,
        gc_notify_updated_slot: Ptr<
            function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>,
        >,
        write_barrier_mode: WriteBarrierMode,
    ) {
        // Add a FinalizationRegistry to the tail of the dirty list.
        rt::dcheck!(
            !self.has_dirty_js_finalization_registries()
                || is_js_finalization_registry(self.dirty_js_finalization_registries_list())
        );
        // DCHECK(IsUndefined(finalization_registry->next_dirty()));
        // DCHECK(!finalization_registry->scheduled_for_cleanup());
        finalization_registry.set_scheduled_for_cleanup(true);
        if is_undefined_object(self.dirty_js_finalization_registries_list_tail()) {
            rt::dcheck!(is_undefined_object(self.dirty_js_finalization_registries_list()));
            self.set_dirty_js_finalization_registries_list(TaggedObject::from_tagged_impl(
                finalization_registry.base.base,
            ));
            // dirty_js_finalization_registries_list is rescanned by
            // process_weak_list_roots.
        } else {
            let tail = cast::<JSFinalizationRegistry, Object, _, Tagged<JSFinalizationRegistry>>(
                self.dirty_js_finalization_registries_list_tail(),
            );
            tail.set_next_dirty(TaggedUnion::from_tagged(finalization_registry), write_barrier_mode);
            gc_notify_updated_slot.call_2(
                tail.base,
                tail.raw_field(offset_of!(JSFinalizationRegistry, next_dirty) as i32),
                finalization_registry.base,
            );
        }
        self.set_dirty_js_finalization_registries_list_tail(TaggedObject::from_tagged_impl(
            finalization_registry.base.base,
        ));
        // dirty_js_finalization_registries_list_tail is rescanned by
        // process_weak_list_roots.
    }

    pub unsafe fn dequeue_dirty_js_finalization_registry(&self) -> MaybeDirectHandle<JSFinalizationRegistry> {
        // Take a FinalizationRegistry from the head of the dirty list for fairness.
        if self.has_dirty_js_finalization_registries() {
            let head = <DirectHandle<JSFinalizationRegistry>>::with_object(
                cast::<JSFinalizationRegistry, Object, _, Tagged<JSFinalizationRegistry>>(
                    self.dirty_js_finalization_registries_list(),
                ),
                self.isolate(),
            );
            self.set_dirty_js_finalization_registries_list(TaggedObject::from_tagged_impl(head.next_dirty().base.base));
            head.set_next_dirty(
                TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_heap(self.p()).undefined_value()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            if head.deref().base.base.eq(self.dirty_js_finalization_registries_list_tail().base) {
                self.set_dirty_js_finalization_registries_list_tail(TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_heap(self.p()).undefined_value().base.base.base,
                ));
            }
            return MaybeDirectHandle::from_direct_handle(head);
        }
        MaybeDirectHandle::new()
    }

    /// Called from Heap::notify_context_disposed to remove all
    /// FinalizationRegistries with {context} from the dirty list when the context
    /// e.g. navigates away or is detached. If the dirty list is empty afterwards,
    /// the cleanup task is aborted if needed.
    pub unsafe fn remove_dirty_finalization_registries_on_context(&self, context: Tagged<NativeContext>) {
        let isolate = self.isolate();
        let mut prev =
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
        let current = self.dirty_js_finalization_registries_list();
        while !is_undefined_object(current) {
            let finalization_registry =
                cast::<JSFinalizationRegistry, Object, _, Tagged<JSFinalizationRegistry>>(current);
            if finalization_registry.native_context().base.base.eq(context.base.base) {
                if is_undefined_object(prev) {
                    self.set_dirty_js_finalization_registries_list(TaggedObject::from_tagged_impl(
                        finalization_registry.next_dirty().base.base,
                    ));
                } else {
                    cast::<JSFinalizationRegistry, Object, _, Tagged<JSFinalizationRegistry>>(prev)
                        .set_next_dirty(finalization_registry.next_dirty(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                }
                finalization_registry.set_scheduled_for_cleanup(false);
                current.assign(finalization_registry.next_dirty().base.base);
                finalization_registry.set_next_dirty(
                    TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            } else {
                prev = current;
                current.assign(finalization_registry.next_dirty().base.base);
            }
        }
        self.set_dirty_js_finalization_registries_list_tail(prev);
    }

    pub unsafe fn keep_during_job(&self, target: DirectHandle<HeapObject>) {
        rt::dcheck!(
            is_undefined(self.weak_refs_keep_during_job())
                || is_ordered_hash_set_heap_object(self.weak_refs_keep_during_job())
        );
        let mut table: Handle_2<OrderedHashSet> = if is_undefined(self.weak_refs_keep_during_job()) {
            self.isolate().factory().new_ordered_hash_set()
        } else {
            handle::<_, Handle_2<OrderedHashSet>>(
                cast::<OrderedHashSet, HeapObject, _, Tagged<OrderedHashSet>>(self.weak_refs_keep_during_job()),
                self.isolate(),
            )
        };
        let maybe_table = OrderedHashSet::add_handle(
            self.isolate(),
            table,
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(target),
        );
        if !maybe_table.to_handle(table.p()) {
            self.fatal_process_out_of_memory(c"Fatal JavaScript error: Too many distinct WeakRef objects created or dereferenced during single event loop turn.".p());
        }
        self.set_weak_refs_keep_during_job(table.deref().base);
    }

    pub unsafe fn clear_kept_objects(&self) {
        self.set_weak_refs_keep_during_job(ReadOnlyRoots::from_isolate(self.isolate()).undefined_value().base.base);
    }

    // ===========================================================================
    // Object statistics tracking. ===============================================
    // ===========================================================================

    /// Returns the number of buckets used by object statistics tracking during a
    /// major GC. Note that the following methods fail gracefully when the bounds
    /// are exceeded though.
    pub unsafe fn number_of_tracked_heap_object_types(&self) -> usize { ObjectStats::OBJECT_STATS_COUNT as usize }

    /// Returns object statistics about count and size at the last major GC.
    /// Objects are being grouped into buckets that roughly resemble existing
    /// instance types.
    pub unsafe fn object_count_at_last_gc(&self, index: usize) -> usize {
        if eq_unique_ptr(self.live_object_stats, Ptr::null()) || index >= ObjectStats::OBJECT_STATS_COUNT as usize {
            return 0;
        }
        self.live_object_stats.object_count_last_gc(index)
    }

    pub unsafe fn object_size_at_last_gc(&self, index: usize) -> usize {
        if eq_unique_ptr(self.live_object_stats, Ptr::null()) || index >= ObjectStats::OBJECT_STATS_COUNT as usize {
            return 0;
        }
        self.live_object_stats.object_size_last_gc(index)
    }

    /// Retrieves names of buckets used by object statistics tracking.
    pub unsafe fn get_object_type_name(
        &self,
        index: usize,
        object_type: Ptr<Ptr<i8>>,
        object_sub_type: Ptr<Ptr<i8>>,
    ) -> bool {
        if index >= ObjectStats::OBJECT_STATS_COUNT as usize {
            return false;
        }
        match index as i32 {
            0 /* INTERNALIZED_TWO_BYTE_STRING_TYPE */ => {
                *object_type.m() = c"INTERNALIZED_TWO_BYTE_STRING_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2 /* EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE */ => {
                *object_type.m() = c"EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            8 /* INTERNALIZED_ONE_BYTE_STRING_TYPE */ => {
                *object_type.m() = c"INTERNALIZED_ONE_BYTE_STRING_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            10 /* EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE */ => {
                *object_type.m() = c"EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            18 /* UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE */ => {
                *object_type.m() = c"UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            26 /* UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE */ => {
                *object_type.m() = c"UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            64 /* SEQ_TWO_BYTE_STRING_TYPE */ => {
                *object_type.m() = c"SEQ_TWO_BYTE_STRING_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            65 /* CONS_TWO_BYTE_STRING_TYPE */ => {
                *object_type.m() = c"CONS_TWO_BYTE_STRING_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            66 /* EXTERNAL_TWO_BYTE_STRING_TYPE */ => {
                *object_type.m() = c"EXTERNAL_TWO_BYTE_STRING_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            67 /* SLICED_TWO_BYTE_STRING_TYPE */ => {
                *object_type.m() = c"SLICED_TWO_BYTE_STRING_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            69 /* THIN_TWO_BYTE_STRING_TYPE */ => {
                *object_type.m() = c"THIN_TWO_BYTE_STRING_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            72 /* SEQ_ONE_BYTE_STRING_TYPE */ => {
                *object_type.m() = c"SEQ_ONE_BYTE_STRING_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            73 /* CONS_ONE_BYTE_STRING_TYPE */ => {
                *object_type.m() = c"CONS_ONE_BYTE_STRING_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            74 /* EXTERNAL_ONE_BYTE_STRING_TYPE */ => {
                *object_type.m() = c"EXTERNAL_ONE_BYTE_STRING_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            75 /* SLICED_ONE_BYTE_STRING_TYPE */ => {
                *object_type.m() = c"SLICED_ONE_BYTE_STRING_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            77 /* THIN_ONE_BYTE_STRING_TYPE */ => {
                *object_type.m() = c"THIN_ONE_BYTE_STRING_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            82 /* UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE */ => {
                *object_type.m() = c"UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            90 /* UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE */ => {
                *object_type.m() = c"UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            96 /* SHARED_SEQ_TWO_BYTE_STRING_TYPE */ => {
                *object_type.m() = c"SHARED_SEQ_TWO_BYTE_STRING_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            98 /* SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE */ => {
                *object_type.m() = c"SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            104 /* SHARED_SEQ_ONE_BYTE_STRING_TYPE */ => {
                *object_type.m() = c"SHARED_SEQ_ONE_BYTE_STRING_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            106 /* SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE */ => {
                *object_type.m() = c"SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            114 /* SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE */ => {
                *object_type.m() = c"SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            122 /* SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE */ => {
                *object_type.m() = c"SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            128 /* SYMBOL_TYPE */ => {
                *object_type.m() = c"SYMBOL_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            129 /* BIG_INT_BASE_TYPE */ => {
                *object_type.m() = c"BIG_INT_BASE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            130 /* HEAP_NUMBER_TYPE */ => {
                *object_type.m() = c"HEAP_NUMBER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            131 /* ODDBALL_TYPE */ => {
                *object_type.m() = c"ODDBALL_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            132 /* PROMISE_FULFILL_REACTION_JOB_TASK_TYPE */ => {
                *object_type.m() = c"PROMISE_FULFILL_REACTION_JOB_TASK_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            133 /* PROMISE_REJECT_REACTION_JOB_TASK_TYPE */ => {
                *object_type.m() = c"PROMISE_REJECT_REACTION_JOB_TASK_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            134 /* ASYNC_RESUME_TASK_TYPE */ => {
                *object_type.m() = c"ASYNC_RESUME_TASK_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            135 /* CALLABLE_TASK_TYPE */ => {
                *object_type.m() = c"CALLABLE_TASK_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            136 /* CALLBACK_TASK_TYPE */ => {
                *object_type.m() = c"CALLBACK_TASK_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            137 /* PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE */ => {
                *object_type.m() = c"PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            138 /* LOAD_HANDLER_TYPE */ => {
                *object_type.m() = c"LOAD_HANDLER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            139 /* STORE_HANDLER_TYPE */ => {
                *object_type.m() = c"STORE_HANDLER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            140 /* ACCESS_CHECK_INFO_TYPE */ => {
                *object_type.m() = c"ACCESS_CHECK_INFO_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            141 /* ACCESSOR_PAIR_TYPE */ => {
                *object_type.m() = c"ACCESSOR_PAIR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            142 /* ALIASED_ARGUMENTS_ENTRY_TYPE */ => {
                *object_type.m() = c"ALIASED_ARGUMENTS_ENTRY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            143 /* ARRAY_BOILERPLATE_DESCRIPTION_TYPE */ => {
                *object_type.m() = c"ARRAY_BOILERPLATE_DESCRIPTION_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            144 /* ASYNC_GENERATOR_REQUEST_TYPE */ => {
                *object_type.m() = c"ASYNC_GENERATOR_REQUEST_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            145 /* BREAK_POINT_TYPE */ => {
                *object_type.m() = c"BREAK_POINT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            146 /* BREAK_POINT_INFO_TYPE */ => {
                *object_type.m() = c"BREAK_POINT_INFO_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            147 /* BYTECODE_WRAPPER_TYPE */ => {
                *object_type.m() = c"BYTECODE_WRAPPER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            148 /* CALL_SITE_INFO_TYPE */ => {
                *object_type.m() = c"CALL_SITE_INFO_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            149 /* CLASS_BOILERPLATE_TYPE */ => {
                *object_type.m() = c"CLASS_BOILERPLATE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            150 /* CLASS_POSITIONS_TYPE */ => {
                *object_type.m() = c"CLASS_POSITIONS_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            151 /* CODE_WRAPPER_TYPE */ => {
                *object_type.m() = c"CODE_WRAPPER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            152 /* DEBUG_SCRIPT_SCOPE_INFO_TYPE */ => {
                *object_type.m() = c"DEBUG_SCRIPT_SCOPE_INFO_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            153 /* ENUM_CACHE_TYPE */ => {
                *object_type.m() = c"ENUM_CACHE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            154 /* ERROR_STACK_DATA_TYPE */ => {
                *object_type.m() = c"ERROR_STACK_DATA_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            155 /* FEEDBACK_CELL_TYPE */ => {
                *object_type.m() = c"FEEDBACK_CELL_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            156 /* FOR_IN_ENUMERATOR_HOLDER_TYPE */ => {
                *object_type.m() = c"FOR_IN_ENUMERATOR_HOLDER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            157 /* FUNCTION_TEMPLATE_RARE_DATA_TYPE */ => {
                *object_type.m() = c"FUNCTION_TEMPLATE_RARE_DATA_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            158 /* MODULE_REQUEST_TYPE */ => {
                *object_type.m() = c"MODULE_REQUEST_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            159 /* PROMISE_CAPABILITY_TYPE */ => {
                *object_type.m() = c"PROMISE_CAPABILITY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            160 /* PROMISE_REACTION_TYPE */ => {
                *object_type.m() = c"PROMISE_REACTION_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            161 /* PROPERTY_DESCRIPTOR_OBJECT_TYPE */ => {
                *object_type.m() = c"PROPERTY_DESCRIPTOR_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            162 /* PROTOTYPE_INFO_TYPE */ => {
                *object_type.m() = c"PROTOTYPE_INFO_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            163 /* PROTOTYPE_SHARED_CLOSURE_INFO_TYPE */ => {
                *object_type.m() = c"PROTOTYPE_SHARED_CLOSURE_INFO_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            164 /* REG_EXP_BOILERPLATE_DESCRIPTION_TYPE */ => {
                *object_type.m() = c"REG_EXP_BOILERPLATE_DESCRIPTION_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            165 /* REG_EXP_DATA_WRAPPER_TYPE */ => {
                *object_type.m() = c"REG_EXP_DATA_WRAPPER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            166 /* SCRIPT_TYPE */ => {
                *object_type.m() = c"SCRIPT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            167 /* SCRIPT_OR_MODULE_TYPE */ => {
                *object_type.m() = c"SCRIPT_OR_MODULE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            168 /* SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE */ => {
                *object_type.m() = c"SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            169 /* STACK_FRAME_INFO_TYPE */ => {
                *object_type.m() = c"STACK_FRAME_INFO_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            170 /* STACK_TRACE_INFO_TYPE */ => {
                *object_type.m() = c"STACK_TRACE_INFO_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            171 /* TEMPLATE_OBJECT_DESCRIPTION_TYPE */ => {
                *object_type.m() = c"TEMPLATE_OBJECT_DESCRIPTION_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            172 /* TUPLE2_TYPE */ => {
                *object_type.m() = c"TUPLE2_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            173 /* WASM_EXCEPTION_TAG_TYPE */ => {
                *object_type.m() = c"WASM_EXCEPTION_TAG_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            174 /* UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE */ => {
                *object_type.m() = c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            175 /* UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE */ => {
                *object_type.m() = c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            176 /* UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE */ => {
                *object_type.m() = c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            177 /* UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE */ => {
                *object_type.m() = c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            178 /* REG_EXP_DATA_TYPE */ => {
                *object_type.m() = c"REG_EXP_DATA_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            179 /* ATOM_REG_EXP_DATA_TYPE */ => {
                *object_type.m() = c"ATOM_REG_EXP_DATA_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            180 /* IR_REG_EXP_DATA_TYPE */ => {
                *object_type.m() = c"IR_REG_EXP_DATA_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            181 /* WASM_FUNCTION_DATA_TYPE */ => {
                *object_type.m() = c"WASM_FUNCTION_DATA_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            182 /* WASM_CAPI_FUNCTION_DATA_TYPE */ => {
                *object_type.m() = c"WASM_CAPI_FUNCTION_DATA_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            183 /* WASM_EXPORTED_FUNCTION_DATA_TYPE */ => {
                *object_type.m() = c"WASM_EXPORTED_FUNCTION_DATA_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            184 /* BYTECODE_ARRAY_TYPE */ => {
                *object_type.m() = c"BYTECODE_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            185 /* CODE_TYPE */ => {
                *object_type.m() = c"CODE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            186 /* DEBUG_INFO_TYPE */ => {
                *object_type.m() = c"DEBUG_INFO_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            187 /* INTERPRETER_DATA_TYPE */ => {
                *object_type.m() = c"INTERPRETER_DATA_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            188 /* WASM_DISPATCH_TABLE_TYPE */ => {
                *object_type.m() = c"WASM_DISPATCH_TABLE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            189 /* WASM_INTERNAL_FUNCTION_TYPE */ => {
                *object_type.m() = c"WASM_INTERNAL_FUNCTION_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            190 /* WASM_SUSPENDER_OBJECT_TYPE */ => {
                *object_type.m() = c"WASM_SUSPENDER_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            191 /* WASM_TRUSTED_INSTANCE_DATA_TYPE */ => {
                *object_type.m() = c"WASM_TRUSTED_INSTANCE_DATA_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            192 /* PROTECTED_FIXED_ARRAY_TYPE */ => {
                *object_type.m() = c"PROTECTED_FIXED_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            193 /* PROTECTED_WEAK_FIXED_ARRAY_TYPE */ => {
                *object_type.m() = c"PROTECTED_WEAK_FIXED_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            194 /* TRUSTED_BYTE_ARRAY_TYPE */ => {
                *object_type.m() = c"TRUSTED_BYTE_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            195 /* TRUSTED_FIXED_ARRAY_TYPE */ => {
                *object_type.m() = c"TRUSTED_FIXED_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            196 /* TRUSTED_WEAK_FIXED_ARRAY_TYPE */ => {
                *object_type.m() = c"TRUSTED_WEAK_FIXED_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            197 /* INSTRUCTION_STREAM_TYPE */ => {
                *object_type.m() = c"INSTRUCTION_STREAM_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            198 /* SHARED_FUNCTION_INFO_WRAPPER_TYPE */ => {
                *object_type.m() = c"SHARED_FUNCTION_INFO_WRAPPER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            199 /* TRUSTED_FOREIGN_TYPE */ => {
                *object_type.m() = c"TRUSTED_FOREIGN_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            200 /* WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE */ => {
                *object_type.m() = c"WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            201 /* WASM_IMPORT_DATA_TYPE */ => {
                *object_type.m() = c"WASM_IMPORT_DATA_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            202 /* MAP_TYPE */ => {
                *object_type.m() = c"MAP_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            203 /* WASM_CUSTOM_MAP_TYPE */ => {
                *object_type.m() = c"WASM_CUSTOM_MAP_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            204 /* FOREIGN_TYPE */ => {
                *object_type.m() = c"FOREIGN_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            205 /* FIXED_ARRAY_TYPE */ => {
                *object_type.m() = c"FIXED_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            206 /* HASH_TABLE_TYPE */ => {
                *object_type.m() = c"HASH_TABLE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            207 /* EPHEMERON_HASH_TABLE_TYPE */ => {
                *object_type.m() = c"EPHEMERON_HASH_TABLE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            208 /* GLOBAL_DICTIONARY_TYPE */ => {
                *object_type.m() = c"GLOBAL_DICTIONARY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            209 /* NAME_DICTIONARY_TYPE */ => {
                *object_type.m() = c"NAME_DICTIONARY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            210 /* NAME_TO_INDEX_HASH_TABLE_TYPE */ => {
                *object_type.m() = c"NAME_TO_INDEX_HASH_TABLE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            211 /* NUMBER_DICTIONARY_TYPE */ => {
                *object_type.m() = c"NUMBER_DICTIONARY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            212 /* REGISTERED_SYMBOL_TABLE_TYPE */ => {
                *object_type.m() = c"REGISTERED_SYMBOL_TABLE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            213 /* SIMPLE_NAME_DICTIONARY_TYPE */ => {
                *object_type.m() = c"SIMPLE_NAME_DICTIONARY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            214 /* SIMPLE_NUMBER_DICTIONARY_TYPE */ => {
                *object_type.m() = c"SIMPLE_NUMBER_DICTIONARY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            215 /* ORDERED_HASH_MAP_TYPE */ => {
                *object_type.m() = c"ORDERED_HASH_MAP_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            216 /* ORDERED_HASH_SET_TYPE */ => {
                *object_type.m() = c"ORDERED_HASH_SET_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            217 /* ORDERED_NAME_DICTIONARY_TYPE */ => {
                *object_type.m() = c"ORDERED_NAME_DICTIONARY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            218 /* WEAK_FIXED_ARRAY_TYPE */ => {
                *object_type.m() = c"WEAK_FIXED_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            219 /* TRANSITION_ARRAY_TYPE */ => {
                *object_type.m() = c"TRANSITION_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            220 /* BYTE_ARRAY_TYPE */ => {
                *object_type.m() = c"BYTE_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            221 /* CLOSURE_FEEDBACK_CELL_ARRAY_TYPE */ => {
                *object_type.m() = c"CLOSURE_FEEDBACK_CELL_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            222 /* FIXED_DOUBLE_ARRAY_TYPE */ => {
                *object_type.m() = c"FIXED_DOUBLE_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            223 /* OBJECT_BOILERPLATE_DESCRIPTION_TYPE */ => {
                *object_type.m() = c"OBJECT_BOILERPLATE_DESCRIPTION_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            224 /* REG_EXP_MATCH_INFO_TYPE */ => {
                *object_type.m() = c"REG_EXP_MATCH_INFO_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            225 /* SLOPPY_ARGUMENTS_ELEMENTS_TYPE */ => {
                *object_type.m() = c"SLOPPY_ARGUMENTS_ELEMENTS_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            226 /* WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE */ => {
                *object_type.m() = c"WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            227 /* AWAIT_CONTEXT_TYPE */ => {
                *object_type.m() = c"AWAIT_CONTEXT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            228 /* BLOCK_CONTEXT_TYPE */ => {
                *object_type.m() = c"BLOCK_CONTEXT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            229 /* CATCH_CONTEXT_TYPE */ => {
                *object_type.m() = c"CATCH_CONTEXT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            230 /* DEBUG_EVALUATE_CONTEXT_TYPE */ => {
                *object_type.m() = c"DEBUG_EVALUATE_CONTEXT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            231 /* EVAL_CONTEXT_TYPE */ => {
                *object_type.m() = c"EVAL_CONTEXT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            232 /* FUNCTION_CONTEXT_TYPE */ => {
                *object_type.m() = c"FUNCTION_CONTEXT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            233 /* MODULE_CONTEXT_TYPE */ => {
                *object_type.m() = c"MODULE_CONTEXT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            234 /* NATIVE_CONTEXT_TYPE */ => {
                *object_type.m() = c"NATIVE_CONTEXT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            235 /* SCRIPT_CONTEXT_TYPE */ => {
                *object_type.m() = c"SCRIPT_CONTEXT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            236 /* WITH_CONTEXT_TYPE */ => {
                *object_type.m() = c"WITH_CONTEXT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            237 /* TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE */ => {
                *object_type.m() = c"TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            238 /* TURBOSHAFT_FLOAT64_SET_TYPE_TYPE */ => {
                *object_type.m() = c"TURBOSHAFT_FLOAT64_SET_TYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            239 /* TURBOSHAFT_WORD32_RANGE_TYPE_TYPE */ => {
                *object_type.m() = c"TURBOSHAFT_WORD32_RANGE_TYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            240 /* TURBOSHAFT_WORD32_SET_TYPE_TYPE */ => {
                *object_type.m() = c"TURBOSHAFT_WORD32_SET_TYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            241 /* TURBOSHAFT_WORD64_RANGE_TYPE_TYPE */ => {
                *object_type.m() = c"TURBOSHAFT_WORD64_RANGE_TYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            242 /* TURBOSHAFT_WORD64_SET_TYPE_TYPE */ => {
                *object_type.m() = c"TURBOSHAFT_WORD64_SET_TYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            243 /* TURBOFAN_BITSET_TYPE_TYPE */ => {
                *object_type.m() = c"TURBOFAN_BITSET_TYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            244 /* TURBOFAN_HEAP_CONSTANT_TYPE_TYPE */ => {
                *object_type.m() = c"TURBOFAN_HEAP_CONSTANT_TYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            245 /* TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE */ => {
                *object_type.m() = c"TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            246 /* TURBOFAN_RANGE_TYPE_TYPE */ => {
                *object_type.m() = c"TURBOFAN_RANGE_TYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            247 /* TURBOFAN_UNION_TYPE_TYPE */ => {
                *object_type.m() = c"TURBOFAN_UNION_TYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            248 /* SMALL_ORDERED_HASH_MAP_TYPE */ => {
                *object_type.m() = c"SMALL_ORDERED_HASH_MAP_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            249 /* SMALL_ORDERED_HASH_SET_TYPE */ => {
                *object_type.m() = c"SMALL_ORDERED_HASH_SET_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            250 /* SMALL_ORDERED_NAME_DICTIONARY_TYPE */ => {
                *object_type.m() = c"SMALL_ORDERED_NAME_DICTIONARY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            251 /* FUNCTION_TEMPLATE_INFO_TYPE */ => {
                *object_type.m() = c"FUNCTION_TEMPLATE_INFO_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            252 /* OBJECT_TEMPLATE_INFO_TYPE */ => {
                *object_type.m() = c"OBJECT_TEMPLATE_INFO_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            253 /* DICTIONARY_TEMPLATE_INFO_TYPE */ => {
                *object_type.m() = c"DICTIONARY_TEMPLATE_INFO_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            254 /* SOURCE_TEXT_MODULE_TYPE */ => {
                *object_type.m() = c"SOURCE_TEXT_MODULE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            255 /* SYNTHETIC_MODULE_TYPE */ => {
                *object_type.m() = c"SYNTHETIC_MODULE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            256 /* ACCESSOR_INFO_TYPE */ => {
                *object_type.m() = c"ACCESSOR_INFO_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            257 /* ALLOCATION_SITE_TYPE */ => {
                *object_type.m() = c"ALLOCATION_SITE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            258 /* ARRAY_LIST_TYPE */ => {
                *object_type.m() = c"ARRAY_LIST_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            259 /* CELL_TYPE */ => {
                *object_type.m() = c"CELL_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            260 /* CONTEXT_CELL_TYPE */ => {
                *object_type.m() = c"CONTEXT_CELL_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            261 /* COVERAGE_INFO_TYPE */ => {
                *object_type.m() = c"COVERAGE_INFO_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            262 /* CPP_GCMANAGED_BASE_TYPE */ => {
                *object_type.m() = c"CPP_GCMANAGED_BASE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            263 /* CPP_HEAP_EXTERNAL_OBJECT_TYPE */ => {
                *object_type.m() = c"CPP_HEAP_EXTERNAL_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            264 /* DESCRIPTOR_ARRAY_TYPE */ => {
                *object_type.m() = c"DESCRIPTOR_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            265 /* DOUBLE_STRING_CACHE_TYPE */ => {
                *object_type.m() = c"DOUBLE_STRING_CACHE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            266 /* EMBEDDER_DATA_ARRAY_TYPE */ => {
                *object_type.m() = c"EMBEDDER_DATA_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            267 /* FEEDBACK_METADATA_TYPE */ => {
                *object_type.m() = c"FEEDBACK_METADATA_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            268 /* FEEDBACK_VECTOR_TYPE */ => {
                *object_type.m() = c"FEEDBACK_VECTOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            269 /* FILLER_TYPE */ => {
                *object_type.m() = c"FILLER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            270 /* FREE_SPACE_TYPE */ => {
                *object_type.m() = c"FREE_SPACE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            271 /* HASH_SEED_WRAPPER_TYPE */ => {
                *object_type.m() = c"HASH_SEED_WRAPPER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            272 /* HOLE_TYPE */ => {
                *object_type.m() = c"HOLE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            273 /* INTERCEPTOR_INFO_TYPE */ => {
                *object_type.m() = c"INTERCEPTOR_INFO_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            274 /* MEGA_DOM_HANDLER_TYPE */ => {
                *object_type.m() = c"MEGA_DOM_HANDLER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            275 /* ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE */ => {
                *object_type.m() = c"ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            276 /* PREPARSE_DATA_TYPE */ => {
                *object_type.m() = c"PREPARSE_DATA_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            277 /* PROPERTY_ARRAY_TYPE */ => {
                *object_type.m() = c"PROPERTY_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            278 /* PROPERTY_CELL_TYPE */ => {
                *object_type.m() = c"PROPERTY_CELL_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            279 /* SCOPE_INFO_TYPE */ => {
                *object_type.m() = c"SCOPE_INFO_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            280 /* SCRIPT_CONTEXT_TABLE_TYPE */ => {
                *object_type.m() = c"SCRIPT_CONTEXT_TABLE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            281 /* SHARED_FUNCTION_INFO_TYPE */ => {
                *object_type.m() = c"SHARED_FUNCTION_INFO_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            282 /* SORT_STATE_TYPE */ => {
                *object_type.m() = c"SORT_STATE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            283 /* SWISS_NAME_DICTIONARY_TYPE */ => {
                *object_type.m() = c"SWISS_NAME_DICTIONARY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            284 /* UNINITIALIZED_HEAP_NUMBER_TYPE */ => {
                *object_type.m() = c"UNINITIALIZED_HEAP_NUMBER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            285 /* WASM_CONTINUATION_OBJECT_TYPE */ => {
                *object_type.m() = c"WASM_CONTINUATION_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            286 /* WASM_FAST_API_CALL_DATA_TYPE */ => {
                *object_type.m() = c"WASM_FAST_API_CALL_DATA_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            287 /* WASM_FUNC_REF_TYPE */ => {
                *object_type.m() = c"WASM_FUNC_REF_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            288 /* WASM_NULL_TYPE */ => {
                *object_type.m() = c"WASM_NULL_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            289 /* WASM_RESUME_DATA_TYPE */ => {
                *object_type.m() = c"WASM_RESUME_DATA_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            290 /* WASM_STACK_OBJECT_TYPE */ => {
                *object_type.m() = c"WASM_STACK_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            291 /* WASM_STRING_VIEW_ITER_TYPE */ => {
                *object_type.m() = c"WASM_STRING_VIEW_ITER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            292 /* WASM_TYPE_INFO_TYPE */ => {
                *object_type.m() = c"WASM_TYPE_INFO_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            293 /* WEAK_ARRAY_LIST_TYPE */ => {
                *object_type.m() = c"WEAK_ARRAY_LIST_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            294 /* WEAK_CELL_TYPE */ => {
                *object_type.m() = c"WEAK_CELL_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            295 /* WASM_ARRAY_TYPE */ => {
                *object_type.m() = c"WASM_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            296 /* WASM_STRUCT_TYPE */ => {
                *object_type.m() = c"WASM_STRUCT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            297 /* JS_PROXY_TYPE */ => {
                *object_type.m() = c"JS_PROXY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            1057 /* JS_OBJECT_TYPE */ => {
                *object_type.m() = c"JS_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            298 /* JS_MODULE_NAMESPACE_TYPE */ => {
                *object_type.m() = c"JS_MODULE_NAMESPACE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            299 /* JS_DEFERRED_MODULE_NAMESPACE_TYPE */ => {
                *object_type.m() = c"JS_DEFERRED_MODULE_NAMESPACE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            300 /* JS_GLOBAL_OBJECT_TYPE */ => {
                *object_type.m() = c"JS_GLOBAL_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            301 /* JS_GLOBAL_PROXY_TYPE */ => {
                *object_type.m() = c"JS_GLOBAL_PROXY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            1040 /* JS_SPECIAL_API_OBJECT_TYPE */ => {
                *object_type.m() = c"JS_SPECIAL_API_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            1041 /* JS_PRIMITIVE_WRAPPER_TYPE */ => {
                *object_type.m() = c"JS_PRIMITIVE_WRAPPER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            1058 /* JS_API_OBJECT_TYPE */ => {
                *object_type.m() = c"JS_API_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2058 /* JS_LAST_DUMMY_API_OBJECT_TYPE */ => {
                *object_type.m() = c"JS_LAST_DUMMY_API_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2059 /* JS_DATA_VIEW_TYPE */ => {
                *object_type.m() = c"JS_DATA_VIEW_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2060 /* JS_RAB_GSAB_DATA_VIEW_TYPE */ => {
                *object_type.m() = c"JS_RAB_GSAB_DATA_VIEW_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2061 /* JS_TYPED_ARRAY_TYPE */ => {
                *object_type.m() = c"JS_TYPED_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2062 /* JS_DETACHED_TYPED_ARRAY_TYPE */ => {
                *object_type.m() = c"JS_DETACHED_TYPED_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2063 /* JS_ARRAY_BUFFER_TYPE */ => {
                *object_type.m() = c"JS_ARRAY_BUFFER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2064 /* JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE */ => {
                *object_type.m() = c"JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2065 /* JS_FUNCTION_WITH_PROTOTYPE_TYPE */ => {
                *object_type.m() = c"JS_FUNCTION_WITH_PROTOTYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2066 /* BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type.m() = c"BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2067 /* BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type.m() = c"BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2068 /* FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type.m() = c"FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2069 /* FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type.m() = c"FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2070 /* FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type.m() = c"FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2071 /* INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type.m() = c"INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2072 /* INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type.m() = c"INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2073 /* INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type.m() = c"INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2074 /* UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type.m() = c"UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2075 /* UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type.m() = c"UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2076 /* UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type.m() = c"UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2077 /* UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type.m() = c"UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2078 /* JS_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type.m() = c"JS_ARRAY_CONSTRUCTOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2079 /* JS_PROMISE_CONSTRUCTOR_TYPE */ => {
                *object_type.m() = c"JS_PROMISE_CONSTRUCTOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2080 /* JS_REG_EXP_CONSTRUCTOR_TYPE */ => {
                *object_type.m() = c"JS_REG_EXP_CONSTRUCTOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2081 /* JS_CLASS_CONSTRUCTOR_TYPE */ => {
                *object_type.m() = c"JS_CLASS_CONSTRUCTOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2082 /* JS_BOUND_FUNCTION_TYPE */ => {
                *object_type.m() = c"JS_BOUND_FUNCTION_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2083 /* JS_WRAPPED_FUNCTION_TYPE */ => {
                *object_type.m() = c"JS_WRAPPED_FUNCTION_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2084 /* JS_ARRAY_ITERATOR_PROTOTYPE_TYPE */ => {
                *object_type.m() = c"JS_ARRAY_ITERATOR_PROTOTYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2085 /* JS_ITERATOR_PROTOTYPE_TYPE */ => {
                *object_type.m() = c"JS_ITERATOR_PROTOTYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2086 /* JS_MAP_ITERATOR_PROTOTYPE_TYPE */ => {
                *object_type.m() = c"JS_MAP_ITERATOR_PROTOTYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2087 /* JS_OBJECT_PROTOTYPE_TYPE */ => {
                *object_type.m() = c"JS_OBJECT_PROTOTYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2088 /* JS_PROMISE_PROTOTYPE_TYPE */ => {
                *object_type.m() = c"JS_PROMISE_PROTOTYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2089 /* JS_REG_EXP_PROTOTYPE_TYPE */ => {
                *object_type.m() = c"JS_REG_EXP_PROTOTYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2090 /* JS_SET_ITERATOR_PROTOTYPE_TYPE */ => {
                *object_type.m() = c"JS_SET_ITERATOR_PROTOTYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2091 /* JS_SET_PROTOTYPE_TYPE */ => {
                *object_type.m() = c"JS_SET_PROTOTYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2092 /* JS_STRING_ITERATOR_PROTOTYPE_TYPE */ => {
                *object_type.m() = c"JS_STRING_ITERATOR_PROTOTYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2093 /* JS_TYPED_ARRAY_PROTOTYPE_TYPE */ => {
                *object_type.m() = c"JS_TYPED_ARRAY_PROTOTYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2094 /* JS_ITERATOR_CONCAT_HELPER_TYPE */ => {
                *object_type.m() = c"JS_ITERATOR_CONCAT_HELPER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2095 /* JS_ITERATOR_DROP_HELPER_TYPE */ => {
                *object_type.m() = c"JS_ITERATOR_DROP_HELPER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2096 /* JS_ITERATOR_FILTER_HELPER_TYPE */ => {
                *object_type.m() = c"JS_ITERATOR_FILTER_HELPER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2097 /* JS_ITERATOR_FLAT_MAP_HELPER_TYPE */ => {
                *object_type.m() = c"JS_ITERATOR_FLAT_MAP_HELPER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2098 /* JS_ITERATOR_MAP_HELPER_TYPE */ => {
                *object_type.m() = c"JS_ITERATOR_MAP_HELPER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2099 /* JS_ITERATOR_TAKE_HELPER_TYPE */ => {
                *object_type.m() = c"JS_ITERATOR_TAKE_HELPER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2100 /* JS_ITERATOR_ZIP_HELPER_TYPE */ => {
                *object_type.m() = c"JS_ITERATOR_ZIP_HELPER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2101 /* JS_ITERATOR_ZIP_KEYED_HELPER_TYPE */ => {
                *object_type.m() = c"JS_ITERATOR_ZIP_KEYED_HELPER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2102 /* JS_MAP_KEY_ITERATOR_TYPE */ => {
                *object_type.m() = c"JS_MAP_KEY_ITERATOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2103 /* JS_MAP_KEY_VALUE_ITERATOR_TYPE */ => {
                *object_type.m() = c"JS_MAP_KEY_VALUE_ITERATOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2104 /* JS_MAP_VALUE_ITERATOR_TYPE */ => {
                *object_type.m() = c"JS_MAP_VALUE_ITERATOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2105 /* JS_SET_KEY_VALUE_ITERATOR_TYPE */ => {
                *object_type.m() = c"JS_SET_KEY_VALUE_ITERATOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2106 /* JS_SET_VALUE_ITERATOR_TYPE */ => {
                *object_type.m() = c"JS_SET_VALUE_ITERATOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2107 /* JS_DISPOSABLE_STACK_BASE_TYPE */ => {
                *object_type.m() = c"JS_DISPOSABLE_STACK_BASE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2108 /* JS_ASYNC_DISPOSABLE_STACK_TYPE */ => {
                *object_type.m() = c"JS_ASYNC_DISPOSABLE_STACK_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2109 /* JS_SYNC_DISPOSABLE_STACK_TYPE */ => {
                *object_type.m() = c"JS_SYNC_DISPOSABLE_STACK_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2110 /* JS_GENERATOR_OBJECT_TYPE */ => {
                *object_type.m() = c"JS_GENERATOR_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2111 /* JS_ASYNC_FUNCTION_OBJECT_TYPE */ => {
                *object_type.m() = c"JS_ASYNC_FUNCTION_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2112 /* JS_ASYNC_GENERATOR_OBJECT_TYPE */ => {
                *object_type.m() = c"JS_ASYNC_GENERATOR_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2113 /* JS_MAP_TYPE */ => {
                *object_type.m() = c"JS_MAP_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2114 /* JS_SET_TYPE */ => {
                *object_type.m() = c"JS_SET_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2115 /* JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE */ => {
                *object_type.m() = c"JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2116 /* JS_PROMISE_TYPE */ => {
                *object_type.m() = c"JS_PROMISE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2117 /* JS_WEAK_MAP_TYPE */ => {
                *object_type.m() = c"JS_WEAK_MAP_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2118 /* JS_WEAK_SET_TYPE */ => {
                *object_type.m() = c"JS_WEAK_SET_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2119 /* JS_ARGUMENTS_OBJECT_TYPE */ => {
                *object_type.m() = c"JS_ARGUMENTS_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2120 /* JS_ARRAY_TYPE */ => {
                *object_type.m() = c"JS_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2121 /* JS_ARRAY_ITERATOR_TYPE */ => {
                *object_type.m() = c"JS_ARRAY_ITERATOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2122 /* JS_ASYNC_FROM_SYNC_ITERATOR_TYPE */ => {
                *object_type.m() = c"JS_ASYNC_FROM_SYNC_ITERATOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2123 /* JS_COLLATOR_TYPE */ => {
                *object_type.m() = c"JS_COLLATOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2124 /* JS_CONTEXT_EXTENSION_OBJECT_TYPE */ => {
                *object_type.m() = c"JS_CONTEXT_EXTENSION_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2125 /* JS_DATE_TYPE */ => {
                *object_type.m() = c"JS_DATE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2126 /* JS_DATE_TIME_FORMAT_TYPE */ => {
                *object_type.m() = c"JS_DATE_TIME_FORMAT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2127 /* JS_DISPLAY_NAMES_TYPE */ => {
                *object_type.m() = c"JS_DISPLAY_NAMES_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2128 /* JS_DURATION_FORMAT_TYPE */ => {
                *object_type.m() = c"JS_DURATION_FORMAT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2129 /* JS_ERROR_TYPE */ => {
                *object_type.m() = c"JS_ERROR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2130 /* JS_EXTERNAL_OBJECT_TYPE */ => {
                *object_type.m() = c"JS_EXTERNAL_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2131 /* JS_FINALIZATION_REGISTRY_TYPE */ => {
                *object_type.m() = c"JS_FINALIZATION_REGISTRY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2132 /* JS_LIST_FORMAT_TYPE */ => {
                *object_type.m() = c"JS_LIST_FORMAT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2133 /* JS_LOCALE_TYPE */ => {
                *object_type.m() = c"JS_LOCALE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2134 /* JS_MESSAGE_OBJECT_TYPE */ => {
                *object_type.m() = c"JS_MESSAGE_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2135 /* JS_NUMBER_FORMAT_TYPE */ => {
                *object_type.m() = c"JS_NUMBER_FORMAT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2136 /* JS_PLURAL_RULES_TYPE */ => {
                *object_type.m() = c"JS_PLURAL_RULES_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2137 /* JS_RAW_JSON_TYPE */ => {
                *object_type.m() = c"JS_RAW_JSON_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2138 /* JS_REG_EXP_TYPE */ => {
                *object_type.m() = c"JS_REG_EXP_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2139 /* JS_REG_EXP_STRING_ITERATOR_TYPE */ => {
                *object_type.m() = c"JS_REG_EXP_STRING_ITERATOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2140 /* JS_RELATIVE_TIME_FORMAT_TYPE */ => {
                *object_type.m() = c"JS_RELATIVE_TIME_FORMAT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2141 /* JS_SEGMENT_ITERATOR_TYPE */ => {
                *object_type.m() = c"JS_SEGMENT_ITERATOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2142 /* JS_SEGMENTER_TYPE */ => {
                *object_type.m() = c"JS_SEGMENTER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2143 /* JS_SEGMENTS_TYPE */ => {
                *object_type.m() = c"JS_SEGMENTS_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2144 /* JS_SHADOW_REALM_TYPE */ => {
                *object_type.m() = c"JS_SHADOW_REALM_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2145 /* JS_STRING_ITERATOR_TYPE */ => {
                *object_type.m() = c"JS_STRING_ITERATOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2146 /* JS_TEMPORAL_DURATION_TYPE */ => {
                *object_type.m() = c"JS_TEMPORAL_DURATION_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2147 /* JS_TEMPORAL_INSTANT_TYPE */ => {
                *object_type.m() = c"JS_TEMPORAL_INSTANT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2148 /* JS_TEMPORAL_PLAIN_DATE_TYPE */ => {
                *object_type.m() = c"JS_TEMPORAL_PLAIN_DATE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2149 /* JS_TEMPORAL_PLAIN_DATE_TIME_TYPE */ => {
                *object_type.m() = c"JS_TEMPORAL_PLAIN_DATE_TIME_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2150 /* JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE */ => {
                *object_type.m() = c"JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2151 /* JS_TEMPORAL_PLAIN_TIME_TYPE */ => {
                *object_type.m() = c"JS_TEMPORAL_PLAIN_TIME_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2152 /* JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE */ => {
                *object_type.m() = c"JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2153 /* JS_TEMPORAL_ZONED_DATE_TIME_TYPE */ => {
                *object_type.m() = c"JS_TEMPORAL_ZONED_DATE_TIME_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2154 /* JS_V8_BREAK_ITERATOR_TYPE */ => {
                *object_type.m() = c"JS_V8_BREAK_ITERATOR_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2155 /* JS_VALID_ITERATOR_WRAPPER_TYPE */ => {
                *object_type.m() = c"JS_VALID_ITERATOR_WRAPPER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2156 /* JS_WEAK_REF_TYPE */ => {
                *object_type.m() = c"JS_WEAK_REF_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2157 /* WASM_CUSTOM_MAP_WRAPPER_TYPE */ => {
                *object_type.m() = c"WASM_CUSTOM_MAP_WRAPPER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2158 /* WASM_EXCEPTION_PACKAGE_TYPE */ => {
                *object_type.m() = c"WASM_EXCEPTION_PACKAGE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2159 /* WASM_GLOBAL_OBJECT_TYPE */ => {
                *object_type.m() = c"WASM_GLOBAL_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2160 /* WASM_INSTANCE_OBJECT_TYPE */ => {
                *object_type.m() = c"WASM_INSTANCE_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2161 /* WASM_MEMORY_OBJECT_TYPE */ => {
                *object_type.m() = c"WASM_MEMORY_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2162 /* WASM_MODULE_OBJECT_TYPE */ => {
                *object_type.m() = c"WASM_MODULE_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2163 /* WASM_SUSPENDING_OBJECT_TYPE */ => {
                *object_type.m() = c"WASM_SUSPENDING_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2164 /* WASM_TABLE_OBJECT_TYPE */ => {
                *object_type.m() = c"WASM_TABLE_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2165 /* WASM_TAG_OBJECT_TYPE */ => {
                *object_type.m() = c"WASM_TAG_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2166 /* WASM_VALUE_OBJECT_TYPE */ => {
                *object_type.m() = c"WASM_VALUE_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2167 => {
                *object_type.m() = c"BYTECODE_HANDLER".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2168 => {
                *object_type.m() = c"FOR_TESTING".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2169 => {
                *object_type.m() = c"FOR_TESTING_JS".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2170 => {
                *object_type.m() = c"BUILTIN".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2171 => {
                *object_type.m() = c"REGEXP".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2172 => {
                *object_type.m() = c"WASM_FUNCTION".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2173 => {
                *object_type.m() = c"WASM_TO_CAPI_FUNCTION".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2174 => {
                *object_type.m() = c"WASM_TO_JS_FUNCTION".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2175 => {
                *object_type.m() = c"JS_TO_WASM_FUNCTION".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2176 => {
                *object_type.m() = c"C_WASM_ENTRY".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2177 => {
                *object_type.m() = c"INTERPRETED_FUNCTION".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2178 => {
                *object_type.m() = c"BASELINE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2179 => {
                *object_type.m() = c"MAGLEV".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2180 => {
                *object_type.m() = c"TURBOFAN_JS".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2181 => {
                *object_type.m() = c"WASM_STACK_ENTRY".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2182 => {
                *object_type.m() = c"ARRAY_BOILERPLATE_DESCRIPTION_ELEMENTS_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2183 => {
                *object_type.m() = c"ARRAY_DICTIONARY_ELEMENTS_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2184 => {
                *object_type.m() = c"ARRAY_ELEMENTS_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2185 => {
                *object_type.m() = c"BOILERPLATE_ELEMENTS_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2186 => {
                *object_type.m() = c"BOILERPLATE_PROPERTY_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2187 => {
                *object_type.m() = c"BOILERPLATE_PROPERTY_DICTIONARY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2188 => {
                *object_type.m() = c"BYTECODE_ARRAY_CONSTANT_POOL_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2189 => {
                *object_type.m() = c"BYTECODE_ARRAY_HANDLER_TABLE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2190 => {
                *object_type.m() = c"COW_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2191 => {
                *object_type.m() = c"DEOPTIMIZATION_DATA_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2192 => {
                *object_type.m() = c"DEPENDENT_CODE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2193 => {
                *object_type.m() = c"DEPRECATED_DESCRIPTOR_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2194 => {
                *object_type.m() = c"EMBEDDED_OBJECT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2195 => {
                *object_type.m() = c"ENUM_KEYS_CACHE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2196 => {
                *object_type.m() = c"ENUM_INDICES_CACHE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2197 => {
                *object_type.m() = c"FEEDBACK_VECTOR_ENTRY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2198 => {
                *object_type.m() = c"FEEDBACK_VECTOR_HEADER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2199 => {
                *object_type.m() = c"FEEDBACK_VECTOR_SLOT_CALL_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2200 => {
                *object_type.m() = c"FEEDBACK_VECTOR_SLOT_CALL_UNUSED_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2201 => {
                *object_type.m() = c"FEEDBACK_VECTOR_SLOT_ENUM_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2202 => {
                *object_type.m() = c"FEEDBACK_VECTOR_SLOT_LOAD_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2203 => {
                *object_type.m() = c"FEEDBACK_VECTOR_SLOT_LOAD_UNUSED_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2204 => {
                *object_type.m() = c"FEEDBACK_VECTOR_SLOT_OTHER_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2205 => {
                *object_type.m() = c"FEEDBACK_VECTOR_SLOT_STORE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2206 => {
                *object_type.m() = c"FEEDBACK_VECTOR_SLOT_STORE_UNUSED_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2207 => {
                *object_type.m() = c"FUNCTION_TEMPLATE_INFO_ENTRIES_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2208 => {
                *object_type.m() = c"GLOBAL_ELEMENTS_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2209 => {
                *object_type.m() = c"GLOBAL_PROPERTIES_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2210 => {
                *object_type.m() = c"JS_ARRAY_BOILERPLATE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2211 => {
                *object_type.m() = c"JS_COLLECTION_TABLE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2212 => {
                *object_type.m() = c"JS_OBJECT_BOILERPLATE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2213 => {
                *object_type.m() = c"JS_UNCOMPILED_FUNCTION_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2214 => {
                *object_type.m() = c"MAP_ABANDONED_PROTOTYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2215 => {
                *object_type.m() = c"MAP_DEPRECATED_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2216 => {
                *object_type.m() = c"MAP_DICTIONARY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2217 => {
                *object_type.m() = c"MAP_PROTOTYPE_DICTIONARY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2218 => {
                *object_type.m() = c"MAP_PROTOTYPE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2219 => {
                *object_type.m() = c"MAP_STABLE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2220 => {
                *object_type.m() = c"NUMBER_STRING_CACHE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2221 => {
                *object_type.m() = c"OBJECT_DICTIONARY_ELEMENTS_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2222 => {
                *object_type.m() = c"OBJECT_ELEMENTS_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2223 => {
                *object_type.m() = c"OBJECT_PROPERTY_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2224 => {
                *object_type.m() = c"OBJECT_PROPERTY_DICTIONARY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2225 => {
                *object_type.m() = c"OBJECT_TO_CODE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2226 => {
                *object_type.m() = c"OPTIMIZED_CODE_LITERALS_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2227 => {
                *object_type.m() = c"OTHER_CONTEXT_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2228 => {
                *object_type.m() = c"PROTOTYPE_DESCRIPTOR_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2229 => {
                *object_type.m() = c"PROTOTYPE_PROPERTY_ARRAY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2230 => {
                *object_type.m() = c"PROTOTYPE_PROPERTY_DICTIONARY_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2231 => {
                *object_type.m() = c"PROTOTYPE_USERS_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2232 => {
                *object_type.m() = c"REGEXP_MULTIPLE_CACHE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2233 => {
                *object_type.m() = c"RELOC_INFO_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2234 => {
                *object_type.m() = c"RETAINED_MAPS_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2235 => {
                *object_type.m() = c"SCRIPT_LIST_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2236 => {
                *object_type.m() = c"SCRIPT_INFOS_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2237 => {
                *object_type.m() = c"SCRIPT_SOURCE_EXTERNAL_ONE_BYTE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2238 => {
                *object_type.m() = c"SCRIPT_SOURCE_EXTERNAL_TWO_BYTE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2239 => {
                *object_type.m() = c"SCRIPT_SOURCE_NON_EXTERNAL_ONE_BYTE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2240 => {
                *object_type.m() = c"SCRIPT_SOURCE_NON_EXTERNAL_TWO_BYTE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2241 => {
                *object_type.m() = c"SERIALIZED_OBJECTS_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2242 => {
                *object_type.m() = c"STRING_SPLIT_CACHE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2243 => {
                *object_type.m() = c"STRING_EXTERNAL_RESOURCE_ONE_BYTE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2244 => {
                *object_type.m() = c"STRING_EXTERNAL_RESOURCE_TWO_BYTE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2245 => {
                *object_type.m() = c"SOURCE_POSITION_TABLE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2246 => {
                *object_type.m() = c"UNCOMPILED_SHARED_FUNCTION_INFO_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2247 => {
                *object_type.m() = c"WASTED_DESCRIPTOR_ARRAY_DETAILS_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2248 => {
                *object_type.m() = c"WASTED_DESCRIPTOR_ARRAY_VALUES_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            2249 => {
                *object_type.m() = c"WEAK_NEW_SPACE_OBJECT_TO_CODE_TYPE".p();
                *object_sub_type.m() = Ptr::new(rt::EMPTY.as_ptr());
                return true;
            }
            _ => {}
        }
        false
    }

    /// The total number of native contexts object on the heap.
    pub unsafe fn number_of_native_contexts(&self) -> usize {
        let mut result: i32 = 0;
        let mut context = self.native_contexts_list();
        while !is_undefined_object(context) {
            result = result.wrapping_add(1);
            let native_context = cast::<Context, Object, _, Tagged<Context>>(context);
            context = native_context.next_context_link();
        }
        result as usize
    }

    pub unsafe fn find_all_native_contexts(&self, ret: Ptr<VectorNativeContext>) {
        *ret.m() = VectorNativeContext::new();
        let _result = rt::guard(ret);
        let mut context = self.native_contexts_list();
        while !is_undefined_object(context) {
            let native_context = cast::<NativeContext, Object, _, Tagged<NativeContext>>(context);
            ret.push_back_move(handle::<_, Handle_2<NativeContext>>(native_context, self.isolate()));
            context = native_context.next_context_link();
        }
        core::mem::forget(_result);
    }

    pub unsafe fn find_all_retained_maps(&self, ret: Ptr<VectorWeakArrayList>) {
        *ret.m() = VectorWeakArrayList::new();
        let _result = rt::guard(ret);
        let mut context = self.native_contexts_list();
        while !is_undefined_object(context) {
            let native_context = cast::<NativeContext, Object, _, Tagged<NativeContext>>(context);
            ret.push_back_move(cast::<WeakArrayList, Object, _, Tagged<WeakArrayList>>(native_context.retained_maps()));
            context = native_context.next_context_link();
        }
        core::mem::forget(_result);
    }

    /// The total number of native contexts that were detached but were not
    /// garbage collected yet.
    pub unsafe fn number_of_detached_contexts(&self) -> usize {
        // The detached_contexts() array has two entries per detached context.
        (*Ptr::to(&mut self.detached_contexts().length()).value_move() / 2) as usize
    }

    /// Checks whether the given object is allowed to be migrated from its
    /// current space into the given destination space. Used for debugging.
    pub unsafe fn allowed_to_be_migrated(
        &self,
        map: Tagged<Map>,
        object: TaggedHeapObject,
        dst: AllocationSpace,
    ) -> bool {
        // Object migration is governed by the following rules:
        //
        // 1) Objects in new-space can be migrated to the old space
        //    that matches their target space or they stay in new-space.
        // 2) Objects in old-space stay in the same space when migrating.
        // 3) Fillers (two or more words) can migrate due to left-trimming of
        //    fixed arrays in new-space or old space.
        // 4) Fillers (one word) can never migrate, they are skipped by
        //    incremental marking explicitly to prevent invalid pattern.
        //
        // Since this function is used for debugging only, we do not place
        // asserts here, but check everything explicitly.
        if map.base.base.eq(ReadOnlyRoots::from_heap(self.p()).one_pointer_filler_map().base.base.base) {
            return false;
        }
        let type_ = map.instance_type();
        let chunk = MutablePage::from_heap_object(self.isolate(), object);
        let src = chunk.owner_identity();
        match src {
            AllocationSpace::NEW_SPACE => matches!(dst, AllocationSpace::NEW_SPACE | AllocationSpace::OLD_SPACE),
            AllocationSpace::OLD_SPACE => matches!(dst, AllocationSpace::OLD_SPACE),
            AllocationSpace::CODE_SPACE => {
                matches!(dst, AllocationSpace::CODE_SPACE) && type_ == instance_types::INSTRUCTION_STREAM_TYPE
            }
            AllocationSpace::SHARED_SPACE => matches!(dst, AllocationSpace::SHARED_SPACE),
            AllocationSpace::TRUSTED_SPACE => matches!(dst, AllocationSpace::TRUSTED_SPACE),
            AllocationSpace::SHARED_TRUSTED_SPACE => matches!(dst, AllocationSpace::SHARED_TRUSTED_SPACE),
            AllocationSpace::LO_SPACE
            | AllocationSpace::CODE_LO_SPACE
            | AllocationSpace::NEW_LO_SPACE
            | AllocationSpace::SHARED_LO_SPACE
            | AllocationSpace::TRUSTED_LO_SPACE
            | AllocationSpace::SHARED_TRUSTED_LO_SPACE
            | AllocationSpace::RO_SPACE => false,
        }
    }

    pub unsafe fn embedder_allocation_counter(&self) -> usize { CppHeap::from(self.cpp_heap).allocated_size() }

    pub unsafe fn external_allocation_counter(&self) -> usize {
        self.external_allocation_counter_at_last_gc.wrapping_add(self.allocated_external_memory_since_mark_compact())
    }

    /// Create ObjectStats if live_object_stats or dead_object_stats are nullptr.
    pub unsafe fn create_object_stats(&self) {
        if !TracingFlags::is_gc_stats_enabled() {
            return;
        }
        if !self.live_object_stats.to_bool() {
            self.live_object_stats.reset::<(), (), (), ()>({
                let p = rt::operator_new(size_of::<ObjectStats>()).cast::<ObjectStats>();
                p.construct(self.p());
                p
            });
        }
        if !self.dead_object_stats.to_bool() {
            self.dead_object_stats.reset::<(), (), (), ()>({
                let p = rt::operator_new(size_of::<ObjectStats>()).cast::<ObjectStats>();
                p.construct(self.p());
                p
            });
        }
    }

    /// Returns the map of a HeapObject. Can be used during garbage collection,
    /// i.e. it supports a forwarded map.
    pub unsafe fn gc_safe_map_of_heap_object(&self, object: TaggedHeapObject) -> Tagged<Map> {
        let map_word = object.map_word(RELAXED_LOAD);
        if map_word.is_forwarding_address() {
            return map_word.to_forwarding_address(object).map();
        }
        map_word.to_map()
    }

    /// Casts a heap object to an InstructionStream, DCHECKs that the
    /// inner_pointer is within the object, and returns the attached Code object.
    pub unsafe fn gc_safe_get_code_from_instruction_stream(
        &self,
        instruction_stream: TaggedHeapObject,
        inner_pointer: usize,
    ) -> Tagged<GcSafeCode> {
        let istream = unchecked_cast_heap_object::<Tagged<InstructionStream>>(instruction_stream);
        rt::dcheck!(!istream.base.is_null());
        rt::dcheck!(self.gc_safe_instruction_stream_contains(istream, inner_pointer));
        unchecked_cast_union_2(istream.raw_code(ACQUIRE_LOAD))
    }

    /// Returns true if {addr} is contained within {instruction_stream} and false
    /// otherwise. Mostly useful for debugging.
    pub unsafe fn gc_safe_instruction_stream_contains(
        &self,
        instruction_stream: Tagged<InstructionStream>,
        addr: usize,
    ) -> bool {
        let map = self.gc_safe_map_of_heap_object(instruction_stream.base);
        // DCHECK_EQ(map, ReadOnlyRoots(this).instruction_stream_map());
        let builtin_lookup_result = OffHeapInstructionStream::try_lookup_code(self.isolate(), addr);
        if Builtins::IsBuiltinId(builtin_lookup_result) {
            // Builtins don't have InstructionStream objects.
            // DCHECK(!Builtins::is_builtin_id(instruction_stream->code(ACQUIRE_LOAD)->builtin_id()));
            return false;
        }
        let start = instruction_stream.base.address();
        let end = start.wrapping_add(instruction_stream.size_from_map(map) as usize);
        start <= addr && addr < end
    }

    pub unsafe fn gc_safe_try_find_instruction_stream_for_inner_pointer(
        &self,
        inner_pointer: usize,
    ) -> optional_3<Tagged<InstructionStream>> {
        let start = ThreadIsolation::start_of_jit_allocation_at(inner_pointer, JitAllocationType::InstructionStream);
        if start.has_value() {
            return optional_3::from_value(unchecked_cast_heap_object::<Tagged<InstructionStream>>(
                HeapObject::from_address(*start.deref_mut()),
            ));
        }
        optional_3::new()
    }

    pub unsafe fn gc_safe_try_find_code_for_inner_pointer(
        &self,
        inner_pointer: usize,
    ) -> optional_3<Tagged<GcSafeCode>> {
        let maybe_builtin = OffHeapInstructionStream::try_lookup_code(self.isolate(), inner_pointer);
        if Builtins::IsBuiltinId(maybe_builtin) {
            return optional_3::from_value(cast::<GcSafeCode, Code, _, Tagged<GcSafeCode>>(
                self.isolate().builtins().code(maybe_builtin),
            ));
        }
        let maybe_istream = self.gc_safe_try_find_instruction_stream_for_inner_pointer(inner_pointer);
        if !maybe_istream.to_bool() {
            return optional_3::new();
        }
        optional_3::from_value(
            self.gc_safe_get_code_from_instruction_stream(maybe_istream.deref_mut_2().base, inner_pointer),
        )
    }

    pub unsafe fn find_code_for_inner_pointer(&self, inner_pointer: usize) -> Tagged<Code> {
        trusted_cast::<Code, GcSafeCode, _, _>(self.gc_safe_find_code_for_inner_pointer(inner_pointer))
    }

    /// Use the GcSafe family of functions if called while GC is in progress.
    pub unsafe fn gc_safe_find_code_for_inner_pointer(&self, inner_pointer: usize) -> Tagged<GcSafeCode> {
        let maybe_code = self.gc_safe_try_find_code_for_inner_pointer(inner_pointer);
        // Callers expect that the code object is found.
        check!(maybe_code.base.base.base.base.base.has_value(), c"maybe_code.has_value()");
        unchecked_cast_2(*maybe_code.value_mut())
    }

    /// Only intended for use from the `jco` gdb macro.
    pub unsafe fn try_find_code_for_inner_pointer_for_printing(
        &self,
        inner_pointer: usize,
    ) -> optional_3<Tagged<Code>> {
        if self.in_space_slow(inner_pointer, AllocationSpace::CODE_SPACE)
            || self.in_space_slow(inner_pointer, AllocationSpace::CODE_LO_SPACE)
            || OffHeapInstructionStream::pc_is_off_heap(self.isolate(), inner_pointer)
        {
            let maybe_code = self.gc_safe_try_find_code_for_inner_pointer(inner_pointer);
            if maybe_code.base.base.base.base.base.has_value() {
                return optional_3::from_value(trusted_cast::<Code, GcSafeCode, _, Tagged<Code>>(
                    *maybe_code.value_mut(),
                ));
            }
        }
        optional_3::new()
    }

    pub unsafe fn is_stressing_scavenge(&self) -> bool {
        V8_FLAGS.stress_scavenge.to_value() > 0 && !self.new_space().is_null()
    }

    pub unsafe fn set_marking_flag(&self, flag: IsolateMarkingFlag, value: bool) {
        self.isolate().isolate_data_mut().set_marking_flag(flag, value);
    }

    pub unsafe fn set_is_marking_flag(&self, value: bool) {
        self.set_marking_flag(IsolateMarkingFlag::LocalMajorMarking, value);
    }

    // ===========================================================================
    // Remembered set API. =======================================================
    // ===========================================================================

    /// Used for query incremental marking status in generated code.
    pub unsafe fn is_marking_flag_address(&self) -> Ptr<u8> {
        self.isolate().isolate_data_mut().is_marking_flag.p().cast()
    }

    pub unsafe fn set_is_minor_marking_flag(&self, value: bool) {
        self.set_marking_flag(IsolateMarkingFlag::LocalMinorMarking, value);
    }

    pub unsafe fn set_is_shared_marking_flag(&self, value: bool) {
        self.set_marking_flag(IsolateMarkingFlag::SharedMarking, value);
    }

    pub unsafe fn promoted_since_last_gc(&self) -> usize {
        self.limits().promoted_since_last_gc(self.old_generation_size_of_objects())
    }
}

impl StrongRootAllocatorBase {
    pub unsafe fn construct(&self, heap: Ptr<LocalHeap>) { *self.m() = Self::new(heap.heap()); }

    pub unsafe fn construct_from_isolate(&self, isolate: Ptr<Isolate>) { *self.m() = Self::new(isolate.heap_mut()); }

    pub unsafe fn construct_from_isolate_2(&self, isolate: Ptr<v8_isolate::Isolate>) {
        self.construct_from_isolate(isolate.cast());
    }

    pub unsafe fn construct_from_local_isolate(&self, isolate: Ptr<LocalIsolate>) {
        self.construct(isolate.heap_mut());
    }

    /// Allocate/deallocate a range of n elements of type internal::address.
    /// StrongRootBlocks are allocated as a block of addresses, prefixed with a
    /// StrongRootsEntry pointer:
    ///
    ///   | StrongRootsEntry*
    ///   | Address 1
    ///   | ...
    ///   | Address N
    ///
    /// The allocate method registers the range "Address 1" to "Address N" with the
    /// heap as a strong root array, saves that entry in StrongRootsEntry*, and
    /// returns a pointer to Address 1.
    pub unsafe fn allocate_impl(&self, n: usize) -> Ptr<usize> {
        let block = malloc(size_of::<Ptr<StrongRootsEntry>>().wrapping_add(n.wrapping_mul(size_of::<usize>())));
        let header = block.cast::<Ptr<StrongRootsEntry>>();
        let ret_ = block.cast::<i8>().add(size_of::<Ptr<StrongRootsEntry>>()).cast::<usize>();
        rt::memset(ret_.cast::<rt::c_void>(), NULL_ADDRESS as i32, n.wrapping_mul(size_of::<usize>()));
        *header.m() = self.heap().register_strong_roots(
            c"StrongRootAllocator".p(),
            FullObjectSlot::with_ptr_ptr(ret_),
            FullObjectSlot::with_ptr_ptr(ret_.add(n)),
        );
        ret_
    }

    pub unsafe fn deallocate_impl(&self, p: Ptr<usize>, n: usize) {
        // The allocate method returns a pointer to Address 1, so the deallocate
        // method has to offset that pointer back by sizeof(StrongRootsEntry*).
        let block =
            p.cast::<i8>().offset((size_of::<Ptr<StrongRootsEntry>>() as isize).wrapping_neg()).cast::<rt::c_void>();
        let header = block.cast::<Ptr<StrongRootsEntry>>();
        self.heap().unregister_strong_roots(*header);
        free(block);
    }
}

impl Heap {
    // =============================================================================

    pub unsafe fn set_allocation_timeout(&self, allocation_timeout: i32) {
        self.heap_allocator.set_allocation_timeout(allocation_timeout);
    }

    pub unsafe fn reset_allocation_timeouts(&self) {
        HeapAllocator::set_allocation_gc_interval(V8_FLAGS.gc_interval.to_value());
        self.heap_allocator.update_allocation_timeout();
        self.set_dispatch_table_gc_interval(V8_FLAGS.dispatch_table_gc_interval.to_value());
        self.m().dispatch_table_allocations = 0;
    }

    /// Used on Minor GCs to finish sweeping for Major GCs if the sweeper tasks
    /// have run out of work. Finishes sweeping using ensure_sweeping_completed() -
    /// but this should be a no-op as all sweeping is already done.
    pub unsafe fn finish_sweeping_if_out_of_work(&self, reason: CompleteSweepingReason) {
        if self.sweeper().major_sweeping_in_progress()
            && self.sweeper().using_major_sweeper_tasks()
            && !self.sweeper().are_major_sweeper_tasks_running()
        {
            // At this point we know that all concurrent sweeping tasks have run
            // out of work and quit: all pages are swept. The main thread still needs
            // to complete sweeping though.
            // DCHECK_IMPLIES(!delay_sweeper_tasks_for_testing, !sweeper()->HasUnsweptPagesForMajorSweeping());
            self.ensure_sweeping_completed(SweepingForcedFinalizationMode::V8Only, reason);
            if !self.limits().using_initial_limit() {
                // Ensure that we don't update limits when starting incremental marking.
                // Shrinking limits there could lead to finalizing incremental marking
                // prematurely.
                rt::dcheck!(!matches!(reason, CompleteSweepingReason::StartMajorMarking));
                rt::dcheck!(!matches!(reason, CompleteSweepingReason::MajorGC));
                // Make sure we don't increase heap limits here.
                let bounds = self.limits().at_most_current_limits();
                // But don't go below the soft limits for starting incremental marking.
                let new_space_capacity = self.new_space_capacity();
                bounds.at_least(
                    self.old_generation_consumed_bytes().wrapping_add(new_space_capacity),
                    self.global_consumed_bytes().wrapping_add(new_space_capacity),
                );
                self.limits().update_allocation_limits(
                    self.current_heap_growing_mode(),
                    bounds.p(),
                    c"FinishSweepingIfOutOfWork".p(),
                );
            }
        }
        // Ensure that sweeping is also completed for the C++ managed heap if it's
        // out of work.
        CppHeap::from(self.cpp_heap()).finish_sweeping_if_out_of_work();
    }

    pub unsafe fn ensure_sweeping_completed(
        &self,
        mode: SweepingForcedFinalizationMode,
        reason: CompleteSweepingReason,
    ) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.tracer(),
            ScopeId::HEAP_ENSURE_SWEEPING_COMPLETED,
            ThreadKind::Main,
        ));
        self.complete_array_buffer_sweeping();
        self.ensure_quarantined_pages_sweeping_completed();
        if self.sweeper().sweeping_in_progress() {
            let was_minor_sweeping_in_progress = self.minor_sweeping_in_progress();
            let was_major_sweeping_in_progress = self.major_sweeping_in_progress();
            self.sweeper().ensure_major_completed();
            if was_major_sweeping_in_progress {
                self.old_space().refill_free_list();
                self.code_space().refill_free_list();
                if !self.shared_space().is_null() {
                    self.shared_space().refill_free_list();
                    self.shared_trusted_space().refill_free_list();
                }
                self.trusted_space().refill_free_list();
            } else if FlagValues::STICKY_MARK_BITS.to_value() {
                // With sticky markbits there is no separate young gen. Minor sweeping
                // will thus sweep pages in old space, so old space freelist should be
                // refilled.
                rt::dcheck!(was_minor_sweeping_in_progress);
                self.old_space().refill_free_list();
            }
            if !FlagValues::STICKY_MARK_BITS.to_value()
                && V8_FLAGS.minor_ms.to_value()
                && self.use_new_space()
                && was_minor_sweeping_in_progress
            {
                let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                    self.tracer(),
                    ScopeId::MINOR_MS_COMPLETE_SWEEPING,
                    ThreadKind::Main,
                ));
                self.paged_new_space().paged_space_mut().refill_free_list();
            }
            self.tracer().notify_full_sweeping_completed_and_stop_cycle_if_finished();
        }
        if matches!(mode, SweepingForcedFinalizationMode::UnifiedHeap) {
            // Ensure that sweeping is also completed for the C++ managed heap.
            CppHeap::from(self.cpp_heap()).finish_sweeping_if_running();
            rt::dcheck!(!HeapBase::sweeper_mut(&*CppHeap::from(self.cpp_heap())).is_sweeping_in_progress());
        }
        // DCHECK_IMPLIES(mode == SweepingForcedFinalizationMode::UnifiedHeap, !tracer()->is_sweeping_in_progress());
    }

    pub unsafe fn ensure_quarantined_pages_sweeping_completed(&self) {
        if V8_FLAGS.minor_ms.to_value() {
            return;
        }
        self.scavenger_collector.complete_sweeping_quarantined_pages_if_needed();
    }

    pub unsafe fn ensure_young_sweeping_completed(&self) {
        self.complete_array_buffer_sweeping();
        self.ensure_quarantined_pages_sweeping_completed();
        if !self.sweeper().minor_sweeping_in_progress() {
            return;
        }
        // DCHECK(!v8_flags.sticky_mark_bits);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.tracer(),
            ScopeId::MINOR_MS_COMPLETE_SWEEPING,
            ThreadKind::Main,
        ));
        self.sweeper().ensure_minor_completed();
        self.paged_new_space().paged_space_mut().refill_free_list();
        self.tracer().notify_young_sweeping_completed_and_stop_cycle_if_finished();
    }

    pub unsafe fn notify_loading_started(&self) { self.loading_state.notify_started(self.p()); }

    pub unsafe fn notify_loading_ended(&self, context: LeaveHeapState) {
        self.loading_state.notify_ended(self.p());
        if matches!(context, LeaveHeapState::Notify) {
            let job = self.incremental_marking().incremental_marking_job();
            if !job.is_null() {
                // The task will start incremental marking (if needed not already started)
                // and advance marking if incremental marking is active.
                job.schedule_task();
            }
        } else {
            rt::dcheck!(matches!(context, LeaveHeapState::ReachedTimeout));
            // Nothing to do here because we only trigger this from a GC.
        }
    }

    pub unsafe fn notify_input_handling_started(&self) {
        if self.is_input_handling() {
            return;
        }
        self.input_handling_state.notify_started(self.p());
    }

    pub unsafe fn notify_input_handling_ended(&self, context: LeaveHeapState) {
        if !self.is_input_handling_initialized() {
            return;
        }
        self.input_handling_state.notify_ended(self.p());
        // TODO(crbug.com/444705203): Merge this function with |notify_loading_ended|
        // once the feature flag is removed.
        if !V8_FLAGS.optimize_for_input_handling.to_value() {
            return;
        }
        if matches!(context, LeaveHeapState::Notify) {
            let job = self.incremental_marking().incremental_marking_job();
            if !job.is_null() {
                // The task will start incremental marking (if needed not already
                // started) and advance marking if incremental marking is active.
                job.schedule_task();
            }
        } else {
            rt::dcheck!(matches!(context, LeaveHeapState::ReachedTimeout));
            // Nothing to do here because we only trigger this from a GC.
        }
    }
}

impl GCHintState {
    pub unsafe fn construct(
        &self,
        max_time_ms: f64,
        track_name: Ptr<i8>,
        track_tag: Ptr<i8>,
        parent_track: Ptr<NamedTrack>,
    ) {
        self.m().start_time_ms = atomic_2::<f64>::new(Self::INACTIVE);
        self.m().max_time_ms = max_time_ms;
        self.m().track = make_unique::<_, unique_ptr<NamedTrack, default_delete<NamedTrack>>>(NamedTrack::new(
            StaticString::new(track_name),
        ));
        self.m().tag = track_tag;
    }

    pub unsafe fn destroy(&self) { self.track.destroy_2(); }

    pub unsafe fn notify_started(&self, heap: Ptr<Heap>) {
        self.is_initialized();
        let now_ms = heap.monotonically_increasing_time_in_ms();
        rt::dcheck!(now_ms != Self::INACTIVE);
        self.start_time_ms.store(now_ms, MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn notify_ended(&self, heap: Ptr<Heap>) {
        self.start_time_ms.store(Self::INACTIVE, MEMORY_ORDER_RELAXED);
    }
}

impl Heap {
    pub unsafe fn next_script_id(&self) -> i32 {
        let last_script_id_slot = FullObjectSlot::with_ptr_ptr(self.roots_table().index_mut(RootIndex::LastScriptId));
        let mut last_id = cast::<Smi, Object, _, TaggedSmi>(last_script_id_slot.relaxed_load());
        let mut new_id = TaggedSmi::new();
        let mut last_id_before_cas = TaggedSmi::new();
        loop {
            if last_id.value() == Smi::MAX_VALUE {
                const { assert!(UnboundScript::NO_SCRIPT_ID == 0) };
                new_id = Smi::from_int(1);
            } else {
                new_id = Smi::from_int(last_id.value().wrapping_add(1));
            }
            // CAS returns the old value on success, and the current value in the slot
            // on failure. Therefore, we want to break if the returned value matches the
            // old value (last_id), and keep looping (with the new last_id value) if it
            // doesn't.
            last_id_before_cas = last_id;
            last_id = cast::<Smi, Object, _, TaggedSmi>(last_script_id_slot.relaxed_compare_and_swap(
                TaggedObject::from_tagged_impl(last_id.base),
                TaggedObject::from_tagged_impl(new_id.base),
            ));
            if !last_id.ne(last_id_before_cas.base) {
                break;
            }
        }
        new_id.value()
    }

    pub unsafe fn next_debugging_id(&self) -> i32 {
        let mut last_id = self.last_debugging_id().value();
        if last_id as u32 == <BitField<i32, 4, 20>>::MAX {
            last_id = DebugInfo::NO_DEBUGGING_ID;
        }
        last_id = last_id.wrapping_add(1);
        self.set_last_debugging_id(Smi::from_int(last_id));
        last_id
    }

    pub unsafe fn next_stack_trace_id(&self) -> i32 {
        let mut last_id = self.last_stack_trace_id().value();
        if last_id == Smi::MAX_VALUE {
            last_id = 0;
        }
        last_id = last_id.wrapping_add(1);
        self.set_last_stack_trace_id(Smi::from_int(last_id));
        last_id
    }

    pub unsafe fn get_total_allocated_bytes(&self) -> usize { self.total_allocated_bytes.load(MEMORY_ORDER_RELAXED) }
}

impl EmbedderStackStateScope {
    pub unsafe fn construct(&self, heap: Ptr<Heap>, origin: EmbedderStackStateOrigin, stack_state: EmbedderStackState) {
        self.m().heap = heap;
        self.m().old_stack_state = self.heap.embedder_stack_state;
        self.m().old_origin = heap.embedder_stack_state_origin;
        // Explicit scopes take precedence over implicit scopes.
        if matches!(origin, EmbedderStackStateOrigin::ExplicitInvocation)
            || ne_value_embedder_stack_state_origin(
                self.heap.embedder_stack_state_origin.p(),
                Ptr::to(&mut EmbedderStackStateOrigin::ExplicitInvocation),
            )
        {
            self.heap.m().embedder_stack_state = stack_state;
            self.heap.m().embedder_stack_state_origin = optional_2::from_value_2(origin);
        }
    }

    pub unsafe fn destroy(&self) {
        self.heap.m().embedder_stack_state = self.old_stack_state;
        self.heap.m().embedder_stack_state_origin = self.old_origin;
    }
}

impl CppClassNamesAsHeapObjectNameScope {
    pub unsafe fn construct(&self, heap: Ptr<v8_cppgc::CppHeap>) {
        self.m().scope = make_unique_class_name_as_heap_object_name_scope(CppHeap::from(heap).cast());
    }

    pub unsafe fn destroy(&self) { self.scope.destroy::<(), (), (), ()>(); }
}

impl CodePageMemoryModificationScopeForDebugging {
    /// When we zap newly allocated MemoryChunks, the chunk is not initialized yet
    /// and we can't use the regular CodePageMemoryModificationScope since it will
    /// access the page header. Hence, use the VirtualMemory for tracking instead.
    pub unsafe fn construct_with_heap(&self, heap: Ptr<Heap>, reservation: Ptr<VirtualMemory>, region: AddressRegion) {
        self.m().rwx_write_scope = RwxMemoryWriteScope::new(c"Write access for zapping.".p());
        unreachable!()
    }

    pub unsafe fn construct(&self, chunk: Ptr<BasePage>) {
        self.m().rwx_write_scope = RwxMemoryWriteScope::new(c"Write access for zapping.".p());
        unreachable!()
    }

    pub unsafe fn destroy(&self) { self.rwx_write_scope.destroy(); }
}

impl ConservativePinningScope {
    /// `frame_address` is used an initial fast frame address. If it doesn't cover
    /// this scope, it will be ignored and replaced with a frame address that does
    /// include this scope.
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        self.m().heap = heap;
        // DCHECK(::heap::base::Stack::IsOnCurrentStack(this));
        // DCHECK(!heap->selective_stack_scan_start_address.has_value());
        // `frame_address` should be higher than `this`, but we observed that this
        // may not hold in some cases (e.g. due to missing inlining or unexpected
        // frame layouts). In such cases, we scan the stack either from the last
        // c_entry_fp or the whole stack.
        let c_entry_fp = *self.heap.isolate().c_entry_fp_address();
        let frame_address: Ptr<rt::c_void> = if c_entry_fp == NULL_ADDRESS {
            self.heap.stack_mut().stack_start()
        } else {
            Ptr::new(c_entry_fp as *mut rt::c_void)
        };
        // The stack segment covered by this scope should include the scope itself.
        rt::dcheck!(!frame_address.is_null());
        rt::dcheck!(self.p().cast() <= frame_address);
        // DCHECK(::heap::base::Stack::IsOnCurrentStack(frame_address));
        self.heap.m().selective_stack_scan_start_address = optional_2::from_value_2(frame_address);
    }

    pub unsafe fn destroy(&self) {
        // DCHECK(heap->selective_stack_scan_start_address.has_value());
        self.heap.selective_stack_scan_start_address.reset();
    }
}

impl Heap {
    pub unsafe fn is_pending_allocation_slow(&self, object: TaggedHeapObject, chunk: Ptr<MemoryChunk>) -> bool {
        let base_space = chunk.metadata_with_isolate_mut(self.isolate()).owner();
        let addr = object.address();
        match base_space.identity() {
            AllocationSpace::NEW_SPACE | AllocationSpace::NEW_LO_SPACE => {
                self.young_pending_allocations.contains_synchronized(addr)
            }
            AllocationSpace::OLD_SPACE => self.allocator().old_space_allocator().is_pending_allocation(addr),
            AllocationSpace::CODE_SPACE => self.allocator().code_space_allocator().is_pending_allocation(addr),
            AllocationSpace::TRUSTED_SPACE => self.allocator().trusted_space_allocator().is_pending_allocation(addr),
            AllocationSpace::LO_SPACE | AllocationSpace::CODE_LO_SPACE | AllocationSpace::TRUSTED_LO_SPACE => {
                addr == self.allocator().pending_large_object()
            }
            AllocationSpace::SHARED_SPACE
            | AllocationSpace::SHARED_LO_SPACE
            | AllocationSpace::SHARED_TRUSTED_SPACE
            | AllocationSpace::SHARED_TRUSTED_LO_SPACE => {
                // TODO(v8:13267): Ensure that all shared space objects have a memory
                // barrier after initialization.
                false
            }
            AllocationSpace::RO_SPACE => unreachable!(),
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/heap.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
