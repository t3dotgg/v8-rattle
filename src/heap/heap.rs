// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/heap-inl.h, src/heap/heap.cc, src/heap/heap.h

use crate::instance_types;
use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::imports::stdout;
use crate::include::{v8_context, v8_isolate};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::StackStartMarker;
use crate::include::cppgc::internal::base_page_handle::BasePageHandle;
use crate::include::cppgc::internal::persistent_node::{CrossThreadPersistentRegion, PersistentRegionBase};
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_array_buffer::{ArrayBufferAllocator, ArrayBufferAllocatorVtable};
use crate::include::v8_callbacks::{
    CrashKeySize, GCCallbackFlags, GCType, GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE,
    GC_CALLBACK_FLAG_COLLECT_ALL_EXTERNAL_MEMORY, GC_CALLBACK_FLAG_FORCED, GC_CALLBACK_FLAG_LAST_RESORT,
    GC_CALLBACK_FLAG_SYNCHRONOUS_PHANTOM_CALLBACK_PROCESSING, GC_CALLBACK_SCHEDULE_IDLE_GARBAGE_COLLECTION,
    GC_TYPE_INCREMENTAL_MARKING, GC_TYPE_MARK_SWEEP_COMPACT, GC_TYPE_MINOR_MARK_SWEEP, GC_TYPE_SCAVENGE,
    NO_GC_CALLBACK_FLAGS,
};
use crate::include::v8_cppgc::{CppHeap, CppHeapCreateParams};
use crate::include::v8_embedder_heap::EmbedderRootsHandler;
use crate::include::v8_internal::{
    GB, HEAP_OBJECT_TAG, KB, MB, NULL_ADDRESS, PTR_COMPR_CAGE_RESERVATION_SIZE, StrongRootAllocatorBase,
};
use crate::include::v8_isolate::{IsolatePriority, MemoryPressureLevel, ResourceConstraints, UseCounterFeature};
use crate::include::v8_local_handle::Local;
use crate::include::v8_platform::{
    PageAllocator, Platform, PlatformVtable, TaskPriority, TaskRunner, TaskRunnerVtable, TaskVtable,
    TracingControllerVtable,
};
use crate::include::v8_promise::PromiseResolver;
use crate::include::v8_script::UnboundScript;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_statistics::{
    HeapSpaceStatistics, HeapStatistics, MeasureMemoryDelegateVtable, MeasureMemoryExecution, MeasureMemoryMode,
};
use crate::include::v8_unwinder::StateTag;
use crate::lib::unordered_map;
use crate::lib::absl::functional::overload::{OverloadReportStatsAsCrashKeysClosure, Overload_2};
use crate::lib::algorithm::{clamp, find_ptr, max};
use crate::lib::array::array;
use crate::lib::atomic::{
    AtomicBaseF64, AtomicBaseHeapState, AtomicBaseI32, AtomicBaseMemoryPressureLevel, AtomicBaseTrue, AtomicBaseUsize,
    AtomicI32, AtomicUsize, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, atomic, atomic_2,
};
use crate::lib::bit::bit_ceil;
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::functional::{function_106, function_3};
use crate::lib::iomanip::{print___iom_t5, print___iom_t6, setprecision_2, setw};
use crate::lib::ios::{dec, fixed, hex, ios_base};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrAllocationObserver, UniquePtrAllocationTrackerForDebugging, UniquePtrArrayBufferSweeper,
    UniquePtrClassNameAsHeapObjectNameScope, UniquePtrCollectionBarrier, UniquePtrConcurrentMarking, UniquePtrCppHeap,
    UniquePtrCppHeap_2, UniquePtrEphemeronRememberedSet, UniquePtrFinalizationRegistryCleanupTask, UniquePtrGCTracer,
    UniquePtrHeapLimits, UniquePtrHeapObjectTaggedUnorderedSet, UniquePtrHeapObjectsFilter, UniquePtrHeapProfiler,
    UniquePtrIncrementalMarking, UniquePtrIsolateSafepoint, UniquePtrMarkCompactCollector,
    UniquePtrMeasureMemoryDelegate, UniquePtrMemoryAllocator, UniquePtrMemoryBalancer, UniquePtrMemoryMeasurement,
    UniquePtrMemoryReducerBase, UniquePtrMinorGCJob, UniquePtrMinorMarkSweepCollector, UniquePtrNamedTrack,
    UniquePtrObjectIterator, UniquePtrObjectStats, UniquePtrPersistentHandles, UniquePtrSafepointScope,
    UniquePtrScavengerCollector, UniquePtrSpace, UniquePtrStressConcurrentAllocationTask, UniquePtrSweeper,
    UniquePtrTask, UniquePtrTaskOnContextDispose, UniquePtrYoungPendingAllocations, default_delete, eq_unique_ptr,
    make_unique, make_unique_4, make_unique_heap, make_unique_isolate, shared_ptr,
};
use crate::lib::optional::{
    NULLOPT, OptionalDestructBaseTrue, OptionalMoveBaseOptionalTimedHistogramScope, OptionalMoveBaseSafepointScope,
    OptionalMoveBaseTimedHistogramScope, OptionalMutexGuard, optional, optional_2,
};
use crate::lib::ostream::{basic_ostream, print_str, print_string, shl, shl_3};
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_174_VALUE, SOURCE_LOCATION_IMPL_231_VALUE, SOURCE_LOCATION_IMPL_254_VALUE,
    SOURCE_LOCATION_IMPL_297_VALUE, SOURCE_LOCATION_IMPL_448_VALUE, SOURCE_LOCATION_IMPL_558_VALUE, source_location,
};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::sstream::{basic_ostringstream, basic_stringstream};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{IGNORE_STATIC, __ignore_type};
use crate::lib::unordered_map::UnorderedMapHeapObjectTaggedUnorderedSetUniquePtr;
use crate::lib::unordered_set::UnorderedSetHeapObject;
use crate::lib::utility::{PairFn, make_pair, make_pair_move_i8, pair};
use crate::lib::vector::{
    VectorCustomSpaceBase, VectorElementOfImplCorpusTypeAllocator, VectorFnPairAllocator,
    VectorHeapObjectAllocationTracker, VectorHeapObjectTaggedAllocator, VectorI32Allocator, VectorIsolate_2,
    VectorMicrotaskQueue, VectorNativeContext, VectorPrototypeInfo, VectorTaggedImpl, VectorWeakArrayList, erase,
};
use crate::opaque::{
    AllowAllocationTag, ByteSizeTag, ClearFreedMemoryModeTag, ClearRecordedSlotsTag, GCEpochTag, HeapObjectSizeTag,
    HexAddressTag, InvalidateExternalPointerSlotsTag, InvalidateRecordedSlotsTag, PerformHeapLimitCheckTag,
    PerformIneffectiveMarkCompactCheckTag, VerifyNoSlotsRecordedTag,
};
use crate::src::api::api;
use crate::src::api::api::Utils;
use crate::src::base::bounded_page_allocator;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::atomicops::relaxed_store_i32;
use crate::src::base::bit_field::BitFieldI32_4_20;
use crate::src::base::bounded_page_allocator::{BoundedPageAllocator, BoundedPageAllocatorAllocationStatus};
use crate::src::base::build_config::PAGE_SIZE_BITS;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::{
    check, check_lt_3, check_not_null, cmp_eq_impl_13, fatal_no_security_impact, unreachable, v8_fatal,
};
use crate::src::base::macros::round_up_usize;
use crate::src::base::numerics::safe_conversions::{SATURATE_FAST_OP_IS_SUPPORTED_2, SaturateFastOp, saturated_cast};
use crate::src::base::numerics::safe_conversions_impl::{DstRangeRelationToSrcRangeImpl_2, IntegerRepresentation};
use crate::src::base::platform::platform;
use crate::src::base::platform::memory::{free, malloc};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{OS, PreventNonDefaultParameters};
use crate::src::base::platform::time::{TimeConstants, TimeDelta, TimeTicks};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{StrongAlias, eq, eq_2, print_gc_epoch};
use crate::src::base::thread_id::ThreadId;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{ConstVector, vector_of};
use crate::src::baseline::baseline_batch_compiler;
use crate::src::builtins::builtins::{Builtins, inc};
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::assert_scope::{
    DisallowJSObjectModification, DisallowJavascriptExecution, PerThreadAssertScopeEmpty,
};
use crate::src::common::code_memory_access::{
    Allocate, Deallocate, JitAllocationType, RwxMemoryWriteScope, ThreadIsolation, WritableFreeSpace, WritableJitPage,
};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AccessMode, AllocationAlignment, AllocationHint, AllocationSpace, AllocationType, BlockingBehavior,
    CLEARED_FREE_MEMORY_VALUE, DOUBLE_SIZE, EXTERNAL_ALLOCATION_SOFT_LIMIT, Executability, GarbageCollectionReason,
    GarbageCollector, HeapGrowingMode, INITIAL_GC_EPOCH, IsolateMarkingFlag, MAXIMAL_CODE_RANGE_SIZE, PtrComprCageBase,
    RELAXED_LOAD, RELAXED_STORE, RELEASE_STORE, RequestedGCKind, SYSTEM_POINTER_SIZE, TAGGED_SIZE, ThreadKind,
    TrustedPointerMode, is_any_code_space, requested_gc_kind, to_string, to_string_garbage_collection_reason,
};
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, MainCage, V8HeapCompressionSchemeImpl};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher;
use crate::src::copies::base::logging::{
    cmp_eq_impl_heap_state, cmp_ge_impl_isize, cmp_gt_impl_i32, cmp_le_impl_usize_3, cmp_ne_impl_fn,
};
use crate::src::copies::base::macros::{round_down_262144, round_up_x_i32};
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::copies::lib::memory::{
    make_unique_new_large_object_space, make_unique_paged_new_space, make_unique_semi_space_new_space,
    make_unique_sticky_space, make_unique_task_on_context_dispose,
};
use crate::src::copies::lib::optional::ne_v_embedder_stack_state_origin;
use crate::src::debug::debug::Debug;
use crate::src::execution::embedder_state::EmbedderState;
use crate::src::execution::isolate::{ExecutionAccess, Isolate, PrintStackMode};
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::v8threads::ThreadManager;
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::global_handles::{EternalHandles, GlobalHandles};
use crate::src::handles::handle_scope_implementer::HandleScopeImplementer;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::handles::persistent_handles::PersistentHandlesList;
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::allocation_observer::{AllocationObserver, PauseAllocationObserversScope};
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult};
use crate::src::heap::array_buffer_sweeper::ArrayBufferSweeper;
use crate::src::heap::base::basic_slot_set::{BasicSlotSetAccessMode, EmptyBucketMode};
use crate::src::heap::base::stack::{Stack, StackVisitor};
use crate::src::heap::base::worklist::WorklistBase;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::{BaseSpace, BaseSpaceVtable};
use crate::src::heap::code_range::CodeRange;
use crate::src::heap::code_stats::CodeStatistics;
use crate::src::heap::collection_barrier::{CollectionBarrier, Construct};
use crate::src::heap::combined_heap::Next;
use crate::src::heap::concurrent_marking::ConcurrentMarking;
use crate::src::heap::conservative_stack_visitor::ConservativeStackVisitor;
use crate::src::heap::cppgc_internal::heap_base::{ClassNameAsHeapObjectNameScope, HeapBase};
use crate::src::heap::cppgc_js::cpp_heap;
use crate::src::heap::ephemeron_remembered_set::EphemeronRememberedSet;
use crate::src::heap::factory::Factory;
use crate::src::heap::finalization_registry_cleanup_task::FinalizationRegistryCleanupTask;
use crate::src::heap::free_list::{FIRST_CATEGORY, FreeList, FreeListCategory};
use crate::src::heap::gc_callbacks::{GCCallbacks, GCCallbacksInSafepoint, GCRootsProvider, GCRootsProviderVtable};
use crate::src::heap::gc_tracer::{
    GCTracer, GCTracerMarkingType, GCTracerScope, RecordGCPhasesInfo, ScopeId, YoungGenerationSpeedMode,
};
use crate::src::heap::heap_allocator::{AllocationRetryMode, HeapAllocator};
use crate::src::heap::heap_controller::{HeapLimitBounds, HeapLimits};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_layout_tracer::HeapLayoutTracer;
use crate::src::heap::heap_visitor::{
    HeapVisitorVtable, SLOT_OFFSET_CONTEXT, SLOT_OFFSET_JS_FINALIZATION_REGISTRY, WeakListVisitorContext,
    WeakListVisitorJSFinalizationRegistry, visit_weak_list,
};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::incremental_marking_job::IncrementalMarkingJob;
use crate::src::heap::large_page::{LargePage, NextPage};
use crate::src::heap::large_spaces::{
    Begin, CodeLargeObjectSpace, End, LargeObjectSpace, NewLargeObjectSpace, OldLargeObjectSpace,
    SharedLargeObjectSpace, SharedTrustedLargeObjectSpace, TrustedLargeObjectSpace,
};
use crate::src::heap::local_heap::{AtomicThreadState, LocalHeap};
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::heap::mark_compact::MarkCompactCollector;
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::marking_state::{MarkingState, NonAtomicMarkingState};
use crate::src::heap::memory_allocator::MemoryAllocator;
use crate::src::heap::memory_balancer::MemoryBalancer;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_measurement::MemoryMeasurement;
use crate::src::heap::memory_pool::MemoryPool;
use crate::src::heap::memory_reducer::{MemoryReducerBase, MemoryReducerBaseVtable};
use crate::src::heap::minor_gc_job::MinorGCJob;
use crate::src::heap::minor_mark_sweep::MinorMarkSweepCollector;
use crate::src::heap::mutable_page::{CastTraitsMutablePage, MutablePage, RememberedSetType};
use crate::src::heap::new_spaces::{NewSpace, NewSpaceVtable, PagedNewSpace, PagedSpaceForNewSpace, SemiSpaceNewSpace};
use crate::src::heap::normal_page::{CastTraitsNormalPage, NormalPage};
use crate::src::heap::object_lock::ObjectLock;
use crate::src::heap::object_stats::ObjectStats;
use crate::src::heap::paged_spaces::{
    CodeSpace, OldSpace, PagedSpace, PagedSpaceBase, SharedSpace, SharedTrustedSpace, StickySpace, TrustedSpace,
};
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::heap::pending_allocations::YoungPendingAllocations;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::heap::read_only_spaces::{ReadOnlySpace, ReadOnlySpaceVtable, SharedReadOnlySpace};
use crate::src::heap::remembered_set::RememberedSet;
use crate::src::heap::safepoint::{
    GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE, GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE_STATIC, GlobalSafepoint,
    GlobalSafepointForSharedSpaceIsolateTag, IsolateSafepoint, SafepointScope,
};
use crate::src::heap::scavenger::ScavengerCollector;
use crate::src::heap::spaces::{ObjectIterator, ObjectIteratorVtable, PageIteratorImpl, Space, SpaceIterator, SpaceVtable};
use crate::src::heap::stress_scavenge_observer::{StressScavengeObserver, StressScavengeObserverVtable};
use crate::src::heap::sweeper::Sweeper;
use crate::src::heap::visit_object::visit_object;
use crate::src::heap::weak_object_worklists::WeakObjects;
use crate::src::ic::stub_cache::StubCache;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::v8::{HEAP_OOM, V8};
use crate::src::logging::code_events::Logger;
use crate::src::logging::counters::{Counters, Histogram, StatsCounter, TimedHistogram};
use crate::src::logging::counters_scopes::{
    OptionalTimedHistogramScope, OptionalTimedHistogramScopeMode, TimedHistogramScope,
};
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::tracing_flags::TracingFlags;
use crate::src::objects::{number_string_cache, slots_atomic};
use crate::src::objects::allocation_site::AllocationSiteCache;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    cast, sbx_cast_ptr, trusted_cast, try_cast, unchecked_cast, unchecked_cast_2, unchecked_cast_heap_object,
    unchecked_cast_union_2,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::{Code, GcSafeCode};
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot, OffHeapCompressedObjectSlot};
use crate::src::objects::contexts::{Context, ContextCell, ContextField, NativeContext};
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{NameDictionary, NumberDictionary};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata};
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, SetCapacity, SizeFor, TrustedFixedArray,
    TrustedWeakFixedArray, WeakArrayList, WeakFixedArray,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, ELEMENT_SIZE, PrimitiveArrayBase, TrustedByteArray};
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
use crate::src::objects::lookup_cache::DescriptorLookupCache;
use crate::src::objects::map::Map;
use crate::src::objects::map_word::MapWord;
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
    CppHeapPointerSlot, ExternalPointerSlot, FullObjectSlot, SLOT_DATA_SIZE_U32, SLOT_DATA_SIZE_USIZE,
    SlotBaseAtomicSlot, SlotBaseCompressedMaybeObjectSlot, SlotBaseCompressedObjectSlot, SlotBaseFullObjectSlot,
    SlotBaseOffHeapObjectSlot, TrustedPointerSlot, relaxed_memset_tagged_compressed_object_slot,
};
use crate::src::objects::slots_atomic::{AtomicSlot, AtomicSlotReference};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ExternalString, ExternalStringResourceWrapper, InternalizedString, String};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedHeapObject, TaggedJSFinalizationRegistry, TaggedMaybeObject, TaggedObject, TaggedSmi,
    TaggedSmiUnionWeakArrayList, TaggedWeakArrayListReadOnly, make_weak,
};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::objects::templates::{FunctionTemplateInfo, TemplateInfo};
use crate::src::objects::union::Union;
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
use crate::src::utils::utils::{get_current_stack_position, print_f, print_isolate};
use crate::src::wasm::stacks::StackPool;
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_objects::{WasmDispatchTable, WasmNull};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use rt::offset_of;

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
    pub label: *const i8,
    pub start: FullObjectSlot,
    pub end: FullObjectSlot,
    pub prev: *mut StrongRootsEntry,
    pub next: *mut StrongRootsEntry,
}

impl StrongRootsEntry {
    #[inline]
    pub unsafe fn new(label: *const i8) -> Self {
        Self {
            label,
            start: FullObjectSlot::new(),
            end: FullObjectSlot::new(),
            prev: std::ptr::null_mut::<Self>(),
            next: std::ptr::null_mut::<Self>(),
        }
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
    pub heap: *mut Heap,
}

impl rt::Destroy for ConservativePinningScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConservativePinningScope) { ConservativePinningScope::destroy(this) }
}

#[inline]
pub unsafe fn bitnot(val: GCFlag) -> Flags<GCFlag, u8> { <Flags<GCFlag, u8>>::from_flag_gc_flag(val).bitnot_2() }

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap {
    /// The amount of external memory registered through the API.
    pub external_memory_total: AtomicUsize,
    /// This can be calculated directly from a pointer to the heap; however, it is
    /// more expedient to get at the isolate directly from within Heap methods.
    pub isolate: *mut Isolate,
    pub heap_allocator: *mut HeapAllocator,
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
    pub always_allocate_scope_count: AtomicUsize,
    /// Stores the memory pressure level that set by memory_pressure_notification
    /// and reset by a mark-compact garbage collection.
    pub memory_pressure_level: atomic<MemoryPressureLevel, AtomicBaseMemoryPressureLevel>,
    pub near_heap_limit_callbacks: VectorFnPairAllocator,
    /// For keeping track of context disposals.
    pub contexts_disposed: i32,
    /// Spaces owned by this heap through space.
    pub new_space: *mut NewSpace,
    pub old_space: *mut OldSpace,
    pub code_space: *mut CodeSpace,
    pub shared_space: *mut SharedSpace,
    pub lo_space: *mut OldLargeObjectSpace,
    pub code_lo_space: *mut CodeLargeObjectSpace,
    pub new_lo_space: *mut NewLargeObjectSpace,
    pub shared_lo_space: *mut SharedLargeObjectSpace,
    pub read_only_space: *mut ReadOnlySpace,
    pub trusted_space: *mut TrustedSpace,
    pub shared_trusted_space: *mut SharedTrustedSpace,
    pub trusted_lo_space: *mut TrustedLargeObjectSpace,
    pub shared_trusted_lo_space: *mut SharedTrustedLargeObjectSpace,
    /// Either pointer to owned shared spaces or pointer to unowned shared spaces
    /// in another isolate.
    pub shared_allocation_space: *mut PagedSpace,
    pub shared_lo_allocation_space: *mut OldLargeObjectSpace,
    pub shared_trusted_allocation_space: *mut SharedTrustedSpace,
    pub shared_trusted_lo_allocation_space: *mut SharedTrustedLargeObjectSpace,
    /// Map from the space id to the space.
    pub space: [UniquePtrSpace; (AllocationSpace::LAST_SPACE as i32 + 1) as usize],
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
    pub main_thread_local_heap: *mut LocalHeap,
    pub gc_state: atomic<HeapState, AtomicBaseHeapState>,
    /// Starts marking when stress_marking_percentage% of the marking start limit
    /// is reached.
    pub stress_marking_percentage: i32,
    /// Observer that can cause early scavenge start.
    pub stress_scavenge_observer: *mut StressScavengeObserver,
    /// The maximum percent of the marking limit reached without causing marking.
    /// This is tracked when specifying --fuzzer-gc-analysis.
    pub max_marking_limit_reached: atomic_2<f64>,
    /// How many mark-sweep collections happened.
    pub ms_count: u32,
    /// How many gc happened.
    pub gc_count: StrongAlias<GCEpochTag, u32>,
    /// The number of Mark-Compact garbage collections that are considered as
    /// ineffective. See is_ineffective_mark_compact() predicate.
    pub consecutive_ineffective_mark_compacts: AtomicI32,
    pub mmap_region_base: usize,
    /// For post mortem debugging.
    pub remembered_unmapped_pages_index: i32,
    pub remembered_unmapped_pages: [usize; Heap::REMEMBERED_UNMAPPED_PAGES as usize],
    /// Weak list heads, threaded through the objects.
    /// List heads are initialized lazily and contain the undefined_value at start.
    /// {native_contexts_list} is an Address instead of an Object to allow the use
    /// of atomic accessors.
    pub native_contexts_list: AtomicUsize,
    pub dirty_js_finalization_registries_list: TaggedObject,
    /// Weak list tails.
    pub dirty_js_finalization_registries_list_tail: TaggedObject,
    pub gc_prologue_callbacks: GCCallbacks,
    pub gc_epilogue_callbacks: GCCallbacks,
    /// Global list of GCRootsProvider objects. This should only be used for
    /// objects, which aren't strictly tied to a single thread/LocalHeap.
    pub global_gc_roots_providers_mutex: Mutex,
    pub global_gc_roots_providers: SmallVector<*mut GCRootsProvider, 4>,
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
    pub tracer: UniquePtrGCTracer,
    pub sweeper: UniquePtrSweeper,
    pub mark_compact_collector: UniquePtrMarkCompactCollector,
    pub minor_mark_sweep_collector: UniquePtrMinorMarkSweepCollector,
    pub scavenger_collector: UniquePtrScavengerCollector,
    pub array_buffer_sweeper: UniquePtrArrayBufferSweeper,
    pub memory_allocator: UniquePtrMemoryAllocator,
    pub limits: UniquePtrHeapLimits,
    pub incremental_marking: UniquePtrIncrementalMarking,
    pub concurrent_marking: UniquePtrConcurrentMarking,
    pub memory_measurement: UniquePtrMemoryMeasurement,
    pub memory_reducer: UniquePtrMemoryReducerBase,
    pub live_object_stats: UniquePtrObjectStats,
    pub dead_object_stats: UniquePtrObjectStats,
    pub minor_gc_job: UniquePtrMinorGCJob,
    pub stress_concurrent_allocation_observer: UniquePtrAllocationObserver,
    pub allocation_tracker_for_debugging: UniquePtrAllocationTrackerForDebugging,
    pub ephemeron_remembered_set: UniquePtrEphemeronRememberedSet,
    pub heap_profiler: UniquePtrHeapProfiler,
    pub task_runner: shared_ptr<TaskRunner>,
    pub young_pending_allocations: UniquePtrYoungPendingAllocations,
    // This object controls virtual space reserved for code on the V8 heap. This
    // is only valid for 64-bit architectures where PLATFORM_REQUIRES_CODE_RANGE.
    //
    // Owned by the isolate group when V8_COMPRESS_POINTERS, otherwise owned by
    // the heap.
    pub code_range: *mut CodeRange,
    /// V8 configuration where V8 owns the heap which is either created or passed
    /// in during Isolate initialization.
    pub owning_cpp_heap: UniquePtrCppHeap_2,
    /// Deprecated API where the heap is owned by the embedder. This field is
    /// always set, independent of which CppHeap configuration (owned, unowned) is
    /// used. As soon as Isolate::AttachCppHeap() is removed, this field should
    /// also be removed and we should exclusively rely on the owning version.
    pub cpp_heap: *mut CppHeap,
    /// Owned by the embedder.
    pub embedder_roots_handler: *mut EmbedderRootsHandler,
    pub embedder_stack_state: EmbedderStackState,
    pub embedder_stack_state_origin: optional<EmbedderStackStateOrigin>,
    pub stack_start_marker: *const rt::c_void,
    pub strong_roots_head: *mut StrongRootsEntry,
    pub strong_roots_mutex: Mutex,
    pub heap_expansion_mutex: Mutex,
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
    pub current_gc_flags: Flags<GCFlag, u8>,
    /// Currently set GC callback flags that are used to pass information between
    /// the embedder and V8's GC.
    pub current_gc_callback_flags: GCCallbackFlags,
    pub safepoint: UniquePtrIsolateSafepoint,
    pub is_current_gc_forced: bool,
    pub is_current_gc_for_heap_profiler: bool,
    pub current_or_last_garbage_collector: GarbageCollector,
    pub external_string_table: ExternalStringTable,
    pub allocation_type_for_in_place_internalizable_strings: AllocationType,
    pub collection_barrier: UniquePtrCollectionBarrier,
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
    pub allocation_trackers: VectorHeapObjectAllocationTracker,
    pub is_finalization_registry_cleanup_task_posted: bool,
    pub marking_state: MarkingState,
    pub non_atomic_marking_state: NonAtomicMarkingState,
    /// This field is used only when not running with MinorMS.
    pub resize_new_space_mode: ResizeNewSpaceMode,
    pub mb: UniquePtrMemoryBalancer,
    pub tracing_track: UniquePtrNamedTrack,
    pub loading_state: GCHintState,
    pub input_handling_state: GCHintState,
    /// On-stack address used for selective consevative stack scanning. No value
    /// means that selective conservative stack scanning is not enabled.
    pub selective_stack_scan_start_address: optional<*const rt::c_void>,
    /// The amount of physical memory on the device passed in by the embedder. If
    /// no value was provided this will be 0.
    pub physical_memory: usize,
    pub total_allocated_bytes: AtomicUsize,
    pub gc_tracing_category_enabled: *const u8,
    pub gc_extra_tracing_category_enabled: *const u8,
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
    pub heap: *mut Heap,
    pub event_name: *const i8,
}

impl rt::Destroy for DevToolsTraceEventScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DevToolsTraceEventScope) { DevToolsTraceEventScope::destroy(this) }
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
    pub heap: *mut Heap,
    pub bytes: usize,
    pub old_strings: VectorTaggedImpl,
    /// Used to protect access with --shared-string-table.
    pub mutex: Mutex,
}

impl ExternalStringTable {
    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        (*this).heap = heap;
        (*this).bytes = 0;
        (*this).old_strings = VectorTaggedImpl::new();
        Mutex::construct(&raw mut (*this).mutex);
    }

    #[inline]
    pub unsafe fn get_bytes(this: *const Self) -> usize { (*this).bytes }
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
    pub track: UniquePtrNamedTrack,
    /// What to tag |track| with when high responsiveness mode is active.
    pub tag: *const i8,
}

impl GCHintState {
    /// Maximum time spent in high responsiveness mode, in ms.
    #[inline]
    pub unsafe fn max_time(this: *const Self) -> f64 { (*this).max_time_ms }

    /// Sentinel value meaning that we are not currently in high responsiveness
    /// mode.
    pub const INACTIVE: f64 = -1.0;
}

impl Heap {
    #[inline]
    pub unsafe fn increment_dispatch_table_allocations(this: *mut Self) -> i32 {
        (*this).dispatch_table_allocations = (*this).dispatch_table_allocations.wrapping_add(1);
        (*this).dispatch_table_allocations
    }

    #[inline]
    pub unsafe fn dispatch_table_gc_interval(this: *const Self) -> i32 { (*this).dispatch_table_gc_interval }

    #[inline]
    pub unsafe fn set_dispatch_table_gc_interval(this: *mut Self, interval: i32) {
        (*this).dispatch_table_gc_interval = interval;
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
    pub unsafe fn try_get_allocation_space_from_index(index: usize) -> optional<AllocationSpace> {
        if index > AllocationSpace::LAST_SPACE as usize {
            return optional::<AllocationSpace>::from_nullopt_t_allocation_space(NULLOPT);
        }
        const { assert!(AllocationSpace::FIRST_SPACE as i32 == 0) };
        optional::from_v(AllocationSpace::allocation_space(index as u32))
    }

    #[inline]
    pub unsafe fn is_young_generation_collector(collector: GarbageCollector) -> bool {
        matches!(collector, GarbageCollector::SCAVENGER | GarbageCollector::MINOR_MARK_SWEEPER)
    }

    #[inline]
    pub unsafe fn young_generation_collector() -> GarbageCollector {
        if (*V8_FLAGS.p()).minor_ms.to_bool() {
            GarbageCollector::MINOR_MARK_SWEEPER
        } else {
            GarbageCollector::SCAVENGER
        }
    }

    #[inline]
    pub unsafe fn tracing_track(this: *const Self) -> *const NamedTrack { (*this).tracing_track.deref() }

    #[inline]
    pub unsafe fn is_gc_tracing_category_enabled(this: *const Self) -> bool {
        *(*this).gc_tracing_category_enabled != 0
    }

    #[inline]
    pub unsafe fn is_gc_extra_tracing_category_enabled(this: *const Self) -> bool {
        *(*this).gc_extra_tracing_category_enabled != 0
    }

    #[inline]
    pub unsafe fn conservative_stack_scanning_mode_for_minor_gc(this: *const Self) -> StackScanMode {
        if (*V8_FLAGS.p()).scavenger_conservative_object_pinning.to_bool() {
            return StackScanMode::Full;
        }
        if (*this).selective_stack_scan_start_address.base.base.base.base.base.has_value() {
            return StackScanMode::Selective;
        }
        StackScanMode::None
    }

    #[inline]
    pub unsafe fn conservative_stack_scanning_mode_for_major_gc(this: *const Self) -> StackScanMode {
        if (*V8_FLAGS.p()).conservative_stack_scanning.to_bool() {
            return StackScanMode::Full;
        }
        if (*this).selective_stack_scan_start_address.base.base.base.base.base.has_value() {
            return StackScanMode::Selective;
        }
        StackScanMode::None
    }

    #[inline]
    pub unsafe fn should_use_precise_pinning_for_minor_gc(this: *const Self) -> bool {
        (*V8_FLAGS.p()).scavenger_precise_object_pinning.to_bool()
    }

    #[inline]
    pub unsafe fn should_use_precise_pinning_for_major_gc(this: *const Self) -> bool {
        (*V8_FLAGS.p()).precise_object_pinning.to_bool()
    }

    #[inline]
    pub unsafe fn ephemeron_remembered_set(this: *mut Self) -> *mut EphemeronRememberedSet {
        (*this).ephemeron_remembered_set.get()
    }

    #[inline]
    pub unsafe fn heap_profiler(this: *const Self) -> *mut HeapProfiler { (*this).heap_profiler.get() }

    #[inline]
    pub unsafe fn set_native_contexts_list(this: *mut Self, object: TaggedObject) {
        AtomicBaseUsize::store(
            &raw mut (*this).native_contexts_list.base.base,
            object.base.ptr(),
            MEMORY_ORDER_RELEASE,
        );
    }

    #[inline]
    pub unsafe fn native_contexts_list(this: *const Self) -> TaggedObject {
        TaggedObject::with_o(AtomicBaseUsize::load(
            &raw const (*this).native_contexts_list.base.base,
            MEMORY_ORDER_ACQUIRE,
        ))
    }

    #[inline]
    pub unsafe fn set_dirty_js_finalization_registries_list(this: *mut Self, object: TaggedObject) {
        (*this).dirty_js_finalization_registries_list = object;
    }

    #[inline]
    pub unsafe fn dirty_js_finalization_registries_list(this: *mut Self) -> TaggedObject {
        (*this).dirty_js_finalization_registries_list
    }

    #[inline]
    pub unsafe fn set_dirty_js_finalization_registries_list_tail(this: *mut Self, object: TaggedObject) {
        (*this).dirty_js_finalization_registries_list_tail = object;
    }

    #[inline]
    pub unsafe fn dirty_js_finalization_registries_list_tail(this: *mut Self) -> TaggedObject {
        (*this).dirty_js_finalization_registries_list_tail
    }

    /// Number of mark-sweeps.
    #[inline]
    pub unsafe fn ms_count(this: *const Self) -> i32 { (*this).ms_count as i32 }

    #[inline]
    pub unsafe fn gc_state(this: *const Self) -> HeapState {
        AtomicBaseHeapState::load(&raw const (*this).gc_state.base, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn is_tearing_down(this: *const Self) -> bool { matches!(Self::gc_state(this), HeapState::TEAR_DOWN) }

    #[inline]
    pub unsafe fn is_in_gc(this: *const Self) -> bool {
        // Load state only once and store it in local variable. Otherwise multiples
        // loads could return different states on background threads.
        let state = Self::gc_state(this);
        !matches!(state, HeapState::NOT_IN_GC | HeapState::TEAR_DOWN)
    }

    #[inline]
    pub unsafe fn force_oom(this: *const Self) -> bool { (*this).force_oom }

    #[inline]
    pub unsafe fn ignore_local_gc_requests(this: *const Self) -> bool { (*this).ignore_local_gc_requests_depth > 0 }

    #[inline]
    pub unsafe fn is_allocation_observer_active(this: *const Self) -> bool {
        (*this).pause_allocation_observers_depth == 0
    }

    #[inline]
    pub unsafe fn safepoint(this: *mut Self) -> *mut IsolateSafepoint { (*this).safepoint.get() }

    #[inline]
    pub unsafe fn deserialization_complete(this: *const Self) -> bool { (*this).deserialization_complete }

    /// We can only invoke Safepoint() on the main thread local heap after
    /// deserialization is complete. Before that, main_thread_local_heap might be
    /// null.
    #[inline(always)]
    pub unsafe fn can_safepoint(this: *const Self) -> bool { Self::deserialization_complete(this) }

    #[inline]
    pub unsafe fn high_memory_pressure(this: *mut Self) -> bool {
        !matches!(
            AtomicBaseMemoryPressureLevel::load(&raw const (*this).memory_pressure_level.base, MEMORY_ORDER_RELAXED),
            MemoryPressureLevel::None
        )
    }

    #[inline]
    pub unsafe fn new_space(this: *const Self) -> *mut NewSpace { (*this).new_space }

    #[inline]
    pub unsafe fn old_space(this: *const Self) -> *mut OldSpace { (*this).old_space }

    #[inline]
    pub unsafe fn code_space(this: *const Self) -> *mut CodeSpace { (*this).code_space }

    #[inline]
    pub unsafe fn shared_space(this: *const Self) -> *mut SharedSpace { (*this).shared_space }

    #[inline]
    pub unsafe fn lo_space(this: *const Self) -> *mut OldLargeObjectSpace { (*this).lo_space }

    #[inline]
    pub unsafe fn code_lo_space(this: *const Self) -> *mut CodeLargeObjectSpace { (*this).code_lo_space }

    #[inline]
    pub unsafe fn shared_lo_space(this: *const Self) -> *mut SharedLargeObjectSpace { (*this).shared_lo_space }

    #[inline]
    pub unsafe fn new_lo_space(this: *const Self) -> *mut NewLargeObjectSpace { (*this).new_lo_space }

    #[inline]
    pub unsafe fn read_only_space(this: *const Self) -> *mut ReadOnlySpace { (*this).read_only_space }

    #[inline]
    pub unsafe fn trusted_space(this: *const Self) -> *mut TrustedSpace { (*this).trusted_space }

    #[inline]
    pub unsafe fn shared_trusted_space(this: *const Self) -> *mut SharedTrustedSpace { (*this).shared_trusted_space }

    #[inline]
    pub unsafe fn trusted_lo_space(this: *const Self) -> *mut TrustedLargeObjectSpace { (*this).trusted_lo_space }

    #[inline]
    pub unsafe fn shared_trusted_lo_space(this: *const Self) -> *mut SharedTrustedLargeObjectSpace {
        (*this).shared_trusted_lo_space
    }

    #[inline]
    pub unsafe fn shared_allocation_space(this: *const Self) -> *mut PagedSpace { (*this).shared_allocation_space }

    #[inline]
    pub unsafe fn shared_lo_allocation_space(this: *const Self) -> *mut OldLargeObjectSpace {
        (*this).shared_lo_allocation_space
    }

    #[inline]
    pub unsafe fn shared_trusted_allocation_space(this: *const Self) -> *mut SharedTrustedSpace {
        (*this).shared_trusted_allocation_space
    }

    #[inline]
    pub unsafe fn shared_trusted_lo_allocation_space(this: *const Self) -> *mut SharedTrustedLargeObjectSpace {
        (*this).shared_trusted_lo_allocation_space
    }

    #[inline]
    pub unsafe fn young_external_pointer_space(this: *mut Self) -> *mut ExternalPointerTableSpace {
        &raw mut (*this).young_external_pointer_space
    }

    #[inline]
    pub unsafe fn old_external_pointer_space(this: *mut Self) -> *mut ExternalPointerTableSpace {
        &raw mut (*this).old_external_pointer_space
    }

    #[inline]
    pub unsafe fn read_only_external_pointer_space(this: *mut Self) -> *mut ExternalPointerTableSpace {
        &raw mut (*this).read_only_external_pointer_space
    }

    #[inline]
    pub unsafe fn cpp_heap_pointer_space(this: *mut Self) -> *mut CppHeapPointerTableSpace {
        &raw mut (*this).cpp_heap_pointer_space
    }

    #[inline]
    pub unsafe fn trusted_pointer_space(
        this: *mut Self,
    ) -> *mut ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864> {
        &raw mut (*this).trusted_pointer_space
    }

    #[inline]
    pub unsafe fn read_only_trusted_pointer_space(
        this: *mut Self,
    ) -> *mut ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864> {
        &raw mut (*this).read_only_trusted_pointer_space
    }

    #[inline]
    pub unsafe fn js_dispatch_table_space(
        this: *mut Self,
    ) -> *mut ExternalEntityTableSpace<JSDispatchEntry, 536870912> {
        &raw mut (*this).js_dispatch_table_space
    }

    #[inline]
    pub unsafe fn read_only_js_dispatch_table_space(
        this: *mut Self,
    ) -> *mut ExternalEntityTableSpace<JSDispatchEntry, 536870912> {
        &raw mut (*this).read_only_js_dispatch_table_space
    }

    // ===========================================================================
    // Getters to other components. ==============================================
    // ===========================================================================

    #[inline]
    pub unsafe fn tracer(this: *mut Self) -> *mut GCTracer { (*this).tracer.get() }

    #[inline]
    pub unsafe fn memory_allocator(this: *mut Self) -> *mut MemoryAllocator { (*this).memory_allocator.get() }

    #[inline]
    pub unsafe fn memory_allocator_const(this: *const Self) -> *const MemoryAllocator { (*this).memory_allocator.get() }

    #[inline]
    pub unsafe fn mark_compact_collector(this: *mut Self) -> *mut MarkCompactCollector {
        (*this).mark_compact_collector.get()
    }

    #[inline]
    pub unsafe fn minor_mark_sweep_collector(this: *mut Self) -> *mut MinorMarkSweepCollector {
        (*this).minor_mark_sweep_collector.get()
    }

    #[inline]
    pub unsafe fn sweeper(this: *mut Self) -> *mut Sweeper { (*this).sweeper.get() }

    #[inline]
    pub unsafe fn array_buffer_sweeper(this: *const Self) -> *mut ArrayBufferSweeper {
        (*this).array_buffer_sweeper.get()
    }

    #[inline]
    pub unsafe fn code_range(this: *mut Self) -> *mut CodeRange { (*this).code_range }

    #[inline]
    pub unsafe fn main_thread_local_heap(this: *mut Self) -> *mut LocalHeap { (*this).main_thread_local_heap }

    #[inline]
    pub unsafe fn as_heap(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn young_pending_allocations(this: *const Self) -> *mut YoungPendingAllocations {
        (*this).young_pending_allocations.get()
    }

    #[inline]
    pub unsafe fn set_is_finalization_registry_cleanup_task_posted(this: *mut Self, posted: bool) {
        (*this).is_finalization_registry_cleanup_task_posted = posted;
    }

    #[inline]
    pub unsafe fn set_get_externally_allocated_memory_in_bytes_callback(
        this: *mut Self,
        callback: Option<unsafe fn() -> usize>,
    ) {
        (*this).external_memory_callback = callback;
    }

    // ===========================================================================
    // Incremental marking API. ==================================================
    // ===========================================================================

    #[inline]
    pub unsafe fn gc_flags_for_incremental_marking(this: *mut Self) -> Flags<GCFlag, u8> {
        <Flags<GCFlag, u8>>::from_flag_gc_flag(if Self::should_optimize_for_memory_usage(this) {
            GCFlag::ReduceMemoryFootprint
        } else {
            GCFlag::NoFlags
        })
    }

    #[inline]
    pub unsafe fn memory_reducer(this: *const Self) -> *mut MemoryReducerBase { (*this).memory_reducer.get() }

    #[inline]
    pub unsafe fn limits(this: *const Self) -> *mut HeapLimits { (*this).limits.get() }

    #[inline]
    pub unsafe fn incremental_marking(this: *const Self) -> *mut IncrementalMarking {
        (*this).incremental_marking.get()
    }

    // ===========================================================================
    // Concurrent marking API. ===================================================
    // ===========================================================================

    #[inline]
    pub unsafe fn concurrent_marking(this: *const Self) -> *mut ConcurrentMarking { (*this).concurrent_marking.get() }

    // ===========================================================================
    // Unified heap (C++) support. ===============================================
    // ===========================================================================

    #[inline]
    pub unsafe fn cpp_heap(this: *const Self) -> *mut CppHeap { (*this).cpp_heap }

    #[inline]
    pub unsafe fn max_semi_space_size(this: *mut Self) -> usize { (*this).max_semi_space_size }

    #[inline]
    pub unsafe fn initial_semi_space_size(this: *mut Self) -> usize { (*this).initial_semispace_size }

    #[inline]
    pub unsafe fn physical_memory(this: *const Self) -> usize {
        // Prevent access before its initialization in configure_heap().
        (*this).physical_memory
    }

    #[inline]
    pub unsafe fn heap_expansion_mutex(this: *mut Self) -> *mut Mutex { &raw mut (*this).heap_expansion_mutex }

    #[inline]
    pub unsafe fn increment_promoted_objects_size(this: *mut Self, object_size: usize) {
        (*this).promoted_objects_size = (*this).promoted_objects_size.wrapping_add(object_size);
    }

    #[inline]
    pub unsafe fn promoted_objects_size(this: *mut Self) -> usize { (*this).promoted_objects_size }

    #[inline]
    pub unsafe fn increment_new_space_surviving_object_size(this: *mut Self, object_size: usize) {
        (*this).new_space_surviving_object_size = (*this).new_space_surviving_object_size.wrapping_add(object_size);
    }

    #[inline]
    pub unsafe fn new_space_surviving_object_size(this: *mut Self) -> usize { (*this).new_space_surviving_object_size }

    #[inline]
    pub unsafe fn survived_young_object_size(this: *mut Self) -> usize {
        (*this).promoted_objects_size.wrapping_add((*this).new_space_surviving_object_size)
    }

    #[inline]
    pub unsafe fn increment_nodes_died_in_new_space(this: *mut Self, count: i32) {
        (*this).nodes_died_in_new_space = (*this).nodes_died_in_new_space.wrapping_add(count);
    }

    #[inline]
    pub unsafe fn increment_nodes_copied_in_new_space(this: *mut Self) {
        (*this).nodes_copied_in_new_space = (*this).nodes_copied_in_new_space.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn increment_nodes_promoted(this: *mut Self) {
        (*this).nodes_promoted = (*this).nodes_promoted.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn increment_young_survivors_counter(this: *mut Self, survived: usize) {
        (*this).survived_since_last_expansion = (*this).survived_since_last_expansion.wrapping_add(survived);
    }

    /// Returns true if the last scavenge had a high survival rate, i.e., at least
    /// --scavenger-high-survival-threshold percent of the young generation
    /// capacity survived.
    #[inline]
    pub unsafe fn has_high_young_generation_survival_rate(this: *const Self) -> bool {
        (*this).high_young_generation_survival_rate
    }

    #[inline]
    pub unsafe fn set_new_space_allocation_counter_for_testing(this: *mut Self, new_value: usize) {
        (*this).new_space_allocation_counter = new_value;
    }

    #[inline]
    pub unsafe fn update_old_generation_allocation_counter(this: *mut Self) {
        (*this).old_generation_allocation_counter_at_last_gc = Self::old_generation_allocation_counter(this);
    }

    #[inline]
    pub unsafe fn old_generation_allocation_counter(this: *mut Self) -> usize {
        (*this).old_generation_allocation_counter_at_last_gc.wrapping_add(Self::promoted_since_last_gc(this))
    }

    /// This should be used only for testing.
    #[inline]
    pub unsafe fn set_old_generation_allocation_counter_at_last_gc(this: *mut Self, new_value: usize) {
        (*this).old_generation_allocation_counter_at_last_gc = new_value;
    }

    #[inline]
    pub unsafe fn gc_count(this: *const Self) -> StrongAlias<GCEpochTag, u32> { (*this).gc_count }

    #[inline]
    pub unsafe fn is_current_gc_forced(this: *const Self) -> bool { (*this).is_current_gc_forced }

    #[inline]
    pub unsafe fn current_or_last_garbage_collector(this: *const Self) -> GarbageCollector {
        (*this).current_or_last_garbage_collector
    }

    /// Returns whether the currently in-progress GC should avoid increasing the
    /// ages on any objects that live for a set number of collections.
    #[inline]
    pub unsafe fn should_current_gc_keep_ages_unchanged(this: *const Self) -> bool {
        (*this).is_current_gc_forced || (*this).is_current_gc_for_heap_profiler
    }

    #[inline]
    pub unsafe fn has_heap_object_allocation_tracker(this: *const Self) -> bool {
        !VectorHeapObjectAllocationTracker::empty(&raw const (*this).allocation_trackers)
    }

    // ===========================================================================
    // Sweeping. =================================================================
    // ===========================================================================

    #[inline]
    pub unsafe fn sweeping_in_progress(this: *const Self) -> bool {
        Sweeper::sweeping_in_progress((*this).sweeper.arrow())
    }

    #[inline]
    pub unsafe fn sweeping_in_progress_for_space(this: *const Self, space: AllocationSpace) -> bool {
        Sweeper::sweeping_in_progress_for_space((*this).sweeper.arrow(), space)
    }

    #[inline]
    pub unsafe fn minor_sweeping_in_progress(this: *const Self) -> bool {
        Sweeper::minor_sweeping_in_progress((*this).sweeper.arrow())
    }

    #[inline]
    pub unsafe fn major_sweeping_in_progress(this: *const Self) -> bool {
        Sweeper::major_sweeping_in_progress((*this).sweeper.arrow())
    }

    #[inline]
    pub unsafe fn get_random_mmap_addr(this: *mut Self) -> *mut rt::c_void {
        let result = get_random_mmap_addr();
        result
    }

    #[inline]
    pub unsafe fn should_reduce_memory(this: *const Self) -> bool {
        bitand_4::<GCFlag, u8>((*this).current_gc_flags, GCFlag::ReduceMemoryFootprint).to_u8() != 0
    }

    #[inline]
    pub unsafe fn is_last_resort_gc(this: *mut Self) -> bool {
        bitand_4::<GCFlag, u8>((*this).current_gc_flags, GCFlag::LastResort).to_u8() != 0
    }

    #[inline]
    pub unsafe fn marking_state(this: *mut Self) -> *mut MarkingState { &raw mut (*this).marking_state }

    #[inline]
    pub unsafe fn non_atomic_marking_state(this: *mut Self) -> *mut NonAtomicMarkingState {
        &raw mut (*this).non_atomic_marking_state
    }

    #[inline]
    pub unsafe fn is_inline_allocation_enabled(this: *const Self) -> bool { (*this).inline_allocation_enabled }

    #[inline]
    pub unsafe fn add_total_allocated_bytes(this: *mut Self, size: usize) {
        AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).total_allocated_bytes.base, size, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut HeapAllocator { (*this).heap_allocator }

    #[inline]
    pub unsafe fn use_new_space(this: *const Self) -> bool {
        !Self::new_space(this).is_null() || FlagValues::STICKY_MARK_BITS.to_bool()
    }
}

impl ExternalStringTable {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Mutex::destroy(&raw mut (*this).mutex);
        VectorTaggedImpl::destroy(&raw mut (*this).old_strings);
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
    pub unsafe fn always_allocate(this: *const Self) -> bool {
        AtomicBaseUsize::to_usize(&raw const (*this).always_allocate_scope_count.base.base) != 0
    }

    #[inline]
    pub unsafe fn minor_gc_job(this: *mut Self) -> *mut MinorGCJob { (*this).minor_gc_job.get() }

    #[inline]
    pub unsafe fn set_force_oom(this: *mut Self, value: bool) { (*this).force_oom = value; }

    #[inline]
    pub unsafe fn set_force_gc_on_next_allocation(this: *mut Self, value: bool) {
        (*this).force_gc_on_next_allocation = value;
    }

    #[inline]
    pub unsafe fn memory_measurement(this: *mut Self) -> *mut MemoryMeasurement { (*this).memory_measurement.get() }

    #[inline]
    pub unsafe fn allocation_type_for_in_place_internalizable_strings(this: *const Self) -> AllocationType {
        (*this).allocation_type_for_in_place_internalizable_strings
    }

    pub const MMAP_REGION_MASK: usize = 0xFFFFFFFF;
}

/// When changing any of these fields please also update cs/crash::ReadHeapStats.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CageStats {
    pub start: StrongAlias<HexAddressTag, usize>,
    pub size: StrongAlias<ByteSizeTag, usize>,
    pub free_size: StrongAlias<ByteSizeTag, usize>,
    pub largest_free_region: StrongAlias<ByteSizeTag, usize>,
    pub last_allocation_status: BoundedPageAllocatorAllocationStatus,
}

/// When changing any of these fields please also update cs/crash::ReadHeapStats.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStats {
    pub start_marker: isize,
    pub ro_space_size: StrongAlias<ByteSizeTag, usize>,
    pub ro_space_capacity: StrongAlias<ByteSizeTag, usize>,
    pub new_space_size: StrongAlias<ByteSizeTag, usize>,
    pub new_space_capacity: StrongAlias<ByteSizeTag, usize>,
    pub old_space_size: StrongAlias<ByteSizeTag, usize>,
    pub old_space_capacity: StrongAlias<ByteSizeTag, usize>,
    pub code_space_size: StrongAlias<ByteSizeTag, usize>,
    pub code_space_capacity: StrongAlias<ByteSizeTag, usize>,
    pub map_space_size: StrongAlias<ByteSizeTag, usize>,
    pub map_space_capacity: StrongAlias<ByteSizeTag, usize>,
    pub lo_space_size: StrongAlias<ByteSizeTag, usize>,
    pub code_lo_space_size: StrongAlias<ByteSizeTag, usize>,
    pub global_handle_count: usize,
    pub weak_global_handle_count: usize,
    pub pending_global_handle_count: usize,
    pub near_death_global_handle_count: usize,
    pub free_global_handle_count: usize,
    pub memory_allocator_size: StrongAlias<ByteSizeTag, usize>,
    pub memory_allocator_capacity: StrongAlias<ByteSizeTag, usize>,
    pub malloced_memory: StrongAlias<ByteSizeTag, usize>,
    pub malloced_peak_memory: StrongAlias<ByteSizeTag, usize>,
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
    pub unsafe fn construct(this: *mut Self) {
        (*this).start_marker = 0;
        (*this).ro_space_size = rt::zeroed!(StrongAlias<ByteSizeTag, usize>);
        (*this).ro_space_capacity = rt::zeroed!(StrongAlias<ByteSizeTag, usize>);
        (*this).new_space_size = rt::zeroed!(StrongAlias<ByteSizeTag, usize>);
        (*this).new_space_capacity = rt::zeroed!(StrongAlias<ByteSizeTag, usize>);
        (*this).old_space_size = rt::zeroed!(StrongAlias<ByteSizeTag, usize>);
        (*this).old_space_capacity = rt::zeroed!(StrongAlias<ByteSizeTag, usize>);
        (*this).code_space_size = rt::zeroed!(StrongAlias<ByteSizeTag, usize>);
        (*this).code_space_capacity = rt::zeroed!(StrongAlias<ByteSizeTag, usize>);
        (*this).map_space_size = rt::zeroed!(StrongAlias<ByteSizeTag, usize>);
        (*this).map_space_capacity = rt::zeroed!(StrongAlias<ByteSizeTag, usize>);
        (*this).lo_space_size = rt::zeroed!(StrongAlias<ByteSizeTag, usize>);
        (*this).code_lo_space_size = rt::zeroed!(StrongAlias<ByteSizeTag, usize>);
        (*this).global_handle_count = 0;
        (*this).weak_global_handle_count = 0;
        (*this).pending_global_handle_count = 0;
        (*this).near_death_global_handle_count = 0;
        (*this).free_global_handle_count = 0;
        (*this).memory_allocator_size = rt::zeroed!(StrongAlias<ByteSizeTag, usize>);
        (*this).memory_allocator_capacity = rt::zeroed!(StrongAlias<ByteSizeTag, usize>);
        (*this).malloced_memory = rt::zeroed!(StrongAlias<ByteSizeTag, usize>);
        (*this).malloced_peak_memory = rt::zeroed!(StrongAlias<ByteSizeTag, usize>);
        (*this).isolate_count = 0;
        (*this).native_context_count = 0;
        (*this).last_os_error = 0;
        (*this).is_main_isolate = false;
        (*this).main_cage = CageStats {
            start: rt::zeroed!(StrongAlias<HexAddressTag, usize>),
            size: rt::zeroed!(StrongAlias<ByteSizeTag, usize>),
            free_size: rt::zeroed!(StrongAlias<ByteSizeTag, usize>),
            largest_free_region: rt::zeroed!(StrongAlias<ByteSizeTag, usize>),
            last_allocation_status: BoundedPageAllocatorAllocationStatus::Success,
        };
        (*this).trusted_cage = CageStats {
            start: rt::zeroed!(StrongAlias<HexAddressTag, usize>),
            size: rt::zeroed!(StrongAlias<ByteSizeTag, usize>),
            free_size: rt::zeroed!(StrongAlias<ByteSizeTag, usize>),
            largest_free_region: rt::zeroed!(StrongAlias<ByteSizeTag, usize>),
            last_allocation_status: BoundedPageAllocatorAllocationStatus::Success,
        };
        (*this).code_cage = CageStats {
            start: rt::zeroed!(StrongAlias<HexAddressTag, usize>),
            size: rt::zeroed!(StrongAlias<ByteSizeTag, usize>),
            free_size: rt::zeroed!(StrongAlias<ByteSizeTag, usize>),
            largest_free_region: rt::zeroed!(StrongAlias<ByteSizeTag, usize>),
            last_allocation_status: BoundedPageAllocatorAllocationStatus::Success,
        };
        (*this).last_few_messages = [0; (Heap::TRACE_RING_BUFFER_SIZE + 1) as usize];
        (*this).end_marker = 0;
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
    pub heap: *mut Heap,
}

impl rt::Destroy for AlwaysAllocateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut AlwaysAllocateScope) { AlwaysAllocateScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksScope {
    pub heap: *mut Heap,
}

impl rt::Destroy for GCCallbacksScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut GCCallbacksScope) { GCCallbacksScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlwaysAllocateScopeForTesting {
    pub scope: AlwaysAllocateScope,
}

impl AlwaysAllocateScopeForTesting {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AlwaysAllocateScope::destroy(&raw mut (*this).scope); }
}

impl rt::Destroy for AlwaysAllocateScopeForTesting {
    #[inline(always)]
    unsafe fn destroy(this: *mut AlwaysAllocateScopeForTesting) { AlwaysAllocateScopeForTesting::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePageMemoryModificationScopeForDebugging {
    pub rwx_write_scope: RwxMemoryWriteScope,
}

impl rt::Destroy for CodePageMemoryModificationScopeForDebugging {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodePageMemoryModificationScopeForDebugging) {
        CodePageMemoryModificationScopeForDebugging::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IgnoreLocalGCRequests {
    pub heap: *mut Heap,
}

impl rt::Destroy for IgnoreLocalGCRequests {
    #[inline(always)]
    unsafe fn destroy(this: *mut IgnoreLocalGCRequests) { IgnoreLocalGCRequests::destroy(this) }
}

/// Space iterator for iterating over all the paged spaces of the heap: Map
/// space, old space and code space. Returns each space in turn, and null when it
/// is done.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpaceIterator {
    pub heap: *const Heap,
    pub counter: i32,
}

impl PagedSpaceIterator {
    #[inline]
    pub unsafe fn new(heap: *const Heap) -> Self {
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
    pub heap: *mut Heap,
    /// The safepoint scope pointer is null if a scope already existed when the
    /// iterator was created (i.e. when using the constructor that passes a
    /// safepoint_scope reference).
    /// nullable
    pub safepoint_scope: UniquePtrSafepointScope,
    pub filter: UniquePtrHeapObjectsFilter,
    /// Space iterator for iterating all the spaces.
    pub space_iterator: SpaceIterator,
    /// Object iterator for the space currently being iterated.
    pub object_iterator: UniquePtrObjectIterator,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HeapObjectsFiltering {
    NoFiltering,
    FilterUnreachable,
}

impl rt::Destroy for HeapObjectIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut HeapObjectIterator) { HeapObjectIterator::destroy(this) }
}

/// Abstract base class for checking whether a weak object should be retained.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakObjectRetainer {
    pub vptr: *const rt::Table,
}

impl WeakObjectRetainer {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const WEAK_OBJECT_RETAINER_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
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
        type_info: std::ptr::null(),
        slots: WeakObjectRetainerVtable {
            destroy: WeakObjectRetainer::destroy,
            delete: |p0| unsafe {
                WeakObjectRetainer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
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
    pub vptr: *const rt::Table,
}

impl HeapObjectAllocationTracker {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const HEAP_OBJECT_ALLOCATION_TRACKER_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn move_event(this: *mut Self, from: usize, to: usize, size: i32) {}

    #[inline]
    pub unsafe fn update_object_size_event(this: *mut Self, addr: usize, size: i32) {}

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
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
        type_info: std::ptr::null(),
        slots: HeapObjectAllocationTrackerVtable {
            allocation_event: |p0, p1, p2| rt::pure_virtual(),
            move_event: HeapObjectAllocationTracker::move_event,
            update_object_size_event: HeapObjectAllocationTracker::update_object_size_event,
            destroy: HeapObjectAllocationTracker::destroy,
            delete: |p0| unsafe {
                HeapObjectAllocationTracker::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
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

impl StrongRootAllocatorUsize {
    #[inline]
    pub unsafe fn new(heap_or_isolate: *mut Heap) -> Self {
        Self { base: StrongRootAllocatorBase::new(heap_or_isolate) }
    }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut usize {
        StrongRootAllocatorBase::allocate_impl(this as *mut StrongRootAllocatorBase, n)
    }

    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut usize, n: usize) {
        StrongRootAllocatorBase::deallocate_impl(this as *mut StrongRootAllocatorBase, p, n);
    }
}

impl Allocate<usize> for StrongRootAllocatorUsize {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, n: usize) -> *mut usize { StrongRootAllocatorUsize::allocate(this, n) }
}

impl Deallocate<usize> for StrongRootAllocatorUsize {
    #[inline(always)]
    unsafe fn deallocate(this: *mut Self, p: *mut usize, n: usize) { StrongRootAllocatorUsize::deallocate(this, p, n) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderStackStateScope {
    pub heap: *mut Heap,
    pub old_stack_state: EmbedderStackState,
    pub old_origin: optional<EmbedderStackStateOrigin>,
}

impl rt::Destroy for EmbedderStackStateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut EmbedderStackStateScope) { EmbedderStackStateScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisableConservativeStackScanningScopeForTesting {
    pub embedder_scope: EmbedderStackStateScope,
}

impl DisableConservativeStackScanningScopeForTesting {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EmbedderStackStateScope::destroy(&raw mut (*this).embedder_scope); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        EmbedderStackStateScope::construct(
            &raw mut (*this).embedder_scope,
            heap,
            EmbedderStackStateOrigin::ExplicitInvocation,
            EmbedderStackState::NoHeapPointers,
        );
    }
}

impl rt::Destroy for DisableConservativeStackScanningScopeForTesting {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisableConservativeStackScanningScopeForTesting) {
        DisableConservativeStackScanningScopeForTesting::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppClassNamesAsHeapObjectNameScope {
    pub scope: UniquePtrClassNameAsHeapObjectNameScope,
}

impl rt::Destroy for CppClassNamesAsHeapObjectNameScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppClassNamesAsHeapObjectNameScope) {
        CppClassNamesAsHeapObjectNameScope::destroy(this)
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
    pub heap: *mut Heap,
    pub visitor: *mut RootVisitor,
    pub cage_base: PtrComprCageBase,
}

impl ClearStaleLeftTrimmedPointerVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RootVisitor::destroy(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn synchronize(this: *mut Self, tag: SyncTag) {
        ((**((*this).visitor as *const *const RootVisitorVtable)).synchronize)((*this).visitor, tag as u32);
    }

    #[inline]
    pub unsafe fn collector(this: *const Self) -> GarbageCollector {
        GarbageCollector::garbage_collector(((**((*this).visitor as *const *const RootVisitorVtable)).collector)(
            (*this).visitor,
        ))
    }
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
    type_info: std::ptr::null(),
    slots: ClearStaleLeftTrimmedPointerVisitorVtable {
        destroy: ClearStaleLeftTrimmedPointerVisitor::destroy,
        delete: |p0| unsafe {
            ClearStaleLeftTrimmedPointerVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            ClearStaleLeftTrimmedPointerVisitor::visit_root_pointers(
                p0,
                Root::root(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_root_pointer: |p0, p1, p2, p3| unsafe {
            ClearStaleLeftTrimmedPointerVisitor::visit_root_pointer(p0, Root::root(p1), p2, rt::same_bytes(p3))
        },
        visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            RootVisitor::visit_compressed_root_pointers(
                p0 as *mut RootVisitor,
                Root::root(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_running_code: |p0, p1, p2| unsafe {
            ClearStaleLeftTrimmedPointerVisitor::visit_running_code(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        synchronize: |p0, p1| unsafe { ClearStaleLeftTrimmedPointerVisitor::synchronize(p0, SyncTag::sync_tag(p1)) },
        collector: |p0| unsafe { ClearStaleLeftTrimmedPointerVisitor::collector(p0) as i32 },
    },
},));

impl Heap {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { Isolate::from_heap(this) }

    /// Check if we run on isolate's main thread.
    #[inline]
    pub unsafe fn is_main_thread(this: *const Self) -> bool {
        Isolate::thread_id(Self::isolate(this)).eq(ThreadId::current())
    }

    #[inline(always)]
    pub unsafe fn external_memory(this: *const Self) -> usize {
        AtomicBaseUsize::load(&raw const (*this).external_memory_total.base.base, MEMORY_ORDER_RELAXED)
    }

    // ===========================================================================
    // Root set access. ==========================================================
    // ===========================================================================

    /// Shortcut to the roots table stored in the Isolate.
    #[inline(always)]
    pub unsafe fn roots_table(this: *mut Self) -> *mut RootsTable { Isolate::roots_table(Self::isolate(this)) }
}

pub trait ApiPrivateSymbolTable: Sized {
    unsafe fn api_private_symbol_table(this: *mut Self) -> Tagged<RegisteredSymbolTable>;
}

impl Heap {
    #[inline]
    pub unsafe fn api_private_symbol_table(this: *mut Self) -> Tagged<RegisteredSymbolTable> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::ApiPrivateSymbolTable));
        unchecked_cast::<Tagged<RegisteredSymbolTable>>(obj)
    }
}

pub trait ApiSymbolTable: Sized {
    unsafe fn api_symbol_table(this: *mut Self) -> Tagged<RegisteredSymbolTable>;
}

impl Heap {
    #[inline]
    pub unsafe fn api_symbol_table(this: *mut Self) -> Tagged<RegisteredSymbolTable> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::ApiSymbolTable));
        unchecked_cast::<Tagged<RegisteredSymbolTable>>(obj)
    }
}

pub trait ArgumentsIteratorAccessor: Sized {
    unsafe fn arguments_iterator_accessor(this: *mut Self) -> Tagged<AccessorInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn arguments_iterator_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::ArgumentsIteratorAccessor));
        unchecked_cast::<Tagged<AccessorInfo>>(obj)
    }
}

pub trait ArrayBufferDetachingProtector: Sized {
    unsafe fn array_buffer_detaching_protector(this: *mut Self) -> Tagged<PropertyCell>;
}

impl Heap {
    #[inline]
    pub unsafe fn array_buffer_detaching_protector(this: *mut Self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::ArrayBufferDetachingProtector,
        ));
        unchecked_cast::<Tagged<PropertyCell>>(obj)
    }
}

pub trait ArrayBufferMutableProtector: Sized {
    unsafe fn array_buffer_mutable_protector(this: *mut Self) -> Tagged<PropertyCell>;
}

impl Heap {
    #[inline]
    pub unsafe fn array_buffer_mutable_protector(this: *mut Self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::ArrayBufferMutableProtector,
        ));
        unchecked_cast::<Tagged<PropertyCell>>(obj)
    }
}

pub trait ArrayFromAsyncArrayLikeOnFulfilledSharedFun: Sized {
    unsafe fn array_from_async_array_like_on_fulfilled_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn array_from_async_array_like_on_fulfilled_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::ArrayFromAsyncArrayLikeOnFulfilledSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait ArrayFromAsyncArrayLikeOnRejectedSharedFun: Sized {
    unsafe fn array_from_async_array_like_on_rejected_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn array_from_async_array_like_on_rejected_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::ArrayFromAsyncArrayLikeOnRejectedSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait ArrayFromAsyncIterableOnFulfilledSharedFun: Sized {
    unsafe fn array_from_async_iterable_on_fulfilled_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn array_from_async_iterable_on_fulfilled_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::ArrayFromAsyncIterableOnFulfilledSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait ArrayFromAsyncIterableOnRejectedSharedFun: Sized {
    unsafe fn array_from_async_iterable_on_rejected_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn array_from_async_iterable_on_rejected_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::ArrayFromAsyncIterableOnRejectedSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait ArrayIteratorProtector: Sized {
    unsafe fn array_iterator_protector(this: *mut Self) -> Tagged<PropertyCell>;
}

impl Heap {
    #[inline]
    pub unsafe fn array_iterator_protector(this: *mut Self) -> Tagged<PropertyCell> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::ArrayIteratorProtector));
        unchecked_cast::<Tagged<PropertyCell>>(obj)
    }
}

pub trait ArrayLengthAccessor: Sized {
    unsafe fn array_length_accessor(this: *mut Self) -> Tagged<AccessorInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn array_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::ArrayLengthAccessor));
        unchecked_cast::<Tagged<AccessorInfo>>(obj)
    }
}

pub trait ArraySpeciesProtector: Sized {
    unsafe fn array_species_protector(this: *mut Self) -> Tagged<PropertyCell>;
}

impl Heap {
    #[inline]
    pub unsafe fn array_species_protector(this: *mut Self) -> Tagged<PropertyCell> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::ArraySpeciesProtector));
        unchecked_cast::<Tagged<PropertyCell>>(obj)
    }
}

pub trait AsyncDisposableStackOnFulfilledSharedFun: Sized {
    unsafe fn async_disposable_stack_on_fulfilled_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn async_disposable_stack_on_fulfilled_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::AsyncDisposableStackOnFulfilledSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait AsyncDisposableStackOnRejectedSharedFun: Sized {
    unsafe fn async_disposable_stack_on_rejected_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn async_disposable_stack_on_rejected_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::AsyncDisposableStackOnRejectedSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait AsyncDisposeFromSyncDisposeSharedFun: Sized {
    unsafe fn async_dispose_from_sync_dispose_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn async_dispose_from_sync_dispose_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::AsyncDisposeFromSyncDisposeSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait AsyncFromSyncIteratorCloseSyncAndRethrowSharedFun: Sized {
    unsafe fn async_from_sync_iterator_close_sync_and_rethrow_shared_fun(this: *mut Self)
    -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn async_from_sync_iterator_close_sync_and_rethrow_shared_fun(
        this: *mut Self,
    ) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::AsyncFromSyncIteratorCloseSyncAndRethrowSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait AsyncFunctionAwaitRejectClosureSharedFun: Sized {
    unsafe fn async_function_await_reject_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn async_function_await_reject_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::AsyncFunctionAwaitRejectClosureSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait AsyncFunctionAwaitResolveClosureSharedFun: Sized {
    unsafe fn async_function_await_resolve_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn async_function_await_resolve_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::AsyncFunctionAwaitResolveClosureSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait AsyncGeneratorAwaitRejectClosureSharedFun: Sized {
    unsafe fn async_generator_await_reject_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn async_generator_await_reject_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::AsyncGeneratorAwaitRejectClosureSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait AsyncGeneratorAwaitResolveClosureSharedFun: Sized {
    unsafe fn async_generator_await_resolve_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn async_generator_await_resolve_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::AsyncGeneratorAwaitResolveClosureSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait AsyncGeneratorReturnClosedRejectClosureSharedFun: Sized {
    unsafe fn async_generator_return_closed_reject_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn async_generator_return_closed_reject_closure_shared_fun(
        this: *mut Self,
    ) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::AsyncGeneratorReturnClosedRejectClosureSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait AsyncGeneratorReturnClosedResolveClosureSharedFun: Sized {
    unsafe fn async_generator_return_closed_resolve_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn async_generator_return_closed_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::AsyncGeneratorReturnClosedResolveClosureSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait AsyncGeneratorReturnResolveClosureSharedFun: Sized {
    unsafe fn async_generator_return_resolve_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn async_generator_return_resolve_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::AsyncGeneratorReturnResolveClosureSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait AsyncGeneratorYieldWithAwaitResolveClosureSharedFun: Sized {
    unsafe fn async_generator_yield_with_await_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn async_generator_yield_with_await_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::AsyncGeneratorYieldWithAwaitResolveClosureSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait AsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun: Sized {
    unsafe fn async_iterator_prototype_async_dispose_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn async_iterator_prototype_async_dispose_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::AsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait AsyncIteratorValueUnwrapSharedFun: Sized {
    unsafe fn async_iterator_value_unwrap_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn async_iterator_value_unwrap_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::AsyncIteratorValueUnwrapSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait BasicBlockProfilingData: Sized {
    unsafe fn basic_block_profiling_data(this: *mut Self) -> Tagged<ArrayList>;
}

impl Heap {
    #[inline]
    pub unsafe fn basic_block_profiling_data(this: *mut Self) -> Tagged<ArrayList> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::BasicBlockProfilingData));
        unchecked_cast::<Tagged<ArrayList>>(obj)
    }
}

pub trait BoundFunctionLengthAccessor: Sized {
    unsafe fn bound_function_length_accessor(this: *mut Self) -> Tagged<AccessorInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn bound_function_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::BoundFunctionLengthAccessor,
        ));
        unchecked_cast::<Tagged<AccessorInfo>>(obj)
    }
}

pub trait BoundFunctionNameAccessor: Sized {
    unsafe fn bound_function_name_accessor(this: *mut Self) -> Tagged<AccessorInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn bound_function_name_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::BoundFunctionNameAccessor));
        unchecked_cast::<Tagged<AccessorInfo>>(obj)
    }
}

pub trait BuiltinsConstantsTable: Sized {
    unsafe fn builtins_constants_table(this: *mut Self) -> Tagged<FixedArray>;
}

impl Heap {
    #[inline]
    pub unsafe fn builtins_constants_table(this: *mut Self) -> Tagged<FixedArray> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::BuiltinsConstantsTable));
        unchecked_cast::<Tagged<FixedArray>>(obj)
    }
}

pub trait CachedBigintDivisor: Sized {
    unsafe fn cached_bigint_divisor(this: *mut Self) -> TaggedObject;
}

impl Heap {
    #[inline]
    pub unsafe fn cached_bigint_divisor(this: *mut Self) -> TaggedObject {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::CachedBigIntDivisor));
        unchecked_cast::<TaggedObject>(obj)
    }
}

pub trait ConstructStubCreateDeoptPcOffset: Sized {
    unsafe fn construct_stub_create_deopt_pc_offset(this: *mut Self) -> TaggedSmi;
}

impl Heap {
    #[inline]
    pub unsafe fn construct_stub_create_deopt_pc_offset(this: *mut Self) -> TaggedSmi {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::ConstructStubCreateDeoptPCOffset,
        ));
        unchecked_cast::<TaggedSmi>(obj)
    }
}

pub trait ConstructStubInvokeDeoptPcOffset: Sized {
    unsafe fn construct_stub_invoke_deopt_pc_offset(this: *mut Self) -> TaggedSmi;
}

impl Heap {
    #[inline]
    pub unsafe fn construct_stub_invoke_deopt_pc_offset(this: *mut Self) -> TaggedSmi {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::ConstructStubInvokeDeoptPCOffset,
        ));
        unchecked_cast::<TaggedSmi>(obj)
    }
}

pub trait CurrentMicrotask: Sized {
    unsafe fn current_microtask(this: *mut Self) -> TaggedHeapObject;
}

impl Heap {
    #[inline]
    pub unsafe fn current_microtask(this: *mut Self) -> TaggedHeapObject {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::CurrentMicrotask));
        unchecked_cast::<TaggedHeapObject>(obj)
    }
}

pub trait DeoptPcOffsetAfterAdaptShadowStack: Sized {
    unsafe fn deopt_pc_offset_after_adapt_shadow_stack(this: *mut Self) -> TaggedSmi;
}

impl Heap {
    #[inline]
    pub unsafe fn deopt_pc_offset_after_adapt_shadow_stack(this: *mut Self) -> TaggedSmi {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::DeoptPCOffsetAfterAdaptShadowStack,
        ));
        unchecked_cast::<TaggedSmi>(obj)
    }
}

pub trait DetachedContexts: Sized {
    unsafe fn detached_contexts(this: *mut Self) -> Tagged<WeakArrayList>;
}

impl Heap {
    #[inline]
    pub unsafe fn detached_contexts(this: *mut Self) -> Tagged<WeakArrayList> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::DetachedContexts));
        unchecked_cast::<Tagged<WeakArrayList>>(obj)
    }
}

pub trait DoubleStringCache: Sized {
    unsafe fn double_string_cache(this: *mut Self) -> Tagged<number_string_cache::DoubleStringCache>;
}

impl Heap {
    #[inline]
    pub unsafe fn double_string_cache(this: *mut Self) -> Tagged<number_string_cache::DoubleStringCache> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::DoubleStringCache));
        unchecked_cast::<Tagged<number_string_cache::DoubleStringCache>>(obj)
    }
}

pub trait EmptyProtectedFixedArray: Sized {
    unsafe fn empty_protected_fixed_array(this: *mut Self) -> Tagged<ProtectedFixedArray>;
}

impl Heap {
    #[inline]
    pub unsafe fn empty_protected_fixed_array(this: *mut Self) -> Tagged<ProtectedFixedArray> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyProtectedFixedArray));
        unchecked_cast::<Tagged<ProtectedFixedArray>>(obj)
    }
}

pub trait EmptyProtectedWeakFixedArray: Sized {
    unsafe fn empty_protected_weak_fixed_array(this: *mut Self) -> Tagged<ProtectedWeakFixedArray>;
}

impl Heap {
    #[inline]
    pub unsafe fn empty_protected_weak_fixed_array(this: *mut Self) -> Tagged<ProtectedWeakFixedArray> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::EmptyProtectedWeakFixedArray,
        ));
        unchecked_cast::<Tagged<ProtectedWeakFixedArray>>(obj)
    }
}

pub trait EmptyScript: Sized {
    unsafe fn empty_script(this: *mut Self) -> Tagged<Script>;
}

impl Heap {
    #[inline]
    pub unsafe fn empty_script(this: *mut Self) -> Tagged<Script> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyScript));
        unchecked_cast::<Tagged<Script>>(obj)
    }
}

pub trait EmptyTrustedByteArray: Sized {
    unsafe fn empty_trusted_byte_array(this: *mut Self) -> Tagged<TrustedByteArray>;
}

impl Heap {
    #[inline]
    pub unsafe fn empty_trusted_byte_array(this: *mut Self) -> Tagged<TrustedByteArray> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyTrustedByteArray));
        unchecked_cast::<Tagged<TrustedByteArray>>(obj)
    }
}

pub trait EmptyTrustedFixedArray: Sized {
    unsafe fn empty_trusted_fixed_array(this: *mut Self) -> Tagged<TrustedFixedArray>;
}

impl Heap {
    #[inline]
    pub unsafe fn empty_trusted_fixed_array(this: *mut Self) -> Tagged<TrustedFixedArray> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyTrustedFixedArray));
        unchecked_cast::<Tagged<TrustedFixedArray>>(obj)
    }
}

pub trait EmptyTrustedWeakFixedArray: Sized {
    unsafe fn empty_trusted_weak_fixed_array(this: *mut Self) -> Tagged<TrustedWeakFixedArray>;
}

impl Heap {
    #[inline]
    pub unsafe fn empty_trusted_weak_fixed_array(this: *mut Self) -> Tagged<TrustedWeakFixedArray> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::EmptyTrustedWeakFixedArray,
        ));
        unchecked_cast::<Tagged<TrustedWeakFixedArray>>(obj)
    }
}

pub trait EmptyWasmDispatchTable: Sized {
    unsafe fn empty_wasm_dispatch_table(this: *mut Self) -> Tagged<WasmDispatchTable>;
}

impl Heap {
    #[inline]
    pub unsafe fn empty_wasm_dispatch_table(this: *mut Self) -> Tagged<WasmDispatchTable> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyWasmDispatchTable));
        unchecked_cast::<Tagged<WasmDispatchTable>>(obj)
    }
}

pub trait ErrorStackGetterFunTemplate: Sized {
    unsafe fn error_stack_getter_fun_template(this: *mut Self) -> Tagged<FunctionTemplateInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn error_stack_getter_fun_template(this: *mut Self) -> Tagged<FunctionTemplateInfo> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::ErrorStackGetterSharedFun));
        unchecked_cast::<Tagged<FunctionTemplateInfo>>(obj)
    }
}

pub trait ErrorStackSetterFunTemplate: Sized {
    unsafe fn error_stack_setter_fun_template(this: *mut Self) -> Tagged<FunctionTemplateInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn error_stack_setter_fun_template(this: *mut Self) -> Tagged<FunctionTemplateInfo> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::ErrorStackSetterSharedFun));
        unchecked_cast::<Tagged<FunctionTemplateInfo>>(obj)
    }
}

pub trait FeedbackVectorsForProfilingTools: Sized {
    unsafe fn feedback_vectors_for_profiling_tools(this: *mut Self) -> TaggedObject;
}

impl Heap {
    #[inline]
    pub unsafe fn feedback_vectors_for_profiling_tools(this: *mut Self) -> TaggedObject {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::FeedbackVectorsForProfilingTools,
        ));
        unchecked_cast::<TaggedObject>(obj)
    }
}

pub trait FunctionLengthAccessor: Sized {
    unsafe fn function_length_accessor(this: *mut Self) -> Tagged<AccessorInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn function_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionLengthAccessor));
        unchecked_cast::<Tagged<AccessorInfo>>(obj)
    }
}

pub trait FunctionNameAccessor: Sized {
    unsafe fn function_name_accessor(this: *mut Self) -> Tagged<AccessorInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn function_name_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionNameAccessor));
        unchecked_cast::<Tagged<AccessorInfo>>(obj)
    }
}

pub trait FunctionPrototypeAccessor: Sized {
    unsafe fn function_prototype_accessor(this: *mut Self) -> Tagged<AccessorInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn function_prototype_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionPrototypeAccessor));
        unchecked_cast::<Tagged<AccessorInfo>>(obj)
    }
}

pub trait FunctionsMarkedForDisabledEagerInlining: Sized {
    unsafe fn functions_marked_for_disabled_eager_inlining(this: *mut Self) -> TaggedObject;
}

impl Heap {
    #[inline]
    pub unsafe fn functions_marked_for_disabled_eager_inlining(this: *mut Self) -> TaggedObject {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::FunctionsMarkedForDisabledEagerInlining,
        ));
        unchecked_cast::<TaggedObject>(obj)
    }
}

pub trait FunctionsMarkedForManualOptimization: Sized {
    unsafe fn functions_marked_for_manual_optimization(this: *mut Self) -> TaggedObject;
}

impl Heap {
    #[inline]
    pub unsafe fn functions_marked_for_manual_optimization(this: *mut Self) -> TaggedObject {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::FunctionsMarkedForManualOptimization,
        ));
        unchecked_cast::<TaggedObject>(obj)
    }
}

pub trait InterpreterEntryReturnPcOffset: Sized {
    unsafe fn interpreter_entry_return_pc_offset(this: *mut Self) -> TaggedSmi;
}

impl Heap {
    #[inline]
    pub unsafe fn interpreter_entry_return_pc_offset(this: *mut Self) -> TaggedSmi {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::InterpreterEntryReturnPCOffset,
        ));
        unchecked_cast::<TaggedSmi>(obj)
    }
}

pub trait IsConcatSpreadableProtector: Sized {
    unsafe fn is_concat_spreadable_protector(this: *mut Self) -> Tagged<PropertyCell>;
}

impl Heap {
    #[inline]
    pub unsafe fn is_concat_spreadable_protector(this: *mut Self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::IsConcatSpreadableProtector,
        ));
        unchecked_cast::<Tagged<PropertyCell>>(obj)
    }
}

pub trait JsToWasmWrappers: Sized {
    unsafe fn js_to_wasm_wrappers(this: *mut Self) -> Tagged<ProtectedWeakFixedArray>;
}

impl Heap {
    #[inline]
    pub unsafe fn js_to_wasm_wrappers(this: *mut Self) -> Tagged<ProtectedWeakFixedArray> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::JSToWasmWrappers));
        unchecked_cast::<Tagged<ProtectedWeakFixedArray>>(obj)
    }
}

pub trait LastDebuggingId: Sized {
    unsafe fn last_debugging_id(this: *mut Self) -> TaggedSmi;
}

impl Heap {
    #[inline]
    pub unsafe fn last_debugging_id(this: *mut Self) -> TaggedSmi {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::LastDebuggingId));
        unchecked_cast::<TaggedSmi>(obj)
    }
}

pub trait LastScriptId: Sized {
    unsafe fn last_script_id(this: *mut Self) -> TaggedSmi;
}

impl Heap {
    #[inline]
    pub unsafe fn last_script_id(this: *mut Self) -> TaggedSmi {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::LastScriptId));
        unchecked_cast::<TaggedSmi>(obj)
    }
}

pub trait LastStackTraceId: Sized {
    unsafe fn last_stack_trace_id(this: *mut Self) -> TaggedSmi;
}

impl Heap {
    #[inline]
    pub unsafe fn last_stack_trace_id(this: *mut Self) -> TaggedSmi {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::LastStackTraceId));
        unchecked_cast::<TaggedSmi>(obj)
    }
}

pub trait LazyClosureAccessor: Sized {
    unsafe fn lazy_closure_accessor(this: *mut Self) -> Tagged<AccessorInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn lazy_closure_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::InstantiateLazyClosureAccessor,
        ));
        unchecked_cast::<Tagged<AccessorInfo>>(obj)
    }
}

pub trait LocalsBlockListCache: Sized {
    unsafe fn locals_block_list_cache(this: *mut Self) -> TaggedHeapObject;
}

impl Heap {
    #[inline]
    pub unsafe fn locals_block_list_cache(this: *mut Self) -> TaggedHeapObject {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::DebugLocalsBlockListCache));
        unchecked_cast::<TaggedHeapObject>(obj)
    }
}

pub trait MapIteratorProtector: Sized {
    unsafe fn map_iterator_protector(this: *mut Self) -> Tagged<PropertyCell>;
}

impl Heap {
    #[inline]
    pub unsafe fn map_iterator_protector(this: *mut Self) -> Tagged<PropertyCell> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::MapIteratorProtector));
        unchecked_cast::<Tagged<PropertyCell>>(obj)
    }
}

pub trait MaterializedObjects: Sized {
    unsafe fn materialized_objects(this: *mut Self) -> Tagged<FixedArray>;
}

impl Heap {
    #[inline]
    pub unsafe fn materialized_objects(this: *mut Self) -> Tagged<FixedArray> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::MaterializedObjects));
        unchecked_cast::<Tagged<FixedArray>>(obj)
    }
}

pub trait MegaDomProtector: Sized {
    unsafe fn mega_dom_protector(this: *mut Self) -> Tagged<PropertyCell>;
}

impl Heap {
    #[inline]
    pub unsafe fn mega_dom_protector(this: *mut Self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::MegaDOMProtector));
        unchecked_cast::<Tagged<PropertyCell>>(obj)
    }
}

pub trait MessageListeners: Sized {
    unsafe fn message_listeners(this: *mut Self) -> Tagged<ArrayList>;
}

impl Heap {
    #[inline]
    pub unsafe fn message_listeners(this: *mut Self) -> Tagged<ArrayList> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::MessageListeners));
        unchecked_cast::<Tagged<ArrayList>>(obj)
    }
}

pub trait ModuleNamespacePropertyAccessor: Sized {
    unsafe fn module_namespace_property_accessor(this: *mut Self) -> Tagged<AccessorInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn module_namespace_property_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::ModuleNamespaceEntryAccessor,
        ));
        unchecked_cast::<Tagged<AccessorInfo>>(obj)
    }
}

pub trait NextCachedBigintDivisor: Sized {
    unsafe fn next_cached_bigint_divisor(this: *mut Self) -> TaggedObject;
}

impl Heap {
    #[inline]
    pub unsafe fn next_cached_bigint_divisor(this: *mut Self) -> TaggedObject {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::NextCachedBigIntDivisor));
        unchecked_cast::<TaggedObject>(obj)
    }
}

pub trait NextTemplateSerialNumber: Sized {
    unsafe fn next_template_serial_number(this: *mut Self) -> TaggedSmi;
}

impl Heap {
    #[inline]
    pub unsafe fn next_template_serial_number(this: *mut Self) -> TaggedSmi {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::NextTemplateSerialNumber));
        unchecked_cast::<TaggedSmi>(obj)
    }
}

pub trait NoDateTimeConfigurationChangeProtector: Sized {
    unsafe fn no_date_time_configuration_change_protector(this: *mut Self) -> Tagged<PropertyCell>;
}

impl Heap {
    #[inline]
    pub unsafe fn no_date_time_configuration_change_protector(this: *mut Self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::NoDateTimeConfigurationChangeProtector,
        ));
        unchecked_cast::<Tagged<PropertyCell>>(obj)
    }
}

pub trait NoElementsProtector: Sized {
    unsafe fn no_elements_protector(this: *mut Self) -> Tagged<PropertyCell>;
}

impl Heap {
    #[inline]
    pub unsafe fn no_elements_protector(this: *mut Self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::NoElementsProtector));
        unchecked_cast::<Tagged<PropertyCell>>(obj)
    }
}

pub trait NoProfilingProtector: Sized {
    unsafe fn no_profiling_protector(this: *mut Self) -> Tagged<PropertyCell>;
}

impl Heap {
    #[inline]
    pub unsafe fn no_profiling_protector(this: *mut Self) -> Tagged<PropertyCell> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::NoProfilingProtector));
        unchecked_cast::<Tagged<PropertyCell>>(obj)
    }
}

pub trait NoUndetectableObjectsProtector: Sized {
    unsafe fn no_undetectable_objects_protector(this: *mut Self) -> Tagged<PropertyCell>;
}

impl Heap {
    #[inline]
    pub unsafe fn no_undetectable_objects_protector(this: *mut Self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::NoUndetectableObjectsProtector,
        ));
        unchecked_cast::<Tagged<PropertyCell>>(obj)
    }
}

pub trait NumberStringNotRegexpLikeProtector: Sized {
    unsafe fn number_string_not_regexp_like_protector(this: *mut Self) -> Tagged<PropertyCell>;
}

impl Heap {
    #[inline]
    pub unsafe fn number_string_not_regexp_like_protector(this: *mut Self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::NumberStringNotRegexpLikeProtector,
        ));
        unchecked_cast::<Tagged<PropertyCell>>(obj)
    }
}

pub trait PromiseAllResolveElementClosureSharedFun: Sized {
    unsafe fn promise_all_resolve_element_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn promise_all_resolve_element_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::PromiseAllResolveElementClosureSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait PromiseAllSettledRejectElementClosureSharedFun: Sized {
    unsafe fn promise_all_settled_reject_element_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn promise_all_settled_reject_element_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::PromiseAllSettledRejectElementClosureSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait PromiseAllSettledResolveElementClosureSharedFun: Sized {
    unsafe fn promise_all_settled_resolve_element_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn promise_all_settled_resolve_element_closure_shared_fun(
        this: *mut Self,
    ) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::PromiseAllSettledResolveElementClosureSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait PromiseAnyRejectElementClosureSharedFun: Sized {
    unsafe fn promise_any_reject_element_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn promise_any_reject_element_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::PromiseAnyRejectElementClosureSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait PromiseCapabilityDefaultRejectSharedFun: Sized {
    unsafe fn promise_capability_default_reject_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn promise_capability_default_reject_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::PromiseCapabilityDefaultRejectSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait PromiseCapabilityDefaultResolveSharedFun: Sized {
    unsafe fn promise_capability_default_resolve_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn promise_capability_default_resolve_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::PromiseCapabilityDefaultResolveSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait PromiseCatchFinallySharedFun: Sized {
    unsafe fn promise_catch_finally_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn promise_catch_finally_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::PromiseCatchFinallySharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait PromiseGetCapabilitiesExecutorSharedFun: Sized {
    unsafe fn promise_get_capabilities_executor_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn promise_get_capabilities_executor_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::PromiseGetCapabilitiesExecutorSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait PromiseHookProtector: Sized {
    unsafe fn promise_hook_protector(this: *mut Self) -> Tagged<PropertyCell>;
}

impl Heap {
    #[inline]
    pub unsafe fn promise_hook_protector(this: *mut Self) -> Tagged<PropertyCell> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::PromiseHookProtector));
        unchecked_cast::<Tagged<PropertyCell>>(obj)
    }
}

pub trait PromiseResolveProtector: Sized {
    unsafe fn promise_resolve_protector(this: *mut Self) -> Tagged<PropertyCell>;
}

impl Heap {
    #[inline]
    pub unsafe fn promise_resolve_protector(this: *mut Self) -> Tagged<PropertyCell> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::PromiseResolveProtector));
        unchecked_cast::<Tagged<PropertyCell>>(obj)
    }
}

pub trait PromiseSpeciesProtector: Sized {
    unsafe fn promise_species_protector(this: *mut Self) -> Tagged<PropertyCell>;
}

impl Heap {
    #[inline]
    pub unsafe fn promise_species_protector(this: *mut Self) -> Tagged<PropertyCell> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::PromiseSpeciesProtector));
        unchecked_cast::<Tagged<PropertyCell>>(obj)
    }
}

pub trait PromiseThenFinallySharedFun: Sized {
    unsafe fn promise_then_finally_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn promise_then_finally_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::PromiseThenFinallySharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait PromiseThenProtector: Sized {
    unsafe fn promise_then_protector(this: *mut Self) -> Tagged<PropertyCell>;
}

impl Heap {
    #[inline]
    pub unsafe fn promise_then_protector(this: *mut Self) -> Tagged<PropertyCell> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::PromiseThenProtector));
        unchecked_cast::<Tagged<PropertyCell>>(obj)
    }
}

pub trait PromiseThrowerFinallySharedFun: Sized {
    unsafe fn promise_thrower_finally_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn promise_thrower_finally_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::PromiseThrowerFinallySharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait PromiseValueThunkFinallySharedFun: Sized {
    unsafe fn promise_value_thunk_finally_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn promise_value_thunk_finally_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::PromiseValueThunkFinallySharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait ProxyRevokeSharedFun: Sized {
    unsafe fn proxy_revoke_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn proxy_revoke_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::ProxyRevokeSharedFun));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait PublicSymbolTable: Sized {
    unsafe fn public_symbol_table(this: *mut Self) -> Tagged<RegisteredSymbolTable>;
}

impl Heap {
    #[inline]
    pub unsafe fn public_symbol_table(this: *mut Self) -> Tagged<RegisteredSymbolTable> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::PublicSymbolTable));
        unchecked_cast::<Tagged<RegisteredSymbolTable>>(obj)
    }
}

pub trait RegexpMatchGlobalAtomCache: Sized {
    unsafe fn regexp_match_global_atom_cache(this: *mut Self) -> Tagged<FixedArray>;
}

impl Heap {
    #[inline]
    pub unsafe fn regexp_match_global_atom_cache(this: *mut Self) -> Tagged<FixedArray> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::RegExpMatchGlobalAtomCache,
        ));
        unchecked_cast::<Tagged<FixedArray>>(obj)
    }
}

pub trait RegexpMultipleCache: Sized {
    unsafe fn regexp_multiple_cache(this: *mut Self) -> Tagged<FixedArray>;
}

impl Heap {
    #[inline]
    pub unsafe fn regexp_multiple_cache(this: *mut Self) -> Tagged<FixedArray> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::RegExpMultipleCache));
        unchecked_cast::<Tagged<FixedArray>>(obj)
    }
}

pub trait RegexpSpeciesProtector: Sized {
    unsafe fn regexp_species_protector(this: *mut Self) -> Tagged<PropertyCell>;
}

impl Heap {
    #[inline]
    pub unsafe fn regexp_species_protector(this: *mut Self) -> Tagged<PropertyCell> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::RegExpSpeciesProtector));
        unchecked_cast::<Tagged<PropertyCell>>(obj)
    }
}

pub trait RegexpSplitCache: Sized {
    unsafe fn regexp_split_cache(this: *mut Self) -> Tagged<FixedArray>;
}

impl Heap {
    #[inline]
    pub unsafe fn regexp_split_cache(this: *mut Self) -> Tagged<FixedArray> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::RegExpSplitCache));
        unchecked_cast::<Tagged<FixedArray>>(obj)
    }
}

pub trait ScriptList: Sized {
    unsafe fn script_list(this: *mut Self) -> Tagged<WeakArrayList>;
}

impl Heap {
    #[inline]
    pub unsafe fn script_list(this: *mut Self) -> Tagged<WeakArrayList> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::ScriptList));
        unchecked_cast::<Tagged<WeakArrayList>>(obj)
    }
}

pub trait SerializedGlobalProxySizes: Sized {
    unsafe fn serialized_global_proxy_sizes(this: *mut Self) -> Tagged<FixedArray>;
}

impl Heap {
    #[inline]
    pub unsafe fn serialized_global_proxy_sizes(this: *mut Self) -> Tagged<FixedArray> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::SerializedGlobalProxySizes,
        ));
        unchecked_cast::<Tagged<FixedArray>>(obj)
    }
}

pub trait SerializedObjects: Sized {
    unsafe fn serialized_objects(this: *mut Self) -> TaggedHeapObject;
}

impl Heap {
    #[inline]
    pub unsafe fn serialized_objects(this: *mut Self) -> TaggedHeapObject {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::SerializedObjects));
        unchecked_cast::<TaggedHeapObject>(obj)
    }
}

pub trait SetIteratorProtector: Sized {
    unsafe fn set_iterator_protector(this: *mut Self) -> Tagged<PropertyCell>;
}

impl Heap {
    #[inline]
    pub unsafe fn set_iterator_protector(this: *mut Self) -> Tagged<PropertyCell> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::SetIteratorProtector));
        unchecked_cast::<Tagged<PropertyCell>>(obj)
    }
}

pub trait ShadowRealmImportValueFulfilledSharedFun: Sized {
    unsafe fn shadow_realm_import_value_fulfilled_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn shadow_realm_import_value_fulfilled_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::ShadowRealmImportValueFulfilledSharedFun,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait SharedWasmMemories: Sized {
    unsafe fn shared_wasm_memories(this: *mut Self) -> Tagged<WeakArrayList>;
}

impl Heap {
    #[inline]
    pub unsafe fn shared_wasm_memories(this: *mut Self) -> Tagged<WeakArrayList> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::SharedWasmMemories));
        unchecked_cast::<Tagged<WeakArrayList>>(obj)
    }
}

pub trait SmiStringCache: Sized {
    unsafe fn smi_string_cache(this: *mut Self) -> Tagged<number_string_cache::SmiStringCache>;
}

impl Heap {
    #[inline]
    pub unsafe fn smi_string_cache(this: *mut Self) -> Tagged<number_string_cache::SmiStringCache> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::SmiStringCache));
        unchecked_cast::<Tagged<number_string_cache::SmiStringCache>>(obj)
    }
}

pub trait SourceTextModuleExecuteAsyncModuleFulfilledSfi: Sized {
    unsafe fn source_text_module_execute_async_module_fulfilled_sfi(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn source_text_module_execute_async_module_fulfilled_sfi(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::SourceTextModuleExecuteAsyncModuleFulfilledSFI,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait SourceTextModuleExecuteAsyncModuleRejectedSfi: Sized {
    unsafe fn source_text_module_execute_async_module_rejected_sfi(this: *mut Self) -> Tagged<SharedFunctionInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn source_text_module_execute_async_module_rejected_sfi(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::SourceTextModuleExecuteAsyncModuleRejectedSFI,
        ));
        unchecked_cast::<Tagged<SharedFunctionInfo>>(obj)
    }
}

pub trait StringIteratorProtector: Sized {
    unsafe fn string_iterator_protector(this: *mut Self) -> Tagged<PropertyCell>;
}

impl Heap {
    #[inline]
    pub unsafe fn string_iterator_protector(this: *mut Self) -> Tagged<PropertyCell> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::StringIteratorProtector));
        unchecked_cast::<Tagged<PropertyCell>>(obj)
    }
}

pub trait StringLengthAccessor: Sized {
    unsafe fn string_length_accessor(this: *mut Self) -> Tagged<AccessorInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn string_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::StringLengthAccessor));
        unchecked_cast::<Tagged<AccessorInfo>>(obj)
    }
}

pub trait StringLengthProtector: Sized {
    unsafe fn string_length_protector(this: *mut Self) -> Tagged<PropertyCell>;
}

impl Heap {
    #[inline]
    pub unsafe fn string_length_protector(this: *mut Self) -> Tagged<PropertyCell> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::StringLengthProtector));
        unchecked_cast::<Tagged<PropertyCell>>(obj)
    }
}

pub trait StringSplitCache: Sized {
    unsafe fn string_split_cache(this: *mut Self) -> Tagged<FixedArray>;
}

impl Heap {
    #[inline]
    pub unsafe fn string_split_cache(this: *mut Self) -> Tagged<FixedArray> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::StringSplitCache));
        unchecked_cast::<Tagged<FixedArray>>(obj)
    }
}

pub trait StringWrapperToPrimitiveProtector: Sized {
    unsafe fn string_wrapper_to_primitive_protector(this: *mut Self) -> Tagged<PropertyCell>;
}

impl Heap {
    #[inline]
    pub unsafe fn string_wrapper_to_primitive_protector(this: *mut Self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::StringWrapperToPrimitiveProtector,
        ));
        unchecked_cast::<Tagged<PropertyCell>>(obj)
    }
}

pub trait TypedArraySpeciesProtector: Sized {
    unsafe fn typed_array_species_protector(this: *mut Self) -> Tagged<PropertyCell>;
}

impl Heap {
    #[inline]
    pub unsafe fn typed_array_species_protector(this: *mut Self) -> Tagged<PropertyCell> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::TypedArraySpeciesProtector,
        ));
        unchecked_cast::<Tagged<PropertyCell>>(obj)
    }
}

pub trait ValueUnavailableAccessor: Sized {
    unsafe fn value_unavailable_accessor(this: *mut Self) -> Tagged<AccessorInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn value_unavailable_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::ValueUnavailableAccessor));
        unchecked_cast::<Tagged<AccessorInfo>>(obj)
    }
}

pub trait WasmCanonicalRtts: Sized {
    unsafe fn wasm_canonical_rtts(this: *mut Self) -> Tagged<WeakFixedArray>;
}

impl Heap {
    #[inline]
    pub unsafe fn wasm_canonical_rtts(this: *mut Self) -> Tagged<WeakFixedArray> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::WasmCanonicalRtts));
        unchecked_cast::<Tagged<WeakFixedArray>>(obj)
    }
}

pub trait WasmSharedCanonicalRtts: Sized {
    unsafe fn wasm_shared_canonical_rtts(this: *mut Self) -> Tagged<WeakFixedArray>;
}

impl Heap {
    #[inline]
    pub unsafe fn wasm_shared_canonical_rtts(this: *mut Self) -> Tagged<WeakFixedArray> {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::WasmSharedCanonicalRtts));
        unchecked_cast::<Tagged<WeakFixedArray>>(obj)
    }
}

pub trait WeakRefsKeepDuringJob: Sized {
    unsafe fn weak_refs_keep_during_job(this: *mut Self) -> TaggedHeapObject;
}

impl Heap {
    #[inline]
    pub unsafe fn weak_refs_keep_during_job(this: *mut Self) -> TaggedHeapObject {
        let obj =
            TaggedObject::with_o(*RootsTable::index_mut(Self::roots_table(this), RootIndex::WeakRefsKeepDuringJob));
        unchecked_cast::<TaggedHeapObject>(obj)
    }
}

pub trait WrappedFunctionLengthAccessor: Sized {
    unsafe fn wrapped_function_length_accessor(this: *mut Self) -> Tagged<AccessorInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn wrapped_function_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::WrappedFunctionLengthAccessor,
        ));
        unchecked_cast::<Tagged<AccessorInfo>>(obj)
    }
}

pub trait WrappedFunctionNameAccessor: Sized {
    unsafe fn wrapped_function_name_accessor(this: *mut Self) -> Tagged<AccessorInfo>;
}

impl Heap {
    #[inline]
    pub unsafe fn wrapped_function_name_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        let obj = TaggedObject::with_o(*RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::WrappedFunctionNameAccessor,
        ));
        unchecked_cast::<Tagged<AccessorInfo>>(obj)
    }
}

impl ApiPrivateSymbolTable for Heap {
    #[inline(always)]
    unsafe fn api_private_symbol_table(this: *mut Self) -> Tagged<RegisteredSymbolTable> {
        Heap::api_private_symbol_table(this)
    }
}

impl ApiSymbolTable for Heap {
    #[inline(always)]
    unsafe fn api_symbol_table(this: *mut Self) -> Tagged<RegisteredSymbolTable> { Heap::api_symbol_table(this) }
}

impl ArgumentsIteratorAccessor for Heap {
    #[inline(always)]
    unsafe fn arguments_iterator_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        Heap::arguments_iterator_accessor(this)
    }
}

impl ArrayBufferDetachingProtector for Heap {
    #[inline(always)]
    unsafe fn array_buffer_detaching_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::array_buffer_detaching_protector(this)
    }
}

impl ArrayBufferMutableProtector for Heap {
    #[inline(always)]
    unsafe fn array_buffer_mutable_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::array_buffer_mutable_protector(this)
    }
}

impl ArrayFromAsyncArrayLikeOnFulfilledSharedFun for Heap {
    #[inline(always)]
    unsafe fn array_from_async_array_like_on_fulfilled_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::array_from_async_array_like_on_fulfilled_shared_fun(this)
    }
}

impl ArrayFromAsyncArrayLikeOnRejectedSharedFun for Heap {
    #[inline(always)]
    unsafe fn array_from_async_array_like_on_rejected_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::array_from_async_array_like_on_rejected_shared_fun(this)
    }
}

impl ArrayFromAsyncIterableOnFulfilledSharedFun for Heap {
    #[inline(always)]
    unsafe fn array_from_async_iterable_on_fulfilled_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::array_from_async_iterable_on_fulfilled_shared_fun(this)
    }
}

impl ArrayFromAsyncIterableOnRejectedSharedFun for Heap {
    #[inline(always)]
    unsafe fn array_from_async_iterable_on_rejected_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::array_from_async_iterable_on_rejected_shared_fun(this)
    }
}

impl ArrayIteratorProtector for Heap {
    #[inline(always)]
    unsafe fn array_iterator_protector(this: *mut Self) -> Tagged<PropertyCell> { Heap::array_iterator_protector(this) }
}

impl ArrayLengthAccessor for Heap {
    #[inline(always)]
    unsafe fn array_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> { Heap::array_length_accessor(this) }
}

impl ArraySpeciesProtector for Heap {
    #[inline(always)]
    unsafe fn array_species_protector(this: *mut Self) -> Tagged<PropertyCell> { Heap::array_species_protector(this) }
}

impl AsyncDisposableStackOnFulfilledSharedFun for Heap {
    #[inline(always)]
    unsafe fn async_disposable_stack_on_fulfilled_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::async_disposable_stack_on_fulfilled_shared_fun(this)
    }
}

impl AsyncDisposableStackOnRejectedSharedFun for Heap {
    #[inline(always)]
    unsafe fn async_disposable_stack_on_rejected_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::async_disposable_stack_on_rejected_shared_fun(this)
    }
}

impl AsyncDisposeFromSyncDisposeSharedFun for Heap {
    #[inline(always)]
    unsafe fn async_dispose_from_sync_dispose_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::async_dispose_from_sync_dispose_shared_fun(this)
    }
}

impl AsyncFromSyncIteratorCloseSyncAndRethrowSharedFun for Heap {
    #[inline(always)]
    unsafe fn async_from_sync_iterator_close_sync_and_rethrow_shared_fun(
        this: *mut Self,
    ) -> Tagged<SharedFunctionInfo> {
        Heap::async_from_sync_iterator_close_sync_and_rethrow_shared_fun(this)
    }
}

impl AsyncFunctionAwaitRejectClosureSharedFun for Heap {
    #[inline(always)]
    unsafe fn async_function_await_reject_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::async_function_await_reject_closure_shared_fun(this)
    }
}

impl AsyncFunctionAwaitResolveClosureSharedFun for Heap {
    #[inline(always)]
    unsafe fn async_function_await_resolve_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::async_function_await_resolve_closure_shared_fun(this)
    }
}

impl AsyncGeneratorAwaitRejectClosureSharedFun for Heap {
    #[inline(always)]
    unsafe fn async_generator_await_reject_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::async_generator_await_reject_closure_shared_fun(this)
    }
}

impl AsyncGeneratorAwaitResolveClosureSharedFun for Heap {
    #[inline(always)]
    unsafe fn async_generator_await_resolve_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::async_generator_await_resolve_closure_shared_fun(this)
    }
}

impl AsyncGeneratorReturnClosedRejectClosureSharedFun for Heap {
    #[inline(always)]
    unsafe fn async_generator_return_closed_reject_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::async_generator_return_closed_reject_closure_shared_fun(this)
    }
}

impl AsyncGeneratorReturnClosedResolveClosureSharedFun for Heap {
    #[inline(always)]
    unsafe fn async_generator_return_closed_resolve_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::async_generator_return_closed_resolve_closure_shared_fun(this)
    }
}

impl AsyncGeneratorReturnResolveClosureSharedFun for Heap {
    #[inline(always)]
    unsafe fn async_generator_return_resolve_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::async_generator_return_resolve_closure_shared_fun(this)
    }
}

impl AsyncGeneratorYieldWithAwaitResolveClosureSharedFun for Heap {
    #[inline(always)]
    unsafe fn async_generator_yield_with_await_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Tagged<SharedFunctionInfo> {
        Heap::async_generator_yield_with_await_resolve_closure_shared_fun(this)
    }
}

impl AsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun for Heap {
    #[inline(always)]
    unsafe fn async_iterator_prototype_async_dispose_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Tagged<SharedFunctionInfo> {
        Heap::async_iterator_prototype_async_dispose_resolve_closure_shared_fun(this)
    }
}

impl AsyncIteratorValueUnwrapSharedFun for Heap {
    #[inline(always)]
    unsafe fn async_iterator_value_unwrap_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::async_iterator_value_unwrap_shared_fun(this)
    }
}

impl BasicBlockProfilingData for Heap {
    #[inline(always)]
    unsafe fn basic_block_profiling_data(this: *mut Self) -> Tagged<ArrayList> {
        Heap::basic_block_profiling_data(this)
    }
}

impl BoundFunctionLengthAccessor for Heap {
    #[inline(always)]
    unsafe fn bound_function_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        Heap::bound_function_length_accessor(this)
    }
}

impl BoundFunctionNameAccessor for Heap {
    #[inline(always)]
    unsafe fn bound_function_name_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        Heap::bound_function_name_accessor(this)
    }
}

impl BuiltinsConstantsTable for Heap {
    #[inline(always)]
    unsafe fn builtins_constants_table(this: *mut Self) -> Tagged<FixedArray> { Heap::builtins_constants_table(this) }
}

impl CachedBigintDivisor for Heap {
    #[inline(always)]
    unsafe fn cached_bigint_divisor(this: *mut Self) -> TaggedObject { Heap::cached_bigint_divisor(this) }
}

impl ConstructStubCreateDeoptPcOffset for Heap {
    #[inline(always)]
    unsafe fn construct_stub_create_deopt_pc_offset(this: *mut Self) -> TaggedSmi {
        Heap::construct_stub_create_deopt_pc_offset(this)
    }
}

impl ConstructStubInvokeDeoptPcOffset for Heap {
    #[inline(always)]
    unsafe fn construct_stub_invoke_deopt_pc_offset(this: *mut Self) -> TaggedSmi {
        Heap::construct_stub_invoke_deopt_pc_offset(this)
    }
}

impl CurrentMicrotask for Heap {
    #[inline(always)]
    unsafe fn current_microtask(this: *mut Self) -> TaggedHeapObject { Heap::current_microtask(this) }
}

impl DeoptPcOffsetAfterAdaptShadowStack for Heap {
    #[inline(always)]
    unsafe fn deopt_pc_offset_after_adapt_shadow_stack(this: *mut Self) -> TaggedSmi {
        Heap::deopt_pc_offset_after_adapt_shadow_stack(this)
    }
}

impl DetachedContexts for Heap {
    #[inline(always)]
    unsafe fn detached_contexts(this: *mut Self) -> Tagged<WeakArrayList> { Heap::detached_contexts(this) }
}

impl DoubleStringCache for Heap {
    #[inline(always)]
    unsafe fn double_string_cache(this: *mut Self) -> Tagged<number_string_cache::DoubleStringCache> {
        Heap::double_string_cache(this)
    }
}

impl EmptyProtectedFixedArray for Heap {
    #[inline(always)]
    unsafe fn empty_protected_fixed_array(this: *mut Self) -> Tagged<ProtectedFixedArray> {
        Heap::empty_protected_fixed_array(this)
    }
}

impl EmptyProtectedWeakFixedArray for Heap {
    #[inline(always)]
    unsafe fn empty_protected_weak_fixed_array(this: *mut Self) -> Tagged<ProtectedWeakFixedArray> {
        Heap::empty_protected_weak_fixed_array(this)
    }
}

impl EmptyScript for Heap {
    #[inline(always)]
    unsafe fn empty_script(this: *mut Self) -> Tagged<Script> { Heap::empty_script(this) }
}

impl EmptyTrustedByteArray for Heap {
    #[inline(always)]
    unsafe fn empty_trusted_byte_array(this: *mut Self) -> Tagged<TrustedByteArray> {
        Heap::empty_trusted_byte_array(this)
    }
}

impl EmptyTrustedFixedArray for Heap {
    #[inline(always)]
    unsafe fn empty_trusted_fixed_array(this: *mut Self) -> Tagged<TrustedFixedArray> {
        Heap::empty_trusted_fixed_array(this)
    }
}

impl EmptyTrustedWeakFixedArray for Heap {
    #[inline(always)]
    unsafe fn empty_trusted_weak_fixed_array(this: *mut Self) -> Tagged<TrustedWeakFixedArray> {
        Heap::empty_trusted_weak_fixed_array(this)
    }
}

impl EmptyWasmDispatchTable for Heap {
    #[inline(always)]
    unsafe fn empty_wasm_dispatch_table(this: *mut Self) -> Tagged<WasmDispatchTable> {
        Heap::empty_wasm_dispatch_table(this)
    }
}

impl ErrorStackGetterFunTemplate for Heap {
    #[inline(always)]
    unsafe fn error_stack_getter_fun_template(this: *mut Self) -> Tagged<FunctionTemplateInfo> {
        Heap::error_stack_getter_fun_template(this)
    }
}

impl ErrorStackSetterFunTemplate for Heap {
    #[inline(always)]
    unsafe fn error_stack_setter_fun_template(this: *mut Self) -> Tagged<FunctionTemplateInfo> {
        Heap::error_stack_setter_fun_template(this)
    }
}

impl FeedbackVectorsForProfilingTools for Heap {
    #[inline(always)]
    unsafe fn feedback_vectors_for_profiling_tools(this: *mut Self) -> TaggedObject {
        Heap::feedback_vectors_for_profiling_tools(this)
    }
}

impl FunctionLengthAccessor for Heap {
    #[inline(always)]
    unsafe fn function_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> { Heap::function_length_accessor(this) }
}

impl FunctionNameAccessor for Heap {
    #[inline(always)]
    unsafe fn function_name_accessor(this: *mut Self) -> Tagged<AccessorInfo> { Heap::function_name_accessor(this) }
}

impl FunctionPrototypeAccessor for Heap {
    #[inline(always)]
    unsafe fn function_prototype_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        Heap::function_prototype_accessor(this)
    }
}

impl FunctionsMarkedForDisabledEagerInlining for Heap {
    #[inline(always)]
    unsafe fn functions_marked_for_disabled_eager_inlining(this: *mut Self) -> TaggedObject {
        Heap::functions_marked_for_disabled_eager_inlining(this)
    }
}

impl FunctionsMarkedForManualOptimization for Heap {
    #[inline(always)]
    unsafe fn functions_marked_for_manual_optimization(this: *mut Self) -> TaggedObject {
        Heap::functions_marked_for_manual_optimization(this)
    }
}

impl InterpreterEntryReturnPcOffset for Heap {
    #[inline(always)]
    unsafe fn interpreter_entry_return_pc_offset(this: *mut Self) -> TaggedSmi {
        Heap::interpreter_entry_return_pc_offset(this)
    }
}

impl IsConcatSpreadableProtector for Heap {
    #[inline(always)]
    unsafe fn is_concat_spreadable_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::is_concat_spreadable_protector(this)
    }
}

impl JsToWasmWrappers for Heap {
    #[inline(always)]
    unsafe fn js_to_wasm_wrappers(this: *mut Self) -> Tagged<ProtectedWeakFixedArray> {
        Heap::js_to_wasm_wrappers(this)
    }
}

impl LastDebuggingId for Heap {
    #[inline(always)]
    unsafe fn last_debugging_id(this: *mut Self) -> TaggedSmi { Heap::last_debugging_id(this) }
}

impl LastScriptId for Heap {
    #[inline(always)]
    unsafe fn last_script_id(this: *mut Self) -> TaggedSmi { Heap::last_script_id(this) }
}

impl LastStackTraceId for Heap {
    #[inline(always)]
    unsafe fn last_stack_trace_id(this: *mut Self) -> TaggedSmi { Heap::last_stack_trace_id(this) }
}

impl LazyClosureAccessor for Heap {
    #[inline(always)]
    unsafe fn lazy_closure_accessor(this: *mut Self) -> Tagged<AccessorInfo> { Heap::lazy_closure_accessor(this) }
}

impl LocalsBlockListCache for Heap {
    #[inline(always)]
    unsafe fn locals_block_list_cache(this: *mut Self) -> TaggedHeapObject { Heap::locals_block_list_cache(this) }
}

impl MapIteratorProtector for Heap {
    #[inline(always)]
    unsafe fn map_iterator_protector(this: *mut Self) -> Tagged<PropertyCell> { Heap::map_iterator_protector(this) }
}

impl MaterializedObjects for Heap {
    #[inline(always)]
    unsafe fn materialized_objects(this: *mut Self) -> Tagged<FixedArray> { Heap::materialized_objects(this) }
}

impl MegaDomProtector for Heap {
    #[inline(always)]
    unsafe fn mega_dom_protector(this: *mut Self) -> Tagged<PropertyCell> { Heap::mega_dom_protector(this) }
}

impl MessageListeners for Heap {
    #[inline(always)]
    unsafe fn message_listeners(this: *mut Self) -> Tagged<ArrayList> { Heap::message_listeners(this) }
}

impl ModuleNamespacePropertyAccessor for Heap {
    #[inline(always)]
    unsafe fn module_namespace_property_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        Heap::module_namespace_property_accessor(this)
    }
}

impl NextCachedBigintDivisor for Heap {
    #[inline(always)]
    unsafe fn next_cached_bigint_divisor(this: *mut Self) -> TaggedObject { Heap::next_cached_bigint_divisor(this) }
}

impl NextTemplateSerialNumber for Heap {
    #[inline(always)]
    unsafe fn next_template_serial_number(this: *mut Self) -> TaggedSmi { Heap::next_template_serial_number(this) }
}

impl NoDateTimeConfigurationChangeProtector for Heap {
    #[inline(always)]
    unsafe fn no_date_time_configuration_change_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::no_date_time_configuration_change_protector(this)
    }
}

impl NoElementsProtector for Heap {
    #[inline(always)]
    unsafe fn no_elements_protector(this: *mut Self) -> Tagged<PropertyCell> { Heap::no_elements_protector(this) }
}

impl NoProfilingProtector for Heap {
    #[inline(always)]
    unsafe fn no_profiling_protector(this: *mut Self) -> Tagged<PropertyCell> { Heap::no_profiling_protector(this) }
}

impl NoUndetectableObjectsProtector for Heap {
    #[inline(always)]
    unsafe fn no_undetectable_objects_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::no_undetectable_objects_protector(this)
    }
}

impl NumberStringNotRegexpLikeProtector for Heap {
    #[inline(always)]
    unsafe fn number_string_not_regexp_like_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::number_string_not_regexp_like_protector(this)
    }
}

impl PromiseAllResolveElementClosureSharedFun for Heap {
    #[inline(always)]
    unsafe fn promise_all_resolve_element_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::promise_all_resolve_element_closure_shared_fun(this)
    }
}

impl PromiseAllSettledRejectElementClosureSharedFun for Heap {
    #[inline(always)]
    unsafe fn promise_all_settled_reject_element_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::promise_all_settled_reject_element_closure_shared_fun(this)
    }
}

impl PromiseAllSettledResolveElementClosureSharedFun for Heap {
    #[inline(always)]
    unsafe fn promise_all_settled_resolve_element_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::promise_all_settled_resolve_element_closure_shared_fun(this)
    }
}

impl PromiseAnyRejectElementClosureSharedFun for Heap {
    #[inline(always)]
    unsafe fn promise_any_reject_element_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::promise_any_reject_element_closure_shared_fun(this)
    }
}

impl PromiseCapabilityDefaultRejectSharedFun for Heap {
    #[inline(always)]
    unsafe fn promise_capability_default_reject_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::promise_capability_default_reject_shared_fun(this)
    }
}

impl PromiseCapabilityDefaultResolveSharedFun for Heap {
    #[inline(always)]
    unsafe fn promise_capability_default_resolve_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::promise_capability_default_resolve_shared_fun(this)
    }
}

impl PromiseCatchFinallySharedFun for Heap {
    #[inline(always)]
    unsafe fn promise_catch_finally_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::promise_catch_finally_shared_fun(this)
    }
}

impl PromiseGetCapabilitiesExecutorSharedFun for Heap {
    #[inline(always)]
    unsafe fn promise_get_capabilities_executor_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::promise_get_capabilities_executor_shared_fun(this)
    }
}

impl PromiseHookProtector for Heap {
    #[inline(always)]
    unsafe fn promise_hook_protector(this: *mut Self) -> Tagged<PropertyCell> { Heap::promise_hook_protector(this) }
}

impl PromiseResolveProtector for Heap {
    #[inline(always)]
    unsafe fn promise_resolve_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::promise_resolve_protector(this)
    }
}

impl PromiseSpeciesProtector for Heap {
    #[inline(always)]
    unsafe fn promise_species_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::promise_species_protector(this)
    }
}

impl PromiseThenFinallySharedFun for Heap {
    #[inline(always)]
    unsafe fn promise_then_finally_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::promise_then_finally_shared_fun(this)
    }
}

impl PromiseThenProtector for Heap {
    #[inline(always)]
    unsafe fn promise_then_protector(this: *mut Self) -> Tagged<PropertyCell> { Heap::promise_then_protector(this) }
}

impl PromiseThrowerFinallySharedFun for Heap {
    #[inline(always)]
    unsafe fn promise_thrower_finally_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::promise_thrower_finally_shared_fun(this)
    }
}

impl PromiseValueThunkFinallySharedFun for Heap {
    #[inline(always)]
    unsafe fn promise_value_thunk_finally_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::promise_value_thunk_finally_shared_fun(this)
    }
}

impl ProxyRevokeSharedFun for Heap {
    #[inline(always)]
    unsafe fn proxy_revoke_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::proxy_revoke_shared_fun(this)
    }
}

impl PublicSymbolTable for Heap {
    #[inline(always)]
    unsafe fn public_symbol_table(this: *mut Self) -> Tagged<RegisteredSymbolTable> { Heap::public_symbol_table(this) }
}

impl RegexpMatchGlobalAtomCache for Heap {
    #[inline(always)]
    unsafe fn regexp_match_global_atom_cache(this: *mut Self) -> Tagged<FixedArray> {
        Heap::regexp_match_global_atom_cache(this)
    }
}

impl RegexpMultipleCache for Heap {
    #[inline(always)]
    unsafe fn regexp_multiple_cache(this: *mut Self) -> Tagged<FixedArray> { Heap::regexp_multiple_cache(this) }
}

impl RegexpSpeciesProtector for Heap {
    #[inline(always)]
    unsafe fn regexp_species_protector(this: *mut Self) -> Tagged<PropertyCell> { Heap::regexp_species_protector(this) }
}

impl RegexpSplitCache for Heap {
    #[inline(always)]
    unsafe fn regexp_split_cache(this: *mut Self) -> Tagged<FixedArray> { Heap::regexp_split_cache(this) }
}

impl ScriptList for Heap {
    #[inline(always)]
    unsafe fn script_list(this: *mut Self) -> Tagged<WeakArrayList> { Heap::script_list(this) }
}

impl SerializedGlobalProxySizes for Heap {
    #[inline(always)]
    unsafe fn serialized_global_proxy_sizes(this: *mut Self) -> Tagged<FixedArray> {
        Heap::serialized_global_proxy_sizes(this)
    }
}

impl SerializedObjects for Heap {
    #[inline(always)]
    unsafe fn serialized_objects(this: *mut Self) -> TaggedHeapObject { Heap::serialized_objects(this) }
}

impl SetIteratorProtector for Heap {
    #[inline(always)]
    unsafe fn set_iterator_protector(this: *mut Self) -> Tagged<PropertyCell> { Heap::set_iterator_protector(this) }
}

impl ShadowRealmImportValueFulfilledSharedFun for Heap {
    #[inline(always)]
    unsafe fn shadow_realm_import_value_fulfilled_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::shadow_realm_import_value_fulfilled_shared_fun(this)
    }
}

impl SharedWasmMemories for Heap {
    #[inline(always)]
    unsafe fn shared_wasm_memories(this: *mut Self) -> Tagged<WeakArrayList> { Heap::shared_wasm_memories(this) }
}

impl SmiStringCache for Heap {
    #[inline(always)]
    unsafe fn smi_string_cache(this: *mut Self) -> Tagged<number_string_cache::SmiStringCache> {
        Heap::smi_string_cache(this)
    }
}

impl SourceTextModuleExecuteAsyncModuleFulfilledSfi for Heap {
    #[inline(always)]
    unsafe fn source_text_module_execute_async_module_fulfilled_sfi(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::source_text_module_execute_async_module_fulfilled_sfi(this)
    }
}

impl SourceTextModuleExecuteAsyncModuleRejectedSfi for Heap {
    #[inline(always)]
    unsafe fn source_text_module_execute_async_module_rejected_sfi(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::source_text_module_execute_async_module_rejected_sfi(this)
    }
}

impl StringIteratorProtector for Heap {
    #[inline(always)]
    unsafe fn string_iterator_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::string_iterator_protector(this)
    }
}

impl StringLengthAccessor for Heap {
    #[inline(always)]
    unsafe fn string_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> { Heap::string_length_accessor(this) }
}

impl StringLengthProtector for Heap {
    #[inline(always)]
    unsafe fn string_length_protector(this: *mut Self) -> Tagged<PropertyCell> { Heap::string_length_protector(this) }
}

impl StringSplitCache for Heap {
    #[inline(always)]
    unsafe fn string_split_cache(this: *mut Self) -> Tagged<FixedArray> { Heap::string_split_cache(this) }
}

impl StringWrapperToPrimitiveProtector for Heap {
    #[inline(always)]
    unsafe fn string_wrapper_to_primitive_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::string_wrapper_to_primitive_protector(this)
    }
}

impl TypedArraySpeciesProtector for Heap {
    #[inline(always)]
    unsafe fn typed_array_species_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::typed_array_species_protector(this)
    }
}

impl ValueUnavailableAccessor for Heap {
    #[inline(always)]
    unsafe fn value_unavailable_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        Heap::value_unavailable_accessor(this)
    }
}

impl WasmCanonicalRtts for Heap {
    #[inline(always)]
    unsafe fn wasm_canonical_rtts(this: *mut Self) -> Tagged<WeakFixedArray> { Heap::wasm_canonical_rtts(this) }
}

impl WasmSharedCanonicalRtts for Heap {
    #[inline(always)]
    unsafe fn wasm_shared_canonical_rtts(this: *mut Self) -> Tagged<WeakFixedArray> {
        Heap::wasm_shared_canonical_rtts(this)
    }
}

impl WeakRefsKeepDuringJob for Heap {
    #[inline(always)]
    unsafe fn weak_refs_keep_during_job(this: *mut Self) -> TaggedHeapObject { Heap::weak_refs_keep_during_job(this) }
}

impl WrappedFunctionLengthAccessor for Heap {
    #[inline(always)]
    unsafe fn wrapped_function_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        Heap::wrapped_function_length_accessor(this)
    }
}

impl WrappedFunctionNameAccessor for Heap {
    #[inline(always)]
    unsafe fn wrapped_function_name_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        Heap::wrapped_function_name_accessor(this)
    }
}

impl Heap {
    #[inline]
    pub unsafe fn set_accessor_info_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::AccessorInfoMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_api_private_symbol_table(this: *mut Self, value: Tagged<RegisteredSymbolTable>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ApiPrivateSymbolTable) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_api_symbol_table(this: *mut Self, value: Tagged<RegisteredSymbolTable>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ApiSymbolTable) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_arguments_marker(this: *mut Self, value: Tagged<ArgumentsMarker>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ArgumentsMarker) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_buffer_detaching_protector(this: *mut Self, value: Tagged<PropertyCell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ArrayBufferDetachingProtector) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_buffer_mutable_protector(this: *mut Self, value: Tagged<PropertyCell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ArrayBufferMutableProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_from_async_array_like_on_fulfilled_shared_fun(
        this: *mut Self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ArrayFromAsyncArrayLikeOnFulfilledSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_from_async_array_like_on_rejected_shared_fun(
        this: *mut Self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ArrayFromAsyncArrayLikeOnRejectedSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_from_async_iterable_on_fulfilled_shared_fun(
        this: *mut Self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ArrayFromAsyncIterableOnFulfilledSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_from_async_iterable_on_rejected_shared_fun(
        this: *mut Self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ArrayFromAsyncIterableOnRejectedSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_iterator_protector(this: *mut Self, value: Tagged<PropertyCell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ArrayIteratorProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_list_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ArrayListMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_species_protector(this: *mut Self, value: Tagged<PropertyCell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ArraySpeciesProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_disposable_stack_on_fulfilled_shared_fun(
        this: *mut Self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::AsyncDisposableStackOnFulfilledSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_disposable_stack_on_rejected_shared_fun(
        this: *mut Self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::AsyncDisposableStackOnRejectedSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_dispose_from_sync_dispose_shared_fun(this: *mut Self, value: Tagged<SharedFunctionInfo>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::AsyncDisposeFromSyncDisposeSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_from_sync_iterator_close_sync_and_rethrow_shared_fun(
        this: *mut Self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::AsyncFromSyncIteratorCloseSyncAndRethrowSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_function_await_reject_closure_shared_fun(
        this: *mut Self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::AsyncFunctionAwaitRejectClosureSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_function_await_resolve_closure_shared_fun(
        this: *mut Self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::AsyncFunctionAwaitResolveClosureSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_generator_await_reject_closure_shared_fun(
        this: *mut Self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::AsyncGeneratorAwaitRejectClosureSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_generator_await_resolve_closure_shared_fun(
        this: *mut Self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::AsyncGeneratorAwaitResolveClosureSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_generator_return_closed_reject_closure_shared_fun(
        this: *mut Self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::AsyncGeneratorReturnClosedRejectClosureSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_generator_return_closed_resolve_closure_shared_fun(
        this: *mut Self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::AsyncGeneratorReturnClosedResolveClosureSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_generator_return_resolve_closure_shared_fun(
        this: *mut Self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::AsyncGeneratorReturnResolveClosureSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_generator_yield_with_await_resolve_closure_shared_fun(
        this: *mut Self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        *RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::AsyncGeneratorYieldWithAwaitResolveClosureSharedFun,
        ) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_iterator_prototype_async_dispose_resolve_closure_shared_fun(
        this: *mut Self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        *RootsTable::index_mut(
            Self::roots_table(this),
            RootIndex::AsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun,
        ) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_iterator_value_unwrap_shared_fun(this: *mut Self, value: Tagged<SharedFunctionInfo>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::AsyncIteratorValueUnwrapSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_atom_regexp_data_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::AtomRegExpDataMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_basic_block_counters_marker(this: *mut Self, value: Tagged<BasicBlockCountersMarker>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::BasicBlockCountersMarker) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_basic_block_profiling_data(this: *mut Self, value: Tagged<ArrayList>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::BasicBlockProfilingData) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_bigint_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::BigIntMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_boolean_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::BooleanMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_builtins_constants_table(this: *mut Self, value: Tagged<FixedArray>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::BuiltinsConstantsTable) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_byte_array_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ByteArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_bytecode_array_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::BytecodeArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_cached_bigint_divisor(this: *mut Self, value: TaggedObject) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::CachedBigIntDivisor) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_cell_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::CellMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_closure_feedback_cell_array_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ClosureFeedbackCellArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_code_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::CodeMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_construct_stub_create_deopt_pc_offset(this: *mut Self, value: TaggedSmi) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ConstructStubCreateDeoptPCOffset) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_construct_stub_invoke_deopt_pc_offset(this: *mut Self, value: TaggedSmi) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ConstructStubInvokeDeoptPCOffset) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_context_cell_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ContextCellMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_coverage_info_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::CoverageInfoMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_cpp_gc_managed_base_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::CppGCManagedBaseMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_cpp_heap_external_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::CppHeapExternalMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_current_microtask(this: *mut Self, value: TaggedHeapObject) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::CurrentMicrotask) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_debug_info_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::DebugInfoMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_deopt_pc_offset_after_adapt_shadow_stack(this: *mut Self, value: TaggedSmi) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::DeoptPCOffsetAfterAdaptShadowStack) =
            value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_descriptor_array_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::DescriptorArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_detached_contexts(this: *mut Self, value: Tagged<WeakArrayList>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::DetachedContexts) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_dictionary_template_info_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::DictionaryTemplateInfoMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_double_string_cache(this: *mut Self, value: Tagged<number_string_cache::DoubleStringCache>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::DoubleStringCache) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_double_string_cache_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::DoubleStringCacheMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_embedder_data_array_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmbedderDataArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_array_boilerplate_description(this: *mut Self, value: Tagged<ArrayBoilerplateDescription>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyArrayBoilerplateDescription) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_array_list(this: *mut Self, value: Tagged<ArrayList>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyArrayList) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_byte_array(this: *mut Self, value: Tagged<ByteArray>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyByteArray) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_closure_feedback_cell_array(this: *mut Self, value: Tagged<ClosureFeedbackCellArray>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyClosureFeedbackCellArray) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_descriptor_array(this: *mut Self, value: Tagged<DescriptorArray>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyDescriptorArray) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_enum_cache(this: *mut Self, value: Tagged<EnumCache>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyEnumCache) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_feedback_metadata(this: *mut Self, value: Tagged<FeedbackMetadata>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyFeedbackMetadata) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_fixed_array(this: *mut Self, value: Tagged<FixedArray>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyFixedArray) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_function_scope_info(this: *mut Self, value: Tagged<ScopeInfo>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyFunctionScopeInfo) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_object_boilerplate_description(
        this: *mut Self,
        value: Tagged<ObjectBoilerplateDescription>,
    ) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyObjectBoilerplateDescription) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_ordered_hash_map(this: *mut Self, value: Tagged<OrderedHashMap>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyOrderedHashMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_ordered_hash_set(this: *mut Self, value: Tagged<OrderedHashSet>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyOrderedHashSet) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_ordered_property_dictionary(this: *mut Self, value: Tagged<OrderedNameDictionary>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyOrderedPropertyDictionary) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_property_array(this: *mut Self, value: Tagged<PropertyArray>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyPropertyArray) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_property_dictionary(this: *mut Self, value: Tagged<NameDictionary>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyPropertyDictionary) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_protected_fixed_array(this: *mut Self, value: Tagged<ProtectedFixedArray>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyProtectedFixedArray) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_protected_weak_fixed_array(this: *mut Self, value: Tagged<ProtectedWeakFixedArray>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyProtectedWeakFixedArray) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_scope_info(this: *mut Self, value: Tagged<ScopeInfo>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyScopeInfo) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_script(this: *mut Self, value: Tagged<Script>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyScript) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_slow_element_dictionary(this: *mut Self, value: Tagged<NumberDictionary>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptySlowElementDictionary) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_string(this: *mut Self, value: Tagged<InternalizedString>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::kempty_string) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_swiss_property_dictionary(this: *mut Self, value: Tagged<SwissNameDictionary>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptySwissPropertyDictionary) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_symbol_table(this: *mut Self, value: Tagged<RegisteredSymbolTable>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptySymbolTable) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_trusted_byte_array(this: *mut Self, value: Tagged<TrustedByteArray>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyTrustedByteArray) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_trusted_fixed_array(this: *mut Self, value: Tagged<TrustedFixedArray>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyTrustedFixedArray) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_trusted_weak_fixed_array(this: *mut Self, value: Tagged<TrustedWeakFixedArray>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyTrustedWeakFixedArray) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_wasm_dispatch_table(this: *mut Self, value: Tagged<WasmDispatchTable>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyWasmDispatchTable) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_weak_array_list(this: *mut Self, value: Tagged<WeakArrayList>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyWeakArrayList) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_weak_fixed_array(this: *mut Self, value: Tagged<WeakFixedArray>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EmptyWeakFixedArray) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_ephemeron_hash_table_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::EphemeronHashTableMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_error_stack_getter_fun_template(this: *mut Self, value: Tagged<FunctionTemplateInfo>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ErrorStackGetterSharedFun) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_error_stack_setter_fun_template(this: *mut Self, value: Tagged<FunctionTemplateInfo>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ErrorStackSetterSharedFun) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_exception(this: *mut Self, value: Tagged<ExceptionHole>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::Exception) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_external_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ExternalMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_false_value(this: *mut Self, value: Tagged<False>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::FalseValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_feedback_metadata_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::FeedbackMetadataArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_feedback_vector_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::FeedbackVectorMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_feedback_vectors_for_profiling_tools(this: *mut Self, value: TaggedObject) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::FeedbackVectorsForProfilingTools) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_fixed_array_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::FixedArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_fixed_cow_array_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::FixedCOWArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_fixed_double_array_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::FixedDoubleArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_foreign_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ForeignMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_free_space_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::FreeSpaceMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_function_template_info_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionTemplateInfoMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_functions_marked_for_disabled_eager_inlining(this: *mut Self, value: TaggedObject) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionsMarkedForDisabledEagerInlining) =
            value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_functions_marked_for_manual_optimization(this: *mut Self, value: TaggedObject) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionsMarkedForManualOptimization) =
            value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_global_dictionary_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::GlobalDictionaryMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_global_property_cell_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::GlobalPropertyCellMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_global_this_binding_scope_info(this: *mut Self, value: Tagged<ScopeInfo>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::GlobalThisBindingScopeInfo) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_hash_seed(this: *mut Self, value: Tagged<HashSeedWrapper>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::HashSeed) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_hash_seed_wrapper_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::HashSeedWrapperMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_hash_table_hole_value(this: *mut Self, value: Tagged<HashTableHole>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::HashTableHoleValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_hash_table_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::HashTableMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_heap_number_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::HeapNumberMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_hole_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::HoleMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_hole_nan_value(this: *mut Self, value: Tagged<HeapNumber>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::HoleNanValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_infinity_value(this: *mut Self, value: Tagged<HeapNumber>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::InfinityValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_instruction_stream_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::InstructionStreamMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_interceptor_info_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::InterceptorInfoMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_interpreter_data_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::InterpreterDataMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_interpreter_entry_return_pc_offset(this: *mut Self, value: TaggedSmi) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::InterpreterEntryReturnPCOffset) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_invalid_prototype_validity_cell(this: *mut Self, value: Tagged<Cell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::InvalidPrototypeValidityCell) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_ir_regexp_data_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::IrRegExpDataMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_is_concat_spreadable_protector(this: *mut Self, value: Tagged<PropertyCell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::IsConcatSpreadableProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_js_to_wasm_wrappers(this: *mut Self, value: Tagged<ProtectedWeakFixedArray>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::JSToWasmWrappers) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_last_debugging_id(this: *mut Self, value: TaggedSmi) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::LastDebuggingId) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_last_script_id(this: *mut Self, value: TaggedSmi) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::LastScriptId) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_last_stack_trace_id(this: *mut Self, value: TaggedSmi) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::LastStackTraceId) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_locals_block_list_cache(this: *mut Self, value: TaggedHeapObject) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::DebugLocalsBlockListCache) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_many_closures_cell(this: *mut Self, value: Tagged<FeedbackCell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ManyClosuresCell) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_many_closures_cell_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ManyClosuresCellMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_map_iterator_protector(this: *mut Self, value: Tagged<PropertyCell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::MapIteratorProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_materialized_objects(this: *mut Self, value: Tagged<FixedArray>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::MaterializedObjects) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_max_safe_integer(this: *mut Self, value: Tagged<HeapNumber>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::MaxSafeInteger) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_max_uint_32(this: *mut Self, value: Tagged<HeapNumber>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::MaxUInt32) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_mega_dom_handler_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::MegaDomHandlerMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_mega_dom_protector(this: *mut Self, value: Tagged<PropertyCell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::MegaDOMProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_message_listeners(this: *mut Self, value: Tagged<ArrayList>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::MessageListeners) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_message_object_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::JSMessageObjectMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_meta_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::MetaMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_minus_infinity_value(this: *mut Self, value: Tagged<HeapNumber>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::MinusInfinityValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_minus_zero_value(this: *mut Self, value: Tagged<HeapNumber>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::MinusZeroValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_module_info_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ModuleInfoMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_name_dictionary_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::NameDictionaryMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_name_to_index_hash_table_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::NameToIndexHashTableMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_nan_value(this: *mut Self, value: Tagged<HeapNumber>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::NanValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_native_scope_info(this: *mut Self, value: Tagged<ScopeInfo>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::NativeScopeInfo) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_next_cached_bigint_divisor(this: *mut Self, value: TaggedObject) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::NextCachedBigIntDivisor) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_next_template_serial_number(this: *mut Self, value: TaggedSmi) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::NextTemplateSerialNumber) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_no_closures_cell_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::NoClosuresCellMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_no_date_time_configuration_change_protector(this: *mut Self, value: Tagged<PropertyCell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::NoDateTimeConfigurationChangeProtector) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_no_elements_protector(this: *mut Self, value: Tagged<PropertyCell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::NoElementsProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_no_profiling_protector(this: *mut Self, value: Tagged<PropertyCell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::NoProfilingProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_no_undetectable_objects_protector(this: *mut Self, value: Tagged<PropertyCell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::NoUndetectableObjectsProtector) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_noop_indexed_interceptor_info(this: *mut Self, value: Tagged<InterceptorInfo>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::NoOpIndexedInterceptorInfo) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_noop_named_interceptor_info(this: *mut Self, value: Tagged<InterceptorInfo>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::NoOpNamedInterceptorInfo) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_null_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::NullMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_null_value(this: *mut Self, value: Tagged<Null>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::NullValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_number_dictionary_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::NumberDictionaryMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_number_string_not_regexp_like_protector(this: *mut Self, value: Tagged<PropertyCell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::NumberStringNotRegexpLikeProtector) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_object_boilerplate_description_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ObjectBoilerplateDescriptionMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_object_template_info_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ObjectTemplateInfoMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_on_heap_basic_block_profiler_data_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::OnHeapBasicBlockProfilerDataMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_one_closure_cell_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::OneClosureCellMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_one_pointer_filler_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::OnePointerFillerMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_optimized_out(this: *mut Self, value: Tagged<OptimizedOut>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::OptimizedOut) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_ordered_hash_map_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::OrderedHashMapMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_ordered_hash_set_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::OrderedHashSetMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_ordered_name_dictionary_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::OrderedNameDictionaryMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_preallocated_number_string_table(this: *mut Self, value: Tagged<FixedArray>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::PreallocatedNumberStringTable) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_preparse_data_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::PreparseDataMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_all_resolve_element_closure_shared_fun(
        this: *mut Self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::PromiseAllResolveElementClosureSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_all_settled_reject_element_closure_shared_fun(
        this: *mut Self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::PromiseAllSettledRejectElementClosureSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_all_settled_resolve_element_closure_shared_fun(
        this: *mut Self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::PromiseAllSettledResolveElementClosureSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_any_reject_element_closure_shared_fun(
        this: *mut Self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::PromiseAnyRejectElementClosureSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_capability_default_reject_shared_fun(this: *mut Self, value: Tagged<SharedFunctionInfo>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::PromiseCapabilityDefaultRejectSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_capability_default_resolve_shared_fun(
        this: *mut Self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::PromiseCapabilityDefaultResolveSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_catch_finally_shared_fun(this: *mut Self, value: Tagged<SharedFunctionInfo>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::PromiseCatchFinallySharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_get_capabilities_executor_shared_fun(this: *mut Self, value: Tagged<SharedFunctionInfo>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::PromiseGetCapabilitiesExecutorSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_hole_value(this: *mut Self, value: Tagged<PromiseHole>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::PromiseHoleValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_hook_protector(this: *mut Self, value: Tagged<PropertyCell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::PromiseHookProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_resolve_protector(this: *mut Self, value: Tagged<PropertyCell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::PromiseResolveProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_species_protector(this: *mut Self, value: Tagged<PropertyCell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::PromiseSpeciesProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_then_finally_shared_fun(this: *mut Self, value: Tagged<SharedFunctionInfo>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::PromiseThenFinallySharedFun) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_then_protector(this: *mut Self, value: Tagged<PropertyCell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::PromiseThenProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_thrower_finally_shared_fun(this: *mut Self, value: Tagged<SharedFunctionInfo>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::PromiseThrowerFinallySharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_value_thunk_finally_shared_fun(this: *mut Self, value: Tagged<SharedFunctionInfo>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::PromiseValueThunkFinallySharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_property_array_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::PropertyArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_property_cell_hole_value(this: *mut Self, value: Tagged<PropertyCellHole>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::PropertyCellHoleValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_protected_fixed_array_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ProtectedFixedArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_protected_weak_fixed_array_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ProtectedWeakFixedArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_proxy_revoke_shared_fun(this: *mut Self, value: Tagged<SharedFunctionInfo>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ProxyRevokeSharedFun) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_public_symbol_table(this: *mut Self, value: Tagged<RegisteredSymbolTable>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::PublicSymbolTable) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_regexp_data_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::RegExpDataMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_regexp_match_global_atom_cache(this: *mut Self, value: Tagged<FixedArray>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::RegExpMatchGlobalAtomCache) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_regexp_match_info_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::RegExpMatchInfoMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_regexp_multiple_cache(this: *mut Self, value: Tagged<FixedArray>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::RegExpMultipleCache) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_regexp_species_protector(this: *mut Self, value: Tagged<PropertyCell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::RegExpSpeciesProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_regexp_split_cache(this: *mut Self, value: Tagged<FixedArray>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::RegExpSplitCache) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_registered_symbol_table_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::RegisteredSymbolTableMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_scope_info_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ScopeInfoMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_script_context_table_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ScriptContextTableMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_script_list(this: *mut Self, value: Tagged<WeakArrayList>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ScriptList) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_self_reference_marker(this: *mut Self, value: Tagged<SelfReferenceMarker>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::SelfReferenceMarker) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_serialized_global_proxy_sizes(this: *mut Self, value: Tagged<FixedArray>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::SerializedGlobalProxySizes) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_serialized_objects(this: *mut Self, value: TaggedHeapObject) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::SerializedObjects) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_set_iterator_protector(this: *mut Self, value: Tagged<PropertyCell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::SetIteratorProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_shadow_realm_import_value_fulfilled_shared_fun(
        this: *mut Self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ShadowRealmImportValueFulfilledSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_shadow_realm_scope_info(this: *mut Self, value: Tagged<ScopeInfo>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ShadowRealmScopeInfo) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_shared_function_info_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::SharedFunctionInfoMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_shared_function_info_wrapper_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::SharedFunctionInfoWrapperMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_shared_wasm_memories(this: *mut Self, value: Tagged<WeakArrayList>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::SharedWasmMemories) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_simple_name_dictionary_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::SimpleNameDictionaryMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_simple_number_dictionary_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::SimpleNumberDictionaryMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_sloppy_arguments_elements_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::SloppyArgumentsElementsMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_small_ordered_hash_map_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::SmallOrderedHashMapMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_small_ordered_hash_set_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::SmallOrderedHashSetMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_small_ordered_name_dictionary_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::SmallOrderedNameDictionaryMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_smi_max_value_plus_one(this: *mut Self, value: Tagged<HeapNumber>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::SmiMaxValuePlusOne) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_smi_min_value(this: *mut Self, value: Tagged<HeapNumber>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::SmiMinValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_smi_string_cache(this: *mut Self, value: Tagged<number_string_cache::SmiStringCache>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::SmiStringCache) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_sort_state_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::SortStateMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_source_text_module_execute_async_module_fulfilled_sfi(
        this: *mut Self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::SourceTextModuleExecuteAsyncModuleFulfilledSFI) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_source_text_module_execute_async_module_rejected_sfi(
        this: *mut Self,
        value: Tagged<SharedFunctionInfo>,
    ) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::SourceTextModuleExecuteAsyncModuleRejectedSFI) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_source_text_module_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::SourceTextModuleMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_stale_register(this: *mut Self, value: Tagged<StaleRegister>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::StaleRegister) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_string_iterator_protector(this: *mut Self, value: Tagged<PropertyCell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::StringIteratorProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_string_length_protector(this: *mut Self, value: Tagged<PropertyCell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::StringLengthProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_string_split_cache(this: *mut Self, value: Tagged<FixedArray>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::StringSplitCache) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_string_wrapper_to_primitive_protector(this: *mut Self, value: Tagged<PropertyCell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::StringWrapperToPrimitiveProtector) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_swiss_name_dictionary_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::SwissNameDictionaryMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_symbol_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::SymbolMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_synthetic_module_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::SyntheticModuleMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_tdz_hole_value(this: *mut Self, value: Tagged<TdzHole>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::TdzHoleValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_termination_exception(this: *mut Self, value: Tagged<TerminationException>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::TerminationException) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_the_hole_value(this: *mut Self, value: Tagged<TheHole>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::TheHoleValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_transition_array_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::TransitionArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_true_value(this: *mut Self, value: Tagged<True>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::TrueValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_trusted_byte_array_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::TrustedByteArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_trusted_fixed_array_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::TrustedFixedArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_trusted_foreign_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::TrustedForeignMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_trusted_weak_fixed_array_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::TrustedWeakFixedArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turbofan_bitset_type_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::TurbofanBitsetTypeMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turbofan_heap_constant_type_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::TurbofanHeapConstantTypeMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turbofan_other_number_constant_type_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::TurbofanOtherNumberConstantTypeMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turbofan_range_type_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::TurbofanRangeTypeMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turbofan_union_type_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::TurbofanUnionTypeMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turboshaft_float64range_type_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::TurboshaftFloat64RangeTypeMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turboshaft_float64set_type_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::TurboshaftFloat64SetTypeMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turboshaft_word32range_type_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::TurboshaftWord32RangeTypeMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turboshaft_word32set_type_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::TurboshaftWord32SetTypeMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turboshaft_word64range_type_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::TurboshaftWord64RangeTypeMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turboshaft_word64set_type_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::TurboshaftWord64SetTypeMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_two_pointer_filler_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::TwoPointerFillerMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_typed_array_species_protector(this: *mut Self, value: Tagged<PropertyCell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::TypedArraySpeciesProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_uncompiled_data_with_preparse_data_and_job_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::UncompiledDataWithPreparseDataAndJobMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_uncompiled_data_with_preparse_data_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::UncompiledDataWithPreparseDataMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_uncompiled_data_without_preparse_data_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::UncompiledDataWithoutPreparseDataMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_uncompiled_data_without_preparse_data_with_job_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::UncompiledDataWithoutPreparseDataWithJobMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_undefined_context_cell(this: *mut Self, value: Tagged<ContextCell>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::UndefinedContextCell) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_undefined_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::UndefinedMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_undefined_nan_value(this: *mut Self, value: Tagged<HeapNumber>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::UndefinedNanValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_undefined_value(this: *mut Self, value: Tagged<Undefined>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::UndefinedValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_uninitialized_heap_number_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::UninitializedHeapNumberMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_uninitialized_value(this: *mut Self, value: Tagged<UninitializedHole>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::UninitializedValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_canonical_rtts(this: *mut Self, value: Tagged<WeakFixedArray>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WasmCanonicalRtts) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_capi_function_data_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WasmCapiFunctionDataMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_continuation_object_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WasmContinuationObjectMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_dispatch_table_for_imports_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WasmDispatchTableForImportsMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_dispatch_table_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WasmDispatchTableMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_exported_function_data_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WasmExportedFunctionDataMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_fast_api_call_data_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WasmFastApiCallDataMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_func_ref_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WasmFuncRefMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_import_data_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WasmImportDataMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_internal_function_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WasmInternalFunctionMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_null(this: *mut Self, value: Tagged<WasmNull>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WasmNull) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_null_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WasmNullMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_resume_data_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WasmResumeDataMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_shared_canonical_rtts(this: *mut Self, value: Tagged<WeakFixedArray>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WasmSharedCanonicalRtts) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_stack_object_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WasmStackObjectMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_string_view_iter_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WasmStringViewIterMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_suspender_object_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WasmSuspenderObjectMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_trusted_instance_data_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WasmTrustedInstanceDataMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_type_info_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WasmTypeInfoMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_weak_array_list_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WeakArrayListMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_weak_cell_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WeakCellMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_weak_fixed_array_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WeakFixedArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_weak_homomorphic_fixed_array_map(this: *mut Self, value: Tagged<Map>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WeakHomomorphicFixedArrayMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_weak_refs_keep_during_job(this: *mut Self, value: TaggedHeapObject) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WeakRefsKeepDuringJob) = value.base.ptr();
    }

    #[inline(always)]
    pub unsafe fn set_root_materialized_objects(this: *mut Self, objects: Tagged<FixedArray>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::MaterializedObjects) = objects.base.base.ptr();
    }

    #[inline(always)]
    pub unsafe fn set_root_script_list(this: *mut Self, value: TaggedObject) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ScriptList) = value.base.ptr();
    }

    #[inline(always)]
    pub unsafe fn set_message_listeners_2(this: *mut Self, value: Tagged<ArrayList>) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::MessageListeners) = value.base.base.ptr();
    }

    #[inline(always)]
    pub unsafe fn set_functions_marked_for_manual_optimization_2(this: *mut Self, hash_table: TaggedObject) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionsMarkedForManualOptimization) =
            hash_table.base.ptr();
    }

    #[inline(always)]
    pub unsafe fn set_functions_marked_for_disabled_eager_inlining_2(this: *mut Self, hash_table: TaggedObject) {
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionsMarkedForDisabledEagerInlining) =
            hash_table.base.ptr();
    }

    #[inline(always)]
    pub unsafe fn set_smi_string_cache_2(this: *mut Self, cache: Tagged<number_string_cache::SmiStringCache>) {
        Self::set_smi_string_cache(this, cache);
    }

    #[inline(always)]
    pub unsafe fn set_double_string_cache_2(this: *mut Self, cache: Tagged<number_string_cache::DoubleStringCache>) {
        Self::set_double_string_cache(this, cache);
    }

    #[inline(always)]
    pub unsafe fn set_cached_bigint_divisor_bigint(this: *mut Self, divisor: Tagged<BigInt>) {
        Self::set_cached_bigint_divisor(this, TaggedObject::from_tagged_impl(divisor.base.base));
    }

    #[inline(always)]
    pub unsafe fn set_next_cached_bigint_divisor_bigint(this: *mut Self, divisor: Tagged<BigInt>) {
        Self::set_next_cached_bigint_divisor(this, TaggedObject::from_tagged_impl(divisor.base.base));
    }

    #[inline(always)]
    pub unsafe fn set_regexp_split_cache_2(this: *mut Self, cache: Tagged<FixedArray>) {
        Self::set_regexp_split_cache(this, cache);
    }

    #[inline(always)]
    pub unsafe fn set_wasm_canonical_rtts_2(this: *mut Self, rtts: Tagged<WeakFixedArray>) {
        Self::set_wasm_canonical_rtts(this, rtts);
    }

    #[inline(always)]
    pub unsafe fn set_wasm_shared_canonical_rtts_2(this: *mut Self, rtts: Tagged<WeakFixedArray>) {
        Self::set_wasm_shared_canonical_rtts(this, rtts);
    }

    #[inline(always)]
    pub unsafe fn set_js_to_wasm_wrappers_2(this: *mut Self, js_to_wasm_wrappers: Tagged<ProtectedWeakFixedArray>) {
        Self::set_js_to_wasm_wrappers(this, js_to_wasm_wrappers);
    }

    #[inline]
    pub unsafe fn paged_space(this: *const Self, index: i32) -> *mut PagedSpace {
        (*(&raw const (*this).space as *const UniquePtrSpace).offset(index as isize)).get() as *mut PagedSpace
    }

    #[inline]
    pub unsafe fn space(this: *const Self, index: i32) -> *mut Space {
        (*(&raw const (*this).space as *const UniquePtrSpace).offset(index as isize)).get()
    }

    #[inline]
    pub unsafe fn space_allocation_space(this: *const Self, allocation_space: AllocationSpace) -> *mut Space {
        Self::space(this, allocation_space as i32)
    }

    /// The potentially overreserved address space region reserved by the code
    /// range if it exists or empty region otherwise.
    #[inline]
    pub unsafe fn code_region(this: *mut Self) -> *const AddressRegion {
        if !(*this).code_range.is_null() {
            VirtualMemory::region(VirtualMemoryCage::reservation((*this).code_range as *mut VirtualMemoryCage))
        } else {
            EMPTY_REGION_STATIC.p()
        }
    }
}

pub const EMPTY_REGION: AddressRegion = AddressRegion { address: 0, size: 0 };

pub static EMPTY_REGION_STATIC: rt::Const<AddressRegion> = rt::Const::new(EMPTY_REGION);

impl Heap {
    /// The base of the code range if it exists or null address.
    #[inline]
    pub unsafe fn code_range_base(this: *mut Self) -> usize {
        if !(*this).code_range.is_null() {
            VirtualMemoryCage::base((*this).code_range as *const VirtualMemoryCage)
        } else {
            NULL_ADDRESS
        }
    }

    /// Return the maximum size objects can be before having to allocate them as
    /// large objects.
    #[inline]
    pub unsafe fn max_regular_heap_object_size(this: *mut Self, allocation: AllocationType) -> i32 {
        HeapAllocator::max_regular_heap_object_size((*this).heap_allocator, allocation)
    }

    /// Allocate an uninitialized object.  The memory is non-executable if the
    /// hardware and OS allow.  This is the single choke-point for allocations
    /// performed by the runtime and should not be bypassed (to extend this to
    /// inlined allocations, use the Heap::disable_inline_allocation() support).
    #[inline(always)]
    pub unsafe fn allocate_raw(
        this: *mut Self,
        size_in_bytes: i32,
        type_: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
    ) -> AllocationResult {
        HeapAllocator::allocate_raw_allocation_type(
            (*this).heap_allocator,
            size_in_bytes,
            type_,
            origin,
            alignment,
            AllocationHint::new(),
        )
    }

    /// Call allocate_raw_with with RetryOrFail. Matches the method in LocalHeap.
    #[inline]
    pub unsafe fn allocate_raw_or_fail(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
    ) -> usize {
        HeapAllocator::allocate_raw_with::<{ AllocationRetryMode::RetryOrFail as u32 }>(
            (*this).heap_allocator,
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
    pub unsafe fn register_external_string(this: *mut Self, string: Tagged<String>) {
        ExternalStringTable::add_string(&raw mut (*this).external_string_table, string);
    }

    // ===========================================================================
    // Getters for spaces. =======================================================
    // ===========================================================================

    #[inline(always)]
    pub unsafe fn new_space_top(this: *mut Self) -> usize {
        if !(*this).new_space.is_null() || FlagValues::STICKY_MARK_BITS.to_bool() {
            MainAllocator::top(HeapAllocator::new_space_allocator(Self::allocator(this)))
        } else {
            NULL_ADDRESS
        }
    }

    #[inline(always)]
    pub unsafe fn new_space_limit(this: *mut Self) -> usize {
        if !(*this).new_space.is_null() || FlagValues::STICKY_MARK_BITS.to_bool() {
            MainAllocator::limit(HeapAllocator::new_space_allocator(Self::allocator(this)))
        } else {
            NULL_ADDRESS
        }
    }

    // ===========================================================================
    // Methods checking/returning the space of a given object/address. ===========
    // ===========================================================================

    /// Returns whether the object resides in new space.
    #[inline]
    pub unsafe fn in_from_page(object: TaggedObject) -> bool {
        is_heap_object(object)
            && Self::in_from_page_heap_object(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object))
    }

    #[inline]
    pub unsafe fn in_from_page_maybe_object(object: TaggedMaybeObject) -> bool {
        let mut heap_object = TaggedHeapObject::new();
        object.base.get_heap_object_with_result(&raw mut heap_object) && Self::in_from_page_heap_object(heap_object)
    }

    #[inline]
    pub unsafe fn in_from_page_heap_object(heap_object: TaggedHeapObject) -> bool {
        MemoryChunk::is_from_page(MemoryChunk::from_heap_object_heap_object(heap_object))
    }

    #[inline]
    pub unsafe fn in_to_page(object: TaggedMaybeObject) -> bool {
        let mut heap_object = TaggedHeapObject::new();
        object.base.get_heap_object_with_result(&raw mut heap_object) && Self::in_to_page_heap_object(heap_object)
    }

    #[inline]
    pub unsafe fn in_to_page_heap_object(heap_object: TaggedHeapObject) -> bool {
        MemoryChunk::is_to_page(MemoryChunk::from_heap_object_heap_object(heap_object))
    }

    /// Returns whether the object resides in old space.
    #[inline]
    pub unsafe fn in_old_space(this: *mut Self, object: TaggedObject) -> bool {
        PagedSpaceBase::contains((*this).old_space as *const PagedSpaceBase, object)
            && (!FlagValues::STICKY_MARK_BITS.to_bool() || !HeapLayout::in_young_generation(object))
    }

    #[inline]
    pub unsafe fn from_writable_heap_object(obj: TaggedHeapObject) -> *mut Self {
        // TODO(leszeks): It's probably not right to use the current Isolate to infer
        // the current heap from an object, rather than reading the heap from the
        // current isolate directly.
        let chunk = BasePage::from_heap_object_isolate(Isolate::Current(), obj);
        // RO_SPACE can be shared between heaps, so we can't use RO_SPACE objects to
        // find a heap. The exception is when the ReadOnlySpace is writeable, during
        // bootstrapping, so explicitly allow this case.
        let heap = BasePage::heap(chunk);
        heap
    }

    /// Copy block of memory from src to dst. Size of block should be aligned
    /// by tagged size.
    #[inline]
    pub unsafe fn copy_block(dst: usize, src: usize, mut byte_size: StrongAlias<HeapObjectSizeTag, u32>) {
        copy_tagged(dst, src, *StrongAlias::<HeapObjectSizeTag, u32>::value(&raw mut byte_size) / TAGGED_SIZE as u32);
    }

    /// Helper for is_pending_allocation.
    #[inline]
    pub unsafe fn is_pending_allocation_internal(this: *mut Self, object: TaggedHeapObject) -> bool {
        let chunk = MemoryChunk::from_heap_object_heap_object(object);
        if MemoryChunk::in_read_only_space(chunk) {
            return false;
        }
        Self::is_pending_allocation_slow(this, object, chunk)
    }

    /// Check if the given object was recently allocated and its fields may appear
    /// as uninitialized to background threads.
    /// This predicate may be invoked from a background thread.
    #[inline]
    pub unsafe fn is_pending_allocation(this: *mut Self, object: TaggedHeapObject) -> bool {
        let result = Self::is_pending_allocation_internal(this, object);
        if (*V8_FLAGS.p()).trace_pending_allocations.to_bool() && result {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl::<StdoutStream, 2>(
                    shl_3::<StdoutStream, Option<unsafe fn(*mut ios_base) -> *mut ios_base>>(
                        shl_3::<StdoutStream, usize>(
                            shl::<StdoutStream, 3>(
                                shl_3::<StdoutStream, Option<unsafe fn(*mut ios_base) -> *mut ios_base>>(
                                    shl::<StdoutStream, 21>(t.live(), rt::literal(b"Pending allocation: \0")),
                                    Some(hex),
                                ),
                                rt::literal(b"0x\0"),
                            ),
                            object.base.ptr(),
                        ),
                        Some(dec),
                    ),
                    rt::literal(b"\n\0"),
                );
            }
        }
        result
    }

    #[inline]
    pub unsafe fn is_pending_allocation_object(this: *mut Self, object: TaggedObject) -> bool {
        is_heap_object(object)
            && Self::is_pending_allocation(this, cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object))
    }
}

impl ExternalStringTable {
    /// Registers an external string.
    #[inline]
    pub unsafe fn add_string(this: *mut Self, string: Tagged<String>) {
        rt::scoped!(OptionalMutexGuard, guard = OptionalMutexGuard::new());
        // With --shared-string-table client isolates may insert into the main
        // isolate's table concurrently.
        if FlagValues::SHARED_STRING_TABLE.to_bool() && Isolate::is_shared_space_isolate(Heap::isolate((*this).heap)) {
            OptionalMutexGuard::emplace::<Mutex>(&raw mut guard, &mut &raw mut (*this).mutex);
        }
        VectorTaggedImpl::push_back(&raw mut (*this).old_strings, string.base.base);
        (*this).bytes = (*this).bytes.wrapping_add(String::length(string.arrow()) as usize);
    }
}

impl Heap {
    /// Converts the given boolean condition to JavaScript boolean value.
    #[inline]
    pub unsafe fn to_boolean(this: *mut Self, condition: bool) -> Tagged<Boolean> {
        let roots = ReadOnlyRoots::from_heap(this);
        <Tagged<Boolean>>::from_tagged_read_only(roots.boolean_value(condition))
    }

    #[inline]
    pub unsafe fn get_next_template_serial_number(this: *mut Self) -> u32 {
        let mut next_serial_number = Self::next_template_serial_number(this).value() as u32;
        if next_serial_number < Smi::MAX_VALUE as u32 {
            next_serial_number += 1;
        } else {
            // In case of overflow, restart from a range where it's ok for serial
            // numbers to be non-unique.
            next_serial_number = TemplateInfo::FIRST_NON_UNIQUE_SERIAL_NUMBER as u32;
        }
        Self::set_next_template_serial_number(this, Smi::from_int(next_serial_number as i32));
        next_serial_number
    }
}

impl AlwaysAllocateScope {
    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        let this = Self { heap };
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*this.heap).always_allocate_scope_count.base, 0);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AtomicBaseTrue::<usize>::post_dec(&raw mut (*(*this).heap).always_allocate_scope_count.base, 0);
    }
}

impl AlwaysAllocateScopeForTesting {
    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self { Self { scope: AlwaysAllocateScope::new(heap) } }
}

impl Heap {
    #[inline]
    pub unsafe fn paged_new_space(this: *const Self) -> *mut PagedNewSpace {
        PagedNewSpace::from(Self::new_space(this))
    }

    #[inline]
    pub unsafe fn semi_space_new_space(this: *const Self) -> *mut SemiSpaceNewSpace {
        SemiSpaceNewSpace::from(Self::new_space(this))
    }

    #[inline]
    pub unsafe fn sticky_space(this: *const Self) -> *mut StickySpace { StickySpace::from(Self::old_space(this)) }
}

impl IgnoreLocalGCRequests {
    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        let this = Self { heap };
        (*this.heap).ignore_local_gc_requests_depth = (*this.heap).ignore_local_gc_requests_depth.wrapping_add(1);
        this
    }
}

impl New<*mut Heap, false, (), (), (), false> for IgnoreLocalGCRequests {
    #[inline(always)]
    unsafe fn new(heap: *mut Heap) -> Self { IgnoreLocalGCRequests::new(heap) }
}

impl IgnoreLocalGCRequests {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*(*this).heap).ignore_local_gc_requests_depth = (*(*this).heap).ignore_local_gc_requests_depth.wrapping_sub(1);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for IgnoreLocalGCRequests {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { IgnoreLocalGCRequests::destroy(this) }
}

// Has to be the last include (doesn't have include guards):

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTrackerForDebugging {
    pub base: HeapObjectAllocationTracker,
    pub heap: *mut Heap,
    /// Count of all allocations performed through C++ bottlenecks. This needs to
    /// be atomic as objects are moved in parallel in the GC which counts as
    /// allocations.
    pub allocations_count: AtomicUsize,
    /// Running hash over allocations performed.
    pub raw_allocations_hash: RunningStringHasher,
}

impl AllocationTrackerForDebugging {
    #[inline]
    pub unsafe fn is_needed() -> bool {
        FlagValues::VERIFY_PREDICTABLE.to_bool()
            || (*V8_FLAGS.p()).fuzzer_gc_analysis.to_bool()
            || (*V8_FLAGS.p()).trace_allocation_stack_interval.to_i32() > 0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        *(this as *mut HeapObjectAllocationTracker) = HeapObjectAllocationTracker::new();
        (*this).base.vptr = &raw const ALLOCATION_TRACKER_FOR_DEBUGGING_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
        (*this).allocations_count = AtomicUsize::from_d(0);
        (*this).raw_allocations_hash = RunningStringHasher::new(0);
        check!(Self::is_needed(), c"IsNeeded()");
        Heap::add_heap_object_allocation_tracker((*this).heap, this as *mut HeapObjectAllocationTracker);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Heap::remove_heap_object_allocation_tracker((*this).heap, this as *mut HeapObjectAllocationTracker);
        if FlagValues::VERIFY_PREDICTABLE.to_bool() || (*V8_FLAGS.p()).fuzzer_gc_analysis.to_bool() {
            Self::print_allocations_hash(this);
        }
        HeapObjectAllocationTracker::destroy(this as *mut HeapObjectAllocationTracker);
    }

    #[inline]
    pub unsafe fn allocation_event(this: *mut Self, addr: usize, size: i32) {
        if FlagValues::VERIFY_PREDICTABLE.to_bool() {
            AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).allocations_count.base, 1, MEMORY_ORDER_RELAXED);
            // Advance synthetic time by making a time request.
            Heap::monotonically_increasing_time_in_ms((*this).heap);
            Self::update_allocations_hash(this, HeapObject::from_address(addr));
            Self::update_allocations_hash_u32(this, size as u32);
            if rt::rem(
                AtomicBaseUsize::to_usize(&raw const (*this).allocations_count.base.base),
                FlagValues::DUMP_ALLOCATIONS_DIGEST_AT_ALLOC.to_i32() as usize,
            ) == 0
            {
                Self::print_allocations_hash(this);
            }
        } else if (*V8_FLAGS.p()).fuzzer_gc_analysis.to_bool() {
            AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).allocations_count.base, 1, MEMORY_ORDER_RELAXED);
        } else if (*V8_FLAGS.p()).trace_allocation_stack_interval.to_i32() > 0 {
            AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).allocations_count.base, 1, MEMORY_ORDER_RELAXED);
            if rt::rem(
                AtomicBaseUsize::to_usize(&raw const (*this).allocations_count.base.base),
                (*V8_FLAGS.p()).trace_allocation_stack_interval.to_i32() as usize,
            ) == 0
            {
                Isolate::print_stack(
                    Heap::isolate((*this).heap),
                    *stdout.p(),
                    PrintStackMode::PrintStackConcise,
                    StrongAlias::<AllowAllocationTag, bool>::from_move(false),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn move_event(this: *mut Self, source: usize, target: usize, size: i32) {
        if FlagValues::VERIFY_PREDICTABLE.to_bool() {
            AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).allocations_count.base, 1, MEMORY_ORDER_RELAXED);
            // Advance synthetic time by making a time request.
            Heap::monotonically_increasing_time_in_ms((*this).heap);
            Self::update_allocations_hash(this, HeapObject::from_address(source));
            Self::update_allocations_hash(this, HeapObject::from_address(target));
            Self::update_allocations_hash_u32(this, size as u32);
            if rt::rem(
                AtomicBaseUsize::to_usize(&raw const (*this).allocations_count.base.base),
                FlagValues::DUMP_ALLOCATIONS_DIGEST_AT_ALLOC.to_i32() as usize,
            ) == 0
            {
                Self::print_allocations_hash(this);
            }
        } else if (*V8_FLAGS.p()).fuzzer_gc_analysis.to_bool() {
            AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).allocations_count.base, 1, MEMORY_ORDER_RELAXED);
        }
    }

    #[inline]
    pub unsafe fn update_object_size_event(this: *mut Self, p1: usize, p2: i32) {}

    #[inline]
    pub unsafe fn update_allocations_hash(this: *mut Self, object: TaggedHeapObject) {
        let object_address = object.address();
        let memory_chunk = MemoryChunk::from_address(object_address);
        let allocation_space = BasePage::owner_identity(sbx_cast_ptr::<BasePage, MutablePage, CastTraitsMutablePage>(
            MemoryChunk::metadata(memory_chunk),
        ) as *const BasePage);
        let value =
            MemoryChunk::offset(memory_chunk, object_address) as u32 | ((allocation_space as u32) << PAGE_SIZE_BITS);
        Self::update_allocations_hash_u32(this, value);
    }

    #[inline]
    pub unsafe fn update_allocations_hash_u32(this: *mut Self, value: u32) {
        let c1 = value as u16;
        let c2 = (value >> 16) as u16;
        RunningStringHasher::add_character(&raw mut (*this).raw_allocations_hash, c1);
        RunningStringHasher::add_character(&raw mut (*this).raw_allocations_hash, c2);
    }

    #[inline]
    pub unsafe fn print_allocations_hash(this: *mut Self) {
        let hash = RunningStringHasher::finalize(&raw mut (*this).raw_allocations_hash);
        print_f(
            c"\n### Allocations = %zu, hash = 0x%08x\n".as_ptr(),
            rt::va!(AtomicBaseUsize::load(&raw const (*this).allocations_count.base.base, MEMORY_ORDER_RELAXED), hash),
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
        type_info: std::ptr::null(),
        slots: AllocationTrackerForDebuggingVtable {
            allocation_event: AllocationTrackerForDebugging::allocation_event,
            move_event: AllocationTrackerForDebugging::move_event,
            update_object_size_event: AllocationTrackerForDebugging::update_object_size_event,
            destroy: AllocationTrackerForDebugging::destroy,
            delete: |p0| unsafe {
                AllocationTrackerForDebugging::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl Construct<Heap> for AllocationTrackerForDebugging {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, heap: *mut Heap) { AllocationTrackerForDebugging::construct(this, heap) }
}

impl Heap {
    // ===========================================================================
    // Deoptimization support API. ===============================================
    // ===========================================================================

    /// Setters for code offsets of well-known deoptimization targets.
    pub unsafe fn set_construct_stub_create_deopt_pc_offset_i32(this: *mut Self, pc_offset: i32) {
        Self::set_construct_stub_create_deopt_pc_offset(this, Smi::from_int(pc_offset));
    }

    pub unsafe fn set_construct_stub_invoke_deopt_pc_offset_i32(this: *mut Self, pc_offset: i32) {
        Self::set_construct_stub_invoke_deopt_pc_offset(this, Smi::from_int(pc_offset));
    }

    pub unsafe fn set_deopt_pc_offset_after_adapt_shadow_stack_i32(this: *mut Self, pc_offset: i32) {
        Self::set_deopt_pc_offset_after_adapt_shadow_stack(this, Smi::from_int(pc_offset));
    }

    pub unsafe fn set_interpreter_entry_return_pc_offset_i32(this: *mut Self, pc_offset: i32) {
        Self::set_interpreter_entry_return_pc_offset(this, Smi::from_int(pc_offset));
    }

    pub unsafe fn set_serialized_objects_2(this: *mut Self, objects: TaggedHeapObject) {
        Self::set_serialized_objects(this, objects);
    }

    pub unsafe fn set_serialized_global_proxy_sizes_2(this: *mut Self, sizes: Tagged<FixedArray>) {
        Self::set_serialized_global_proxy_sizes(this, sizes);
    }

    pub unsafe fn set_basic_block_profiling_data_direct_handle(this: *mut Self, list: DirectHandle<ArrayList>) {
        Self::set_basic_block_profiling_data(this, list.deref());
    }

    pub unsafe fn construct(this: *mut Self) {
        (*this).external_memory_total = AtomicUsize::from_d(0);
        (*this).isolate = Self::isolate(this);
        (*this).heap_allocator = std::ptr::null_mut::<HeapAllocator>();
        (*this).code_range_size = 0;
        (*this).max_semi_space_size = 0;
        (*this).min_semi_space_size = 0;
        (*this).initial_semispace_size = 0;
        (*this).initial_max_old_generation_size_threshold = 0;
        (*this).initial_size_overwritten = false;
        (*this).preconfigured_old_generation_size = false;
        (*this).high_young_generation_survival_rate = false;
        (*this).old_generation_capacity_after_bootstrap = 0;
        (*this).survived_since_last_expansion = 0;
        (*this).always_allocate_scope_count = AtomicUsize::from_d(0);
        (*this).memory_pressure_level =
            atomic::<MemoryPressureLevel, AtomicBaseMemoryPressureLevel>::from_d(MemoryPressureLevel::None);
        (*this).near_heap_limit_callbacks = VectorFnPairAllocator::new();
        (*this).contexts_disposed = 0;
        (*this).new_space = std::ptr::null_mut::<NewSpace>();
        (*this).old_space = std::ptr::null_mut::<OldSpace>();
        (*this).code_space = std::ptr::null_mut::<CodeSpace>();
        (*this).shared_space = std::ptr::null_mut::<SharedSpace>();
        (*this).lo_space = std::ptr::null_mut::<OldLargeObjectSpace>();
        (*this).code_lo_space = std::ptr::null_mut::<CodeLargeObjectSpace>();
        (*this).new_lo_space = std::ptr::null_mut::<NewLargeObjectSpace>();
        (*this).shared_lo_space = std::ptr::null_mut::<SharedLargeObjectSpace>();
        (*this).read_only_space = std::ptr::null_mut::<ReadOnlySpace>();
        (*this).trusted_space = std::ptr::null_mut::<TrustedSpace>();
        (*this).shared_trusted_space = std::ptr::null_mut::<SharedTrustedSpace>();
        (*this).trusted_lo_space = std::ptr::null_mut::<TrustedLargeObjectSpace>();
        (*this).shared_trusted_lo_space = std::ptr::null_mut::<SharedTrustedLargeObjectSpace>();
        (*this).shared_allocation_space = std::ptr::null_mut::<PagedSpace>();
        (*this).shared_lo_allocation_space = std::ptr::null_mut::<OldLargeObjectSpace>();
        (*this).shared_trusted_allocation_space = std::ptr::null_mut::<SharedTrustedSpace>();
        (*this).shared_trusted_lo_allocation_space = std::ptr::null_mut::<SharedTrustedLargeObjectSpace>();
        rt::construct_array(&raw mut (*this).space as *mut UniquePtrSpace, rt::len(&raw const (*this).space), |e_1| {
            *e_1 = UniquePtrSpace::new()
        });
        ExternalPointerTableSpace::construct(&raw mut (*this).young_external_pointer_space);
        ExternalPointerTableSpace::construct(&raw mut (*this).old_external_pointer_space);
        ExternalPointerTableSpace::construct(&raw mut (*this).read_only_external_pointer_space);
        CppHeapPointerTableSpace::construct(&raw mut (*this).cpp_heap_pointer_space);
        ExternalEntityTableSpace::<TrustedPointerTableEntry, 67108864>::construct(
            &raw mut (*this).trusted_pointer_space,
        );
        ExternalEntityTableSpace::<TrustedPointerTableEntry, 67108864>::construct(
            &raw mut (*this).read_only_trusted_pointer_space,
        );
        ExternalEntityTableSpace::<JSDispatchEntry, 536870912>::construct(&raw mut (*this).js_dispatch_table_space);
        ExternalEntityTableSpace::<JSDispatchEntry, 536870912>::construct(
            &raw mut (*this).read_only_js_dispatch_table_space,
        );
        (*this).main_thread_local_heap = std::ptr::null_mut::<LocalHeap>();
        (*this).gc_state = atomic::<HeapState, AtomicBaseHeapState>::from_d(HeapState::NOT_IN_GC);
        (*this).stress_marking_percentage = 0;
        (*this).stress_scavenge_observer = std::ptr::null_mut::<StressScavengeObserver>();
        (*this).max_marking_limit_reached = atomic_2::<f64>::new(0.0);
        (*this).ms_count = 0;
        (*this).gc_count = INITIAL_GC_EPOCH;
        (*this).consecutive_ineffective_mark_compacts = AtomicI32::from_d(0);
        (*this).mmap_region_base = 0;
        (*this).remembered_unmapped_pages_index = 0;
        (*this).native_contexts_list = AtomicUsize::new();
        (*this).dirty_js_finalization_registries_list = TaggedObject::from_tagged_impl(Smi::zero().base);
        (*this).dirty_js_finalization_registries_list_tail = TaggedObject::from_tagged_impl(Smi::zero().base);
        (*this).gc_prologue_callbacks = GCCallbacks::new();
        (*this).gc_epilogue_callbacks = GCCallbacks::new();
        Mutex::construct(&raw mut (*this).global_gc_roots_providers_mutex);
        <SmallVector<*mut GCRootsProvider, 4>>::construct_5(&raw mut (*this).global_gc_roots_providers);
        <SmallVector<UseCounterFeature, 8>>::construct_3(&raw mut (*this).deferred_counters);
        (*this).promoted_objects_size = 0;
        (*this).promotion_ratio = 0.0;
        (*this).promotion_rate = 0.0;
        (*this).new_space_surviving_object_size = 0;
        (*this).previous_new_space_surviving_object_size = 0;
        (*this).new_space_surviving_rate = 0.0;
        (*this).nodes_died_in_new_space = 0;
        (*this).nodes_copied_in_new_space = 0;
        (*this).nodes_promoted = 0;
        (*this).total_gc_time_ms = TimeDelta::new();
        (*this).last_gc_time = 0.0;
        (*this).tracer = UniquePtrGCTracer::new();
        (*this).sweeper = UniquePtrSweeper::new();
        (*this).mark_compact_collector = UniquePtrMarkCompactCollector::new();
        (*this).minor_mark_sweep_collector = UniquePtrMinorMarkSweepCollector::new();
        (*this).scavenger_collector = UniquePtrScavengerCollector::new();
        (*this).array_buffer_sweeper = UniquePtrArrayBufferSweeper::new();
        (*this).memory_allocator = UniquePtrMemoryAllocator::new();
        (*this).limits = UniquePtrHeapLimits::new();
        (*this).incremental_marking = UniquePtrIncrementalMarking::new();
        (*this).concurrent_marking = UniquePtrConcurrentMarking::new();
        (*this).memory_measurement = UniquePtrMemoryMeasurement::new();
        (*this).memory_reducer = UniquePtrMemoryReducerBase::new();
        (*this).live_object_stats = UniquePtrObjectStats::new();
        (*this).dead_object_stats = UniquePtrObjectStats::new();
        (*this).minor_gc_job = UniquePtrMinorGCJob::new();
        (*this).stress_concurrent_allocation_observer = UniquePtrAllocationObserver::new();
        (*this).allocation_tracker_for_debugging = UniquePtrAllocationTrackerForDebugging::new();
        (*this).ephemeron_remembered_set = UniquePtrEphemeronRememberedSet::new();
        (*this).heap_profiler = UniquePtrHeapProfiler::new();
        (*this).task_runner = <shared_ptr<TaskRunner>>::new();
        (*this).young_pending_allocations = UniquePtrYoungPendingAllocations::new();
        (*this).code_range = std::ptr::null_mut::<CodeRange>();
        (*this).owning_cpp_heap = UniquePtrCppHeap_2::new();
        (*this).cpp_heap = std::ptr::null_mut::<CppHeap>();
        (*this).embedder_roots_handler = std::ptr::null_mut::<EmbedderRootsHandler>();
        (*this).embedder_stack_state = EmbedderStackState::MayContainHeapPointers;
        (*this).embedder_stack_state_origin = optional::<EmbedderStackStateOrigin>::new_embedder_stack_state_origin();
        (*this).stack_start_marker = std::ptr::null::<rt::c_void>();
        (*this).strong_roots_head = std::ptr::null_mut::<StrongRootsEntry>();
        Mutex::construct(&raw mut (*this).strong_roots_mutex);
        Mutex::construct(&raw mut (*this).heap_expansion_mutex);
        (*this).need_to_remove_stress_concurrent_allocation_observer = false;
        (*this).new_space_allocation_counter = 0;
        (*this).old_generation_allocation_counter_at_last_gc = 0;
        (*this).external_allocation_counter_at_last_gc = 0;
        (*this).ring_buffer_full = false;
        (*this).ring_buffer_end = 0;
        (*this).configured = false;
        (*this).current_gc_flags = <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::NoFlags);
        (*this).current_gc_callback_flags = NO_GC_CALLBACK_FLAGS;
        (*this).safepoint = make_unique_4::<Self, IsolateSafepoint>(this);
        (*this).is_current_gc_forced = false;
        (*this).is_current_gc_for_heap_profiler = false;
        (*this).current_or_last_garbage_collector = GarbageCollector::SCAVENGER;
        ExternalStringTable::construct(&raw mut (*this).external_string_table, this);
        (*this).allocation_type_for_in_place_internalizable_strings =
            if FlagValues::SHARED_STRING_TABLE.to_bool() { AllocationType::SharedOld } else { AllocationType::Old };
        (*this).collection_barrier = UniquePtrCollectionBarrier::new();
        (*this).ignore_local_gc_requests_depth = 0;
        (*this).gc_callbacks_depth = 0;
        (*this).deserialization_complete = false;
        (*this).inline_allocation_enabled = true;
        (*this).pause_allocation_observers_depth = 0;
        (*this).force_oom = false;
        (*this).force_gc_on_next_allocation = false;
        (*this).delay_sweeper_tasks_for_testing = false;
        (*this).dispatch_table_allocations = 0;
        (*this).dispatch_table_gc_interval = (*V8_FLAGS.p()).dispatch_table_gc_interval.to_i32();
        (*this).allocation_trackers = VectorHeapObjectAllocationTracker::new();
        (*this).is_finalization_registry_cleanup_task_posted = false;
        (*this).marking_state = MarkingState::new((*this).isolate);
        (*this).non_atomic_marking_state = NonAtomicMarkingState::new((*this).isolate);
        (*this).resize_new_space_mode = ResizeNewSpaceMode::None;
        (*this).mb = UniquePtrMemoryBalancer::new();
        (*this).tracing_track = make_unique::<NamedTrack>(NamedTrack::disable_sibling_merge(
            &mut NamedTrack::from_pointer(c"v8::Heap".as_ptr(), this as *const rt::c_void),
        ));
        GCHintState::construct(
            &raw mut (*this).loading_state,
            Self::MAX_LOAD_TIME_MS as f64,
            c"Loading".as_ptr(),
            c"IsLoading".as_ptr(),
            (*this).tracing_track.deref(),
        );
        GCHintState::construct(
            &raw mut (*this).input_handling_state,
            Self::MAX_INPUT_HANDLING_TIME_MS as f64,
            c"InputHandling".as_ptr(),
            c"IsInputHandling".as_ptr(),
            (*this).tracing_track.deref(),
        );
        (*this).selective_stack_scan_start_address = optional::<*const rt::c_void>::new_3();
        (*this).total_allocated_bytes = AtomicUsize::from_d(0);
        let object = TraceEventHelper::get_tracing_controller();
        (*this).gc_tracing_category_enabled = ((**(object as *const *const TracingControllerVtable))
            .get_category_group_enabled)(
            object, c"disabled-by-default-v8.gc".as_ptr()
        );
        let object_2 = TraceEventHelper::get_tracing_controller();
        (*this).gc_extra_tracing_category_enabled = ((**(object_2 as *const *const TracingControllerVtable))
            .get_category_group_enabled)(
            object_2, c"disabled-by-default-v8.gc_extra".as_ptr()
        );
        (*this).notify_context_disposed_counter = 1;
        Self::set_native_contexts_list(this, TaggedObject::from_tagged_impl(Smi::zero().base));
        // Put a dummy entry in the remembered pages so we can find the list the
        // minidump even if there are no real unmapped pages.
        Self::remember_unmapped_page(this, NULL_ADDRESS, false);
    }

    pub unsafe fn destroy(this: *mut Self) {
        GCHintState::destroy(&raw mut (*this).input_handling_state);
        GCHintState::destroy(&raw mut (*this).loading_state);
        UniquePtrNamedTrack::destroy_3(&raw mut (*this).tracing_track);
        UniquePtrMemoryBalancer::destroy_3(&raw mut (*this).mb);
        VectorHeapObjectAllocationTracker::destroy(&raw mut (*this).allocation_trackers);
        UniquePtrCollectionBarrier::destroy_2::<()>(&raw mut (*this).collection_barrier);
        ExternalStringTable::destroy(&raw mut (*this).external_string_table);
        UniquePtrIsolateSafepoint::destroy_2::<()>(&raw mut (*this).safepoint);
        Mutex::destroy(&raw mut (*this).heap_expansion_mutex);
        Mutex::destroy(&raw mut (*this).strong_roots_mutex);
        UniquePtrCppHeap_2::destroy::<(), (), ()>(&raw mut (*this).owning_cpp_heap);
        UniquePtrYoungPendingAllocations::destroy_2::<()>(&raw mut (*this).young_pending_allocations);
        <shared_ptr<TaskRunner>>::destroy(&raw mut (*this).task_runner);
        UniquePtrHeapProfiler::destroy::<(), (), ()>(&raw mut (*this).heap_profiler);
        UniquePtrEphemeronRememberedSet::destroy_2::<()>(&raw mut (*this).ephemeron_remembered_set);
        UniquePtrAllocationTrackerForDebugging::destroy::<(), (), ()>(
            &raw mut (*this).allocation_tracker_for_debugging,
        );
        UniquePtrAllocationObserver::destroy::<(), (), ()>(&raw mut (*this).stress_concurrent_allocation_observer);
        UniquePtrMinorGCJob::destroy_2::<()>(&raw mut (*this).minor_gc_job);
        UniquePtrObjectStats::destroy_2::<()>(&raw mut (*this).dead_object_stats);
        UniquePtrObjectStats::destroy_2::<()>(&raw mut (*this).live_object_stats);
        UniquePtrMemoryReducerBase::destroy::<(), (), ()>(&raw mut (*this).memory_reducer);
        UniquePtrMemoryMeasurement::destroy_2::<()>(&raw mut (*this).memory_measurement);
        UniquePtrConcurrentMarking::destroy_2::<()>(&raw mut (*this).concurrent_marking);
        UniquePtrIncrementalMarking::destroy_2::<()>(&raw mut (*this).incremental_marking);
        UniquePtrHeapLimits::destroy_3(&raw mut (*this).limits);
        UniquePtrMemoryAllocator::destroy_2::<()>(&raw mut (*this).memory_allocator);
        UniquePtrArrayBufferSweeper::destroy_2::<()>(&raw mut (*this).array_buffer_sweeper);
        UniquePtrScavengerCollector::destroy_2::<()>(&raw mut (*this).scavenger_collector);
        UniquePtrMinorMarkSweepCollector::destroy_2::<()>(&raw mut (*this).minor_mark_sweep_collector);
        UniquePtrMarkCompactCollector::destroy_2::<()>(&raw mut (*this).mark_compact_collector);
        UniquePtrSweeper::destroy_2::<()>(&raw mut (*this).sweeper);
        UniquePtrGCTracer::destroy_2::<()>(&raw mut (*this).tracer);
        <SmallVector<UseCounterFeature, 8>>::destroy(&raw mut (*this).deferred_counters);
        <SmallVector<*mut GCRootsProvider, 4>>::destroy(&raw mut (*this).global_gc_roots_providers);
        Mutex::destroy(&raw mut (*this).global_gc_roots_providers_mutex);
        GCCallbacks::destroy(&raw mut (*this).gc_epilogue_callbacks);
        GCCallbacks::destroy(&raw mut (*this).gc_prologue_callbacks);
        ExternalEntityTableSpace::<JSDispatchEntry, 536870912>::destroy(
            &raw mut (*this).read_only_js_dispatch_table_space,
        );
        ExternalEntityTableSpace::<JSDispatchEntry, 536870912>::destroy(&raw mut (*this).js_dispatch_table_space);
        ExternalEntityTableSpace::<TrustedPointerTableEntry, 67108864>::destroy(
            &raw mut (*this).read_only_trusted_pointer_space,
        );
        ExternalEntityTableSpace::<TrustedPointerTableEntry, 67108864>::destroy(&raw mut (*this).trusted_pointer_space);
        CppHeapPointerTableSpace::destroy(&raw mut (*this).cpp_heap_pointer_space);
        ExternalPointerTableSpace::destroy(&raw mut (*this).read_only_external_pointer_space);
        ExternalPointerTableSpace::destroy(&raw mut (*this).old_external_pointer_space);
        ExternalPointerTableSpace::destroy(&raw mut (*this).young_external_pointer_space);
        rt::destroy_array(&raw mut (*this).space as *mut UniquePtrSpace, rt::len(&raw const (*this).space));
        VectorFnPairAllocator::destroy(&raw mut (*this).near_heap_limit_callbacks);
    }

    pub unsafe fn max_reserved(this: *const Self) -> usize {
        let max_new_large_object_space_size = (*this).max_semi_space_size;
        (if (*V8_FLAGS.p()).minor_ms.to_bool() { 1i32 } else { 2i32 } as usize)
            .wrapping_mul((*this).max_semi_space_size)
            .wrapping_add(max_new_large_object_space_size)
            .wrapping_add(HeapLimits::max_old_generation_size(Self::limits(this)))
    }

    pub unsafe fn young_generation_size_from_physical_memory(physical_memory: usize) -> usize {
        // `physical_memory / PHYSICAL_MEMORY_TO_OLD_GENERATION_RATIO` is not the actual
        // heap size, but achieves desires scaling w.r.t. `physical_memory`.
        let target_heap_size = physical_memory / Self::PHYSICAL_MEMORY_TO_OLD_GENERATION_RATIO;
        let capped_heap_size = saturated_cast::<
            usize,
            usize,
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
            *clamp::<usize>(
                &raw const semi_space,
                &((2 * MB) as usize),
                &Self::default_max_semi_space_size(physical_memory),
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
        young_generation_size: *mut usize,
        old_generation_size: *mut usize,
    ) {
        // Initialize values for the case when the given heap size is too small.
        *young_generation_size =
            round_up_usize(Self::young_generation_size_from_heap_size(physical_memory, heap_size), MB as isize);
        if *young_generation_size < heap_size {
            *old_generation_size = heap_size.wrapping_sub(*young_generation_size);
        } else {
            *young_generation_size = 0;
            *old_generation_size = 0;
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

    pub unsafe fn max_old_generation_size(this: *mut Self) -> usize {
        HeapLimits::max_old_generation_size(Self::limits(this))
    }
}

pub unsafe fn number_of_semi_spaces() -> i32 { if (*V8_FLAGS.p()).minor_ms.to_bool() { 1 } else { 2 } }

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
    pub unsafe fn capacity(this: *mut Self) -> usize {
        if !Self::has_been_set_up(this) {
            return 0;
        }
        Self::new_space_capacity(this).wrapping_add(Self::old_generation_capacity(this))
    }

    pub unsafe fn old_generation_capacity(this: *const Self) -> usize {
        if !Self::has_been_set_up(this) {
            return 0;
        }
        let mut spaces = PagedSpaceIterator::new(this);
        let mut total: usize = 0;
        let mut space = PagedSpaceIterator::next(&raw mut spaces);
        while !space.is_null() {
            total = total.wrapping_add(PagedSpaceBase::capacity(space as *const PagedSpaceBase));
            space = PagedSpaceIterator::next(&raw mut spaces);
        }
        if !(*this).shared_lo_space.is_null() {
            total = total
                .wrapping_add(LargeObjectSpace::size_of_objects((*this).shared_lo_space as *const LargeObjectSpace));
        }
        total
            .wrapping_add(LargeObjectSpace::size_of_objects((*this).lo_space as *const LargeObjectSpace))
            .wrapping_add(LargeObjectSpace::size_of_objects((*this).code_lo_space as *const LargeObjectSpace))
            .wrapping_add(LargeObjectSpace::size_of_objects((*this).trusted_lo_space as *const LargeObjectSpace))
    }

    /// Returns the amount of memory currently committed for the old space.
    pub unsafe fn committed_old_generation_memory(this: *mut Self) -> usize {
        if !Self::has_been_set_up(this) {
            return 0;
        }
        let mut spaces = PagedSpaceIterator::new(this);
        let mut total: usize = 0;
        let mut space = PagedSpaceIterator::next(&raw mut spaces);
        while !space.is_null() {
            total = total.wrapping_add(BaseSpace::committed_memory(space as *const BaseSpace));
            space = PagedSpaceIterator::next(&raw mut spaces);
        }
        if !(*this).shared_lo_space.is_null() {
            total = total.wrapping_add(LargeObjectSpace::size((*this).shared_lo_space as *const LargeObjectSpace));
        }
        total
            .wrapping_add(LargeObjectSpace::size((*this).lo_space as *const LargeObjectSpace))
            .wrapping_add(LargeObjectSpace::size((*this).code_lo_space as *const LargeObjectSpace))
            .wrapping_add(LargeObjectSpace::size((*this).trusted_lo_space as *const LargeObjectSpace))
    }

    /// Returns the amount of memory currently committed for the heap.
    pub unsafe fn committed_memory(this: *mut Self) -> usize {
        if !Self::has_been_set_up(this) {
            return 0;
        }
        let new_space_committed: usize = if !(*this).new_space.is_null() {
            ((**((*this).new_space as *const *const BaseSpaceVtable)).committed_memory)(
                (*this).new_space as *const BaseSpace,
            )
        } else {
            0
        };
        let new_lo_space_committed: usize = if !(*this).new_lo_space.is_null() {
            LargeObjectSpace::size((*this).new_lo_space as *const LargeObjectSpace)
        } else {
            0
        };
        new_space_committed
            .wrapping_add(new_lo_space_committed)
            .wrapping_add(Self::committed_old_generation_memory(this))
    }

    /// Returns the amount of physical memory currently committed for the heap.
    pub unsafe fn committed_physical_memory(this: *mut Self) -> usize {
        if !Self::has_been_set_up(this) {
            return 0;
        }
        let mut total: usize = 0;
        {
            rt::object!(it = SpaceIterator::construct(this));
            while SpaceIterator::has_next(it) {
                total = total.wrapping_add({
                    let object = SpaceIterator::next(it) as *const BaseSpace;
                    ((**(object as *const *const BaseSpaceVtable)).committed_physical_memory)(object)
                });
            }
        }
        total
    }

    /// Returns the amount of executable memory currently committed for the heap.
    pub unsafe fn committed_memory_executable(this: *mut Self) -> usize {
        if !Self::has_been_set_up(this) {
            return 0;
        }
        MemoryAllocator::size_executable(Self::memory_allocator(this))
    }

    /// Returns the available bytes in space w/o growing.
    /// Heap doesn't guarantee that it can allocate an object that requires
    /// all available bytes. Check MaxHeapObjectSize() instead.
    pub unsafe fn available(this: *mut Self) -> usize {
        if !Self::has_been_set_up(this) {
            return 0;
        }
        let mut total: usize = 0;
        {
            rt::object!(it = SpaceIterator::construct(this));
            while SpaceIterator::has_next(it) {
                total = total.wrapping_add({
                    let object = SpaceIterator::next(it) as *const Space;
                    ((**(object as *const *const SpaceVtable)).available)(object)
                });
            }
        }
        total = total.wrapping_add(MemoryAllocator::available(Self::memory_allocator(this)));
        total
    }

    pub unsafe fn can_expand_old_generation(this: *const Self, size: usize) -> bool {
        if (*this).force_oom || (*this).force_gc_on_next_allocation {
            return false;
        }
        if Self::old_generation_capacity(this).wrapping_add(size)
            > HeapLimits::max_old_generation_size(Self::limits(this))
        {
            return false;
        }
        // Stay below `max_reserved()` such that it is more likely that committing the
        // second semi space at the beginning of a GC succeeds.
        MemoryAllocator::size(Self::memory_allocator_const(this)).wrapping_add(size) <= Self::max_reserved(this)
    }

    pub unsafe fn is_old_generation_expansion_allowed(
        this: *const Self,
        size: usize,
        expansion_mutex_witness: *const LockGuard<Mutex>,
    ) -> bool {
        Self::old_generation_capacity(this).wrapping_add(size)
            <= HeapLimits::max_old_generation_size(Self::limits(this))
    }

    pub unsafe fn can_promote_young_and_expand_old_generation(this: *const Self, size: usize) -> bool {
        if FlagValues::STICKY_MARK_BITS.to_bool() {
            let new_space_capacity = PagedSpaceBase::capacity(Self::sticky_space(this) as *const PagedSpaceBase)
                .wrapping_sub(StickySpace::young_objects_size(Self::sticky_space(this)));
            let new_lo_space_capacity: usize = if !(*this).new_lo_space.is_null() {
                LargeObjectSpace::size((*this).new_lo_space as *const LargeObjectSpace)
            } else {
                0
            };
            return Self::can_expand_old_generation(
                this,
                size.wrapping_add(new_space_capacity).wrapping_add(new_lo_space_capacity),
            );
        }
        if Self::new_space(this).is_null() {
            return Self::can_expand_old_generation(this, size);
        }
        let object = Self::new_space(this) as *const NewSpace;
        let new_space_capacity: usize = ((**(object as *const *const NewSpaceVtable)).capacity)(object)
            .wrapping_add({
                let object_2 = Self::new_lo_space(this) as *const LargeObjectSpace;
                LargeObjectSpace::size(object_2)
            })
            .wrapping_add(if (*V8_FLAGS.p()).minor_ms.to_bool() {
                0
            } else {
                SemiSpaceNewSpace::quarantined_page_count(Self::semi_space_new_space(this))
                    .wrapping_mul(NormalPage::PAGE_SIZE as usize)
            });
        // Over-estimate the new space size using capacity to allow some slack.
        Self::can_expand_old_generation(this, size.wrapping_add(new_space_capacity))
    }

    /// Returns whether set_up has been called.
    pub unsafe fn has_been_set_up(this: *const Self) -> bool {
        // We will always have an old space when the heap is set up.
        !(*this).old_space.is_null()
    }

    pub unsafe fn should_use_background_threads(this: *const Self) -> bool {
        !(*V8_FLAGS.p()).single_threaded_gc_in_background.to_bool()
            || !Isolate::efficiency_mode_enabled(Self::isolate(this))
    }

    pub unsafe fn should_use_incremental_marking(this: *const Self) -> bool {
        if (*V8_FLAGS.p()).single_threaded_gc_in_background.to_bool()
            && Isolate::efficiency_mode_enabled(Self::isolate(this))
        {
            (*V8_FLAGS.p()).incremental_marking_for_gc_in_background.to_bool()
        } else {
            true
        }
    }

    pub unsafe fn should_optimize_for_battery(this: *const Self) -> bool {
        (*V8_FLAGS.p()).optimize_gc_for_battery.to_bool() || Isolate::battery_saver_mode_enabled(Self::isolate(this))
    }

    /// Checks whether a global GC is necessary
    pub unsafe fn select_garbage_collector(
        this: *const Self,
        space: AllocationSpace,
        gc_reason: GarbageCollectionReason,
        reason: *mut *const i8,
    ) -> GarbageCollector {
        if matches!(gc_reason, GarbageCollectionReason::FinalizeMinorMSForMajorGC) {
            *reason = c"MinorMS finalization for starting major GC".as_ptr();
            return GarbageCollector::MINOR_MARK_SWEEPER;
        }
        if matches!(gc_reason, GarbageCollectionReason::FinalizeConcurrentMinorMS) {
            *reason = c"Concurrent MinorMS needs finalization".as_ptr();
            return GarbageCollector::MINOR_MARK_SWEEPER;
        }
        // Is global GC requested?
        if !matches!(space, AllocationSpace::NEW_SPACE | AllocationSpace::NEW_LO_SPACE) {
            StatsCounter::increment(Counters::gc_compactor_caused_by_request(Isolate::counters((*this).isolate)), 1);
            *reason = c"GC in old space requested".as_ptr();
            return GarbageCollector::MARK_COMPACTOR;
        }
        if (*V8_FLAGS.p()).gc_global.to_bool() || !Self::use_new_space(this) {
            *reason = c"GC in old space forced by flags".as_ptr();
            return GarbageCollector::MARK_COMPACTOR;
        }
        if IncrementalMarking::is_major_marking(Self::incremental_marking(this)) {
            *reason = c"Incremental marking forced finalization".as_ptr();
            return GarbageCollector::MARK_COMPACTOR;
        }
        if !Self::can_promote_young_and_expand_old_generation(this, 0) {
            StatsCounter::increment(
                Counters::gc_compactor_caused_by_oldspace_exhaustion(Isolate::counters((*this).isolate)),
                1,
            );
            *reason = c"scavenge might not succeed".as_ptr();
            return GarbageCollector::MARK_COMPACTOR;
        }
        // Default
        *reason = std::ptr::null::<i8>();
        Self::young_generation_collector()
    }

    pub unsafe fn set_gc_state(this: *mut Self, state: HeapState) {
        AtomicBaseHeapState::store(&raw mut (*this).gc_state.base, state, MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn is_gc_with_main_thread_stack(this: *const Self) -> bool {
        matches!((*this).embedder_stack_state, EmbedderStackState::MayContainHeapPointers)
    }

    pub unsafe fn is_gc_with_stack(this: *const Self) -> bool {
        Self::is_gc_with_main_thread_stack(this) || Stack::has_background_stacks(Self::stack_const(this))
    }

    pub unsafe fn can_shortcut_strings_during_gc(this: *const Self, collector: GarbageCollector) -> bool {
        if !(*V8_FLAGS.p()).shortcut_strings_with_stack.to_bool() && Self::is_gc_with_stack(this) {
            return false;
        }
        match collector {
            GarbageCollector::MINOR_MARK_SWEEPER => {
                if !FlagValues::MINOR_MS_SHORTCUT_STRINGS.to_bool() {
                    return false;
                }
                // Minor MS cannot short cut strings during concurrent marking.
                if IncrementalMarking::is_minor_marking(Self::incremental_marking(this)) {
                    return false;
                }
                // Minor MS uses static roots to check for strings to shortcut.
                if !true {
                    return false;
                }
            }
            GarbageCollector::SCAVENGER => {
                // Scavenger cannot short cut strings during incremental marking.
                if Isolate::has_shared_space(Self::isolate(this))
                    && !Isolate::is_shared_space_isolate(Self::isolate(this))
                    && IncrementalMarking::is_marking(Self::incremental_marking(Isolate::heap(
                        Isolate::shared_space_isolate(Self::isolate(this)),
                    )))
                {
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
    pub unsafe fn print_short_heap_statistics(this: *mut Self) {
        if !(*V8_FLAGS.p()).trace_gc_verbose.to_bool() {
            return;
        }
        print_isolate(
            (*this).isolate as *mut rt::c_void,
            c"Memory allocator,           used: %6zu KB, available:  %7zu KB\n".as_ptr(),
            rt::va!(
                MemoryAllocator::size(Self::memory_allocator(this)) / KB as usize,
                MemoryAllocator::available(Self::memory_allocator(this)) / KB as usize
            ),
        );
        print_isolate(
            (*this).isolate as *mut rt::c_void,
            c"Read-only space,            used: %6zu KB, available:  %7zu KB, committed: %6zu KB\n".as_ptr(),
            rt::va!(
                ReadOnlySpace::size((*this).read_only_space) / KB as usize,
                0usize,
                BaseSpace::committed_memory((*this).read_only_space as *const BaseSpace) / KB as usize
            ),
        );
        print_isolate(
            (*this).isolate as *mut rt::c_void,
            c"New space,                  used: %6zu KB, available:%c %7zu KB, committed: %6zu KB\n".as_ptr(),
            rt::va!(
                Self::new_space_size(this) / KB as usize,
                if (*V8_FLAGS.p()).minor_ms.to_bool() && Self::minor_sweeping_in_progress(this) {
                    b'*' as i8
                } else {
                    b' ' as i8
                } as i32,
                ((**((*this).new_space as *const *const SpaceVtable)).available)((*this).new_space as *const Space)
                    / KB as usize,
                ((**((*this).new_space as *const *const BaseSpaceVtable)).committed_memory)(
                    (*this).new_space as *const BaseSpace
                ) / KB as usize
            ),
        );
        print_isolate(
            (*this).isolate as *mut rt::c_void,
            c"New large object space,     used: %6zu KB, available:  %7zu KB, committed: %6zu KB\n".as_ptr(),
            rt::va!(
                LargeObjectSpace::size_of_objects((*this).new_lo_space as *const LargeObjectSpace) / KB as usize,
                NewLargeObjectSpace::available((*this).new_lo_space) / KB as usize,
                BaseSpace::committed_memory((*this).new_lo_space as *const BaseSpace) / KB as usize
            ),
        );
        print_isolate(
            (*this).isolate as *mut rt::c_void,
            c"Old space,                  used: %6zu KB, available:%c %7zu KB, committed: %6zu KB\n".as_ptr(),
            rt::va!(
                Space::size_of_objects((*this).old_space as *const Space) / KB as usize,
                if Self::major_sweeping_in_progress(this) { b'*' as i8 } else { b' ' as i8 } as i32,
                PagedSpaceBase::available((*this).old_space as *const PagedSpaceBase) / KB as usize,
                BaseSpace::committed_memory((*this).old_space as *const BaseSpace) / KB as usize
            ),
        );
        print_isolate(
            (*this).isolate as *mut rt::c_void,
            c"Code space,                 used: %6zu KB, available:%c %7zu KB, committed: %6zu KB\n".as_ptr(),
            rt::va!(
                Space::size_of_objects((*this).code_space as *const Space) / KB as usize,
                if Self::major_sweeping_in_progress(this) { b'*' as i8 } else { b' ' as i8 } as i32,
                PagedSpaceBase::available((*this).code_space as *const PagedSpaceBase) / KB as usize,
                BaseSpace::committed_memory((*this).code_space as *const BaseSpace) / KB as usize
            ),
        );
        print_isolate(
            (*this).isolate as *mut rt::c_void,
            c"Large object space,         used: %6zu KB, available:  %7zu KB, committed: %6zu KB\n".as_ptr(),
            rt::va!(
                LargeObjectSpace::size_of_objects((*this).lo_space as *const LargeObjectSpace) / KB as usize,
                LargeObjectSpace::available((*this).lo_space as *const LargeObjectSpace) / KB as usize,
                BaseSpace::committed_memory((*this).lo_space as *const BaseSpace) / KB as usize
            ),
        );
        print_isolate(
            (*this).isolate as *mut rt::c_void,
            c"Code large object space,    used: %6zu KB, available:  %7zu KB, committed: %6zu KB\n".as_ptr(),
            rt::va!(
                LargeObjectSpace::size_of_objects((*this).code_lo_space as *const LargeObjectSpace) / KB as usize,
                LargeObjectSpace::available((*this).code_lo_space as *const LargeObjectSpace) / KB as usize,
                BaseSpace::committed_memory((*this).code_lo_space as *const BaseSpace) / KB as usize
            ),
        );
        print_isolate(
            (*this).isolate as *mut rt::c_void,
            c"Trusted space,              used: %6zu KB, available:%c %7zu KB, committed: %6zu KB\n".as_ptr(),
            rt::va!(
                Space::size_of_objects((*this).trusted_space as *const Space) / KB as usize,
                if Self::major_sweeping_in_progress(this) { b'*' as i8 } else { b' ' as i8 } as i32,
                PagedSpaceBase::available((*this).trusted_space as *const PagedSpaceBase) / KB as usize,
                BaseSpace::committed_memory((*this).trusted_space as *const BaseSpace) / KB as usize
            ),
        );
        print_isolate(
            (*this).isolate as *mut rt::c_void,
            c"Trusted large object space, used: %6zu KB, available:  %7zu KB, committed: %6zu KB\n".as_ptr(),
            rt::va!(
                LargeObjectSpace::size_of_objects((*this).trusted_lo_space as *const LargeObjectSpace) / KB as usize,
                LargeObjectSpace::available((*this).trusted_lo_space as *const LargeObjectSpace) / KB as usize,
                BaseSpace::committed_memory((*this).trusted_lo_space as *const BaseSpace) / KB as usize
            ),
        );
        let ro_space = (*this).read_only_space;
        print_isolate(
            (*this).isolate as *mut rt::c_void,
            c"All spaces,                 used: %6zu KB, available:%c %7zu KB, committed: %6zu KB\n".as_ptr(),
            rt::va!(
                Self::size_of_objects(this).wrapping_add(ReadOnlySpace::size(ro_space)) / KB as usize,
                if Self::sweeping_in_progress(this) { b'*' as i8 } else { b' ' as i8 } as i32,
                Self::available(this) / KB as usize,
                Self::committed_memory(this).wrapping_add(BaseSpace::committed_memory(ro_space as *const BaseSpace))
                    / KB as usize
            ),
        );
        let chunks = MemoryAllocator::get_pooled_chunks_count(Self::memory_allocator(this));
        print_isolate(
            (*this).isolate as *mut rt::c_void,
            c"Pool buffering %4zu chunk(s) of committed: %7zu KB\n".as_ptr(),
            rt::va!(chunks, chunks.wrapping_mul(NormalPage::PAGE_SIZE as usize) / KB as usize),
        );
        print_isolate(
            (*this).isolate as *mut rt::c_void,
            c"External memory reported:                  %7ld KB\n".as_ptr(),
            rt::va!(Self::external_memory(this) / KB as usize),
        );
        print_isolate(
            (*this).isolate as *mut rt::c_void,
            c"Backing store memory:                      %7lu KB\n".as_ptr(),
            rt::va!(Self::backing_store_bytes(this) / KB as usize),
        );
        print_isolate(
            (*this).isolate as *mut rt::c_void,
            c"External memory global:                    %7zu KB\n".as_ptr(),
            rt::va!(rt::known((*this).external_memory_callback)() / KB as usize),
        );
        print_isolate(
            (*this).isolate as *mut rt::c_void,
            c"Total time spent in GC:                    %7.1f ms\n".as_ptr(),
            rt::va!(TimeDelta::in_milliseconds_f(&raw const (*this).total_gc_time_ms)),
        );
        if Self::sweeping_in_progress(this) {
            print_isolate(
                (*this).isolate as *mut rt::c_void,
                c"(*) Sweeping is still in progress, making available sizes inaccurate.\n".as_ptr(),
                rt::va!(),
            );
        }
    }

    /// Print statistics of freelists of old_space:
    ///  with v8_flags.trace_gc_freelists: summary of each FreeListCategory.
    ///  with v8_flags.trace_gc_freelists_verbose: also prints the statistics of
    ///  each FreeListCategory of each page.
    pub unsafe fn print_free_lists_stats(this: *mut Self) {
        if (*V8_FLAGS.p()).trace_gc_freelists_verbose.to_bool() {
            print_isolate(
                (*this).isolate as *mut rt::c_void,
                c"Freelists statistics per Page: [category: length || total free bytes]\n".as_ptr(),
                rt::va!(),
            );
        }
        rt::object!(
            categories_lengths = VectorI32Allocator::construct_with_x(FreeList::NUMBER_OF_CATEGORIES as usize, &0)
        );
        rt::object!(
            categories_sums =
                VectorElementOfImplCorpusTypeAllocator::construct_with_x(FreeList::NUMBER_OF_CATEGORIES as usize, &0)
        );
        let mut page_cnt: u32 = 0;
        // This loops computes freelists lengths and sum.
        // If v8_flags.trace_gc_freelists_verbose is enabled, it also prints
        // the stats of each FreeListCategory of each Page.
        let range = Self::old_space(this);
        let mut begin = PagedSpaceBase::begin(range as *mut PagedSpaceBase);
        let end = PagedSpaceBase::end(range as *mut PagedSpaceBase);
        while begin.ne(end) {
            {
                let page = PageIteratorImpl::<NormalPage, *mut NormalPage>::deref(&raw mut begin);
                rt::object!(out_str = basic_ostringstream::construct());
                if (*V8_FLAGS.p()).trace_gc_freelists_verbose.to_bool() {
                    basic_ostream::shl_u32(
                        print___iom_t6(print_str(out_str as *mut basic_ostream, c"Page ".as_ptr()), setw(4)),
                        page_cnt,
                    );
                }
                let mut cat = FIRST_CATEGORY;
                while cat <= FreeList::LAST_CATEGORY {
                    let free_list = NormalPage::free_list_category(page, cat);
                    let length = FreeListCategory::free_list_length(free_list);
                    let sum = FreeListCategory::sum_free_list(free_list);
                    if (*V8_FLAGS.p()).trace_gc_freelists_verbose.to_bool() {
                        print_str(
                            print_str(
                                basic_ostream::shl_usize(
                                    print___iom_t6(
                                        print_str(
                                            basic_ostream::shl_i32(
                                                print___iom_t6(
                                                    print_str(
                                                        basic_ostream::shl_i32(
                                                            print_str(out_str as *mut basic_ostream, c"[".as_ptr()),
                                                            cat,
                                                        ),
                                                        c": ".as_ptr(),
                                                    ),
                                                    setw(4),
                                                ),
                                                length,
                                            ),
                                            c" || ".as_ptr(),
                                        ),
                                        setw(6),
                                    ),
                                    sum,
                                ),
                                c" ]".as_ptr(),
                            ),
                            if cat == FreeList::LAST_CATEGORY { c"\n".as_ptr() } else { c", ".as_ptr() },
                        );
                    }
                    let p = VectorI32Allocator::index(categories_lengths, cat as usize);
                    *p = (*p).wrapping_add(length);
                    let p_2 = VectorElementOfImplCorpusTypeAllocator::index(categories_sums, cat as usize);
                    *p_2 = (*p_2).wrapping_add(sum);
                    cat += 1;
                }
                if (*V8_FLAGS.p()).trace_gc_freelists_verbose.to_bool() {
                    {
                        rt::temp!(t, basic_string<i8>);
                        print_isolate(
                            (*this).isolate as *mut rt::c_void,
                            c"%s".as_ptr(),
                            rt::va!(<basic_string<i8>>::c_str({
                                basic_ostringstream::str(t.p(), out_str);
                                t.live()
                            })),
                        );
                    }
                }
                page_cnt = page_cnt.wrapping_add(1);
            }
            PageIteratorImpl::<NormalPage, *mut NormalPage>::inc(&raw mut begin);
        }
        // Print statistics about old_space (pages, free/wasted/used memory...).
        print_isolate(
            (*this).isolate as *mut rt::c_void,
            c"%d pages. Free space: %.1f MB (waste: %.2f). Usage: %.1f/%.1f (MB) -> %.2f%%.\n".as_ptr(),
            rt::va!(
                page_cnt,
                PagedSpaceBase::available((*this).old_space as *const PagedSpaceBase) as f64 / MB as f64,
                PagedSpaceBase::waste((*this).old_space as *const PagedSpaceBase) as f64 / MB as f64,
                PagedSpaceBase::size((*this).old_space as *const PagedSpaceBase) as f64 / MB as f64,
                PagedSpaceBase::capacity((*this).old_space as *const PagedSpaceBase) as f64 / MB as f64,
                PagedSpaceBase::size((*this).old_space as *const PagedSpaceBase) as f64
                    / PagedSpaceBase::capacity((*this).old_space as *const PagedSpaceBase) as f64
                    * 1e02
            ),
        );
        // Print global statistics of each FreeListCategory (length & sum).
        print_isolate(
            (*this).isolate as *mut rt::c_void,
            c"FreeLists global statistics: [category: length || total free KB]\n".as_ptr(),
            rt::va!(),
        );
        rt::object!(out_str = basic_ostringstream::construct());
        let mut cat = FIRST_CATEGORY;
        while cat <= FreeList::LAST_CATEGORY {
            print_str(
                print_str(
                    basic_ostream::shl_f64(
                        print___iom_t5(
                            basic_ostream::shl_2(
                                print_str(
                                    basic_ostream::shl_i32(
                                        print_str(
                                            basic_ostream::shl_i32(
                                                print_str(out_str as *mut basic_ostream, c"[".as_ptr()),
                                                cat,
                                            ),
                                            c": ".as_ptr(),
                                        ),
                                        *VectorI32Allocator::index(categories_lengths, cat as usize),
                                    ),
                                    c" || ".as_ptr(),
                                ),
                                Some(fixed),
                            ),
                            setprecision_2(2),
                        ),
                        *VectorElementOfImplCorpusTypeAllocator::index(categories_sums, cat as usize) as f64
                            / KB as f64,
                    ),
                    c" KB]".as_ptr(),
                ),
                if cat == FreeList::LAST_CATEGORY { c"\n".as_ptr() } else { c", ".as_ptr() },
            );
            cat += 1;
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_isolate(
                (*this).isolate as *mut rt::c_void,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_ostringstream::str(t.p(), out_str);
                    t.live()
                })),
            );
        }
    }

    /// Dump heap statistics in JSON format.
    pub unsafe fn dump_json_heap_statistics(this: *mut Self, stream: *mut basic_stringstream) {
        rt::local!(stats = HeapStatistics::construct());
        v8_isolate::Isolate::get_heap_statistics(Self::isolate(this) as *mut v8_isolate::Isolate, stats);
        // clang-format off

        let space_statistics = DumpJSONHeapStatisticsClosure { this_: this };
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            print_str(print_str(print_string(print_str(print_string(print_str(print_string(print_str(print_string(print_str(print_string(print_str(print_string(print_str(print_string(print_str(print_string(print_str(print_string(print_str(print_str(print_str(print_str(print_str(basic_ostream::shl_usize(print_str(print_str(print_str(print_str(basic_ostream::shl_usize(print_str(print_str(print_str(print_str(basic_ostream::shl_usize(print_str(print_str(print_str(print_str(basic_ostream::shl_usize(print_str(print_str(print_str(print_str(basic_ostream::shl_usize(print_str(print_str(print_str(print_str(basic_ostream::shl_usize(print_str(print_str(print_str(print_str(basic_ostream::shl_usize(print_str(print_str(print_str(print_str(basic_ostream::shl_usize(print_str(print_str(print_str(print_str(basic_ostream::shl_usize(print_str(print_str(print_str(print_str(basic_ostream::shl_f64(print_str(print_str(print_str(print_str(print_gc_epoch::<GCEpochTag>(print_str(print_str(print_str(print_str(print_str(basic_ostream::shl_void(print_str(print_str(print_str(print_str(print_str(print_str((stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, c"{".as_ptr()), c"\"".as_ptr()), c"isolate".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), c"\"".as_ptr()), Self::isolate(this) as *const rt::c_void), c"\"".as_ptr()), c",\"".as_ptr()), c"id".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), &Self::gc_count(this)), c",\"".as_ptr()), c"time_ms".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), Isolate::time_millis_since_init(Self::isolate(this))), c",\"".as_ptr()), c"total_heap_size".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapStatistics::total_heap_size(stats)), c",\"".as_ptr()), c"total_heap_size_executable".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapStatistics::total_heap_size_executable(stats)), c",\"".as_ptr()), c"total_physical_size".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapStatistics::total_physical_size(stats)), c",\"".as_ptr()), c"total_available_size".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapStatistics::total_available_size(stats)), c",\"".as_ptr()), c"used_heap_size".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapStatistics::used_heap_size(stats)), c",\"".as_ptr()), c"heap_size_limit".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapStatistics::heap_size_limit(stats)), c",\"".as_ptr()), c"malloced_memory".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapStatistics::malloced_memory(stats)), c",\"".as_ptr()), c"external_memory".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapStatistics::external_memory(stats)), c",\"".as_ptr()), c"peak_malloced_memory".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapStatistics::peak_malloced_memory(stats)), c",\"".as_ptr()), c"spaces".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), c"[".as_ptr()), {
                DumpJSONHeapStatisticsClosure::call(t.p(), &raw const space_statistics, AllocationSpace::RO_SPACE as i32);
                t.live()
            }), c",".as_ptr()), {
                DumpJSONHeapStatisticsClosure::call(t_2.p(), &raw const space_statistics, AllocationSpace::NEW_SPACE as i32);
                t_2.live()
            }), c",".as_ptr()), {
                DumpJSONHeapStatisticsClosure::call(t_3.p(), &raw const space_statistics, AllocationSpace::OLD_SPACE as i32);
                t_3.live()
            }), c",".as_ptr()), {
                DumpJSONHeapStatisticsClosure::call(t_4.p(), &raw const space_statistics, AllocationSpace::CODE_SPACE as i32);
                t_4.live()
            }), c",".as_ptr()), {
                DumpJSONHeapStatisticsClosure::call(t_5.p(), &raw const space_statistics, AllocationSpace::LO_SPACE as i32);
                t_5.live()
            }), c",".as_ptr()), {
                DumpJSONHeapStatisticsClosure::call(t_6.p(), &raw const space_statistics, AllocationSpace::CODE_LO_SPACE as i32);
                t_6.live()
            }), c",".as_ptr()), {
                DumpJSONHeapStatisticsClosure::call(t_7.p(), &raw const space_statistics, AllocationSpace::NEW_LO_SPACE as i32);
                t_7.live()
            }), c",".as_ptr()), {
                DumpJSONHeapStatisticsClosure::call(t_8.p(), &raw const space_statistics, AllocationSpace::TRUSTED_SPACE as i32);
                t_8.live()
            }), c",".as_ptr()), {
                DumpJSONHeapStatisticsClosure::call(t_9.p(), &raw const space_statistics, AllocationSpace::TRUSTED_LO_SPACE as i32);
                t_9.live()
            }), c"]".as_ptr()), c"}".as_ptr());
        }
        // clang-format on
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DumpJSONHeapStatisticsClosure {
    pub this_: *mut Heap,
}

impl DumpJSONHeapStatisticsClosure {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, space_index: i32) {
        rt::local!(space_stats = HeapSpaceStatistics::construct());
        v8_isolate::Isolate::get_heap_space_statistics(
            Heap::isolate((*this).this_) as *mut v8_isolate::Isolate,
            space_stats,
            space_index as usize,
        );
        rt::object!(stream = basic_stringstream::construct());
        print_str(basic_ostream::shl_usize(print_str(print_str(print_str(print_str(basic_ostream::shl_usize(print_str(print_str(print_str(print_str(basic_ostream::shl_usize(print_str(print_str(print_str(print_str(basic_ostream::shl_usize(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str((stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, c"{".as_ptr()), c"\"".as_ptr()), c"name".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), c"\"".as_ptr()), to_string(AllocationSpace::allocation_space(space_index as u32))), c"\"".as_ptr()), c",\"".as_ptr()), c"size".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapSpaceStatistics::space_size(space_stats)), c",\"".as_ptr()), c"used_size".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapSpaceStatistics::space_used_size(space_stats)), c",\"".as_ptr()), c"available_size".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapSpaceStatistics::space_available_size(space_stats)), c",\"".as_ptr()), c"physical_size".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapSpaceStatistics::physical_space_size(space_stats)), c"}".as_ptr());
        basic_stringstream::str(ret, stream);
    }
}

impl Heap {
    /// Record statistics after garbage collection.
    pub unsafe fn report_statistics_after_gc(this: *mut Self) {
        if <SmallVector<UseCounterFeature, 8>>::empty(&raw const (*this).deferred_counters) {
            return;
        }
        // Move the contents into a new SmallVector first, in case
        // {Isolate::CountUsage} puts the counters into {deferred_counters} again.
        rt::object!(SmallVector<UseCounterFeature, 8>, to_report = <SmallVector<UseCounterFeature, 8>>::construct_move::<{ INLINE_SIZE_8 }, 0>(&raw mut (*this).deferred_counters));
        Isolate::count_usage_vector(
            Self::isolate(this),
            vector_of::<SmallVector<UseCounterFeature, 8>, UseCounterFeature>(to_report)
                .to_use_counter_feature_vector(),
        );
    }

    pub unsafe fn add_heap_object_allocation_tracker(this: *mut Self, tracker: *mut HeapObjectAllocationTracker) {
        if VectorHeapObjectAllocationTracker::empty(&raw const (*this).allocation_trackers)
            && (*V8_FLAGS.p()).inline_new.to_bool()
        {
            Self::disable_inline_allocation(this);
        }
        VectorHeapObjectAllocationTracker::push_back(&raw mut (*this).allocation_trackers, tracker);
        if VectorHeapObjectAllocationTracker::size(&raw const (*this).allocation_trackers) == 1 {
            Isolate::update_log_object_relocation((*this).isolate);
        }
    }

    pub unsafe fn remove_heap_object_allocation_tracker(this: *mut Self, tracker: *mut HeapObjectAllocationTracker) {
        erase::<HeapObjectAllocationTracker>(&raw mut (*this).allocation_trackers, &raw const tracker);
        if VectorHeapObjectAllocationTracker::empty(&raw const (*this).allocation_trackers) {
            Isolate::update_log_object_relocation((*this).isolate);
        }
        if VectorHeapObjectAllocationTracker::empty(&raw const (*this).allocation_trackers)
            && (*V8_FLAGS.p()).inline_new.to_bool()
        {
            Self::enable_inline_allocation(this);
        }
    }

    pub unsafe fn increment_deferred_counts(this: *mut Self, features: ConstVector<UseCounterFeature>) {
        <SmallVector<UseCounterFeature, 8>>::insert_with_end::<*const UseCounterFeature, *const UseCounterFeature>(
            &raw mut (*this).deferred_counters,
            <SmallVector<UseCounterFeature, 8>>::end(&raw mut (*this).deferred_counters),
            features.begin(),
            features.end(),
        );
    }

    // ===========================================================================
    // Actual GC. ================================================================
    // ===========================================================================

    /// Code that should be run before and after each GC.  Includes
    /// some reporting/verification activities when compiled with DEBUG set.
    pub unsafe fn garbage_collection_prologue(
        this: *mut Self,
        gc_reason: GarbageCollectionReason,
        gc_callback_flags: GCCallbackFlags,
    ) {
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(Self::tracer(this), ScopeId::HEAP_PROLOGUE, ThreadKind::Main));
        (*this).is_current_gc_forced = (gc_callback_flags & GC_CALLBACK_FLAG_FORCED) as i32 != 0
            || bitand_4::<GCFlag, u8>((*this).current_gc_flags, GCFlag::Forced).to_u8() != 0
            || (*this).force_gc_on_next_allocation;
        (*this).is_current_gc_for_heap_profiler = matches!(gc_reason, GarbageCollectionReason::HeapProfiler);
        if (*this).force_gc_on_next_allocation {
            (*this).force_gc_on_next_allocation = false;
        }
        HeapAllocator::update_allocation_timeout((*this).heap_allocator);
        if !Self::minor_gc_job(this).is_null() {
            MinorGCJob::cancel_task_if_scheduled(Self::minor_gc_job(this));
        }
        // Reset GC statistics.
        (*this).promoted_objects_size = 0;
        (*this).previous_new_space_surviving_object_size = (*this).new_space_surviving_object_size;
        (*this).new_space_surviving_object_size = 0;
        (*this).nodes_died_in_new_space = 0;
        (*this).nodes_copied_in_new_space = 0;
        (*this).nodes_promoted = 0;
    }

    pub unsafe fn garbage_collection_prologue_in_safepoint(this: *mut Self, collector: GarbageCollector) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Self::tracer(this),
            ScopeId::HEAP_PROLOGUE_SAFEPOINT,
            ThreadKind::Main,
        ));
        AllocationSiteCache::clear(Isolate::allocation_site_cache((*this).isolate));
        (*this).gc_count = StrongAlias::<GCEpochTag, u32>::from_move(
            (*StrongAlias::<GCEpochTag, u32>::value(&raw mut (*this).gc_count)).wrapping_add(1),
        );
        (*this).new_space_allocation_counter = Self::new_space_allocation_counter(this);
        // We provide a fallback for the case when the page pool timeout is disabled.
        // This is to prevent unbounded growth of the pool for the non-default
        // configuration.
        if (*V8_FLAGS.p()).memory_pool_timeout.to_usize() == 0 && matches!(collector, GarbageCollector::MARK_COMPACTOR)
        {
            let memory_pool = IsolateGroup::memory_pool(Isolate::isolate_group((*this).isolate));
            if !memory_pool.is_null() {
                MemoryPool::release_immediately(memory_pool, (*this).isolate);
            }
        }
    }

    pub unsafe fn new_space_allocation_counter(this: *const Self) -> usize {
        let mut counter = (*this).new_space_allocation_counter;
        if !(*this).new_space.is_null() {
            counter = counter.wrapping_add({
                let object = Self::new_space(this) as *const NewSpace;
                ((**(object as *const *const NewSpaceVtable)).allocated_since_last_gc)(object)
            });
        }
        counter
    }

    pub unsafe fn size_of_objects(this: *mut Self) -> usize {
        let mut total: usize = 0;
        {
            rt::object!(it = SpaceIterator::construct(this));
            while SpaceIterator::has_next(it) {
                total = total.wrapping_add({
                    let object = SpaceIterator::next(it) as *const Space;
                    ((**(object as *const *const SpaceVtable)).size_of_objects)(object)
                });
            }
        }
        total
    }

    pub unsafe fn total_global_handles_size(this: *mut Self) -> usize {
        GlobalHandles::total_size(Isolate::global_handles((*this).isolate))
            .wrapping_add(TracedHandles::total_size_bytes(Isolate::traced_handles((*this).isolate)))
    }

    pub unsafe fn used_global_handles_size(this: *mut Self) -> usize {
        GlobalHandles::used_size(Isolate::global_handles((*this).isolate))
            .wrapping_add(TracedHandles::used_size_bytes(Isolate::traced_handles((*this).isolate)))
    }

    // ===========================================================================
    // Allocation tracking. ======================================================
    // ===========================================================================

    /// Adds {new_space_observer} to new space and {observer} to any other space.
    pub unsafe fn add_allocation_observers_to_all_spaces(
        this: *mut Self,
        observer: *mut AllocationObserver,
        new_space_observer: *mut AllocationObserver,
    ) {
        Self::free_main_thread_linear_allocation_areas(this);
        HeapAllocator::add_allocation_observer(Self::allocator(this), observer, new_space_observer);
    }

    /// Removes {new_space_observer} from new space and {observer} from any other
    /// space.
    pub unsafe fn remove_allocation_observers_from_all_spaces(
        this: *mut Self,
        observer: *mut AllocationObserver,
        new_space_observer: *mut AllocationObserver,
    ) {
        HeapAllocator::remove_allocation_observer(Self::allocator(this), observer, new_space_observer);
    }

    pub unsafe fn publish_main_thread_pending_allocations(this: *mut Self) {
        HeapAllocator::publish_pending_allocations(Self::allocator(this));
    }
}

pub unsafe fn get_gc_type_from_garbage_collector(collector: GarbageCollector) -> GCType {
    match collector {
        GarbageCollector::MARK_COMPACTOR => GC_TYPE_MARK_SWEEP_COMPACT,
        GarbageCollector::SCAVENGER => GC_TYPE_SCAVENGE,
        GarbageCollector::MINOR_MARK_SWEEPER => GC_TYPE_MINOR_MARK_SWEEP,
    }
}

impl Heap {
    pub unsafe fn garbage_collection_epilogue_in_safepoint(this: *mut Self, collector: GarbageCollector) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Self::tracer(this),
            ScopeId::HEAP_EPILOGUE_SAFEPOINT,
            ThreadKind::Main,
        ));
        // Invoke GCEpilogueCallbacks for all involved LocalHeaps.
        // Allows handle derefs for all threads/isolates from this thread.
        IsolateSafepoint::iterate_local_heaps::<HeapGarbageCollectionEpilogueInSafepointClosure>(
            Self::safepoint(this),
            HeapGarbageCollectionEpilogueInSafepointClosure { _empty: 0 },
        );
        if matches!(collector, GarbageCollector::MARK_COMPACTOR)
            && Isolate::is_shared_space_isolate(Self::isolate(this))
        {
            GlobalSafepoint::iterate_client_isolates::<HeapGarbageCollectionEpilogueInSafepointClosure_3>(
                Isolate::global_safepoint(Self::isolate(this)),
                HeapGarbageCollectionEpilogueInSafepointClosure_3 { _empty: 0 },
            );
        }
        // Invoke global GCRootsProviders for all involved Heap.
        let gc_type = get_gc_type_from_garbage_collector(collector);
        for provider in rt::values(
            <SmallVector<*mut GCRootsProvider, 4>>::begin(&raw mut (*this).global_gc_roots_providers),
            <SmallVector<*mut GCRootsProvider, 4>>::end(&raw mut (*this).global_gc_roots_providers),
        ) {
            ((**(provider as *const *const GCRootsProviderVtable)).gc_epilogue_in_safepoint)(provider, gc_type);
        }
        if matches!(collector, GarbageCollector::MARK_COMPACTOR)
            && Isolate::is_shared_space_isolate(Self::isolate(this))
        {
            GlobalSafepoint::iterate_client_isolates::<HeapGarbageCollectionEpilogueInSafepointClosure_4>(
                Isolate::global_safepoint(Self::isolate(this)),
                HeapGarbageCollectionEpilogueInSafepointClosure_4 { gc_type },
            );
        }
        if !Self::new_space(this).is_null() {
            StatsCounter::set(Counters::new_space_bytes_available(Isolate::counters((*this).isolate)), {
                let object = Self::new_space(this) as *const Space;
                ((**(object as *const *const SpaceVtable)).available)(object)
            }
                as i32);
            StatsCounter::set(Counters::new_space_bytes_committed(Isolate::counters((*this).isolate)), {
                let object = Self::new_space(this) as *const BaseSpace;
                ((**(object as *const *const BaseSpaceVtable)).committed_memory)(object)
            }
                as i32);
            StatsCounter::set(Counters::new_space_bytes_used(Isolate::counters((*this).isolate)), {
                let object = Self::new_space(this) as *const Space;
                ((**(object as *const *const SpaceVtable)).size_of_objects)(object)
            } as i32);
        }
        StatsCounter::set(Counters::old_space_bytes_available(Isolate::counters((*this).isolate)), {
            let object = Self::old_space(this) as *const PagedSpaceBase;
            PagedSpaceBase::available(object)
        } as i32);
        StatsCounter::set(Counters::old_space_bytes_committed(Isolate::counters((*this).isolate)), {
            let object = Self::old_space(this) as *const BaseSpace;
            BaseSpace::committed_memory(object)
        } as i32);
        StatsCounter::set(Counters::old_space_bytes_used(Isolate::counters((*this).isolate)), {
            let object = Self::old_space(this) as *const Space;
            Space::size_of_objects(object)
        } as i32);
        StatsCounter::set(
            Counters::code_space_bytes_available(Isolate::counters((*this).isolate)),
            PagedSpaceBase::available(Self::code_space(this) as *const PagedSpaceBase) as i32,
        );
        StatsCounter::set(
            Counters::code_space_bytes_committed(Isolate::counters((*this).isolate)),
            BaseSpace::committed_memory(Self::code_space(this) as *const BaseSpace) as i32,
        );
        StatsCounter::set(
            Counters::code_space_bytes_used(Isolate::counters((*this).isolate)),
            Space::size_of_objects(Self::code_space(this) as *const Space) as i32,
        );
        StatsCounter::set(Counters::lo_space_bytes_available(Isolate::counters((*this).isolate)), {
            let object = Self::lo_space(this) as *const LargeObjectSpace;
            LargeObjectSpace::available(object)
        } as i32);
        StatsCounter::set(Counters::lo_space_bytes_committed(Isolate::counters((*this).isolate)), {
            let object = Self::lo_space(this) as *const BaseSpace;
            BaseSpace::committed_memory(object)
        } as i32);
        StatsCounter::set(Counters::lo_space_bytes_used(Isolate::counters((*this).isolate)), {
            let object = Self::lo_space(this) as *const LargeObjectSpace;
            LargeObjectSpace::size_of_objects(object)
        } as i32);
        // Young generation GCs only run with  memory reducing flags during
        // interleaved GCs.
        if matches!(collector, GarbageCollector::MARK_COMPACTOR) {
            AtomicBaseMemoryPressureLevel::store(
                &raw mut (*this).memory_pressure_level.base,
                MemoryPressureLevel::None,
                MEMORY_ORDER_RELAXED,
            );
            if (*V8_FLAGS.p()).stress_marking.to_u32() > 0 {
                (*this).stress_marking_percentage = Self::next_stress_marking_limit(this);
            }
            // Discard memory if the GC was requested to reduce memory.
            if Self::should_reduce_memory(this) {
                MemoryAllocator::release_pooled_chunks_immediately((*this).memory_allocator.arrow());
                StackPool::release_finished_stacks(Isolate::stack_pool((*this).isolate));
            }
        }
        // Remove collection_requested flag from main thread state, as the collection
        // was just performed.
        let old_state =
            AtomicThreadState::clear_collection_requested(&raw mut (*Self::main_thread_local_heap(this)).state);
        check!(old_state.is_running(), c"old_state.IsRunning()");
        // Resume all threads waiting for the GC.
        CollectionBarrier::resume_threads_awaiting_collection(
            (*this).collection_barrier.arrow(),
            requested_gc_kind::MAJOR,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGarbageCollectionEpilogueInSafepointClosure {
    pub _empty: u8,
}

impl HeapGarbageCollectionEpilogueInSafepointClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        LocalHeap::invoke_gc_epilogue_callbacks_in_safepoint(local_heap, GCCallbacksInSafepoint::LOCAL);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGarbageCollectionEpilogueInSafepointClosure_3 {
    pub _empty: u8,
}

impl HeapGarbageCollectionEpilogueInSafepointClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        IsolateSafepoint::iterate_local_heaps::<HeapGarbageCollectionEpilogueInSafepointClosure_2>(
            Heap::safepoint(Isolate::heap(client)),
            HeapGarbageCollectionEpilogueInSafepointClosure_2 { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGarbageCollectionEpilogueInSafepointClosure_2 {
    pub _empty: u8,
}

impl HeapGarbageCollectionEpilogueInSafepointClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        LocalHeap::invoke_gc_epilogue_callbacks_in_safepoint(local_heap, GCCallbacksInSafepoint::SHARED);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGarbageCollectionEpilogueInSafepointClosure_4 {
    pub gc_type: GCType,
}

impl HeapGarbageCollectionEpilogueInSafepointClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        let range = &raw mut (*Isolate::heap(client)).global_gc_roots_providers;
        for provider in rt::values(
            <SmallVector<*mut GCRootsProvider, 4>>::begin(range),
            <SmallVector<*mut GCRootsProvider, 4>>::end(range),
        ) {
            ((**(provider as *const *const GCRootsProviderVtable)).gc_epilogue_in_safepoint)(provider, (*this).gc_type);
        }
    }
}

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self, local_heap: *mut LocalHeap);
}

impl Call_2 for HeapGarbageCollectionEpilogueInSafepointClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        HeapGarbageCollectionEpilogueInSafepointClosure::call(this, local_heap)
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, client: *mut Isolate);
}

impl Call for HeapGarbageCollectionEpilogueInSafepointClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, client: *mut Isolate) {
        HeapGarbageCollectionEpilogueInSafepointClosure_3::call(this, client)
    }
}

impl Call_2 for HeapGarbageCollectionEpilogueInSafepointClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        HeapGarbageCollectionEpilogueInSafepointClosure_2::call(this, local_heap)
    }
}

impl Call for HeapGarbageCollectionEpilogueInSafepointClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self, client: *mut Isolate) {
        HeapGarbageCollectionEpilogueInSafepointClosure_4::call(this, client)
    }
}

impl Heap {
    pub unsafe fn garbage_collection_epilogue(this: *mut Self, collector: GarbageCollector) {
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(Self::tracer(this), ScopeId::HEAP_EPILOGUE, ThreadKind::Main));
        StatsCounter::set(
            Counters::alive_after_last_gc(Isolate::counters((*this).isolate)),
            Self::size_of_objects(this) as i32,
        );
        if Self::committed_memory(this) > 0 {
            Histogram::add_sample(
                Counters::external_fragmentation_total(Isolate::counters((*this).isolate)) as *mut Histogram,
                rt::f64_to_i32(1e02 - Self::size_of_objects(this) as f64 * 100.0 / Self::committed_memory(this) as f64),
            );
            Histogram::add_sample(
                Counters::heap_sample_total_committed(Isolate::counters((*this).isolate)) as *mut Histogram,
                (Self::committed_memory(this) / KB as usize) as i32,
            );
            Histogram::add_sample(
                Counters::heap_sample_total_used(Isolate::counters((*this).isolate)) as *mut Histogram,
                (Self::size_of_objects(this) / KB as usize) as i32,
            );
        }
        (*this).last_gc_time = Self::monotonically_increasing_time_in_ms(this);
    }
}

impl GCCallbacksScope {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        (*this).heap = heap;
        (*(*this).heap).gc_callbacks_depth = (*(*this).heap).gc_callbacks_depth.wrapping_add(1);
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*(*this).heap).gc_callbacks_depth = (*(*this).heap).gc_callbacks_depth.wrapping_sub(1);
    }

    pub unsafe fn check_reenter(this: *const Self) -> bool { (*(*this).heap).gc_callbacks_depth == 1 }
}

impl Heap {
    /// Invoked when GC was requested via the stack guard.
    pub unsafe fn handle_gc_request(this: *mut Self) {
        if Self::is_stressing_scavenge(this)
            && StressScavengeObserver::has_requested_gc((*this).stress_scavenge_observer)
        {
            Self::collect_garbage(
                this,
                AllocationSpace::NEW_SPACE,
                GarbageCollectionReason::Testing,
                NO_GC_CALLBACK_FLAGS,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
                StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::from_move(true),
            );
            StressScavengeObserver::requested_gc_done((*this).stress_scavenge_observer);
        } else if Self::high_memory_pressure(this) {
            Self::check_memory_pressure(this);
        } else if Self::collection_requested(this) {
            Self::perform_requested_gc(this, (*this).main_thread_local_heap);
        } else if IncrementalMarking::major_collection_requested(Self::incremental_marking(this)) {
            Self::collect_all_garbage(
                this,
                (*this).current_gc_flags,
                GarbageCollectionReason::FinalizeMarkingViaStackGuard,
                (*this).current_gc_callback_flags,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
            );
        } else if MinorMarkSweepCollector::gc_finalization_requsted(Self::minor_mark_sweep_collector(this)) {
            Self::collect_garbage(
                this,
                AllocationSpace::NEW_SPACE,
                GarbageCollectionReason::FinalizeConcurrentMinorMS,
                NO_GC_CALLBACK_FLAGS,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
                StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::from_move(true),
            );
        }
    }
}

pub unsafe fn minor_ms_concurrent_marking_trigger(heap: *mut Heap) -> usize {
    let young_capacity: usize = if FlagValues::STICKY_MARK_BITS.to_bool() {
        // TODO(333906585): Adjust parameters.
        PagedSpaceBase::capacity(Heap::sticky_space(heap) as *const PagedSpaceBase)
            .wrapping_sub(StickySpace::old_objects_size(Heap::sticky_space(heap)))
    } else {
        let object = Heap::new_space(heap) as *const NewSpace;
        ((**(object as *const *const NewSpaceVtable)).total_capacity)(object)
    };
    young_capacity.wrapping_mul((*V8_FLAGS.p()).minor_ms_concurrent_marking_trigger.to_u32() as usize) / 100
}

impl Heap {
    pub unsafe fn start_minor_ms_concurrent_marking_if_needed(this: *mut Self) {
        if IncrementalMarking::is_marking(Self::incremental_marking(this)) {
            return;
        }
        if (*V8_FLAGS.p()).concurrent_minor_ms_marking.to_bool()
            && !Self::is_tearing_down(this)
            && IncrementalMarking::can_and_should_be_started(Self::incremental_marking(this))
            && !(*V8_FLAGS.p()).gc_global.to_bool()
        {
            let usable_capacity: usize;
            let new_space_size: usize;
            if FlagValues::STICKY_MARK_BITS.to_bool() {
                // TODO(333906585): Adjust parameters.
                usable_capacity = PagedSpaceBase::capacity(Self::sticky_space(this) as *const PagedSpaceBase)
                    .wrapping_sub(StickySpace::old_objects_size(Self::sticky_space(this)));
                new_space_size = StickySpace::young_objects_size(Self::sticky_space(this));
            } else {
                usable_capacity =
                    PagedSpaceForNewSpace::usable_capacity(PagedNewSpace::paged_space(Self::paged_new_space(this)));
                let object = Self::new_space(this) as *const BaseSpace;
                new_space_size = ((**(object as *const *const BaseSpaceVtable)).size)(object);
            }
            if usable_capacity
                >= (*V8_FLAGS.p())
                    .minor_ms_min_new_space_capacity_for_concurrent_marking_mb
                    .to_u32()
                    .wrapping_mul(MB as u32) as usize
                && new_space_size >= minor_ms_concurrent_marking_trigger(this)
                && Self::should_use_background_threads(this)
            {
                Self::start_incremental_marking(
                    this,
                    <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::NoFlags),
                    GarbageCollectionReason::Task,
                    NO_GC_CALLBACK_FLAGS,
                    GarbageCollector::MINOR_MARK_SWEEPER,
                    c"missing reason".as_ptr(),
                );
                // Schedule a task for finalizing the GC if needed.
                MinorGCJob::try_schedule_task(Self::minor_gc_job(this));
            }
        }
    }

    pub unsafe fn collect_all_garbage(
        this: *mut Self,
        gc_flags: Flags<GCFlag, u8>,
        gc_reason: GarbageCollectionReason,
        gc_callback_flags: GCCallbackFlags,
        check_heap_limit_reached: StrongAlias<PerformHeapLimitCheckTag, bool>,
    ) {
        (*this).current_gc_flags = gc_flags;
        Self::collect_garbage(
            this,
            AllocationSpace::OLD_SPACE,
            gc_reason,
            gc_callback_flags,
            check_heap_limit_reached,
            StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::from_move(true),
        );
    }
}

/// Frees caches when under memory pressure. The method assumes that callsites
/// are close to crashing and will very aggressively free memory.
pub unsafe fn free_caches_on_memory_pressure(isolate: *mut Isolate, gc_reason: GarbageCollectionReason) {
    Isolate::abort_concurrent_optimization(isolate, BlockingBehavior::DontBlock);
    Isolate::clear_serializer_data(isolate);
    CompilationCache::clear(Isolate::compilation_cache(isolate));
    // TODO(ishell): consider trimming number to string caches to initial size.

    // These GC types signal almost crashing state and should result in purging
    // all caches somehow possible.
    let emergency_or_memory_pressure_gc =
        matches!(gc_reason, GarbageCollectionReason::LastResort | GarbageCollectionReason::MemoryPressure);
    let memory_pool = IsolateGroup::memory_pool(IsolateGroup::current());
    if !memory_pool.is_null() {
        if emergency_or_memory_pressure_gc {
            MemoryPool::release_all_immediately(memory_pool);
        } else {
            MemoryPool::release_immediately(memory_pool, isolate);
        }
    }
    if emergency_or_memory_pressure_gc && (*V8_FLAGS.p()).flush_liftoff_code.to_bool() {
        WasmEngine::flush_liftoff_code(get_wasm_engine());
    }
}

impl Heap {
    pub unsafe fn collect_all_available_garbage(this: *mut Self, gc_reason: GarbageCollectionReason) {
        // Min and max number of attempts for GC. The method will continue with more
        // GCs until the root set is stable.
        // Stop background threads from running/allocating until all individual GCs
        // triggered by this function are done.
        rt::object!(
            safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                Self::isolate(this),
                GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
            )
        );
        CollectionBarrier::stop_time_to_collection_timer(
            (*this).collection_barrier.arrow(),
            requested_gc_kind::LAST_RESORT,
        );
        // Returns the number of roots. We assume stack layout is stable but global
        // roots could change between GCs due to finalizers and weak callbacks.
        let num_roots = CollectAllAvailableGarbageClosure { this_: this };
        if matches!(gc_reason, GarbageCollectionReason::LastResort) {
            Self::invoke_near_heap_limit_callback(this);
        }
        free_caches_on_memory_pressure(Self::isolate(this), gc_reason);
        let mut gc_flags = <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::ReduceMemoryFootprint);
        let mut gc_callback_flags = GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE;
        if matches!(gc_reason, GarbageCollectionReason::LastResort | GarbageCollectionReason::ExternalMemoryPressure) {
            <Flags<GCFlag, u8>>::bitor_assign(&raw mut gc_flags, GCFlag::LastResort);
            gc_callback_flags = gc_callback_flags | GC_CALLBACK_FLAG_LAST_RESORT;
        }
        if matches!(gc_reason, GarbageCollectionReason::LowMemoryNotification) {
            <Flags<GCFlag, u8>>::bitor_assign(&raw mut gc_flags, GCFlag::Forced);
        }
        for attempt in 0..MAX_NUMBER_OF_ATTEMPTS {
            let roots_before = CollectAllAvailableGarbageClosure::call(&raw const num_roots);
            (*this).current_gc_flags = gc_flags;
            Self::collect_garbage(
                this,
                AllocationSpace::OLD_SPACE,
                gc_reason,
                gc_callback_flags,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(false),
                StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::from_move(false),
            );
            // As long as we are at or above the heap limit, we need another GC to
            // survive check_heap_limit_reached() after the loop.
            if Self::reached_heap_limit(this) {
                continue;
            }
            if roots_before == CollectAllAvailableGarbageClosure::call(&raw const num_roots)
                && attempt + 1 >= MIN_NUMBER_OF_ATTEMPTS
            {
                break;
            }
        }
        Self::check_heap_limit_reached(this);
        Self::check_ineffective_mark_compact(
            this,
            Self::old_generation_consumed_bytes(this),
            Self::global_consumed_bytes(this),
            GCTracer::average_mark_compact_mutator_utilization(Self::tracer(this)),
        );
        Self::complete_array_buffer_sweeping(this);
        if matches!(gc_reason, GarbageCollectionReason::LastResort)
            && (*V8_FLAGS.p()).heap_snapshot_on_oom.to_bool()
            && !Isolate::has_active_deserializer(Self::isolate(this))
        {
            HeapProfiler::write_snapshot_to_disk_after_gc(
                Self::heap_profiler(this),
                HeapProfiler::get_default_heap_snapshot_options_for_testing_usage(),
            );
        }
        CollectionBarrier::resume_threads_awaiting_collection(
            (*this).collection_barrier.arrow(),
            requested_gc_kind::LAST_RESORT,
        );
    }
}

/// Min and max number of attempts for GC. The method will continue with more
/// GCs until the root set is stable.
pub const MAX_NUMBER_OF_ATTEMPTS: i32 = 7;

pub const MIN_NUMBER_OF_ATTEMPTS: i32 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectAllAvailableGarbageClosure {
    pub this_: *mut Heap,
}

impl CollectAllAvailableGarbageClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        let mut js_roots: usize = 0;
        js_roots =
            js_roots.wrapping_add(GlobalHandles::handles_count(Isolate::global_handles(Heap::isolate((*this).this_))));
        js_roots = js_roots
            .wrapping_add(EternalHandles::handles_count(Isolate::eternal_handles(Heap::isolate((*this).this_))));
        let mut cpp_roots: usize = 0;
        let cpp_heap = cpp_heap::CppHeap::from((*(*this).this_).cpp_heap);
        cpp_roots = cpp_roots
            .wrapping_add(PersistentRegionBase::nodes_in_use(HeapBase::get_strong_persistent_region(
                cpp_heap as *mut HeapBase,
            ) as *const PersistentRegionBase));
        cpp_roots = cpp_roots.wrapping_add(CrossThreadPersistentRegion::nodes_in_use(
            HeapBase::get_strong_cross_thread_persistent_region(cpp_heap as *mut HeapBase),
        ));
        js_roots.wrapping_add(cpp_roots)
    }
}

impl Heap {
    pub unsafe fn precise_collect_all_garbage(
        this: *mut Self,
        gc_flags: Flags<GCFlag, u8>,
        gc_reason: GarbageCollectionReason,
        gc_callback_flags: GCCallbackFlags,
    ) {
        Self::finalize_incremental_marking_atomically_if_running(this, gc_reason);
        Self::collect_all_garbage(
            this,
            gc_flags,
            gc_reason,
            gc_callback_flags,
            StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
        );
    }

    pub unsafe fn external_memory_hard_limit(this: *mut Self) -> usize {
        HeapLimits::external_memory_low_since_last_gc(Self::limits(this))
            .wrapping_add(HeapLimits::max_old_generation_size(Self::limits(this)) / 2)
    }

    pub unsafe fn external_memory_limit_for_interrupt(this: *mut Self) -> usize {
        HeapLimits::external_memory_limit_for_interrupt(Self::limits(this))
    }

    pub unsafe fn external_memory_soft_limit(this: *mut Self) -> usize {
        HeapLimits::external_memory_low_since_last_gc(Self::limits(this)).wrapping_add(EXTERNAL_ALLOCATION_SOFT_LIMIT)
    }
}

impl DevToolsTraceEventScope {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, event_name: *const i8, event_type: *const i8) {
        (*this).heap = heap;
        (*this).event_name = event_name;
    }

    pub unsafe fn destroy(this: *mut Self) {}
}

pub unsafe fn invoke_external_callbacks<Callback: Copy>(isolate: *mut Isolate, callback: Callback)
where
    Callback: Call_3,
{
    // Temporary override any embedder stack state as callbacks may create
    // their own state on the stack and recursively trigger GC.
    rt::object!(
        embedder_scope = EmbedderStackStateScope::construct(
            Isolate::heap(isolate),
            EmbedderStackStateOrigin::ExplicitInvocation,
            EmbedderStackState::MayContainHeapPointers
        )
    );
    let _callback_state = rt::scoped(VMState::<{ StateTag::EXTERNAL as u16 }>::new(isolate));
    <Callback as Call_3>::call(&raw const callback);
}

impl Heap {
    pub unsafe fn collect_garbage(
        this: *mut Self,
        space: AllocationSpace,
        gc_reason: GarbageCollectionReason,
        gc_callback_flags: GCCallbackFlags,
        perform_heap_limit_check: StrongAlias<PerformHeapLimitCheckTag, bool>,
        check_ineffective_mark_compact: StrongAlias<PerformIneffectiveMarkCompactCheckTag, bool>,
    ) {
        check!(Isolate::is_on_central_stack((*this).isolate), c"isolate_->IsOnCentralStack()");
        // Any handles that are created during GC (eg during API callbacks)
        // should be in a fresh handle scope that is torn down before the GC
        // terminates. We don't really want new handles to appear during GC,
        // but some APIs require it - they should at least be short lived.
        if !(*this).deserialization_complete {
            // During isolate initialization heap always grows. GC is only requested
            // if a new page allocation fails. In such a case we should crash with
            // an out-of-memory instead of performing GC because the prologue/epilogue
            // callbacks may see objects that are not yet deserialized.
            check!(Self::always_allocate(this), c"always_allocate()");
            Self::fatal_process_out_of_memory(this, c"GC during deserialization".as_ptr());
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
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(Self::isolate(this)));
        rt::object!(
            no_js_object_modification = DisallowJSObjectModification::construct_with_isolate(Self::isolate(this))
        );
        // Some custom flushing (currently: flush_bytecode_from_sfi) can create
        // fresh TrustedPointerTableEntries during GC. These must not be affected
        // by an active TrustedPointerPublishingScope, so disable any such scope.
        rt::object!(no_trusted_pointer_tracking = DisableTrustedPointerPublishingScope::construct(Self::isolate(this)));
        let mut collector_reason: *const i8 = std::ptr::null::<i8>();
        let collector = Self::select_garbage_collector(this, space, gc_reason, &raw mut collector_reason);
        (*this).current_or_last_garbage_collector = collector;
        if matches!(collector, GarbageCollector::MARK_COMPACTOR)
            && IncrementalMarking::is_minor_marking(Self::incremental_marking(this))
        {
            let gc_flags = (*this).current_gc_flags;
            // Minor GCs should not be memory reducing.
            <Flags<GCFlag, u8>>::bitand_assign_flags_2(
                &raw mut (*this).current_gc_flags,
                bitnot(GCFlag::ReduceMemoryFootprint),
            );
            Self::collect_garbage(
                this,
                AllocationSpace::NEW_SPACE,
                GarbageCollectionReason::FinalizeMinorMSForMajorGC,
                NO_GC_CALLBACK_FLAGS,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
                StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::from_move(true),
            );
            (*this).current_gc_flags = gc_flags;
        }
        let gc_type = get_gc_type_from_garbage_collector(collector);
        // Prologue callbacks. These callbacks may trigger GC themselves and thus
        // cannot be related exactly to garbage collection cycles.
        //
        // GCTracer scopes are managed by callees.
        invoke_external_callbacks::<HeapCollectGarbageClosure>(
            Self::isolate(this),
            HeapCollectGarbageClosure { this_: this, gc_callback_flags, gc_type },
        );
        // The main garbage collection phase.
        //
        // We need a stack marker at the top of all entry points to allow
        // deterministic passes over the stack. E.g., a verifier that should only
        // find a subset of references of the marker.
        //
        // TODO(chromium:1056170): Consider adding a component that keeps track
        // of relevant GC stack regions where interesting pointers can be found.
        Stack::set_marker_if_needed_and_callback_collect_garbage_closure(
            Self::stack(this),
            HeapCollectGarbageClosure_3 { this_: this, collector, gc_reason, collector_reason, gc_callback_flags },
        );
        if Self::is_loading_initialized(this) && !Self::is_loading(this) {
            Self::notify_loading_ended(this, LeaveHeapState::ReachedTimeout);
        }
        if Self::is_input_handling_initialized(this) && !Self::is_input_handling(this) {
            Self::notify_input_handling_ended(this, LeaveHeapState::ReachedTimeout);
        }
        // Epilogue callbacks. These callbacks may trigger GC themselves and thus
        // cannot be related exactly to garbage collection cycles.
        //
        // GCTracer scopes are managed by callees.
        invoke_external_callbacks::<HeapCollectGarbageClosure_2>(
            Self::isolate(this),
            HeapCollectGarbageClosure_2 { this_: this, gc_callback_flags, gc_type },
        );
        if matches!(collector, GarbageCollector::MARK_COMPACTOR) {
            if (gc_callback_flags & (GC_CALLBACK_FLAG_FORCED | GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE)) as i32
                != 0
            {
                Isolate::count_usage(Self::isolate(this), UseCounterFeature::ForcedGC);
            }
            if (*V8_FLAGS.p()).heap_snapshot_on_gc.to_i32() >= 0 {
                let gc_counter_filter = (*V8_FLAGS.p()).heap_snapshot_on_gc.to_i32() as usize;
                if !Isolate::has_active_deserializer(Self::isolate(this))
                    && (gc_counter_filter == 0 || gc_counter_filter == (*this).ms_count as usize)
                {
                    HeapProfiler::write_snapshot_to_disk_after_gc(
                        Self::heap_profiler(this),
                        HeapProfiler::get_default_heap_snapshot_options_for_testing_usage(),
                    );
                }
            }
        } else {
            // Start incremental marking for the next cycle. We do this only for
            // minor GCs to avoid a loop where mark-compact causes another mark-compact.
            Self::start_incremental_marking_if_allocation_limit_is_reached(
                this,
                Self::main_thread_local_heap(this),
                Self::gc_flags_for_incremental_marking(this),
                GC_CALLBACK_SCHEDULE_IDLE_GARBAGE_COLLECTION,
            );
            if (*V8_FLAGS.p()).minor_ms.to_bool()
                && !matches!(gc_reason, GarbageCollectionReason::FinalizeMinorMSForMajorGC)
            {
                Self::start_minor_ms_concurrent_marking_if_needed(this);
            }
        }
        if *StrongAlias::<PerformHeapLimitCheckTag, bool>::to_bool(&raw const perform_heap_limit_check) {
            Self::check_heap_limit_reached(this);
        }
        if matches!(collector, GarbageCollector::MARK_COMPACTOR) {
            if *StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::to_bool(
                &raw const check_ineffective_mark_compact,
            ) {
                Self::check_ineffective_mark_compact(
                    this,
                    Self::old_generation_consumed_bytes(this),
                    Self::global_consumed_bytes(this),
                    GCTracer::average_mark_compact_mutator_utilization(Self::tracer(this)),
                );
            }
            (*this).current_gc_flags = <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::NoFlags);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapCollectGarbageClosure {
    pub this_: *mut Heap,
    pub gc_callback_flags: GCCallbackFlags,
    pub gc_type: GCType,
}

impl HeapCollectGarbageClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // Ensure that all pending phantom callbacks are invoked.
        GlobalHandles::invoke_second_pass_phantom_callbacks(Isolate::global_handles(Heap::isolate((*this).this_)));
        // Prologue callbacks registered with Heap.
        Heap::call_gc_prologue_callbacks(
            (*this).this_,
            (*this).gc_type,
            (*this).gc_callback_flags,
            ScopeId::HEAP_EXTERNAL_PROLOGUE,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapCollectGarbageClosure_3 {
    pub this_: *mut Heap,
    pub collector: GarbageCollector,
    pub gc_reason: GarbageCollectionReason,
    pub collector_reason: *const i8,
    pub gc_callback_flags: GCCallbackFlags,
}

impl HeapCollectGarbageClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let committed_memory_before: usize = if matches!((*this).collector, GarbageCollector::MARK_COMPACTOR) {
            Heap::committed_old_generation_memory((*this).this_)
        } else {
            0
        };
        GCTracer::start_observable_pause(Heap::tracer((*this).this_), TimeTicks::now());
        let _state = rt::scoped(VMState::<{ StateTag::GC as u16 }>::new(Heap::isolate((*this).this_)));
        rt::object!(
            devtools_trace_event_scope = DevToolsTraceEventScope::construct(
                (*this).this_,
                if Heap::is_young_generation_collector((*this).collector) {
                    rt::literal(b"MinorGC\0")
                } else {
                    rt::literal(b"MajorGC\0")
                } as *const i8,
                to_string_garbage_collection_reason((*this).gc_reason)
            )
        );
        Heap::garbage_collection_prologue((*this).this_, (*this).gc_reason, (*this).gc_callback_flags);
        {
            rt::local!(
                record_gc_phases_info =
                    RecordGCPhasesInfo::construct((*this).this_, (*this).collector, (*this).gc_reason)
            );
            rt::scoped!(optional_2<TimedHistogramScope, OptionalMoveBaseTimedHistogramScope>, histogram_timer_scope = optional_2::<TimedHistogramScope, OptionalMoveBaseTimedHistogramScope>::new());
            rt::scoped!(optional_2<OptionalTimedHistogramScope, OptionalMoveBaseOptionalTimedHistogramScope>, histogram_timer_priority_scope = optional_2::<OptionalTimedHistogramScope, OptionalMoveBaseOptionalTimedHistogramScope>::new());
            if !RecordGCPhasesInfo::type_timer(record_gc_phases_info).is_null() {
                optional_2::<TimedHistogramScope, OptionalMoveBaseTimedHistogramScope>::emplace_0_2::<
                    *mut TimedHistogram,
                    *mut Isolate,
                    *mut TimedHistogram,
                    *mut *mut Isolate,
                >(
                    &raw mut histogram_timer_scope,
                    &mut RecordGCPhasesInfo::type_timer(record_gc_phases_info),
                    &raw mut (*(*this).this_).isolate,
                );
            }
            if !RecordGCPhasesInfo::type_priority_timer(record_gc_phases_info).is_null() {
                optional_2::<OptionalTimedHistogramScope, OptionalMoveBaseOptionalTimedHistogramScope>::emplace_2::<
                    TimedHistogram,
                    *mut Isolate,
                    OptionalTimedHistogramScopeMode,
                    TimedHistogram,
                    *mut *mut Isolate,
                    OptionalTimedHistogramScopeMode,
                >(
                    &raw mut histogram_timer_priority_scope,
                    &mut RecordGCPhasesInfo::type_priority_timer(record_gc_phases_info),
                    &raw mut (*(*this).this_).isolate,
                    &mut OptionalTimedHistogramScopeMode::TAKE_TIME,
                );
            }
            Heap::perform_garbage_collection(
                (*this).this_,
                (*this).collector,
                (*this).gc_reason,
                (*this).collector_reason,
            );
            // Clear flags describing the current GC now that the current GC is
            // complete. Do this before garbage_collection_epilogue() since that could
            // trigger another unforced GC.
            (*(*this).this_).is_current_gc_forced = false;
            (*(*this).this_).is_current_gc_for_heap_profiler = false;
            if matches!((*this).collector, GarbageCollector::MARK_COMPACTOR | GarbageCollector::SCAVENGER) {
                GCTracer::record_gc_phases_histograms(
                    Heap::tracer((*this).this_),
                    RecordGCPhasesInfo::mode(record_gc_phases_info),
                );
            }
            if matches!((*this).collector, GarbageCollector::MARK_COMPACTOR | GarbageCollector::MINOR_MARK_SWEEPER) {
                cpp_heap::CppHeap::finish_atomic_sweeping_if_running(cpp_heap::CppHeap::from(Heap::cpp_heap(
                    (*this).this_,
                )));
            }
        }
        Heap::garbage_collection_epilogue((*this).this_, (*this).collector);
        if matches!((*this).collector, GarbageCollector::MARK_COMPACTOR)
            && (*V8_FLAGS.p()).track_detached_contexts.to_bool()
        {
            Isolate::check_detached_contexts_after_gc(Heap::isolate((*this).this_));
        }
        if matches!((*this).collector, GarbageCollector::MARK_COMPACTOR) {
            if !eq_unique_ptr::<MemoryReducerBase, default_delete<MemoryReducerBase>>(
                (*(*this).this_).memory_reducer,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                let object = (*(*this).this_).memory_reducer.arrow();
                ((**(object as *const *const MemoryReducerBaseVtable)).notify_mark_compact)(
                    object,
                    committed_memory_before,
                );
            }
            if Heap::old_generation_size_of_objects((*this).this_)
                < (*(*this).this_).initial_max_old_generation_size_threshold
            {
                HeapLimits::maybe_reset_maximum_sizes(
                    Heap::limits((*this).this_),
                    Heap::physical_memory((*this).this_),
                );
            }
        }
        GCTracer::stop_atomic_pause(Heap::tracer((*this).this_));
        GCTracer::stop_observable_pause(Heap::tracer((*this).this_), (*this).collector, TimeTicks::now());
        // Young generation cycles finish atomically. It is important that
        // stop_observable_pause, and stop_cycle are called in this
        // order; the latter may replace the current event with that of an
        // interrupted full cycle.
        if Heap::is_young_generation_collector((*this).collector) {
            GCTracer::stop_young_cycle_if_finished(Heap::tracer((*this).this_));
        } else {
            GCTracer::stop_full_cycle_if_finished(Heap::tracer((*this).this_));
        }
        Heap::recompute_limits((*this).this_, (*this).collector);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapCollectGarbageClosure_2 {
    pub this_: *mut Heap,
    pub gc_callback_flags: GCCallbackFlags,
    pub gc_type: GCType,
}

impl HeapCollectGarbageClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // Epilogue callbacks registered with Heap.
        Heap::call_gc_epilogue_callbacks(
            (*this).this_,
            (*this).gc_type,
            (*this).gc_callback_flags,
            ScopeId::HEAP_EXTERNAL_EPILOGUE,
        );
        GlobalHandles::post_garbage_collection_processing(
            Isolate::global_handles(Heap::isolate((*this).this_)),
            (*this).gc_callback_flags,
        );
    }
}

pub trait Call_3: Sized {
    unsafe fn call(this: *const Self);
}

impl Call_3 for HeapCollectGarbageClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { HeapCollectGarbageClosure::call(this) }
}

impl Call_3 for HeapCollectGarbageClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) { HeapCollectGarbageClosure_2::call(this) }
}

impl Heap {
    pub unsafe fn reached_heap_limit(this: *mut Self) -> bool {
        !Self::can_expand_old_generation(this, 0)
            || ((*V8_FLAGS.p()).enforce_global_heap_limit.to_bool()
                && Self::global_consumed_bytes(this) >= HeapLimits::max_global_memory_size(Self::limits(this)))
    }

    pub unsafe fn has_consecutive_ineffective_mark_compact(this: *const Self) -> bool {
        AtomicBaseI32::load(&raw const (*this).consecutive_ineffective_mark_compacts.base.base, MEMORY_ORDER_RELAXED)
            > 0
    }

    pub unsafe fn check_heap_limit_reached(this: *mut Self) {
        if Self::reached_heap_limit(this) {
            Self::invoke_near_heap_limit_callback(this);
            if Self::reached_heap_limit(this) {
                if (*V8_FLAGS.p()).heap_snapshot_on_oom.to_bool()
                    && !Isolate::has_active_deserializer(Self::isolate(this))
                {
                    HeapProfiler::write_snapshot_to_disk_after_gc(
                        Self::heap_profiler(this),
                        HeapProfiler::get_default_heap_snapshot_options_for_testing_usage(),
                    );
                }
                Self::fatal_process_out_of_memory(this, c"Reached heap limit".as_ptr());
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskOnContextDispose {
    pub base: CancelableTask,
    pub isolate: *mut Isolate,
    pub stack_state: EmbedderStackState,
    pub id: usize,
    pub gc_count: StrongAlias<GCEpochTag, u32>,
    pub creation_time: TimeTicks,
}

impl TaskOnContextDispose {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CancelableTask::destroy(this as *mut CancelableTask); }

    #[inline]
    pub unsafe fn try_post_job(heap: *mut Heap, id: usize, gc_count: StrongAlias<GCEpochTag, u32>) {
        rt::scoped!(
            shared_ptr<TaskRunner>,
            task_runner = Heap::get_foreground_task_runner(heap, TaskPriority::UserVisible)
        );
        let object = task_runner.arrow() as *const TaskRunner;
        let non_nestable_tasks_enabled: bool =
            ((**(object as *const *const TaskRunnerVtable)).non_nestable_tasks_enabled)(object);
        rt::scoped!(
            UniquePtrTaskOnContextDispose,
            task = make_unique_task_on_context_dispose(
                Heap::isolate(heap),
                if non_nestable_tasks_enabled {
                    EmbedderStackState::NoHeapPointers
                } else {
                    EmbedderStackState::MayContainHeapPointers
                },
                id,
                gc_count
            )
        );
        if non_nestable_tasks_enabled {
            TaskRunner::post_non_nestable_task(
                task_runner.arrow(),
                UniquePtrTask::from_unique_ptr_task_on_context_dispose(&raw mut task),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_254_VALUE.p() }),
            );
        } else {
            TaskRunner::post_task(
                task_runner.arrow(),
                UniquePtrTask::from_unique_ptr_task_on_context_dispose(&raw mut task),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_448_VALUE.p() }),
            );
        }
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        stack_state: EmbedderStackState,
        id: usize,
        gc_count: StrongAlias<GCEpochTag, u32>,
    ) {
        CancelableTask::construct(this as *mut CancelableTask, isolate);
        (*this).base.base_cancelable.vptr = &raw const TASK_ON_CONTEXT_DISPOSE_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_task.vptr = &raw const TASK_ON_CONTEXT_DISPOSE_VTABLE.0.1.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).stack_state = stack_state;
        (*this).id = id;
        (*this).gc_count = gc_count;
        (*this).creation_time = TimeTicks::now();
    }

    #[inline]
    pub unsafe fn run_internal(this: *mut Self) {
        // If the GC epoch doesn't match anymore, a GC was already triggered since
        // notify_context_disposed(). In this case we just bail out.
        let is_same_epoch = eq_2::<GCEpochTag>(Heap::gc_count(Isolate::heap((*this).isolate)), (*this).gc_count);
        if is_same_epoch {
            Self::try_run_minor_gc(this);
        } else if (*V8_FLAGS.p()).trace_context_disposal.to_bool() {
            Isolate::print_with_timestamp(
                (*this).isolate,
                c"[context-disposal task] epochs do not match, not starting any action.".as_ptr(),
                rt::va!(),
            );
        }
    }

    #[inline]
    pub unsafe fn try_run_minor_gc(this: *mut Self) {
        // We bail out for a young gen below 1MB to avoid executing GC
        // when the mutator is not actually active.
        // Use a small limit here to not postpone other work too much. We only
        // trigger the GC when the estimated GC time is below this limit.
        // Do not trigger Minor GC if marking is running. This would finalize it.
        if IncrementalMarking::is_marking(Heap::incremental_marking(Isolate::heap((*this).isolate))) {
            if (*V8_FLAGS.p()).trace_context_disposal.to_bool() {
                Isolate::print_with_timestamp(
                    (*this).isolate,
                    c"[context-disposal task] marking already running\n".as_ptr(),
                    rt::va!(),
                );
            }
            return;
        }
        let heap = Isolate::heap((*this).isolate);
        let young_gen_gc_speed = GCTracer::young_generation_speed_in_bytes_per_millisecond(
            Heap::tracer(heap),
            YoungGenerationSpeedMode::UpToAndIncludingAtomicPause,
        );
        if !young_gen_gc_speed.to_bool() {
            return;
        }
        let young_gen_bytes = Heap::young_generation_size_of_objects(heap);
        let young_gen_estimate = TimeDelta::from_milliseconds_d(
            young_gen_bytes as f64 / *optional::<f64>::deref(&raw const young_gen_gc_speed),
        );
        let run_young_gen_gc =
            lt_strong_ordering_2(young_gen_estimate.cmp(IDLE_LIMIT), CmpUnspecifiedParam { _empty: 0 })
                && young_gen_bytes > MIN_YOUN_GEN_SIZE;
        if (*V8_FLAGS.p()).trace_context_disposal.to_bool() {
            Isolate::print_with_timestamp((*this).isolate, c"[context-disposal task] young generation size: %zuKB (min: %zuKB), GC speed: %fKB/ms, estimated time: %fms%s\n".as_ptr(), rt::va!(young_gen_bytes / KB as usize, (1 * MB) as usize / KB as usize, *optional::<f64>::deref(&raw const young_gen_gc_speed) / KB as f64, TimeDelta::in_milliseconds_f(&raw const young_gen_estimate), if run_young_gen_gc { c", performing young gen GC".as_ptr() } else { c", not starting young gen GC".as_ptr() }));
        }
        if run_young_gen_gc {
            rt::object!(
                scope = EmbedderStackStateScope::construct(
                    heap,
                    EmbedderStackStateOrigin::ImplicitThroughTask,
                    (*this).stack_state
                )
            );
            Heap::collect_garbage(
                heap,
                AllocationSpace::NEW_SPACE,
                GarbageCollectionReason::IdleContextDisposal,
                NO_GC_CALLBACK_FLAGS,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
                StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::from_move(true),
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

pub static TASK_ON_CONTEXT_DISPOSE_VTABLE: rt::Const<(rt::VTable<TaskOnContextDisposeVtable>, rt::VTable<TaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: TaskOnContextDisposeVtable {
                destroy: TaskOnContextDispose::destroy,
                delete: |p0| unsafe {
                    TaskOnContextDispose::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
                run_internal: TaskOnContextDispose::run_internal,
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(TaskOnContextDispose, base.base_task) as isize),
            type_info: std::ptr::null(),
            slots: TaskVtable {
                destroy: |p0| unsafe {
                    TaskOnContextDispose::destroy((p0 as *mut u8).sub(offset_of!(TaskOnContextDispose, base.base_task))
                        as *mut TaskOnContextDispose)
                },
                delete: |p0| unsafe {
                    TaskOnContextDispose::destroy(
                        (p0 as *mut u8).sub(offset_of!(TaskOnContextDispose, base.base_task))
                            as *mut TaskOnContextDispose,
                    );
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(TaskOnContextDispose, base.base_task)) as *mut rt::c_void
                    );
                },
                run: |p0| unsafe {
                    CancelableTask::run(
                        (p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask
                    )
                },
            },
        },
    ));

impl Heap {
    pub unsafe fn notify_context_disposed(this: *mut Self, has_dependent_context: bool) -> i32 {
        // The survival rate of the disposed context is not indicative of the
        // survival rate of the next one.
        (*this).high_young_generation_survival_rate = false;
        if !has_dependent_context {
            GCTracer::reset_survival_events(Self::tracer(this));
            if !(*this).initial_size_overwritten {
                HeapLimits::reset_allocation_limit(Self::limits(this));
            }
            if (*this).memory_reducer.to_bool() {
                let object = (*this).memory_reducer.arrow();
                ((**(object as *const *const MemoryReducerBaseVtable)).notify_possible_garbage)(object);
            }
        } else if (*V8_FLAGS.p()).idle_gc_on_context_disposal.to_bool() && !FlagValues::SINGLE_GENERATION.to_bool() {
            let id = (*this).notify_context_disposed_counter;
            (*this).notify_context_disposed_counter = id.wrapping_add(1);
            TaskOnContextDispose::try_post_job(this, id, Self::gc_count(this));
        }
        if !Isolate::context(Self::isolate(this)).base.is_null() {
            Self::remove_dirty_finalization_registries_on_context(
                this,
                Isolate::raw_native_context(Self::isolate(this)),
            );
            Context::set_retained_maps(
                Isolate::raw_native_context(Self::isolate(this)).arrow() as *mut Context,
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_heap(this).empty_weak_array_list().base.base.base),
            );
        }
        (*this).contexts_disposed = (*this).contexts_disposed.wrapping_add(1);
        (*this).contexts_disposed
    }

    pub unsafe fn start_incremental_marking(
        this: *mut Self,
        gc_flags: Flags<GCFlag, u8>,
        gc_reason: GarbageCollectionReason,
        gc_callback_flags: GCCallbackFlags,
        collector: GarbageCollector,
        reason: *const i8,
    ) {
        if (*this).gc_callbacks_depth > 0 {
            // Do not start incremental marking while invoking GC callbacks.
            // Heap::collect_garbage already decided which GC is going to be
            // invoked. In case it chose a young-gen GC, starting an incremental
            // full GC during callbacks would break the separate GC phases
            // guarantee.
            return;
        }
        // Completing sweeping below may trigger embedder CppHeap object finalizers
        // (C++ destructors, via finish_sweeping_if_running / finish_sweeping_if_out_of_work),
        // and incremental_marking()->start() triggers embedder GC prologue and
        // epilogue callbacks.
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(Self::isolate(this)));
        rt::object!(
            no_js_object_modification = DisallowJSObjectModification::construct_with_isolate(Self::isolate(this))
        );
        if Self::is_young_generation_collector(collector) {
            Self::complete_sweeping_young(this, CompleteSweepingReason::StartMinorMarking);
        } else {
            // Sweeping needs to be completed such that markbits are all cleared before
            // starting marking again.
            Self::complete_sweeping_full(this, CompleteSweepingReason::StartMajorMarking);
        }
        rt::scoped!(optional_2<SafepointScope, OptionalMoveBaseSafepointScope>, safepoint_scope = optional_2::<SafepointScope, OptionalMoveBaseSafepointScope>::new());
        optional_2::<SafepointScope, OptionalMoveBaseSafepointScope>::emplace_ptr::<
            Isolate,
            GlobalSafepointForSharedSpaceIsolateTag,
        >(
            &raw mut safepoint_scope, &mut Self::isolate(this), GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE_STATIC.p()
        );
        rt::object!(VectorIsolate_2, paused_clients = Self::pause_concurrent_threads_in_clients(this, collector));
        // Now that sweeping is completed, we can start the next full GC cycle.
        GCTracer::start_cycle(
            Self::tracer(this),
            collector,
            gc_reason,
            std::ptr::null::<i8>(),
            GCTracerMarkingType::Incremental,
        );
        (*this).current_gc_flags = gc_flags;
        (*this).current_gc_callback_flags = gc_callback_flags;
        IncrementalMarking::start(Self::incremental_marking(this), collector, gc_reason, reason);
        if matches!(collector, GarbageCollector::MARK_COMPACTOR) {
            // During loading we might overshoot the limit by a large amount. Ensure
            // allocation limits are at least at or above current sizes to not finalize
            // incremental marking prematurely.
            Self::ensure_minimum_remaining_allocation_limit(this, 0);
        }
        if Isolate::is_shared_space_isolate(Self::isolate(this)) {
            for client in
                rt::values(VectorIsolate_2::begin(paused_clients).__i, VectorIsolate_2::end(paused_clients).__i)
            {
                ConcurrentMarking::resume(Self::concurrent_marking(Isolate::heap(client)));
            }
        }
    }

    pub unsafe fn complete_array_buffer_sweeping(this: *mut Self) {
        if ArrayBufferSweeper::sweeping_in_progress(Self::array_buffer_sweeper(this)) {
            let mut scope_id = ScopeId::MC_INCREMENTAL;
            match GCTracer::get_current_collector(Self::tracer(this)) {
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
                rt::scoped(GCTracerScope::with_thread_kind(Self::tracer(this), scope_id, ThreadKind::Main));
            ArrayBufferSweeper::ensure_finished(Self::array_buffer_sweeper(this));
        }
    }

    pub unsafe fn complete_sweeping_full(this: *mut Self, reason: CompleteSweepingReason) {
        Self::ensure_sweeping_completed(this, SweepingForcedFinalizationMode::UnifiedHeap, reason);
    }

    pub unsafe fn start_incremental_marking_on_interrupt(this: *mut Self) {
        Self::start_incremental_marking_if_allocation_limit_is_reached(
            this,
            Self::main_thread_local_heap(this),
            Self::gc_flags_for_incremental_marking(this),
            GC_CALLBACK_SCHEDULE_IDLE_GARBAGE_COLLECTION,
        );
    }

    pub unsafe fn start_incremental_marking_if_allocation_limit_is_reached(
        this: *mut Self,
        local_heap: *mut LocalHeap,
        gc_flags: Flags<GCFlag, u8>,
        gc_callback_flags: GCCallbackFlags,
    ) {
        if IncrementalMarking::is_stopped(Self::incremental_marking(this))
            && IncrementalMarking::can_and_should_be_started(Self::incremental_marking(this))
        {
            let pair { first: limit, second: reason } = Self::incremental_marking_limit_reached(this);
            match limit {
                IncrementalMarkingLimit::HardLimit => {
                    if LocalHeap::is_main_thread_for(local_heap, this) {
                        Self::start_incremental_marking(
                            this,
                            gc_flags,
                            if Self::old_generation_space_available(this) <= Self::new_space_target_capacity(this) {
                                GarbageCollectionReason::AllocationLimit
                            } else {
                                GarbageCollectionReason::GlobalAllocationLimit
                            },
                            gc_callback_flags,
                            GarbageCollector::MARK_COMPACTOR,
                            reason,
                        );
                    } else {
                        let _access = rt::scoped(ExecutionAccess::new(Self::isolate(this)));
                        StackGuard::request_start_incremental_marking(Isolate::stack_guard(Self::isolate(this)));
                        let job = IncrementalMarking::incremental_marking_job(Self::incremental_marking(this));
                        if !job.is_null() {
                            IncrementalMarkingJob::schedule_task(job);
                        }
                    }
                }
                IncrementalMarkingLimit::SoftLimit => {
                    let job = IncrementalMarking::incremental_marking_job(Self::incremental_marking(this));
                    if !job.is_null() {
                        IncrementalMarkingJob::schedule_task(job);
                    }
                }
                IncrementalMarkingLimit::FallbackForEmbedderLimit => {
                    // This is a fallback case where no appropriate limits have been
                    // configured yet.
                    if LocalHeap::is_main_thread_for(local_heap, this) && !Self::memory_reducer(this).is_null() {
                        let object = Self::memory_reducer(this);
                        ((**(object as *const *const MemoryReducerBaseVtable)).notify_possible_garbage)(object);
                    }
                }
                IncrementalMarkingLimit::NoLimit => {}
            }
        }
    }
}

pub trait CopyOrMoveRangeImpl_2<TSlot, AtomicOp, NonAtomicOp>: Sized {
    unsafe fn copy_or_move_range_impl(
        heap: *mut Heap,
        dst_object: TaggedHeapObject,
        dst_slot: TSlot,
        src_slot: TSlot,
        len: i32,
        mode: WriteBarrierMode,
        atomic_op: AtomicOp,
        non_atomic_op: NonAtomicOp,
    );
}

pub unsafe fn copy_or_move_range_impl_compressed_maybe_object_slot_move_range_closure(
    heap: *mut Heap,
    dst_object: TaggedHeapObject,
    dst_slot: CompressedMaybeObjectSlot,
    src_slot: CompressedMaybeObjectSlot,
    len: i32,
    mode: WriteBarrierMode,
    atomic_op: HeapMoveRangeClosure<CompressedMaybeObjectSlot>,
    non_atomic_op: HeapMoveRangeClosure_2<CompressedMaybeObjectSlot>,
) {
    let dst_chunk = MemoryChunk::from_heap_object_heap_object(dst_object);
    // Young generation object with marking being off, we can use plain memcopy
    // without write barriers.
    if !MemoryChunk::pointers_from_here_are_interesting(dst_chunk) {
        HeapMoveRangeClosure_2::<CompressedMaybeObjectSlot>::call(
            &raw const non_atomic_op,
            dst_slot,
            src_slot,
            len as u32,
        );
        return;
    }
    let dst_end = dst_slot.base.add(len as u32);
    // Falling through here means either old generation object or marking being
    // on.
    // Ensure that checking is_marking() flag on the page is enough.
    if (*V8_FLAGS.p()).concurrent_marking.to_bool() && MemoryChunk::is_marking(dst_chunk) {
        HeapMoveRangeClosure::<CompressedMaybeObjectSlot>::call(
            &raw const atomic_op,
            dst_slot,
            dst_end,
            src_slot,
            len as u32,
        );
    } else if (*V8_FLAGS.p()).minor_ms.to_bool() && Sweeper::is_iterating_promoted_pages(Heap::sweeper(heap)) {
        HeapMoveRangeClosure::<CompressedMaybeObjectSlot>::call(
            &raw const atomic_op,
            dst_slot,
            dst_end,
            src_slot,
            len as u32,
        );
    } else {
        HeapMoveRangeClosure_2::<CompressedMaybeObjectSlot>::call(
            &raw const non_atomic_op,
            dst_slot,
            src_slot,
            len as u32,
        );
    }
    if matches!(mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
        return;
    }
    WriteBarrier::for_range::<CompressedMaybeObjectSlot>(heap, dst_object, dst_slot, dst_end);
}

pub trait CopyOrMoveRangeImpl<TSlot, AtomicOp, NonAtomicOp>: Sized {
    unsafe fn copy_or_move_range_impl(
        heap: *mut Heap,
        dst_object: TaggedHeapObject,
        dst_slot: TSlot,
        src_slot: TSlot,
        len: i32,
        mode: WriteBarrierMode,
        atomic_op: AtomicOp,
        non_atomic_op: NonAtomicOp,
    );
}

pub unsafe fn copy_or_move_range_impl_compressed_maybe_object_slot_copy_range_closure(
    heap: *mut Heap,
    dst_object: TaggedHeapObject,
    dst_slot: CompressedMaybeObjectSlot,
    src_slot: CompressedMaybeObjectSlot,
    len: i32,
    mode: WriteBarrierMode,
    atomic_op: HeapCopyRangeClosure<CompressedMaybeObjectSlot>,
    non_atomic_op: HeapCopyRangeClosure_2<CompressedMaybeObjectSlot>,
) {
    let dst_chunk = MemoryChunk::from_heap_object_heap_object(dst_object);
    // Young generation object with marking being off, we can use plain memcopy
    // without write barriers.
    if !MemoryChunk::pointers_from_here_are_interesting(dst_chunk) {
        HeapCopyRangeClosure_2::<CompressedMaybeObjectSlot>::call(
            &raw const non_atomic_op,
            dst_slot,
            src_slot,
            len as u32,
        );
        return;
    }
    let dst_end = dst_slot.base.add(len as u32);
    // Falling through here means either old generation object or marking being
    // on.
    // Ensure that checking is_marking() flag on the page is enough.
    if (*V8_FLAGS.p()).concurrent_marking.to_bool() && MemoryChunk::is_marking(dst_chunk) {
        HeapCopyRangeClosure::<CompressedMaybeObjectSlot>::call(&raw const atomic_op, dst_slot, dst_end, src_slot, len);
    } else if (*V8_FLAGS.p()).minor_ms.to_bool() && Sweeper::is_iterating_promoted_pages(Heap::sweeper(heap)) {
        HeapCopyRangeClosure::<CompressedMaybeObjectSlot>::call(&raw const atomic_op, dst_slot, dst_end, src_slot, len);
    } else {
        HeapCopyRangeClosure_2::<CompressedMaybeObjectSlot>::call(
            &raw const non_atomic_op,
            dst_slot,
            src_slot,
            len as u32,
        );
    }
    if matches!(mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
        return;
    }
    WriteBarrier::for_range::<CompressedMaybeObjectSlot>(heap, dst_object, dst_slot, dst_end);
}

pub unsafe fn copy_or_move_range_impl_compressed_object_slot_move_range_closure(
    heap: *mut Heap,
    dst_object: TaggedHeapObject,
    dst_slot: CompressedObjectSlot,
    src_slot: CompressedObjectSlot,
    len: i32,
    mode: WriteBarrierMode,
    atomic_op: HeapMoveRangeClosure<CompressedObjectSlot>,
    non_atomic_op: HeapMoveRangeClosure_2<CompressedObjectSlot>,
) {
    let dst_chunk = MemoryChunk::from_heap_object_heap_object(dst_object);
    // Young generation object with marking being off, we can use plain memcopy
    // without write barriers.
    if !MemoryChunk::pointers_from_here_are_interesting(dst_chunk) {
        HeapMoveRangeClosure_2::<CompressedObjectSlot>::call(&raw const non_atomic_op, dst_slot, src_slot, len as u32);
        return;
    }
    let dst_end = dst_slot.base.add(len as u32);
    // Falling through here means either old generation object or marking being
    // on.
    // Ensure that checking is_marking() flag on the page is enough.
    if (*V8_FLAGS.p()).concurrent_marking.to_bool() && MemoryChunk::is_marking(dst_chunk) {
        HeapMoveRangeClosure::<CompressedObjectSlot>::call(
            &raw const atomic_op,
            dst_slot,
            dst_end,
            src_slot,
            len as u32,
        );
    } else if (*V8_FLAGS.p()).minor_ms.to_bool() && Sweeper::is_iterating_promoted_pages(Heap::sweeper(heap)) {
        HeapMoveRangeClosure::<CompressedObjectSlot>::call(
            &raw const atomic_op,
            dst_slot,
            dst_end,
            src_slot,
            len as u32,
        );
    } else {
        HeapMoveRangeClosure_2::<CompressedObjectSlot>::call(&raw const non_atomic_op, dst_slot, src_slot, len as u32);
    }
    if matches!(mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
        return;
    }
    WriteBarrier::for_range::<CompressedObjectSlot>(heap, dst_object, dst_slot, dst_end);
}

pub unsafe fn copy_or_move_range_impl_compressed_object_slot_copy_range_closure(
    heap: *mut Heap,
    dst_object: TaggedHeapObject,
    dst_slot: CompressedObjectSlot,
    src_slot: CompressedObjectSlot,
    len: i32,
    mode: WriteBarrierMode,
    atomic_op: HeapCopyRangeClosure<CompressedObjectSlot>,
    non_atomic_op: HeapCopyRangeClosure_2<CompressedObjectSlot>,
) {
    let dst_chunk = MemoryChunk::from_heap_object_heap_object(dst_object);
    // Young generation object with marking being off, we can use plain memcopy
    // without write barriers.
    if !MemoryChunk::pointers_from_here_are_interesting(dst_chunk) {
        HeapCopyRangeClosure_2::<CompressedObjectSlot>::call(&raw const non_atomic_op, dst_slot, src_slot, len as u32);
        return;
    }
    let dst_end = dst_slot.base.add(len as u32);
    // Falling through here means either old generation object or marking being
    // on.
    // Ensure that checking is_marking() flag on the page is enough.
    if (*V8_FLAGS.p()).concurrent_marking.to_bool() && MemoryChunk::is_marking(dst_chunk) {
        HeapCopyRangeClosure::<CompressedObjectSlot>::call(&raw const atomic_op, dst_slot, dst_end, src_slot, len);
    } else if (*V8_FLAGS.p()).minor_ms.to_bool() && Sweeper::is_iterating_promoted_pages(Heap::sweeper(heap)) {
        HeapCopyRangeClosure::<CompressedObjectSlot>::call(&raw const atomic_op, dst_slot, dst_end, src_slot, len);
    } else {
        HeapCopyRangeClosure_2::<CompressedObjectSlot>::call(&raw const non_atomic_op, dst_slot, src_slot, len as u32);
    }
    if matches!(mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
        return;
    }
    WriteBarrier::for_range::<CompressedObjectSlot>(heap, dst_object, dst_slot, dst_end);
}

impl
    CopyOrMoveRangeImpl_2<
        CompressedMaybeObjectSlot,
        HeapMoveRangeClosure<CompressedMaybeObjectSlot>,
        HeapMoveRangeClosure_2<CompressedMaybeObjectSlot>,
    > for *mut Heap
{
    #[inline(always)]
    unsafe fn copy_or_move_range_impl(
        heap: Self,
        dst_object: TaggedHeapObject,
        dst_slot: CompressedMaybeObjectSlot,
        src_slot: CompressedMaybeObjectSlot,
        len: i32,
        mode: WriteBarrierMode,
        atomic_op: HeapMoveRangeClosure<CompressedMaybeObjectSlot>,
        non_atomic_op: HeapMoveRangeClosure_2<CompressedMaybeObjectSlot>,
    ) {
        copy_or_move_range_impl_compressed_maybe_object_slot_move_range_closure(
            heap,
            dst_object,
            dst_slot,
            src_slot,
            len,
            mode,
            atomic_op,
            non_atomic_op,
        )
    }
}

impl
    CopyOrMoveRangeImpl<
        CompressedMaybeObjectSlot,
        HeapCopyRangeClosure<CompressedMaybeObjectSlot>,
        HeapCopyRangeClosure_2<CompressedMaybeObjectSlot>,
    > for *mut Heap
{
    #[inline(always)]
    unsafe fn copy_or_move_range_impl(
        heap: Self,
        dst_object: TaggedHeapObject,
        dst_slot: CompressedMaybeObjectSlot,
        src_slot: CompressedMaybeObjectSlot,
        len: i32,
        mode: WriteBarrierMode,
        atomic_op: HeapCopyRangeClosure<CompressedMaybeObjectSlot>,
        non_atomic_op: HeapCopyRangeClosure_2<CompressedMaybeObjectSlot>,
    ) {
        copy_or_move_range_impl_compressed_maybe_object_slot_copy_range_closure(
            heap,
            dst_object,
            dst_slot,
            src_slot,
            len,
            mode,
            atomic_op,
            non_atomic_op,
        )
    }
}

impl
    CopyOrMoveRangeImpl_2<
        CompressedObjectSlot,
        HeapMoveRangeClosure<CompressedObjectSlot>,
        HeapMoveRangeClosure_2<CompressedObjectSlot>,
    > for *mut Heap
{
    #[inline(always)]
    unsafe fn copy_or_move_range_impl(
        heap: Self,
        dst_object: TaggedHeapObject,
        dst_slot: CompressedObjectSlot,
        src_slot: CompressedObjectSlot,
        len: i32,
        mode: WriteBarrierMode,
        atomic_op: HeapMoveRangeClosure<CompressedObjectSlot>,
        non_atomic_op: HeapMoveRangeClosure_2<CompressedObjectSlot>,
    ) {
        copy_or_move_range_impl_compressed_object_slot_move_range_closure(
            heap,
            dst_object,
            dst_slot,
            src_slot,
            len,
            mode,
            atomic_op,
            non_atomic_op,
        )
    }
}

impl
    CopyOrMoveRangeImpl<
        CompressedObjectSlot,
        HeapCopyRangeClosure<CompressedObjectSlot>,
        HeapCopyRangeClosure_2<CompressedObjectSlot>,
    > for *mut Heap
{
    #[inline(always)]
    unsafe fn copy_or_move_range_impl(
        heap: Self,
        dst_object: TaggedHeapObject,
        dst_slot: CompressedObjectSlot,
        src_slot: CompressedObjectSlot,
        len: i32,
        mode: WriteBarrierMode,
        atomic_op: HeapCopyRangeClosure<CompressedObjectSlot>,
        non_atomic_op: HeapCopyRangeClosure_2<CompressedObjectSlot>,
    ) {
        copy_or_move_range_impl_compressed_object_slot_copy_range_closure(
            heap,
            dst_object,
            dst_slot,
            src_slot,
            len,
            mode,
            atomic_op,
            non_atomic_op,
        )
    }
}

impl Heap {
    /// Move `len` tagged elements from `src_slot` to `dst_slot` of `dst_object`.
    /// The source and destination memory ranges can overlap.
    pub unsafe fn move_range<TSlot: Copy>(
        this: *mut Self,
        dst_object: TaggedHeapObject,
        dst_slot: TSlot,
        src_slot: TSlot,
        len: u32,
        mode: WriteBarrierMode,
    ) where
        *mut Self: CopyOrMoveRangeImpl_2<TSlot, HeapMoveRangeClosure<TSlot>, HeapMoveRangeClosure_2<TSlot>>,
    {
        // Ensure no range overflow.
        let atomic_callback = HeapMoveRangeClosure::<TSlot> { _empty: 0, _of: std::marker::PhantomData };
        let non_atomic_callback = HeapMoveRangeClosure_2::<TSlot> { _empty: 0, _of: std::marker::PhantomData };
        <*mut Self as CopyOrMoveRangeImpl_2<TSlot, HeapMoveRangeClosure<TSlot>, HeapMoveRangeClosure_2<TSlot>>>::copy_or_move_range_impl(this, dst_object, dst_slot, src_slot, len as i32, mode, atomic_callback, non_atomic_callback);
    }

    /// Copy `len` tagged elements from `src_slot` to `dst_slot` of `dst_object`.
    /// The source and destination memory ranges must not overlap.
    pub unsafe fn copy_range<TSlot: Copy>(
        this: *mut Self,
        dst_object: TaggedHeapObject,
        dst_slot: TSlot,
        src_slot: TSlot,
        len: u32,
        mode: WriteBarrierMode,
    ) where
        *mut Self: CopyOrMoveRangeImpl<TSlot, HeapCopyRangeClosure<TSlot>, HeapCopyRangeClosure_2<TSlot>>,
    {
        // Ensure ranges do not overlap.
        let atomic_callback = HeapCopyRangeClosure::<TSlot> { _empty: 0, _of: std::marker::PhantomData };
        let non_atomic_callback = HeapCopyRangeClosure_2::<TSlot> { _empty: 0, _of: std::marker::PhantomData };
        <*mut Self as CopyOrMoveRangeImpl<TSlot, HeapCopyRangeClosure<TSlot>, HeapCopyRangeClosure_2<TSlot>>>::copy_or_move_range_impl(this, dst_object, dst_slot, src_slot, len as i32, mode, atomic_callback, non_atomic_callback);
    }

    /// Trim the given array from the right.
    pub unsafe fn right_trim_array<Array: Copy, const N: i32, T: Copy>(
        this: *mut Self,
        object: Tagged<Array>,
        new_capacity_raw: u32,
        old_capacity_raw: u32,
    ) where
        T: SizeFor + SetCapacity,
    {
        let new_capacity = new_capacity_raw as i32;
        let old_capacity = old_capacity_raw as i32;
        let bytes_to_trim = old_capacity.wrapping_sub(new_capacity).wrapping_mul(N);
        // Calculate location of new array end.
        let old_size = <T as SizeFor>::size_for(old_capacity);
        let old_end = object.base.address().wrapping_add(old_size as usize);
        let new_end = old_end.wrapping_sub(bytes_to_trim as usize);
        let clear_slots = may_contain_recorded_slots(object.base);
        // Technically in new space this write might be omitted (except for debug
        // mode which iterates through the heap), but to play safer we still do it.
        // We do not create a filler for objects in a large object space.
        if !HeapLayout::in_any_large_space(object.base) {
            Self::notify_object_size_change(
                this,
                object.base,
                old_size,
                old_size.wrapping_sub(bytes_to_trim),
                if clear_slots {
                    StrongAlias::<ClearRecordedSlotsTag, bool>::from_move(true)
                } else {
                    StrongAlias::<ClearRecordedSlotsTag, bool>::from_move(false)
                },
            );
            if !FlagValues::BLACK_ALLOCATED_PAGES.to_bool() {
                let filler = HeapObject::from_address(new_end);
                // Clear the mark bits of the black area that belongs now to the filler.
                // This is an optimization. The sweeper will release black fillers anyway.
                if IncrementalMarking::black_allocation(Self::incremental_marking(this))
                    && (*Self::marking_state(this)).base.is_marked(filler)
                {
                    let page = NormalPage::from_address(new_end);
                    MarkingBitmap::clear_range::<{ AccessMode::ATOMIC as i32 }>(
                        MutablePage::marking_bitmap(page as *mut MutablePage),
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
                TaggedMaybeObject::from_tagged_object(TaggedObject::with_o(CLEARED_FREE_MEMORY_VALUE)),
                old_end.wrapping_sub(new_end) / TAGGED_SIZE as usize,
            );
        }
        // Initialize header of the trimmed array. We are storing the new capacity
        // using release store after creating a filler for the left-over space to
        // avoid races with the sweeper thread.
        <T as SetCapacity>::set_capacity(object.arrow() as *mut T, new_capacity as u32, RELEASE_STORE);
        // Notify the heap object allocation tracker of change in object layout. The
        // array may not be moved during GC, and size has to be adjusted nevertheless.
        for tracker in rt::each(
            VectorHeapObjectAllocationTracker::begin(&raw mut (*this).allocation_trackers).__i,
            VectorHeapObjectAllocationTracker::end(&raw mut (*this).allocation_trackers).__i,
        ) {
            ((**(*tracker as *const *const HeapObjectAllocationTrackerVtable)).update_object_size_event)(
                *tracker,
                object.base.address(),
                <T as SizeFor>::size_for(new_capacity),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapMoveRangeClosure<TSlot> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TSlot>,
}

impl HeapMoveRangeClosure<CompressedMaybeObjectSlot> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        dst_slot: CompressedMaybeObjectSlot,
        dst_end: CompressedMaybeObjectSlot,
        src_slot: CompressedMaybeObjectSlot,
        len: u32,
    ) {
        if dst_slot.base.lt(src_slot.base) {
            // Copy tagged values forward using relaxed load/stores that do not
            // involve value decompression.
            let atomic_dst_end = AtomicSlot::from_compressed_maybe_object_slot(dst_end);
            let mut dst = AtomicSlot::from_compressed_maybe_object_slot(dst_slot);
            let mut src = AtomicSlot::from_compressed_maybe_object_slot(src_slot);
            while dst.base.lt(atomic_dst_end.base) {
                AtomicSlotReference::assign(&mut dst.deref(), src.deref());
                SlotBaseAtomicSlot::inc(&raw mut dst.base);
                SlotBaseAtomicSlot::inc(&raw mut src.base);
            }
        } else {
            // Copy tagged values backwards using relaxed load/stores that do not
            // involve value decompression.
            let atomic_dst_begin = AtomicSlot::from_compressed_maybe_object_slot(dst_slot);
            let mut dst =
                AtomicSlot::from_compressed_maybe_object_slot(SlotBaseCompressedMaybeObjectSlot::sub_u32_mut::<
                    { SLOT_DATA_SIZE_U32 },
                >(
                    &mut dst_slot.base.add(len) as *mut CompressedMaybeObjectSlot
                        as *mut SlotBaseCompressedMaybeObjectSlot,
                    1,
                ));
            let mut src =
                AtomicSlot::from_compressed_maybe_object_slot(SlotBaseCompressedMaybeObjectSlot::sub_u32_mut::<
                    { SLOT_DATA_SIZE_U32 },
                >(
                    &mut src_slot.base.add(len) as *mut CompressedMaybeObjectSlot
                        as *mut SlotBaseCompressedMaybeObjectSlot,
                    1,
                ));
            while dst.base.ge(atomic_dst_begin.base) {
                AtomicSlotReference::assign(&mut dst.deref(), src.deref());
                SlotBaseAtomicSlot::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut dst.base);
                SlotBaseAtomicSlot::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut src.base);
            }
        }
    }
}

impl HeapMoveRangeClosure<CompressedObjectSlot> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        dst_slot: CompressedObjectSlot,
        dst_end: CompressedObjectSlot,
        src_slot: CompressedObjectSlot,
        len: u32,
    ) {
        if dst_slot.base.lt(src_slot.base) {
            // Copy tagged values forward using relaxed load/stores that do not
            // involve value decompression.
            let atomic_dst_end = AtomicSlot::from_compressed_object_slot(dst_end);
            let mut dst = AtomicSlot::from_compressed_object_slot(dst_slot);
            let mut src = AtomicSlot::from_compressed_object_slot(src_slot);
            while dst.base.lt(atomic_dst_end.base) {
                AtomicSlotReference::assign(&mut dst.deref(), src.deref());
                SlotBaseAtomicSlot::inc(&raw mut dst.base);
                SlotBaseAtomicSlot::inc(&raw mut src.base);
            }
        } else {
            // Copy tagged values backwards using relaxed load/stores that do not
            // involve value decompression.
            let atomic_dst_begin = AtomicSlot::from_compressed_object_slot(dst_slot);
            let mut dst = AtomicSlot::from_compressed_object_slot(SlotBaseCompressedObjectSlot::sub_u32_mut::<
                { SLOT_DATA_SIZE_U32 },
            >(
                &mut dst_slot.base.add(len) as *mut CompressedObjectSlot as *mut SlotBaseCompressedObjectSlot,
                1,
            ));
            let mut src = AtomicSlot::from_compressed_object_slot(SlotBaseCompressedObjectSlot::sub_u32_mut::<
                { SLOT_DATA_SIZE_U32 },
            >(
                &mut src_slot.base.add(len) as *mut CompressedObjectSlot as *mut SlotBaseCompressedObjectSlot,
                1,
            ));
            while dst.base.ge(atomic_dst_begin.base) {
                AtomicSlotReference::assign(&mut dst.deref(), src.deref());
                SlotBaseAtomicSlot::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut dst.base);
                SlotBaseAtomicSlot::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut src.base);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapMoveRangeClosure_2<TSlot> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TSlot>,
}

impl HeapMoveRangeClosure_2<CompressedMaybeObjectSlot> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        dst_slot: CompressedMaybeObjectSlot,
        src_slot: CompressedMaybeObjectSlot,
        len: u32,
    ) {
        mem_move(
            dst_slot.base.to_void_ptr(),
            src_slot.base.to_void_ptr(),
            len.wrapping_mul(TAGGED_SIZE as u32) as usize,
        );
    }
}

impl HeapMoveRangeClosure_2<CompressedObjectSlot> {
    #[inline]
    pub unsafe fn call(this: *const Self, dst_slot: CompressedObjectSlot, src_slot: CompressedObjectSlot, len: u32) {
        mem_move(
            dst_slot.base.to_void_ptr(),
            src_slot.base.to_void_ptr(),
            len.wrapping_mul(TAGGED_SIZE as u32) as usize,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapCopyRangeClosure<TSlot> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TSlot>,
}

impl<TSlot: Copy> HeapCopyRangeClosure<TSlot> {
    #[inline]
    pub unsafe fn call(this: *const Self, dst_slot: TSlot, dst_end: TSlot, src_slot: TSlot, len: i32)
    where
        AtomicSlot: slots_atomic::New<TSlot>,
    {
        let atomic_dst_end = <AtomicSlot as slots_atomic::New<TSlot>>::new(dst_end);
        let mut dst = <AtomicSlot as slots_atomic::New<TSlot>>::new(dst_slot);
        let mut src = <AtomicSlot as slots_atomic::New<TSlot>>::new(src_slot);
        while dst.base.lt(atomic_dst_end.base) {
            AtomicSlotReference::assign(&mut dst.deref(), src.deref());
            SlotBaseAtomicSlot::inc(&raw mut dst.base);
            SlotBaseAtomicSlot::inc(&raw mut src.base);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapCopyRangeClosure_2<TSlot> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TSlot>,
}

impl HeapCopyRangeClosure_2<CompressedMaybeObjectSlot> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        dst_slot: CompressedMaybeObjectSlot,
        src_slot: CompressedMaybeObjectSlot,
        len: u32,
    ) {
        mem_copy(
            dst_slot.base.to_void_ptr(),
            src_slot.base.to_void_ptr(),
            len.wrapping_mul(TAGGED_SIZE as u32) as usize,
        );
    }
}

impl HeapCopyRangeClosure_2<CompressedObjectSlot> {
    #[inline]
    pub unsafe fn call(this: *const Self, dst_slot: CompressedObjectSlot, src_slot: CompressedObjectSlot, len: u32) {
        mem_copy(
            dst_slot.base.to_void_ptr(),
            src_slot.base.to_void_ptr(),
            len.wrapping_mul(TAGGED_SIZE as u32) as usize,
        );
    }
}

impl Heap {
    pub unsafe fn collection_requested(this: *mut Self) -> bool {
        CollectionBarrier::requested_gc((*this).collection_barrier.arrow()).base.base.base.base.base.has_value()
    }

    pub unsafe fn restore_heap_limit(this: *mut Self, heap_limit: usize) {
        // Do not set the limit lower than the live size + some slack.
        let min_limit = Self::size_of_objects(this).wrapping_add(Self::size_of_objects(this) / 4);
        HeapLimits::set_maximum_sizes(
            Self::limits(this),
            HeapLimits::max_old_generation_size(Self::limits(this)).min(heap_limit.max(min_limit)),
            Self::physical_memory(this),
        );
    }

    pub unsafe fn collect_garbage_with_retry(
        this: *mut Self,
        local_heap: *mut LocalHeap,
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
        __ignore_type::assign::<bool>(
            IGNORE_STATIC.p(),
            &HeapAllocator::retry_custom_allocate(
                LocalHeap::allocator(local_heap),
                FunctionRef::<unsafe fn(usize) -> bool>::new::<CollectGarbageWithRetryClosure>(
                    &CollectGarbageWithRetryClosure { _empty: 0 },
                ),
                allocation_type,
                gc_reason,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectGarbageWithRetryClosure {
    pub _empty: u8,
}

impl CollectGarbageWithRetryClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        // retry_custom_allocate() already checks heap limits before calling
        // the allocate function.
        true
    }
}

impl api::Call<*const CollectGarbageWithRetryClosure, bool> for CollectGarbageWithRetryClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> bool { CollectGarbageWithRetryClosure::call(this) }
}

impl Heap {
    /// Performs GC after background allocation failure.
    pub unsafe fn perform_requested_gc(this: *mut Self, local_heap: *mut LocalHeap) {
        check!(LocalHeap::is_main_thread(local_heap), c"local_heap->is_main_thread()");
        let mut requested_gc = CollectionBarrier::requested_gc((*this).collection_barrier.arrow());
        if !requested_gc.to_bool() {
            return;
        }
        if *optional::<u8>::deref_mut(&raw mut requested_gc) == requested_gc_kind::MAJOR {
            Self::collect_all_garbage(
                this,
                (*this).current_gc_flags,
                GarbageCollectionReason::BackgroundAllocationFailure,
                NO_GC_CALLBACK_FLAGS,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
            );
        } else {
            Self::collect_all_available_garbage(this, GarbageCollectionReason::LastResort);
        }
    }

    pub unsafe fn update_survival_statistics(this: *mut Self, start_new_space_size: i32) {
        if start_new_space_size == 0 {
            return;
        }
        (*this).promotion_ratio = (*this).promoted_objects_size as f64 / start_new_space_size as f64 * 1e02;
        if (*this).previous_new_space_surviving_object_size > 0 {
            (*this).promotion_rate =
                (*this).promoted_objects_size as f64 / (*this).previous_new_space_surviving_object_size as f64 * 1e02;
        } else {
            (*this).promotion_rate = 0.0;
        }
        (*this).new_space_surviving_rate =
            (*this).new_space_surviving_object_size as f64 / start_new_space_size as f64 * 1e02;
        let survival_rate = (*this).promotion_ratio + (*this).new_space_surviving_rate;
        GCTracer::add_survival_ratio(Self::tracer(this), survival_rate);
    }

    /// Records whether the scavenge that just finished had a high survival rate
    /// based on the bytes that survived in regular (non-large) young pages. Needs
    /// to be invoked after the scavenge but before the young generation is
    /// resized.
    pub unsafe fn update_high_young_generation_survival_rate(this: *mut Self, survived_bytes: usize) {
        // Survivors are compared against the young generation capacity instead of
        // the young generation size at the start of the GC. Thus, a high survival
        // rate also implies that the young generation was mostly full.
        let threshold: usize = ((**((*this).new_space as *const *const NewSpaceVtable)).capacity)((*this).new_space)
            .wrapping_mul((*V8_FLAGS.p()).scavenger_high_survival_threshold.to_u32() as usize)
            / 100;
        (*this).high_young_generation_survival_rate = survived_bytes > 0 && survived_bytes >= threshold;
    }

    /// Returns true if the young generation should grow earlier and faster than
    /// usual because of a high survival rate (see --scavenger-fast-growth).
    pub unsafe fn should_grow_young_generation_fast(this: *mut Self) -> bool {
        // Only applies to resizing right after a scavenge, as the survival rate is
        // only computed for scavenges.
        (*V8_FLAGS.p()).scavenger_fast_growth.to_bool()
            && matches!((*this).current_or_last_garbage_collector, GarbageCollector::SCAVENGER)
            && Self::has_high_young_generation_survival_rate(this)
            && !Self::should_optimize_for_memory_usage(this)
    }
}

pub unsafe fn collector_scope_id(collector: GarbageCollector) -> ScopeId {
    match collector {
        GarbageCollector::MARK_COMPACTOR => ScopeId::MARK_COMPACTOR,
        GarbageCollector::MINOR_MARK_SWEEPER => ScopeId::MINOR_MARK_SWEEPER,
        GarbageCollector::SCAVENGER => ScopeId::SCAVENGER,
    }
}

pub unsafe fn clear_stub_caches(isolate: *mut Isolate) {
    StubCache::clear(Isolate::load_stub_cache(isolate));
    StubCache::clear(Isolate::store_stub_cache(isolate));
    StubCache::clear(Isolate::define_own_stub_cache(isolate));
    StubCache::clear(Isolate::has_stub_cache(isolate));
    if Isolate::is_shared_space_isolate(isolate) {
        GlobalSafepoint::iterate_client_isolates::<ClearStubCachesClosure>(
            Isolate::global_safepoint(isolate),
            ClearStubCachesClosure { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearStubCachesClosure {
    pub _empty: u8,
}

impl ClearStubCachesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        StubCache::clear(Isolate::load_stub_cache(client));
        StubCache::clear(Isolate::store_stub_cache(client));
        StubCache::clear(Isolate::define_own_stub_cache(client));
        StubCache::clear(Isolate::has_stub_cache(client));
    }
}

impl Call for ClearStubCachesClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, client: *mut Isolate) { ClearStubCachesClosure::call(this, client) }
}

impl Heap {
    /// Performs garbage collection in a safepoint.
    pub unsafe fn perform_garbage_collection(
        this: *mut Self,
        collector: GarbageCollector,
        gc_reason: GarbageCollectionReason,
        collector_reason: *const i8,
    ) {
        if Self::is_young_generation_collector(collector) {
            if FlagValues::STICKY_MARK_BITS.to_bool() {
                // TODO(333906585): It's not necessary to complete full sweeping here.
                // Make sure that only the OLD_SPACE is swept.
                Self::complete_sweeping_full(this, CompleteSweepingReason::MinorGC);
            } else {
                Self::complete_sweeping_young(this, CompleteSweepingReason::MinorGC);
                if FlagValues::VERIFY_HEAP.to_bool() {
                    // If heap verification is enabled, we want to ensure that sweeping is
                    // completed here, as it will be triggered from Heap::verify anyway.
                    // In this way, sweeping finalization is accounted to the corresponding
                    // full GC cycle.
                    Self::complete_sweeping_full(this, CompleteSweepingReason::Testing);
                }
            }
        } else if !IncrementalMarking::is_major_marking(Self::incremental_marking(this)) {
            Self::complete_sweeping_full(this, CompleteSweepingReason::MajorGC);
        }
        let atomic_pause_start_time = TimeTicks::now();
        rt::scoped!(optional_2<SafepointScope, OptionalMoveBaseSafepointScope>, safepoint_scope = optional_2::<SafepointScope, OptionalMoveBaseSafepointScope>::new());
        optional_2::<SafepointScope, OptionalMoveBaseSafepointScope>::emplace_ptr::<
            Isolate,
            GlobalSafepointForSharedSpaceIsolateTag,
        >(
            &raw mut safepoint_scope, &mut Self::isolate(this), GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE_STATIC.p()
        );
        if !IncrementalMarking::is_marking((*this).incremental_marking.arrow())
            || matches!(collector, GarbageCollector::SCAVENGER)
        {
            GCTracer::start_cycle(
                Self::tracer(this),
                collector,
                gc_reason,
                collector_reason,
                GCTracerMarkingType::Atomic,
            );
        }
        GCTracer::start_atomic_pause(Self::tracer(this));
        if (!Self::is_young_generation_collector(collector) || (*V8_FLAGS.p()).minor_ms.to_bool())
            && IncrementalMarking::is_marking((*this).incremental_marking.arrow())
        {
            GCTracer::update_current_event(Self::tracer(this), gc_reason, collector_reason);
        }
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Self::tracer(this),
            collector_scope_id(collector),
            ThreadKind::Main,
        ));
        CollectionBarrier::stop_time_to_collection_timer((*this).collection_barrier.arrow(), requested_gc_kind::MAJOR);
        rt::object!(VectorIsolate_2, paused_clients = Self::pause_concurrent_threads_in_clients(this, collector));
        if (*V8_FLAGS.p()).empty_shared_heap.to_bool() {
            Self::verify_empty_shared_heap(this);
        }
        Self::free_linear_allocation_areas(this);
        if !IncrementalMarking::is_marking((*this).incremental_marking.arrow()) {
            YoungPendingAllocations::reset_version((*this).young_pending_allocations.arrow());
        }
        GCTracer::start_in_safepoint(Self::tracer(this), atomic_pause_start_time);
        Self::garbage_collection_prologue_in_safepoint(this, collector);
        Self::perform_heap_verification(this);
        let start_young_generation_size =
            Self::new_space_size(this).wrapping_add(if !Self::new_lo_space(this).is_null() {
                let object = Self::new_lo_space(this) as *const LargeObjectSpace;
                LargeObjectSpace::size_of_objects(object)
            } else {
                0
            });
        // Make sure allocation observers are disabled until the new new space
        // capacity is set in the epilogue.
        rt::object!(pause_observers = PauseAllocationObserversScope::construct(this));
        if matches!(collector, GarbageCollector::MARK_COMPACTOR) {
            Self::mark_compact(this);
        } else if matches!(collector, GarbageCollector::MINOR_MARK_SWEEPER) {
            Self::minor_mark_sweep(this);
        } else {
            Self::scavenge(this);
        }
        Self::update_survival_statistics(this, start_young_generation_size as i32);
        if !(*this).initial_size_overwritten && GCTracer::survival_events_recorded(Self::tracer(this)) {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(PagedSpaceBase::mutex(
                Self::old_space(this) as *mut PagedSpaceBase
            )));
            HeapLimits::shrink_allocation_limit_if_not_configured(
                Self::limits(this),
                Self::old_generation_consumed_bytes(this),
                Self::global_consumed_bytes(this),
            );
        }
        StatsCounter::set(Counters::objs_since_last_young(Isolate::counters((*this).isolate)), 0);
        EternalHandles::post_garbage_collection_processing(Isolate::eternal_handles((*this).isolate));
        // Update relocatables.
        Relocatable::post_garbage_collection_processing((*this).isolate);
        if Isolate::is_shared_space_isolate((*this).isolate) {
            // Allows handle derefs for all threads/isolates from this thread.
            GlobalSafepoint::iterate_client_isolates::<PerformGarbageCollectionClosure>(
                Isolate::global_safepoint(Self::isolate(this)),
                PerformGarbageCollectionClosure { _empty: 0 },
            );
        }
        // First round weak callbacks are not supposed to allocate and trigger
        // nested GCs.
        GlobalHandles::invoke_first_pass_weak_callbacks(Isolate::global_handles((*this).isolate));
        if matches!(collector, GarbageCollector::MARK_COMPACTOR | GarbageCollector::MINOR_MARK_SWEEPER) {
            // TraceEpilogue may trigger operations that invalidate global handles. It
            // has to be called *after* all other operations that potentially touch
            // and reset global handles. It is also still part of the main garbage
            // collection pause and thus needs to be called *before* any operation
            // that can potentially trigger recursive garbage collections.
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                Self::tracer(this),
                ScopeId::HEAP_EMBEDDER_TRACING_EPILOGUE,
                ThreadKind::Main,
            ));
            cpp_heap::CppHeap::compact_and_sweep(cpp_heap::CppHeap::from(Self::cpp_heap(this)));
        }
        if matches!(collector, GarbageCollector::MARK_COMPACTOR) {
            clear_stub_caches(Self::isolate(this));
        }
        Self::perform_heap_verification(this);
        Self::garbage_collection_epilogue_in_safepoint(this, collector);
        let atomic_pause_end_time = TimeTicks::now();
        GCTracer::stop_in_safepoint(Self::tracer(this), atomic_pause_end_time);
        Self::resume_concurrent_threads_in_clients(this, &mut rt::scoped(VectorIsolate_2::new_move(paused_clients)).0);
        // After every full GC the old generation allocation limit should be
        // configured.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerformGarbageCollectionClosure {
    pub _empty: u8,
}

impl PerformGarbageCollectionClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        Relocatable::post_garbage_collection_processing(client);
    }
}

impl Call for PerformGarbageCollectionClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, client: *mut Isolate) { PerformGarbageCollectionClosure::call(this, client) }
}

impl Heap {
    pub unsafe fn perform_heap_verification(this: *mut Self) {
        if Isolate::is_shared_space_isolate(Self::isolate(this)) {
            // Allow handle creation for client isolates even if they are parked. This
            // is because some object verification methods create handles.
            GlobalSafepoint::iterate_client_isolates_perform_heap_verification_closure(
                Isolate::global_safepoint(Self::isolate(this)),
                PerformHeapVerificationClosure { _empty: 0 },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerformHeapVerificationClosure {
    pub _empty: u8,
}

impl Heap {
    pub unsafe fn verify_empty_shared_heap(this: *mut Self) {
        if Isolate::has_shared_space(Self::isolate(this)) {
            let object = Self::shared_allocation_space(this) as *const Space;
            let _cmp = cmp_eq_impl_13::<usize, i32>(Space::size_of_objects(object), 0);
            rt::check!(_cmp, v8_fatal, c"shared_allocation_space()->SizeOfObjects() == 0");
            let object_2 = Self::shared_lo_allocation_space(this) as *const LargeObjectSpace;
            let _cmp = cmp_eq_impl_13::<usize, i32>(LargeObjectSpace::size_of_objects(object_2), 0);
            rt::check!(_cmp, v8_fatal, c"shared_lo_allocation_space()->SizeOfObjects() == 0");
            let _cmp = cmp_eq_impl_13::<usize, i32>(
                Space::size_of_objects(Self::shared_trusted_allocation_space(this) as *const Space),
                0,
            );
            rt::check!(_cmp, v8_fatal, c"shared_trusted_allocation_space()->SizeOfObjects() == 0");
            let object_3 = Self::shared_trusted_lo_allocation_space(this) as *const LargeObjectSpace;
            let _cmp = cmp_eq_impl_13::<usize, i32>(LargeObjectSpace::size_of_objects(object_3), 0);
            rt::check!(_cmp, v8_fatal, c"shared_trusted_lo_allocation_space()->SizeOfObjects() == 0");
        }
    }

    pub unsafe fn pause_concurrent_threads_in_clients(
        ret: *mut VectorIsolate_2,
        this: *mut Self,
        collector: GarbageCollector,
    ) {
        *ret = VectorIsolate_2::new();
        let _paused_clients = rt::guard(ret);
        if Isolate::is_shared_space_isolate(Self::isolate(this)) {
            GlobalSafepoint::iterate_client_isolates::<PauseConcurrentThreadsInClientsClosure>(
                Isolate::global_safepoint(Self::isolate(this)),
                PauseConcurrentThreadsInClientsClosure { collector, paused_clients: ret },
            );
        }
        core::mem::forget(_paused_clients);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PauseConcurrentThreadsInClientsClosure {
    pub collector: GarbageCollector,
    pub paused_clients: *mut VectorIsolate_2,
}

impl PauseConcurrentThreadsInClientsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        check!(Heap::deserialization_complete(Isolate::heap(client)), c"client->heap()->deserialization_complete()");
        if (*V8_FLAGS.p()).concurrent_marking.to_bool()
            && ConcurrentMarking::pause(Heap::concurrent_marking(Isolate::heap(client)))
        {
            VectorIsolate_2::push_back((*this).paused_clients, client);
        }
        if matches!((*this).collector, GarbageCollector::MARK_COMPACTOR) {
            let client_sweeper = Heap::sweeper(Isolate::heap(client));
            Sweeper::contribute_and_wait_for_promoted_pages_iteration(client_sweeper);
        }
    }
}

impl Call for PauseConcurrentThreadsInClientsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, client: *mut Isolate) {
        PauseConcurrentThreadsInClientsClosure::call(this, client)
    }
}

impl Heap {
    pub unsafe fn resume_concurrent_threads_in_clients(this: *mut Self, paused_clients: *mut VectorIsolate_2) {
        if Isolate::is_shared_space_isolate(Self::isolate(this)) {
            for client in
                rt::values(VectorIsolate_2::begin(paused_clients).__i, VectorIsolate_2::end(paused_clients).__i)
            {
                ConcurrentMarking::resume(Self::concurrent_marking(Isolate::heap(client)));
            }
        }
    }

    pub unsafe fn collect_garbage_shared(
        this: *mut Self,
        local_heap: *mut LocalHeap,
        gc_reason: GarbageCollectionReason,
    ) -> bool {
        if !(*this).deserialization_complete {
            check!(Self::always_allocate(this), c"always_allocate()");
            Self::fatal_process_out_of_memory(this, c"GC during deserialization".as_ptr());
        }
        let shared_space_isolate = Isolate::shared_space_isolate(Self::isolate(this));
        if shared_space_isolate == Self::isolate(this) && LocalHeap::is_main_thread(local_heap) {
            Self::collect_all_garbage(
                Isolate::heap(shared_space_isolate),
                (*this).current_gc_flags,
                gc_reason,
                (*this).current_gc_callback_flags,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
            );
            true
        } else {
            Self::trigger_and_wait_for_gc_from_background_thread(
                Isolate::heap(shared_space_isolate),
                local_heap,
                requested_gc_kind::MAJOR,
            )
        }
    }

    pub unsafe fn trigger_and_wait_for_gc_from_background_thread(
        this: *mut Self,
        local_heap: *mut LocalHeap,
        kind: RequestedGCKind,
    ) -> bool {
        if !(*this).deserialization_complete {
            check!(Self::always_allocate(this), c"always_allocate()");
            Self::fatal_process_out_of_memory(this, c"GC during deserialization".as_ptr());
        }
        if !CollectionBarrier::try_request_gc((*this).collection_barrier.arrow(), kind) {
            return false;
        }
        let old_state =
            AtomicThreadState::set_collection_requested(&raw mut (*Self::main_thread_local_heap(this)).state);
        if old_state.is_running() {
            let performed_gc =
                CollectionBarrier::await_collection_background((*this).collection_barrier.arrow(), local_heap, kind);
            performed_gc
        } else {
            false
        }
    }

    pub unsafe fn complete_sweeping_young(this: *mut Self, reason: CompleteSweepingReason) {
        // If sweeping is in progress and there are no sweeper tasks running, finish
        // the sweeping here, to avoid having to pause and resume during the young
        // generation GC.
        Self::finish_sweeping_if_out_of_work(this, reason);
        Self::ensure_young_sweeping_completed(this);
        // Always complete sweeping if young generation is enabled.
        let iheap = cpp_heap::CppHeap::from(Self::cpp_heap(this));
        if HeapBase::generational_gc_supported(iheap as *const HeapBase) {
            cpp_heap::CppHeap::finish_sweeping_if_running(iheap);
        }
    }

    /// Ensures that sweeping is finished for that object's page.
    pub unsafe fn ensure_sweeping_completed_for_object(this: *mut Self, object: TaggedHeapObject) {
        if !Self::sweeping_in_progress(this) {
            return;
        }
        let chunk = MemoryChunk::from_heap_object_heap_object(object);
        if MemoryChunk::in_read_only_space(chunk) {
            return;
        }
        let mutable_page = sbx_cast_ptr::<BasePage, MutablePage, CastTraitsMutablePage>(MemoryChunk::metadata(chunk));
        if MutablePage::sweeping_done(mutable_page) {
            return;
        }
        // sweeping_done() is always true for large pages.
        let page = sbx_cast_ptr::<MutablePage, NormalPage, CastTraitsNormalPage>(mutable_page);
        Sweeper::ensure_page_is_swept(Self::sweeper(this), page);
    }

    pub unsafe fn recompute_limits(this: *mut Self, collector: GarbageCollector) {
        if matches!(collector, GarbageCollector::MARK_COMPACTOR) {
            let new_limits = HeapLimits::update_allocation_limits(
                Self::limits(this),
                Self::current_heap_growing_mode(this),
                &HeapLimitBounds {
                    minimum_old_generation_allocation_limit: 0,
                    maximum_old_generation_allocation_limit: usize::MAX,
                    minimum_global_allocation_limit: 0,
                    maximum_global_allocation_limit: usize::MAX,
                },
                c"RecomputeLimitsAfterMajorGC".as_ptr(),
            );
            if (*V8_FLAGS.p()).memory_balancer.to_bool() {
                // Now recompute the new allocation limit.
                MemoryBalancer::recompute_limits(
                    (*this).mb.arrow(),
                    new_limits.global_allocation_limit.wrapping_sub(new_limits.old_generation_allocation_limit),
                    TimeTicks::now(),
                );
            }
        } else if (*V8_FLAGS.p()).scavenger_updates_allocation_limit.to_bool()
            && Self::is_young_generation_collector(collector)
            && Self::has_low_young_generation_allocation_rate(this)
            && !HeapLimits::using_initial_limit(Self::limits(this))
        {
            HeapLimits::update_allocation_limits(
                Self::limits(this),
                Self::current_heap_growing_mode(this),
                &HeapLimits::at_most_current_limits(Self::limits(this)),
                c"RecomputeLimitsAfterMinorGC".as_ptr(),
            );
        }
    }

    pub unsafe fn call_gc_prologue_callbacks(
        this: *mut Self,
        gc_type: GCType,
        flags: GCCallbackFlags,
        scope_id: ScopeId,
    ) {
        if GCCallbacks::is_empty(&raw const (*this).gc_prologue_callbacks) {
            return;
        }
        rt::object!(scope = GCCallbacksScope::construct(this));
        if GCCallbacksScope::check_reenter(scope) {
            let _gc_tracer_scope =
                rt::scoped(GCTracerScope::with_thread_kind(Self::tracer(this), scope_id, ThreadKind::Main));
            let _handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
            GCCallbacks::invoke(&raw const (*this).gc_prologue_callbacks, gc_type, flags);
        }
    }

    pub unsafe fn call_gc_epilogue_callbacks(
        this: *mut Self,
        gc_type: GCType,
        flags: GCCallbackFlags,
        scope_id: ScopeId,
    ) {
        if GCCallbacks::is_empty(&raw const (*this).gc_epilogue_callbacks) {
            return;
        }
        rt::object!(scope = GCCallbacksScope::construct(this));
        if GCCallbacksScope::check_reenter(scope) {
            let _gc_tracer_scope =
                rt::scoped(GCTracerScope::with_thread_kind(Self::tracer(this), scope_id, ThreadKind::Main));
            let _handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
            GCCallbacks::invoke(&raw const (*this).gc_epilogue_callbacks, gc_type, flags);
        }
    }

    /// Performs a major collection in the whole heap.
    pub unsafe fn mark_compact(this: *mut Self) {
        Self::set_gc_state(this, HeapState::MARK_COMPACT);
        Logger::code_moving_gc_event(Isolate::logger((*this).isolate));
        Self::update_old_generation_allocation_counter(this);
        let external_memory_before_gc = Self::allocated_external_memory_since_mark_compact(this);
        MarkCompactCollector::prepare(Self::mark_compact_collector(this));
        (*this).ms_count = (*this).ms_count.wrapping_add(1);
        (*this).contexts_disposed = 0;
        // All surviving young objects are promoted on full GCs and the survival rate
        // of earlier scavenges is not indicative anymore.
        (*this).high_young_generation_survival_rate = false;
        Self::mark_compact_prologue(this);
        MarkCompactCollector::collect_garbage(Self::mark_compact_collector(this));
        Self::mark_compact_epilogue(this);
        // This should be updated before post_garbage_collection_processing, which
        // can cause another GC. Take into account the objects promoted during
        // GC.
        (*this).old_generation_allocation_counter_at_last_gc =
            (*this).old_generation_allocation_counter_at_last_gc.wrapping_add((*this).promoted_objects_size);
        (*this).external_allocation_counter_at_last_gc =
            (*this).external_allocation_counter_at_last_gc.wrapping_add(external_memory_before_gc);
        HeapLimits::update_consumed_after_gc(Self::limits(this));
    }

    /// Performs a minor collection of just the young generation.
    pub unsafe fn minor_mark_sweep(this: *mut Self) {
        let _cmp = cmp_eq_impl_heap_state(HeapState::NOT_IN_GC, Self::gc_state(this));
        rt::check!(_cmp, v8_fatal, c"NOT_IN_GC == gc_state()");
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(Self::tracer(this), ScopeId::MINOR_MS, ThreadKind::Main));
        Self::set_gc_state(this, HeapState::MINOR_MARK_SWEEP);
        MinorMarkSweepCollector::collect_garbage((*this).minor_mark_sweep_collector.arrow());
        Self::set_gc_state(this, HeapState::NOT_IN_GC);
    }

    pub unsafe fn mark_compact_epilogue(this: *mut Self) {
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(Self::tracer(this), ScopeId::MC_EPILOGUE, ThreadKind::Main));
        Self::set_gc_state(this, HeapState::NOT_IN_GC);
        StatsCounter::set(Counters::objs_since_last_full(Isolate::counters((*this).isolate)), 0);
    }

    /// Code to be run before and after mark-compact.
    pub unsafe fn mark_compact_prologue(this: *mut Self) {
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(Self::tracer(this), ScopeId::MC_PROLOGUE, ThreadKind::Main));
        DescriptorLookupCache::clear(Isolate::descriptor_lookup_cache((*this).isolate));
        ResultsCache::clear(Self::string_split_cache(this));
        ResultsCache::clear(Self::regexp_split_cache(this));
        ResultsCache::clear(Self::regexp_multiple_cache(this));
        ResultsCacheMatchGlobalAtom::clear(this);
        // Flush the number to string caches.
        number_string_cache::SmiStringCache::clear(Self::smi_string_cache(this).arrow());
        number_string_cache::DoubleStringCache::clear(Self::double_string_cache(this).arrow());
    }

    /// Performs a minor collection in new generation.
    pub unsafe fn scavenge(this: *mut Self) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Self::tracer(this),
            ScopeId::SCAVENGER_SCAVENGE,
            ThreadKind::Main,
        ));
        Self::set_gc_state(this, HeapState::SCAVENGE);
        // Implements Cheney's copying algorithm
        ScavengerCollector::collect_garbage((*this).scavenger_collector.arrow());
        Self::set_gc_state(this, HeapState::NOT_IN_GC);
    }
}

impl ExternalStringTable {
    pub unsafe fn contains(this: *mut Self, string: Tagged<String>) -> bool {
        for i in 0..VectorTaggedImpl::size(&raw const (*this).old_strings) {
            if (*VectorTaggedImpl::index(&raw mut (*this).old_strings, i)).eq(string.base.base) {
                return true;
            }
        }
        false
    }

    pub unsafe fn verify(this: *mut Self) {}

    pub unsafe fn iterate(this: *mut Self, v: *mut RootVisitor) {
        if !VectorTaggedImpl::empty(&raw const (*this).old_strings) {
            ((**(v as *const *const RootVisitorVtable)).visit_root_pointers)(
                v,
                Root::ExternalStringsTable as i32,
                std::ptr::null::<i8>(),
                rt::same_bytes(FullObjectSlot::with_object(VectorTaggedImpl::data(&raw mut (*this).old_strings))),
                rt::same_bytes(FullObjectSlot::with_object(
                    VectorTaggedImpl::data(&raw mut (*this).old_strings)
                        .add(VectorTaggedImpl::size(&raw const (*this).old_strings)),
                )),
            );
        }
    }

    pub unsafe fn update_references(
        this: *mut Self,
        updater_func: Option<unsafe fn(*mut Heap, usize) -> Tagged<String>>,
    ) {
        if !VectorTaggedImpl::empty(&raw const (*this).old_strings) {
            let start = FullObjectSlot::with_object(VectorTaggedImpl::data(&raw mut (*this).old_strings));
            let end = FullObjectSlot::with_object(
                VectorTaggedImpl::data(&raw mut (*this).old_strings)
                    .add(VectorTaggedImpl::size(&raw const (*this).old_strings)),
            );
            let mut p = start;
            while p.base.lt(end.base) {
                let a =
                    TaggedObject::from_tagged_impl(rt::known(updater_func)((*this).heap, rt::same_bytes(p)).base.base);
                p.store(a);
                SlotBaseFullObjectSlot::inc_2(&raw mut p.base);
            }
        }
    }
}

impl Heap {
    pub unsafe fn process_all_weak_references(this: *mut Self, retainer: *mut WeakObjectRetainer) {
        Self::process_native_contexts(this, retainer);
        Self::process_dirty_js_finalization_registries(this, retainer);
    }

    pub unsafe fn process_native_contexts(this: *mut Self, retainer: *mut WeakObjectRetainer) {
        let head = visit_weak_list::<Context, { SLOT_OFFSET_CONTEXT }, WeakListVisitorContext>(
            this,
            Self::native_contexts_list(this),
            retainer,
        );
        // Update the head of the list of contexts.
        Self::set_native_contexts_list(this, head);
    }

    pub unsafe fn process_dirty_js_finalization_registries(this: *mut Self, retainer: *mut WeakObjectRetainer) {
        let head = visit_weak_list::<
            JSFinalizationRegistry,
            { SLOT_OFFSET_JS_FINALIZATION_REGISTRY },
            WeakListVisitorJSFinalizationRegistry,
        >(this, Self::dirty_js_finalization_registries_list(this), retainer);
        Self::set_dirty_js_finalization_registries_list(this, head);
        // If the list is empty, set the tail to undefined. Otherwise the tail is set
        // by WeakListVisitor<JSFinalizationRegistry>::VisitLiveObject.
        if is_undefined_object(head) {
            Self::set_dirty_js_finalization_registries_list_tail(this, head);
        }
    }

    pub unsafe fn process_weak_list_roots(this: *mut Self, retainer: *mut WeakObjectRetainer) {
        Self::set_native_contexts_list(
            this,
            ((**(retainer as *const *const WeakObjectRetainerVtable)).retain_as)(
                retainer,
                rt::same_bytes(Self::native_contexts_list(this)),
            ),
        );
        Self::set_dirty_js_finalization_registries_list(
            this,
            ((**(retainer as *const *const WeakObjectRetainerVtable)).retain_as)(
                retainer,
                rt::same_bytes(Self::dirty_js_finalization_registries_list(this)),
            ),
        );
        Self::set_dirty_js_finalization_registries_list_tail(
            this,
            ((**(retainer as *const *const WeakObjectRetainerVtable)).retain_as)(
                retainer,
                rt::same_bytes(Self::dirty_js_finalization_registries_list_tail(this)),
            ),
        );
    }

    pub unsafe fn add_to_weak_native_context_list(this: *mut Self, context: Tagged<Context>) {
        Context::set_no_cell(
            context.arrow(),
            ContextField::NEXT_CONTEXT_LINK as i32,
            Self::native_contexts_list(this),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_native_contexts_list(this, TaggedObject::from_tagged_impl(context.base.base));
    }

    /// Returns the size of the initial area of a code-range, which is marked
    /// writable and reserved to contain unwind information.
    pub unsafe fn get_code_range_reserved_area_size() -> usize { CodeRange::get_writable_reserved_area_size() }

    pub unsafe fn precede_with_filler(this: *mut Self, object: TaggedHeapObject, filler_size: i32) -> TaggedHeapObject {
        Self::create_filler_object_at(
            this,
            object.address(),
            filler_size,
            StrongAlias::<ClearFreedMemoryModeTag, bool>::from_move(false),
            optional::<AllocationType>::new_allocation_type(),
        );
        HeapObject::from_address(object.address().wrapping_add(filler_size as usize))
    }

    pub unsafe fn precede_with_filler_background(
        this: *mut Self,
        object: TaggedHeapObject,
        filler_size: i32,
    ) -> TaggedHeapObject {
        {
            let mut t = rt::room!(WritableFreeSpace);
            WritableFreeSpace::for_non_executable_memory(&raw mut t, object.address(), filler_size as usize);
            Self::create_filler_object_at_background(this, &raw mut t);
        }
        HeapObject::from_address(object.address().wrapping_add(filler_size as usize))
    }

    /// Creates a filler object if needed for alignment and returns a heap object
    /// immediately after it. If any space is left after the returned object,
    /// another filler object is created so the over allocated memory is iterable.
    pub unsafe fn align_with_filler_background(
        this: *mut Self,
        mut object: TaggedHeapObject,
        object_size: i32,
        allocation_size: i32,
        alignment: AllocationAlignment,
    ) -> TaggedHeapObject {
        let filler_size = allocation_size.wrapping_sub(object_size);
        let pre_filler = MainAllocator::get_fill_to_align(object.address(), alignment);
        if pre_filler != 0 {
            object = Self::precede_with_filler_background(this, object, pre_filler);
        }
        let post_filler = filler_size.wrapping_sub(pre_filler);
        if post_filler != 0 {
            {
                let mut t = rt::room!(WritableFreeSpace);
                WritableFreeSpace::for_non_executable_memory(
                    &raw mut t,
                    object.address().wrapping_add(object_size as usize),
                    post_filler as usize,
                );
                Self::create_filler_object_at_background(this, &raw mut t);
            }
        }
        object
    }

    pub unsafe fn allocate_external_backing_store(
        this: *mut Self,
        allocate: *const function_3<usize, *mut rt::c_void>,
        mut byte_length: usize,
    ) -> *mut rt::c_void {
        let object = Isolate::array_buffer_allocator(Self::isolate(this)) as *const ArrayBufferAllocator;
        let max: usize = ((**(object as *const *const ArrayBufferAllocatorVtable)).max_allocation_size)(object);
        if byte_length > max {
            return std::ptr::null_mut::<rt::c_void>();
        }
        if !Self::always_allocate(this) && !Self::new_space(this).is_null() {
            let new_space_backing_store_bytes = Self::young_external_memory_bytes(this);
            if !IncrementalMarking::is_major_marking(Self::incremental_marking(this))
                && new_space_backing_store_bytes
                    >= 2usize.wrapping_mul(Self::default_max_semi_space_size(Self::physical_memory(this)))
                && new_space_backing_store_bytes >= byte_length
            {
                // Performing a young generation GC amortizes over the allocated backing
                // store bytes and may free enough external bytes for this allocation.
                Self::collect_garbage(
                    this,
                    AllocationSpace::NEW_SPACE,
                    GarbageCollectionReason::ExternalMemoryPressure,
                    NO_GC_CALLBACK_FLAGS,
                    StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
                    StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::from_move(true),
                );
            }
        }
        let mut result = function_3::<usize, *mut rt::c_void>::call(allocate, byte_length);
        if !result.is_null() || Self::always_allocate(this) {
            return result;
        }
        __ignore_type::assign::<bool>(
            IGNORE_STATIC.p(),
            &HeapAllocator::retry_custom_allocate(
                Self::allocator(this),
                FunctionRef::<unsafe fn(usize) -> bool>::new::<AllocateExternalBackingStoreClosure>(
                    &AllocateExternalBackingStoreClosure {
                        result: &raw mut result,
                        allocate,
                        byte_length: &raw mut byte_length,
                    },
                ),
                AllocationType::Old,
                GarbageCollectionReason::AllocationFailure,
            ),
        );
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateExternalBackingStoreClosure {
    pub result: *mut *mut rt::c_void,
    pub allocate: *const function_3<usize, *mut rt::c_void>,
    pub byte_length: *mut usize,
}

impl AllocateExternalBackingStoreClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut rt::c_void {
        let p = (*this).result;
        *p = function_3::<usize, *mut rt::c_void>::call((*this).allocate, *(*this).byte_length);
        *p
    }
}

impl api::Call<*const AllocateExternalBackingStoreClosure, *mut rt::c_void> for AllocateExternalBackingStoreClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> *mut rt::c_void { AllocateExternalBackingStoreClosure::call(this) }
}

impl Heap {
    pub unsafe fn young_external_memory_bytes(this: *const Self) -> usize {
        ArrayBufferSweeper::young_bytes(Self::array_buffer_sweeper(this))
    }

    /// Extends the allocation limits (only if necessary) such that they are at
    /// least at or above the current consumed bytes.
    pub unsafe fn ensure_minimum_remaining_allocation_limit(this: *mut Self, at_least_remaining: usize) {
        let _guard =
            rt::scoped(LockGuard::<Mutex>::new(PagedSpaceBase::mutex(Self::old_space(this) as *mut PagedSpaceBase)));
        if Self::old_generation_space_available(this) > at_least_remaining
            && Self::global_space_available(this) > HeapLimits::global_memory_size_from_v8_size(at_least_remaining)
        {
            return;
        }
        // At least with ArrayBufferExtensions, external memory could overflow size_t
        // on 32-bit. Use a saturated cast here to defend against this.
        let mut new_old_generation_allocation_limit =
            saturated_cast::<
                usize,
                usize,
                { SATURATE_FAST_OP_IS_SUPPORTED_2 },
                SaturateFastOp<usize, usize>,
                DstRangeRelationToSrcRangeImpl_2<usize, { IntegerRepresentation::Unsigned as i32 }>,
            >(Self::old_generation_consumed_bytes(this).wrapping_add(at_least_remaining))
            .max(HeapLimits::old_generation_allocation_limit(Self::limits(this)));
        // We need to clamp the new limit between the allowed minimum and maximum
        // value. We do not currently cap allocated external memory, so the global
        // bytes counter could legitimately be larger than the maximum allowed limit.
        new_old_generation_allocation_limit = *clamp::<usize>(
            &raw const new_old_generation_allocation_limit,
            &HeapLimits::min_old_generation_size(Self::limits(this)),
            &HeapLimits::max_old_generation_size(Self::limits(this)),
        );
        let mut new_global_allocation_limit = Self::global_consumed_bytes(this)
            .wrapping_add(HeapLimits::global_memory_size_from_v8_size(at_least_remaining))
            .max(HeapLimits::global_allocation_limit(Self::limits(this)));
        new_global_allocation_limit = *clamp::<usize>(
            &raw const new_global_allocation_limit,
            &HeapLimits::min_global_memory_size(Self::limits(this)),
            &HeapLimits::max_global_memory_size(Self::limits(this)),
        );
        HeapLimits::set_allocation_limit(
            Self::limits(this),
            new_old_generation_allocation_limit,
            new_global_allocation_limit,
            c"EnsureMinimumRemainingAllocationLimit".as_ptr(),
        );
    }
}

pub unsafe fn create_filler_object_at_impl(
    free_space: *const WritableFreeSpace,
    heap: *mut Heap,
    clear_memory_mode: StrongAlias<ClearFreedMemoryModeTag, bool>,
) {
    let size = WritableFreeSpace::size(free_space);
    if size == 0 {
        return;
    }
    // TODO(v8:13070): Filler sizes are irrelevant for 8GB+ heaps. Adding them
    // should be avoided in this mode.
    let roots = ReadOnlyRoots::from_heap(heap);
    if size == TAGGED_SIZE {
        HeapObject::set_filler_map(
            free_space,
            <Tagged<Map>>::from_tagged_read_only(roots.unchecked_one_pointer_filler_map()),
        );
        // Ensure the filler map is properly initialized.
    } else if size == 2 * TAGGED_SIZE {
        HeapObject::set_filler_map(
            free_space,
            <Tagged<Map>>::from_tagged_read_only(roots.unchecked_two_pointer_filler_map()),
        );
        if *StrongAlias::<ClearFreedMemoryModeTag, bool>::to_bool(&raw const clear_memory_mode) {
            WritableFreeSpace::clear_tagged::<4>(free_space, (size / TAGGED_SIZE - 1) as usize);
        }
        // Ensure the filler map is properly initialized.
    } else {
        HeapObject::set_filler_map(free_space, <Tagged<Map>>::from_tagged_read_only(roots.unchecked_free_space_map()));
        FreeSpace::set_size(free_space, size, RELAXED_STORE);
        if *StrongAlias::<ClearFreedMemoryModeTag, bool>::to_bool(&raw const clear_memory_mode) {
            WritableFreeSpace::clear_tagged::<8>(free_space, (size / TAGGED_SIZE - 2) as usize);
        }
        // During bootstrapping we need to create a free space object before its
        // map is initialized. In this case we cannot access the map yet, as it
        // might be null, or not set up properly yet.
    }
}

impl Heap {
    /// Initialize a filler object at a specific address. Unlike
    /// `create_filler_object_at` this method will not perform slot verification since
    /// this would race on background threads.
    pub unsafe fn create_filler_object_at_background(this: *mut Self, free_space: *const WritableFreeSpace) {
        // TODO(leszeks): Verify that no slots need to be recorded.
        // Do not verify whether slots are cleared here: the concurrent thread is not
        // allowed to access the main thread's remembered set.
        Self::create_filler_object_at_raw(
            this,
            free_space,
            StrongAlias::<ClearFreedMemoryModeTag, bool>::from_move(false),
            StrongAlias::<ClearRecordedSlotsTag, bool>::from_move(false),
            StrongAlias::<VerifyNoSlotsRecordedTag, bool>::from_move(false),
        );
    }

    pub unsafe fn create_filler_object_at(
        this: *mut Self,
        addr: usize,
        size: i32,
        clear_memory_mode: StrongAlias<ClearFreedMemoryModeTag, bool>,
        mut allocation_type: optional<AllocationType>,
    ) {
        if size == 0 {
            return;
        }
        let non_code_space = (allocation_type.base.base.base.base.base.has_value()
            && !matches!(*optional::<AllocationType>::value_mut(&raw mut allocation_type), AllocationType::Code))
            || !BasePage::is_executable(MemoryChunk::metadata_with_isolate(
                MemoryChunk::from_address(addr),
                Self::isolate(this),
            ));
        if non_code_space {
            let mut free_space = rt::room!(WritableFreeSpace);
            WritableFreeSpace::for_non_executable_memory(&raw mut free_space, addr, size as usize);
            Self::create_filler_object_at_raw(
                this,
                &raw const free_space,
                clear_memory_mode,
                StrongAlias::<ClearRecordedSlotsTag, bool>::from_move(false),
                StrongAlias::<VerifyNoSlotsRecordedTag, bool>::from_move(true),
            );
            return;
        }
        rt::object!(jit_page = WritableJitPage::construct(addr, size as usize));
        let mut free_space = rt::room!(WritableFreeSpace);
        WritableJitPage::free_range(&raw mut free_space, jit_page, addr, size as usize);
        Self::create_filler_object_at_raw(
            this,
            &raw const free_space,
            clear_memory_mode,
            StrongAlias::<ClearRecordedSlotsTag, bool>::from_move(false),
            StrongAlias::<VerifyNoSlotsRecordedTag, bool>::from_move(true),
        );
    }

    /// Creates a filler object in the specified memory area. This method is the
    /// internal method used by all CreateFillerObjectAtXXX-methods.
    pub unsafe fn create_filler_object_at_raw(
        this: *mut Self,
        free_space: *const WritableFreeSpace,
        clear_memory_mode: StrongAlias<ClearFreedMemoryModeTag, bool>,
        clear_slots_mode: StrongAlias<ClearRecordedSlotsTag, bool>,
        verify_no_slots_recorded: StrongAlias<VerifyNoSlotsRecordedTag, bool>,
    ) {
        // TODO(mlippautz): It would be nice to DCHECK that we never call this
        // with {addr} pointing into large object space; however we currently do,
        // see, e.g., Factory::new_filler_object and in many tests.
        let size = WritableFreeSpace::size(free_space) as usize;
        if size == 0 {
            return;
        }
        create_filler_object_at_impl(free_space, this, clear_memory_mode);
        let addr = WritableFreeSpace::address(free_space);
        if *StrongAlias::<ClearRecordedSlotsTag, bool>::to_bool(&raw const clear_slots_mode) {
            Self::clear_recorded_slot_range(this, addr, addr.wrapping_add(size), SlotClearingMode::CheckSweeping);
        } else if *StrongAlias::<VerifyNoSlotsRecordedTag, bool>::to_bool(&raw const verify_no_slots_recorded) {
        }
    }

    pub unsafe fn can_move_object_start(this: *mut Self, object: TaggedHeapObject) -> bool {
        if !(*V8_FLAGS.p()).move_object_start.to_bool() {
            return false;
        }
        // Sampling heap profiler may have a reference to the object.
        if HeapProfiler::is_sampling_allocations(Self::heap_profiler(this)) {
            return false;
        }
        if HeapLayout::in_any_large_space(object) {
            return false;
        }
        // Compilation jobs may have references to the object.
        if Isolate::concurrent_recompilation_enabled(Self::isolate(this))
            && OptimizingCompileDispatcher::has_jobs(Isolate::optimizing_compile_dispatcher(Self::isolate(this)))
        {
            return false;
        }
        // Concurrent marking does not support moving object starts without snapshot
        // protocol.
        //
        // TODO(v8:13726): This can be improved via concurrently reading the contents
        // in the marker at the cost of some complexity.
        if IncrementalMarking::is_marking(Self::incremental_marking(this)) {
            return false;
        }
        // Concurrent sweeper does not support moving object starts. It assumes that
        // markbits (black regions) and object starts are matching up.
        if !MutablePage::sweeping_done(MutablePage::from_heap_object(Self::isolate(this), object)) {
            return false;
        }
        true
    }

    pub unsafe fn is_immovable(this: *mut Self, object: TaggedHeapObject) -> bool {
        let metadata =
            MemoryChunk::metadata_with_isolate(MemoryChunk::from_heap_object_heap_object(object), Self::isolate(this))
                as *const BasePage;
        BasePage::never_evacuate(metadata) || BasePage::is_large(metadata)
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
    pub unsafe fn on_move_event(
        this: *mut Self,
        source: TaggedHeapObject,
        target: TaggedHeapObject,
        size_in_bytes: i32,
    ) {
        if HeapProfiler::is_tracking_object_moves(Self::heap_profiler(this)) {
            HeapProfiler::object_move_event(
                Self::heap_profiler(this),
                source.address(),
                target.address(),
                size_in_bytes,
                /* is_embedder_object= */ false,
            );
        }
        for tracker in rt::each(
            VectorHeapObjectAllocationTracker::begin(&raw mut (*this).allocation_trackers).__i,
            VectorHeapObjectAllocationTracker::end(&raw mut (*this).allocation_trackers).__i,
        ) {
            ((**(*tracker as *const *const HeapObjectAllocationTrackerVtable)).move_event)(
                *tracker,
                source.address(),
                target.address(),
                size_in_bytes,
            );
        }
        if is_shared_function_info_heap_object(target) {
            let logger = Isolate::v8_file_logger((*this).isolate);
            if V8FileLogger::is_listening_to_code_events(logger) {
                V8FileLogger::shared_function_info_move_event(logger, source.address(), target.address());
            }
        } else if is_native_context_heap_object(target) {
            if !Isolate::current_embedder_state((*this).isolate).is_null() {
                EmbedderState::on_move_event(
                    Isolate::current_embedder_state((*this).isolate),
                    source.address(),
                    target.address(),
                );
            }
            Logger::native_context_move_event(Isolate::logger((*this).isolate), source.address(), target.address());
        } else if is_map_heap_object(target) {
            if (*V8_FLAGS.p()).log.to_bool() {
                V8FileLogger::map_move_event(
                    Isolate::v8_file_logger((*this).isolate),
                    cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(source),
                    cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(target),
                );
            }
        }
    }

    pub unsafe fn left_trim_fixed_array(
        this: *mut Self,
        object: Tagged<FixedArrayBase>,
        elements_to_trim: u32,
    ) -> Tagged<FixedArrayBase> {
        if elements_to_trim == 0 {
            // This simplifies reasoning in the rest of the function.
            return object;
        }
        check!(!object.base.is_null(), c"!object.is_null()");
        // Add custom visitor to concurrent marker if new left-trimmable type
        // is added.
        let element_size: i32 = if is_fixed_array_heap_object(object.base) { TAGGED_SIZE } else { DOUBLE_SIZE };
        let bytes_to_trim = elements_to_trim.wrapping_mul(element_size as u32);
        let map = HeapObject::map(object.arrow() as *const HeapObject);
        // For now this trick is only applied to fixed arrays which may be in new
        // space or old space. In a large object space the object's start must
        // coincide with chunk and thus the trick is just not applicable.
        const { assert!(offset_of!(FixedArrayBase, base.map) == 0) };
        const { assert!(offset_of!(FixedArrayBase, length) == TAGGED_SIZE as usize) };
        const { assert!(size_of::<FixedArrayBase>() == (2 * TAGGED_SIZE) as usize) };
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(object.arrow()));
        // Calculate location of new array start.
        let old_start = object.base.address();
        let new_start = old_start.wrapping_add(bytes_to_trim as usize);
        let clear_recorded_slots: StrongAlias<ClearRecordedSlotsTag, bool> = if may_contain_recorded_slots(object.base)
        {
            StrongAlias::<ClearRecordedSlotsTag, bool>::from_move(true)
        } else {
            StrongAlias::<ClearRecordedSlotsTag, bool>::from_move(false)
        };
        // Technically in new space this write might be omitted (except for
        // debug mode which iterates through the heap), but to play safer
        // we still do it.
        {
            let mut t = rt::room!(WritableFreeSpace);
            WritableFreeSpace::for_non_executable_memory(&raw mut t, old_start, bytes_to_trim as usize);
            Self::create_filler_object_at_raw(
                this,
                &raw mut t,
                StrongAlias::<ClearFreedMemoryModeTag, bool>::from_move(true),
                clear_recorded_slots,
                StrongAlias::<VerifyNoSlotsRecordedTag, bool>::from_move(true),
            );
        }
        // The length field of FixedArray is a uint32, therefore we need to ensure
        // that its new location is not in any of the remembered sets.
        let new_header_end = new_start.wrapping_add((2 * TAGGED_SIZE) as usize);
        if *StrongAlias::<ClearRecordedSlotsTag, bool>::to_bool(&raw const clear_recorded_slots) {
            Self::clear_recorded_slot_range(this, new_start, new_header_end, SlotClearingMode::Unconditional);
        }
        // Initialize header of the trimmed array. Since left trimming is only
        // performed on pages which are not concurrently swept creating a filler
        // object does not require synchronization.
        <TaggedField<Object>>::relaxed_store_i32(
            object.base,
            bytes_to_trim as i32,
            TaggedObject::with_o(MapWord::from_map(map).ptr()),
        );
        relaxed_store_i32(
            HeapObject::ptr(object.arrow() as *const HeapObject)
                .wrapping_add(bytes_to_trim as usize)
                .wrapping_add(TAGGED_SIZE as usize)
                .wrapping_sub(HEAP_OBJECT_TAG as usize) as *mut i32,
            len.wrapping_sub(elements_to_trim) as i32,
        );
        let new_object = cast::<TaggedHeapObject, Tagged<FixedArrayBase>, FixedArrayBase, HeapObject>(
            HeapObject::from_address(new_start),
        );
        if Isolate::log_object_relocation(Self::isolate(this)) {
            // Notify the heap profiler of change in object layout.
            Self::on_move_event(
                this,
                object.base,
                new_object.base,
                HeapObject::size(new_object.arrow() as *const HeapObject),
            );
        }
        new_object
    }

    pub unsafe fn right_trim_array_byte_array(
        this: *mut Self,
        object: Tagged<ByteArray>,
        new_capacity_raw: u32,
        old_capacity_raw: u32,
    ) {
        let new_capacity = new_capacity_raw as i32;
        let old_capacity = old_capacity_raw as i32;
        let bytes_to_trim = old_capacity.wrapping_sub(new_capacity) * ELEMENT_SIZE;
        // Calculate location of new array end.
        let old_size = <PrimitiveArrayBase<ByteArray, u8>>::size_for(old_capacity);
        let old_end = object.base.address().wrapping_add(old_size as usize);
        let new_end = old_end.wrapping_sub(bytes_to_trim as usize);
        let clear_slots = may_contain_recorded_slots(object.base);
        // Technically in new space this write might be omitted (except for debug
        // mode which iterates through the heap), but to play safer we still do it.
        // We do not create a filler for objects in a large object space.
        if !HeapLayout::in_any_large_space(object.base) {
            Self::notify_object_size_change(
                this,
                object.base,
                old_size,
                old_size.wrapping_sub(bytes_to_trim),
                if clear_slots {
                    StrongAlias::<ClearRecordedSlotsTag, bool>::from_move(true)
                } else {
                    StrongAlias::<ClearRecordedSlotsTag, bool>::from_move(false)
                },
            );
            if !FlagValues::BLACK_ALLOCATED_PAGES.to_bool() {
                let filler = HeapObject::from_address(new_end);
                // Clear the mark bits of the black area that belongs now to the filler.
                // This is an optimization. The sweeper will release black fillers anyway.
                if IncrementalMarking::black_allocation(Self::incremental_marking(this))
                    && (*Self::marking_state(this)).base.is_marked(filler)
                {
                    let page = NormalPage::from_address(new_end);
                    MarkingBitmap::clear_range::<{ AccessMode::ATOMIC as i32 }>(
                        MutablePage::marking_bitmap(page as *mut MutablePage),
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
                TaggedMaybeObject::from_tagged_object(TaggedObject::with_o(CLEARED_FREE_MEMORY_VALUE)),
                old_end.wrapping_sub(new_end) / TAGGED_SIZE as usize,
            );
        }
        // Initialize header of the trimmed array. We are storing the new capacity
        // using release store after creating a filler for the left-over space to
        // avoid races with the sweeper thread.
        <PrimitiveArrayBase<ByteArray, u8>>::set_capacity(
            object.arrow() as *mut PrimitiveArrayBase<ByteArray, u8>,
            new_capacity as u32,
            RELEASE_STORE,
        );
        // Notify the heap object allocation tracker of change in object layout. The
        // array may not be moved during GC, and size has to be adjusted nevertheless.
        for tracker in rt::each(
            VectorHeapObjectAllocationTracker::begin(&raw mut (*this).allocation_trackers).__i,
            VectorHeapObjectAllocationTracker::end(&raw mut (*this).allocation_trackers).__i,
        ) {
            ((**(*tracker as *const *const HeapObjectAllocationTrackerVtable)).update_object_size_event)(
                *tracker,
                object.base.address(),
                <PrimitiveArrayBase<ByteArray, u8>>::size_for(new_capacity),
            );
        }
    }

    pub unsafe fn make_heap_iterable(this: *mut Self, reason: CompleteSweepingReason) {
        Self::ensure_sweeping_completed(this, SweepingForcedFinalizationMode::V8Only, reason);
        Self::make_linear_allocation_areas_iterable(this);
    }

    /// Make all LABs of all threads iterable.
    pub unsafe fn make_linear_allocation_areas_iterable(this: *mut Self) {
        HeapAllocator::make_linear_allocation_areas_iterable(Self::allocator(this));
        IsolateSafepoint::iterate_local_heaps::<HeapMakeLinearAllocationAreasIterableClosure>(
            Self::safepoint(this),
            HeapMakeLinearAllocationAreasIterableClosure { _empty: 0 },
        );
        if Isolate::is_shared_space_isolate(Self::isolate(this)) {
            GlobalSafepoint::iterate_client_isolates::<HeapMakeLinearAllocationAreasIterableClosure_2>(
                Isolate::global_safepoint(Self::isolate(this)),
                HeapMakeLinearAllocationAreasIterableClosure_2 { _empty: 0 },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapMakeLinearAllocationAreasIterableClosure {
    pub _empty: u8,
}

impl HeapMakeLinearAllocationAreasIterableClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        LocalHeap::make_linear_allocation_areas_iterable(local_heap);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapMakeLinearAllocationAreasIterableClosure_2 {
    pub _empty: u8,
}

impl HeapMakeLinearAllocationAreasIterableClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        Heap::make_linear_allocation_areas_iterable(Isolate::heap(client));
    }
}

impl Call_2 for HeapMakeLinearAllocationAreasIterableClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        HeapMakeLinearAllocationAreasIterableClosure::call(this, local_heap)
    }
}

impl Call for HeapMakeLinearAllocationAreasIterableClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, client: *mut Isolate) {
        HeapMakeLinearAllocationAreasIterableClosure_2::call(this, client)
    }
}

impl Heap {
    pub unsafe fn free_linear_allocation_areas(this: *mut Self) {
        Self::free_main_thread_linear_allocation_areas(this);
        IsolateSafepoint::iterate_local_heaps::<HeapFreeLinearAllocationAreasClosure>(
            Self::safepoint(this),
            HeapFreeLinearAllocationAreasClosure { _empty: 0 },
        );
        if Isolate::is_shared_space_isolate(Self::isolate(this)) {
            GlobalSafepoint::iterate_client_isolates::<HeapFreeLinearAllocationAreasClosure_2>(
                Isolate::global_safepoint(Self::isolate(this)),
                HeapFreeLinearAllocationAreasClosure_2 { _empty: 0 },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapFreeLinearAllocationAreasClosure {
    pub _empty: u8,
}

impl HeapFreeLinearAllocationAreasClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        LocalHeap::free_linear_allocation_areas(local_heap);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapFreeLinearAllocationAreasClosure_2 {
    pub _empty: u8,
}

impl HeapFreeLinearAllocationAreasClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        Heap::free_linear_allocation_areas(Isolate::heap(client));
    }
}

impl Call_2 for HeapFreeLinearAllocationAreasClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        HeapFreeLinearAllocationAreasClosure::call(this, local_heap)
    }
}

impl Call for HeapFreeLinearAllocationAreasClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, client: *mut Isolate) {
        HeapFreeLinearAllocationAreasClosure_2::call(this, client)
    }
}

impl Heap {
    pub unsafe fn free_main_thread_linear_allocation_areas(this: *mut Self) {
        HeapAllocator::free_linear_allocation_areas(Self::allocator(this));
    }

    /// Enables/Disables black allocation in shared LABs when not using black
    /// allocated pages.
    pub unsafe fn mark_shared_linear_allocation_areas_black(this: *mut Self) {
        HeapAllocator::mark_shared_linear_allocation_areas_black(Self::allocator(this));
        LocalHeap::mark_shared_linear_allocation_areas_black(Self::main_thread_local_heap(this));
        IsolateSafepoint::iterate_local_heaps::<MarkSharedLinearAllocationAreasBlackClosure>(
            Self::safepoint(this),
            MarkSharedLinearAllocationAreasBlackClosure { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkSharedLinearAllocationAreasBlackClosure {
    pub _empty: u8,
}

impl MarkSharedLinearAllocationAreasBlackClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        LocalHeap::mark_shared_linear_allocation_areas_black(local_heap);
    }
}

impl Call_2 for MarkSharedLinearAllocationAreasBlackClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkSharedLinearAllocationAreasBlackClosure::call(this, local_heap)
    }
}

impl Heap {
    /// Free shared LABs and reset freelists.
    pub unsafe fn free_shared_linear_allocation_areas_and_reset_free_lists(this: *mut Self) {
        HeapAllocator::free_shared_linear_allocation_areas_and_reset_free_lists(Self::allocator(this));
        LocalHeap::free_shared_linear_allocation_areas_and_reset_free_lists(Self::main_thread_local_heap(this));
        IsolateSafepoint::iterate_local_heaps::<FreeSharedLinearAllocationAreasAndResetFreeListsClosure>(
            Self::safepoint(this),
            FreeSharedLinearAllocationAreasAndResetFreeListsClosure { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeSharedLinearAllocationAreasAndResetFreeListsClosure {
    pub _empty: u8,
}

impl FreeSharedLinearAllocationAreasAndResetFreeListsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        LocalHeap::free_shared_linear_allocation_areas_and_reset_free_lists(local_heap);
    }
}

impl Call_2 for FreeSharedLinearAllocationAreasAndResetFreeListsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        FreeSharedLinearAllocationAreasAndResetFreeListsClosure::call(this, local_heap)
    }
}

impl Heap {
    pub unsafe fn unmark(this: *mut Self) {
        let unmark_space = UnmarkClosure { _empty: 0 };
        UnmarkClosure::call::<OldSpace, PagedSpaceBase, NormalPage>(&raw const unmark_space, Self::old_space(this));
        UnmarkClosure::call::<OldLargeObjectSpace, LargeObjectSpace, LargePage>(
            &raw const unmark_space,
            Self::lo_space(this),
        );
        if Isolate::is_shared_space_isolate(Self::isolate(this)) {
            UnmarkClosure::call::<SharedSpace, PagedSpaceBase, NormalPage>(
                &raw const unmark_space,
                Self::shared_space(this),
            );
            UnmarkClosure::call::<SharedLargeObjectSpace, LargeObjectSpace, LargePage>(
                &raw const unmark_space,
                Self::shared_lo_space(this),
            );
        }
        {
            let _scope = rt::scoped(RwxMemoryWriteScope::new(c"For writing flags.".as_ptr()));
            UnmarkClosure::call::<CodeSpace, PagedSpaceBase, NormalPage>(
                &raw const unmark_space,
                Self::code_space(this),
            );
            UnmarkClosure::call::<CodeLargeObjectSpace, LargeObjectSpace, LargePage>(
                &raw const unmark_space,
                Self::code_lo_space(this),
            );
        }
        UnmarkClosure::call::<TrustedSpace, PagedSpaceBase, NormalPage>(
            &raw const unmark_space,
            Self::trusted_space(this),
        );
        UnmarkClosure::call::<TrustedLargeObjectSpace, LargeObjectSpace, LargePage>(
            &raw const unmark_space,
            Self::trusted_lo_space(this),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmarkClosure {
    pub _empty: u8,
}

impl UnmarkClosure {
    #[inline]
    pub unsafe fn call<space_auto: Copy, T: Copy, U: Copy>(this: *const Self, space: *mut space_auto)
    where
        T: Begin<U> + End<U>,
        U: NextPage<*mut U>,
    {
        let mut begin = <T as Begin<U>>::begin(space as *mut T);
        let end = <T as End<U>>::end(space as *mut T);
        while begin.ne(end) {
            let page = PageIteratorImpl::<U, *mut U>::deref(&raw mut begin);
            MarkingBitmap::clear_non_atomic(MutablePage::marking_bitmap(page as *mut MutablePage));
            MutablePage::set_major_gc_in_progress(page as *mut MutablePage);
            MutablePage::set_live_bytes(page as *mut MutablePage, 0);
            PageIteratorImpl::<U, *mut U>::inc(&raw mut begin);
        }
    }
}

impl Heap {
    pub unsafe fn deactivate_major_gc_in_progress_flag(this: *mut Self) {
        let deactivate_space = DeactivateMajorGCInProgressFlagClosure { _empty: 0 };
        DeactivateMajorGCInProgressFlagClosure::call::<OldSpace, PagedSpaceBase, NormalPage>(
            &raw const deactivate_space,
            Self::old_space(this),
        );
        DeactivateMajorGCInProgressFlagClosure::call::<OldLargeObjectSpace, LargeObjectSpace, LargePage>(
            &raw const deactivate_space,
            Self::lo_space(this),
        );
        {
            let _scope = rt::scoped(RwxMemoryWriteScope::new(c"For writing flags.".as_ptr()));
            DeactivateMajorGCInProgressFlagClosure::call::<CodeSpace, PagedSpaceBase, NormalPage>(
                &raw const deactivate_space,
                Self::code_space(this),
            );
            DeactivateMajorGCInProgressFlagClosure::call::<CodeLargeObjectSpace, LargeObjectSpace, LargePage>(
                &raw const deactivate_space,
                Self::code_lo_space(this),
            );
        }
        if Isolate::is_shared_space_isolate(Self::isolate(this)) {
            DeactivateMajorGCInProgressFlagClosure::call::<SharedSpace, PagedSpaceBase, NormalPage>(
                &raw const deactivate_space,
                Self::shared_space(this),
            );
            DeactivateMajorGCInProgressFlagClosure::call::<SharedLargeObjectSpace, LargeObjectSpace, LargePage>(
                &raw const deactivate_space,
                Self::shared_lo_space(this),
            );
        }
        DeactivateMajorGCInProgressFlagClosure::call::<TrustedSpace, PagedSpaceBase, NormalPage>(
            &raw const deactivate_space,
            Self::trusted_space(this),
        );
        DeactivateMajorGCInProgressFlagClosure::call::<TrustedLargeObjectSpace, LargeObjectSpace, LargePage>(
            &raw const deactivate_space,
            Self::trusted_lo_space(this),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeactivateMajorGCInProgressFlagClosure {
    pub _empty: u8,
}

impl DeactivateMajorGCInProgressFlagClosure {
    #[inline]
    pub unsafe fn call<space_auto: Copy, T: Copy, U: Copy>(this: *const Self, space: *mut space_auto)
    where
        T: Begin<U> + End<U>,
        U: NextPage<*mut U>,
    {
        let mut begin = <T as Begin<U>>::begin(space as *mut T);
        let end = <T as End<U>>::end(space as *mut T);
        while begin.ne(end) {
            let metadata = PageIteratorImpl::<U, *mut U>::deref(&raw mut begin);
            MutablePage::reset_major_gc_in_progress(metadata as *mut MutablePage);
            PageIteratorImpl::<U, *mut U>::inc(&raw mut begin);
        }
    }
}

pub unsafe fn compute_mutator_utilization_impl(mutator_speed: f64, mut gc_speed: optional<f64>) -> f64 {
    let conservative_gc_speed_in_bytes_per_millisecond: f64 = 2e05;
    if !gc_speed.to_bool() {
        gc_speed = optional::<f64>::from_v_2(conservative_gc_speed_in_bytes_per_millisecond);
    }
    // Derivation:
    // mutator_utilization = mutator_time / (mutator_time + gc_time)
    // mutator_time = 1 / mutator_speed
    // gc_time = 1 / gc_speed
    // mutator_utilization = (1 / mutator_speed) /
    //                       (1 / mutator_speed + 1 / gc_speed)
    // mutator_utilization = gc_speed / (mutator_speed + gc_speed)
    *optional::<f64>::deref_mut(&raw mut gc_speed) / (mutator_speed + *optional::<f64>::deref_mut(&raw mut gc_speed))
}

impl Heap {
    pub unsafe fn compute_mutator_utilization(
        this: *mut Self,
        tag: *const i8,
        mutator_speed: f64,
        gc_speed: optional<f64>,
    ) -> f64 {
        let result = compute_mutator_utilization_impl(mutator_speed, gc_speed);
        if (*V8_FLAGS.p()).trace_mutator_utilization.to_bool() {
            Isolate::print_with_timestamp(
                Self::isolate(this),
                c"%s mutator utilization = %.3f (mutator_speed=%.f, gc_speed=%.f)\n".as_ptr(),
                rt::va!(tag, result, mutator_speed, optional::<f64>::value_or_2(&raw const gc_speed, &mut 0)),
            );
        }
        result
    }

    pub unsafe fn has_low_young_generation_allocation_rate(this: *mut Self) -> bool {
        let mu = Self::compute_mutator_utilization(
            this,
            c"Young generation".as_ptr(),
            GCTracer::new_space_allocation_throughput_in_bytes_per_millisecond(Self::tracer(this)),
            GCTracer::young_generation_speed_in_bytes_per_millisecond(
                Self::tracer(this),
                YoungGenerationSpeedMode::OnlyAtomicPause,
            ),
        );
        let high_mutator_utilization: f64 = 0.993;
        mu > high_mutator_utilization
    }

    pub unsafe fn has_low_old_generation_allocation_rate(this: *mut Self) -> bool {
        let mu = Self::compute_mutator_utilization(
            this,
            c"Old generation".as_ptr(),
            GCTracer::old_generation_allocation_throughput_in_bytes_per_millisecond(Self::tracer(this)),
            GCTracer::old_generation_speed_in_bytes_per_millisecond(Self::tracer(this)),
        );
        let high_mutator_utilization: f64 = 0.993;
        mu > high_mutator_utilization
    }

    pub unsafe fn has_low_embedder_allocation_rate(this: *mut Self) -> bool {
        let mu = Self::compute_mutator_utilization(
            this,
            c"Embedder".as_ptr(),
            GCTracer::embedder_allocation_throughput_in_bytes_per_millisecond(Self::tracer(this)),
            GCTracer::embedder_speed_in_bytes_per_millisecond(Self::tracer(this)),
        );
        let high_mutator_utilization: f64 = 0.993;
        mu > high_mutator_utilization
    }

    pub unsafe fn has_low_allocation_rate(this: *mut Self) -> bool {
        Self::has_low_young_generation_allocation_rate(this)
            && Self::has_low_old_generation_allocation_rate(this)
            && Self::has_low_embedder_allocation_rate(this)
    }

    pub unsafe fn old_generation_space_available(this: *mut Self) -> usize {
        let bytes = Self::old_generation_consumed_bytes(this);
        if HeapLimits::old_generation_allocation_limit(Self::limits(this)) <= bytes {
            return 0;
        }
        HeapLimits::old_generation_allocation_limit(Self::limits(this)).wrapping_sub(bytes)
    }

    pub unsafe fn global_space_available(this: *mut Self) -> usize {
        let global_size = Self::global_consumed_bytes(this);
        let global_limit = HeapLimits::global_allocation_limit(Self::limits(this));
        if global_size < global_limit { global_limit.wrapping_sub(global_size) } else { 0 }
    }

    pub unsafe fn is_ineffective_mark_compact(
        this: *mut Self,
        old_generation_size: usize,
        global_size: usize,
        mutator_utilization: f64,
    ) -> bool {
        let mut high_heap_ratio = old_generation_size as f64
            >= (*V8_FLAGS.p()).ineffective_gc_size_threshold.to_f64()
                * HeapLimits::max_old_generation_size(Self::limits(this)) as f64;
        if (*V8_FLAGS.p()).enforce_global_heap_limit.to_bool() {
            high_heap_ratio |= global_size as f64
                >= (*V8_FLAGS.p()).ineffective_gc_size_threshold.to_f64()
                    * HeapLimits::max_global_memory_size(Self::limits(this)) as f64;
        }
        high_heap_ratio && mutator_utilization < (*V8_FLAGS.p()).ineffective_gc_mutator_utilization_threshold.to_f64()
    }
}

pub const MAX_CONSECUTIVE_INEFFECTIVE_MARK_COMPACTS: i32 = 4;

impl Heap {
    pub unsafe fn check_ineffective_mark_compact(
        this: *mut Self,
        old_generation_size: usize,
        global_size: usize,
        mutator_utilization: f64,
    ) {
        if !(*V8_FLAGS.p()).detect_ineffective_gcs_near_heap_limit.to_bool() {
            return;
        }
        if !Self::is_ineffective_mark_compact(this, old_generation_size, global_size, mutator_utilization) {
            AtomicI32::assign(&raw mut (*this).consecutive_ineffective_mark_compacts, 0);
            return;
        }
        if AtomicBaseTrue::<i32>::inc(&raw mut (*this).consecutive_ineffective_mark_compacts.base)
            == MAX_CONSECUTIVE_INEFFECTIVE_MARK_COMPACTS
        {
            if Self::invoke_near_heap_limit_callback(this) {
                // The callback increased the heap limit.
                AtomicI32::assign(&raw mut (*this).consecutive_ineffective_mark_compacts, 0);
                return;
            }
            if (*V8_FLAGS.p()).heap_snapshot_on_oom.to_bool() && !Isolate::has_active_deserializer(Self::isolate(this))
            {
                HeapProfiler::write_snapshot_to_disk_after_gc(
                    Self::heap_profiler(this),
                    HeapProfiler::get_default_heap_snapshot_options_for_testing_usage(),
                );
            }
            Self::fatal_process_out_of_memory(this, c"Ineffective mark-compacts near heap limit".as_ptr());
        }
    }

    pub unsafe fn has_high_fragmentation(this: *mut Self) -> bool {
        let used = Self::old_generation_size_of_objects(this);
        let committed = Self::committed_old_generation_memory(this);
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

    pub unsafe fn should_optimize_for_memory_usage(this: *mut Self) -> bool {
        let old_generation_slack = HeapLimits::max_old_generation_size(Self::limits(this)) / 8;
        matches!(Isolate::priority(Self::isolate(this)), IsolatePriority::BestEffort)
            || Isolate::memory_saver_mode_enabled(Self::isolate(this))
            || Self::high_memory_pressure(this)
            || !Self::can_expand_old_generation(this, old_generation_slack)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActivateMemoryReducerTask {
    pub base: CancelableTask,
    pub heap: *mut Heap,
}

impl ActivateMemoryReducerTask {
    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        CancelableTask::construct(this as *mut CancelableTask, Heap::isolate(heap));
        (*this).base.base_cancelable.vptr =
            &raw const ACTIVATE_MEMORY_REDUCER_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_task.vptr = &raw const ACTIVATE_MEMORY_REDUCER_TASK_VTABLE.0.1.slots as *const rt::Table;
        (*this).heap = heap;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CancelableTask::destroy(this as *mut CancelableTask); }

    /// v8::internal::CancelableTask overrides.
    #[inline]
    pub unsafe fn run_internal(this: *mut Self) {
        Heap::activate_memory_reducer_if_needed_on_main_thread((*this).heap);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActivateMemoryReducerTaskVtable {
    pub destroy: unsafe fn(*mut ActivateMemoryReducerTask),
    pub delete: unsafe fn(*mut ActivateMemoryReducerTask),
    pub run: unsafe fn(*mut ActivateMemoryReducerTask),
    pub run_internal: unsafe fn(*mut ActivateMemoryReducerTask),
}

pub static ACTIVATE_MEMORY_REDUCER_TASK_VTABLE: rt::Const<(
    rt::VTable<ActivateMemoryReducerTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ActivateMemoryReducerTaskVtable {
            destroy: ActivateMemoryReducerTask::destroy,
            delete: |p0| unsafe {
                ActivateMemoryReducerTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: ActivateMemoryReducerTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ActivateMemoryReducerTask, base.base_task) as isize),
        type_info: std::ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                ActivateMemoryReducerTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(ActivateMemoryReducerTask, base.base_task))
                        as *mut ActivateMemoryReducerTask,
                )
            },
            delete: |p0| unsafe {
                ActivateMemoryReducerTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(ActivateMemoryReducerTask, base.base_task))
                        as *mut ActivateMemoryReducerTask,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(ActivateMemoryReducerTask, base.base_task)) as *mut rt::c_void
                );
            },
            run: |p0| unsafe {
                CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
            },
        },
    },
));

impl Construct<Heap> for ActivateMemoryReducerTask {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, heap: *mut Heap) { ActivateMemoryReducerTask::construct(this, heap) }
}

impl Heap {
    pub unsafe fn activate_memory_reducer_if_needed(this: *mut Self) {
        if eq_unique_ptr::<MemoryReducerBase, default_delete<MemoryReducerBase>>(
            (*this).memory_reducer,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            return;
        }
        // This method may be called from any thread. Post a task to run it on the
        // isolate's main thread to avoid synchronization.
        TaskRunner::post_task(
            (*this).task_runner.arrow(),
            UniquePtrTask::from_unique_ptr_activate_memory_reducer_task(
                &mut rt::scoped(make_unique_4::<Self, ActivateMemoryReducerTask>(this)).0,
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_558_VALUE.p() }),
        );
    }

    pub unsafe fn activate_memory_reducer_if_needed_on_main_thread(this: *mut Self) {
        // Only trigger this if we are still backgrounded.
        if !Isolate::is_backgrounded(Self::isolate(this)) {
            return;
        }
        // Activate memory reducer when switching to background if
        // - there was no mark compact since the start.
        // - the committed memory can be potentially reduced.
        // 2 pages for the old, code, and map space + 1 page for new space.
        let min_committed_memory: i32 = 7 * NormalPage::PAGE_SIZE;
        if (*V8_FLAGS.p()).memory_reducer_limit_based.to_bool()
            || ((*this).ms_count == 0 && Self::committed_memory(this) > min_committed_memory as usize)
        {
            let object = (*this).memory_reducer.arrow();
            ((**(object as *const *const MemoryReducerBaseVtable)).notify_possible_garbage)(object);
        }
    }

    pub unsafe fn should_resize_new_space(this: *mut Self) -> ResizeNewSpaceMode {
        if Self::should_reduce_memory(this) {
            return if (*V8_FLAGS.p()).predictable.to_bool() {
                ResizeNewSpaceMode::None
            } else {
                ResizeNewSpaceMode::Shrink
            };
        }
        let allocation_throughput = GCTracer::allocation_throughput_in_bytes_per_millisecond((*this).tracer.arrow());
        let should_shrink = !(*V8_FLAGS.p()).predictable.to_bool()
            && allocation_throughput != 0.0
            && allocation_throughput < LOW_ALLOCATION_THROUGHPUT as f64;
        // With a high survival rate, a single scavenge cannot reach the default
        // growing threshold as the young generation capacity excludes page headers.
        // Grow right away in this case to avoid scavenging repeatedly a young
        // generation that is too small for the live objects.
        let should_grow = ((**((*this).new_space as *const *const NewSpaceVtable)).total_capacity)((*this).new_space)
            < ((**((*this).new_space as *const *const NewSpaceVtable)).maximum_capacity)((*this).new_space)
            && (Self::should_grow_young_generation_fast(this)
                || (*this).survived_since_last_expansion
                    > ((**((*this).new_space as *const *const NewSpaceVtable)).total_capacity)((*this).new_space));
        if should_grow {
            (*this).survived_since_last_expansion = 0;
        }
        if should_grow == should_shrink {
            return ResizeNewSpaceMode::None;
        }
        if should_grow { ResizeNewSpaceMode::Grow } else { ResizeNewSpaceMode::Shrink }
    }
}

pub const LOW_ALLOCATION_THROUGHPUT: usize = 1000;

pub unsafe fn compute_reduced_new_space_size(new_space: *mut NewSpace) -> usize {
    let new_capacity: usize = ((**(new_space as *const *const NewSpaceVtable)).minimum_capacity)(new_space).max(
        2usize.wrapping_mul(((**(new_space as *const *const BaseSpaceVtable)).size)(new_space as *const BaseSpace)),
    );
    let rounded_new_capacity = round_up_usize(new_capacity, NormalPage::PAGE_SIZE as isize);
    ((**(new_space as *const *const NewSpaceVtable)).total_capacity)(new_space).min(rounded_new_capacity)
}

impl Heap {
    pub unsafe fn start_resize_new_space(this: *mut Self) {
        (*this).resize_new_space_mode = Self::should_resize_new_space(this);
        if matches!((*this).resize_new_space_mode, ResizeNewSpaceMode::Shrink) {
            let reduced_capacity = compute_reduced_new_space_size(Self::new_space(this));
            PagedNewSpace::start_shrinking(Self::paged_new_space(this), reduced_capacity);
        }
    }

    pub unsafe fn resize_new_space(this: *mut Self) {
        let mode: ResizeNewSpaceMode = if (*V8_FLAGS.p()).minor_ms.to_bool() {
            (*this).resize_new_space_mode
        } else {
            Self::should_resize_new_space(this)
        };
        (*this).resize_new_space_mode = ResizeNewSpaceMode::None;
        match mode {
            ResizeNewSpaceMode::Shrink => {
                Self::reduce_new_space_size(this);
            }
            ResizeNewSpaceMode::Grow => {
                Self::expand_new_space_size(this);
            }
            ResizeNewSpaceMode::None => {}
        }
    }

    pub unsafe fn reduce_new_space_size_for_testing(this: *mut Self) { Self::reduce_new_space_size(this); }

    pub unsafe fn expand_new_space_size_for_testing(this: *mut Self) { Self::expand_new_space_size(this); }

    pub unsafe fn expand_new_space_size(this: *mut Self) {
        // Grow the size of new space if there is room to grow, and enough data
        // has survived scavenge since the last expansion.
        let mut growth_factor = (*V8_FLAGS.p()).semi_space_growth_factor.to_i32() as usize;
        if Self::should_grow_young_generation_fast(this) {
            growth_factor = growth_factor.wrapping_mul(2);
        }
        let suggested_capacity = growth_factor
            .wrapping_mul(((**((*this).new_space as *const *const NewSpaceVtable)).total_capacity)((*this).new_space));
        let chosen_capacity = suggested_capacity
            .min(((**((*this).new_space as *const *const NewSpaceVtable)).maximum_capacity)((*this).new_space));
        if chosen_capacity > ((**((*this).new_space as *const *const NewSpaceVtable)).total_capacity)((*this).new_space)
        {
            ((**((*this).new_space as *const *const NewSpaceVtable)).grow)((*this).new_space, chosen_capacity);
            NewLargeObjectSpace::set_capacity(Self::new_lo_space(this), {
                let object = Self::new_space(this) as *const NewSpace;
                ((**(object as *const *const NewSpaceVtable)).total_capacity)(object)
            });
        }
    }

    pub unsafe fn reduce_new_space_size(this: *mut Self) {
        // Shrinking indicates a low allocation rate or memory reduction. The
        // survival rate of earlier scavenges is not indicative anymore.
        (*this).high_young_generation_survival_rate = false;
        if !(*V8_FLAGS.p()).minor_ms.to_bool() {
            let reduced_capacity = compute_reduced_new_space_size(Self::new_space(this));
            SemiSpaceNewSpace::shrink(Self::semi_space_new_space(this), reduced_capacity);
        } else {
            // MinorMS starts shrinking new space as part of sweeping.
            PagedNewSpace::finish_shrinking(Self::paged_new_space(this));
        }
        NewLargeObjectSpace::set_capacity((*this).new_lo_space, {
            let object = Self::new_space(this) as *const NewSpace;
            ((**(object as *const *const NewSpaceVtable)).total_capacity)(object)
        });
    }

    pub unsafe fn new_space_size(this: *mut Self) -> usize {
        if FlagValues::STICKY_MARK_BITS.to_bool() {
            return StickySpace::young_objects_size(Self::sticky_space(this));
        }
        if !Self::new_space(this).is_null() {
            let object = Self::new_space(this) as *const BaseSpace;
            ((**(object as *const *const BaseSpaceVtable)).size)(object)
        } else {
            0
        }
    }

    pub unsafe fn new_space_capacity(this: *const Self) -> usize {
        if FlagValues::STICKY_MARK_BITS.to_bool() {
            return PagedSpaceBase::capacity(Self::sticky_space(this) as *const PagedSpaceBase)
                .wrapping_sub(StickySpace::young_objects_size(Self::sticky_space(this)));
        }
        if !Self::new_space(this).is_null() {
            let object = Self::new_space(this) as *const NewSpace;
            ((**(object as *const *const NewSpaceVtable)).capacity)(object)
        } else {
            0
        }
    }

    pub unsafe fn new_space_target_capacity(this: *const Self) -> usize {
        if FlagValues::STICKY_MARK_BITS.to_bool() {
            // TODO(333906585): Adjust target capacity for new sticky-space.
            return PagedSpaceBase::capacity(Self::sticky_space(this) as *const PagedSpaceBase)
                .wrapping_sub(StickySpace::young_objects_size(Self::sticky_space(this)));
        }
        if !Self::new_space(this).is_null() {
            let object = Self::new_space(this) as *const NewSpace;
            ((**(object as *const *const NewSpaceVtable)).total_capacity)(object)
        } else {
            0
        }
    }

    pub unsafe fn finalize_incremental_marking_atomically(this: *mut Self, gc_reason: GarbageCollectionReason) {
        Self::collect_all_garbage(
            this,
            (*this).current_gc_flags,
            gc_reason,
            (*this).current_gc_callback_flags,
            StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
        );
    }

    pub unsafe fn finalize_incremental_marking_atomically_if_running(
        this: *mut Self,
        gc_reason: GarbageCollectionReason,
    ) {
        if !IncrementalMarking::is_stopped(Self::incremental_marking(this)) {
            Self::finalize_incremental_marking_atomically(this, gc_reason);
        }
    }

    pub unsafe fn invoke_incremental_marking_prologue_callbacks(this: *mut Self) {
        let _state = rt::scoped(VMState::<{ StateTag::EXTERNAL as u16 }>::new((*this).isolate));
        Self::call_gc_prologue_callbacks(
            this,
            GC_TYPE_INCREMENTAL_MARKING,
            NO_GC_CALLBACK_FLAGS,
            ScopeId::MC_INCREMENTAL_EXTERNAL_PROLOGUE,
        );
    }

    pub unsafe fn invoke_incremental_marking_epilogue_callbacks(this: *mut Self) {
        let _state = rt::scoped(VMState::<{ StateTag::EXTERNAL as u16 }>::new((*this).isolate));
        Self::call_gc_epilogue_callbacks(
            this,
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
    pub base: HeapVisitorVtable<ExternalPointerSlotInvalidator>,
    pub isolate: *mut Isolate,
    pub target: TaggedHeapObject,
    pub num_invalidated_slots: i32,
}

impl ExternalPointerSlotInvalidator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapVisitorVtable::<Self>::destroy(this as *mut HeapVisitorVtable<Self>); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self {
            base: HeapVisitorVtable::<Self>::from_isolate(isolate),
            isolate,
            target: TaggedHeapObject::new(),
            num_invalidated_slots: 0,
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const EXTERNAL_POINTER_SLOT_INVALIDATOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(
        this: *mut Self,
        host: Tagged<Code>,
        slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
    ) {
    }

    #[inline]
    pub unsafe fn visit_map_pointer(this: *mut Self, host: TaggedHeapObject) {}

    #[inline]
    pub unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        let space = IsolateForSandbox::get_external_pointer_table_space_for(
            &mut IsolateForSandbox::new::<Isolate>((*this).isolate),
            slot.tag_range(),
            host.address(),
        );
        ExternalPointerTableSpace::notify_external_pointer_field_invalidated(
            space,
            slot.base.address(),
            slot.tag_range(),
        );
        (*this).num_invalidated_slots = (*this).num_invalidated_slots.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn visit_cpp_heap_pointer(this: *mut Self, host: TaggedHeapObject, slot: CppHeapPointerSlot) {
        let space = Heap::cpp_heap_pointer_space(Isolate::heap((*this).isolate));
        CppHeapPointerTableSpace::notify_cpp_heap_pointer_field_invalidated(space, slot.base.address());
        (*this).num_invalidated_slots = (*this).num_invalidated_slots.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn visit(this: *mut Self, target: TaggedHeapObject) -> i32 {
        (*this).target = target;
        (*this).num_invalidated_slots = 0;
        HeapVisitorVtable::<Self>::visit(this as *mut HeapVisitorVtable<Self>, target);
        (*this).num_invalidated_slots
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
        type_info: std::ptr::null(),
        slots: ExternalPointerSlotInvalidatorVtable {
            destroy: ExternalPointerSlotInvalidator::destroy,
            delete: |p0| unsafe {
                ExternalPointerSlotInvalidator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                ExternalPointerSlotInvalidator::visit_pointers(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                ExternalPointerSlotInvalidator::visit_pointers_compressed_maybe_object_slot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                ExternalPointerSlotInvalidator::visit_instruction_stream_pointer(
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
                ObjectVisitor::visit_code_target(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_embedded_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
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
                ExternalPointerSlotInvalidator::visit_external_pointer(p0, rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                ExternalPointerSlotInvalidator::visit_cpp_heap_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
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
                ExternalPointerSlotInvalidator::visit_map_pointer(p0, rt::same_bytes(p1))
            },
        },
    },));

pub trait VisitExternalPointer: Sized {
    unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot);
}

impl VisitExternalPointer for ExternalPointerSlotInvalidator {
    #[inline(always)]
    unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        ExternalPointerSlotInvalidator::visit_external_pointer(this, host, slot)
    }
}

pub trait VisitCppHeapPointer: Sized {
    unsafe fn visit_cpp_heap_pointer(this: *mut Self, host: TaggedHeapObject, slot: CppHeapPointerSlot);
}

impl VisitCppHeapPointer for ExternalPointerSlotInvalidator {
    #[inline(always)]
    unsafe fn visit_cpp_heap_pointer(this: *mut Self, host: TaggedHeapObject, slot: CppHeapPointerSlot) {
        ExternalPointerSlotInvalidator::visit_cpp_heap_pointer(this, host, slot)
    }
}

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
        this: *mut Self,
        object: TaggedHeapObject,
        p2: *const PerThreadAssertScopeEmpty<false>,
        invalidate_recorded_slots: StrongAlias<InvalidateRecordedSlotsTag, bool>,
        invalidate_external_pointer_slots: StrongAlias<InvalidateExternalPointerSlotsTag, bool>,
        new_size: i32,
    ) {
        if *StrongAlias::<InvalidateRecordedSlotsTag, bool>::to_bool(&raw const invalidate_recorded_slots) {
            let may_contain_recorded_slots = self::may_contain_recorded_slots(object);
            let page = MutablePage::from_heap_object(Self::isolate(this), object);
            // Do not remove the recorded slot in the map word as this one can never be
            // invalidated.
            let clear_range_start = object.address().wrapping_add(TAGGED_SIZE as usize);
            // Only slots in the range of the new object size (which is potentially
            // smaller than the original one) can be invalidated. Clearing of recorded
            // slots up to the original object size even conflicts with concurrent
            // sweeping.
            let clear_range_end = object.address().wrapping_add(new_size as usize);
            if IncrementalMarking::is_marking(Self::incremental_marking(this)) {
                ObjectLock::lock(Self::isolate(this), object);
                *PENDING_LAYOUT_CHANGE_OBJECT_ADDRESS.p() = object.address();
                if may_contain_recorded_slots && IncrementalMarking::is_compacting(Self::incremental_marking(this)) {
                    RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::remove_range::<2>(
                        page,
                        clear_range_start,
                        clear_range_end,
                        EmptyBucketMode::KEEP_EMPTY_BUCKETS,
                    );
                }
            }
            if may_contain_recorded_slots {
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::remove_range::<0>(
                    page,
                    clear_range_start,
                    clear_range_end,
                    EmptyBucketMode::KEEP_EMPTY_BUCKETS,
                );
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::remove_range::<1>(
                    page,
                    clear_range_start,
                    clear_range_end,
                    EmptyBucketMode::KEEP_EMPTY_BUCKETS,
                );
                RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::remove_range::<3>(
                    page,
                    clear_range_start,
                    clear_range_end,
                    EmptyBucketMode::KEEP_EMPTY_BUCKETS,
                );
            }
        }
        // During pointer table compaction, the external and cpp heap pointer tables
        // record addresses of fields that index into the pointer tables. As
        // such, they need to be informed when such a field is invalidated.
        if eq::<InvalidateExternalPointerSlotsTag>(
            invalidate_external_pointer_slots,
            StrongAlias::<InvalidateExternalPointerSlotsTag, bool>::from_move(true),
        ) {
            // Currently, the only time this function receives
            // InvalidateExternalPointerSlots{true} is when an external string
            // transitions to a thin string.
            let mut slot_invalidator = ExternalPointerSlotInvalidator::new(Self::isolate(this));
            ExternalPointerSlotInvalidator::visit(&raw mut slot_invalidator, object);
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
            ObjectLock::unlock(Isolate::Current(), object);
            *PENDING_LAYOUT_CHANGE_OBJECT_ADDRESS.p() = NULL_ADDRESS;
        }
    }

    /// The runtime uses this function to inform the GC of object size changes. The
    /// GC will fill this area with a filler object and might clear recorded slots
    /// in that area.
    pub unsafe fn notify_object_size_change(
        this: *mut Self,
        object: TaggedHeapObject,
        mut old_size: i32,
        mut new_size: i32,
        clear_recorded_slots: StrongAlias<ClearRecordedSlotsTag, bool>,
    ) {
        old_size = old_size;
        new_size = new_size;
        if new_size == old_size {
            return;
        }
        let current = LocalHeap::try_get_current() as *const LocalHeap;
        let is_non_main_thread = !current.is_null() && !LocalHeap::is_main_thread(current);
        let verify_no_slots_recorded: StrongAlias<VerifyNoSlotsRecordedTag, bool> = if !is_non_main_thread {
            StrongAlias::<VerifyNoSlotsRecordedTag, bool>::from_move(true)
        } else {
            StrongAlias::<VerifyNoSlotsRecordedTag, bool>::from_move(false)
        };
        let clear_memory_mode = StrongAlias::<ClearFreedMemoryModeTag, bool>::from_move(false);
        let filler = object.address().wrapping_add(new_size as usize);
        let filler_size = old_size.wrapping_sub(new_size);
        {
            let mut t = rt::room!(WritableFreeSpace);
            WritableFreeSpace::for_non_executable_memory(&raw mut t, filler, filler_size as usize);
            Self::create_filler_object_at_raw(
                this,
                &raw mut t,
                clear_memory_mode,
                clear_recorded_slots,
                verify_no_slots_recorded,
            );
        }
    }

    pub unsafe fn monotonically_increasing_time_in_ms(this: *const Self) -> f64 {
        let object = V8::get_current_platform();
        ((**(object as *const *const PlatformVtable)).monotonically_increasing_time)(object)
            * TimeConstants::MILLISECONDS_PER_SECOND as f64
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPressureInterruptTask {
    pub base: CancelableTask,
    pub heap: *mut Heap,
}

impl MemoryPressureInterruptTask {
    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        CancelableTask::construct(this as *mut CancelableTask, Heap::isolate(heap));
        (*this).base.base_cancelable.vptr =
            &raw const MEMORY_PRESSURE_INTERRUPT_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_task.vptr = &raw const MEMORY_PRESSURE_INTERRUPT_TASK_VTABLE.0.1.slots as *const rt::Table;
        (*this).heap = heap;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CancelableTask::destroy(this as *mut CancelableTask); }

    /// v8::internal::CancelableTask overrides.
    #[inline]
    pub unsafe fn run_internal(this: *mut Self) { Heap::check_memory_pressure((*this).heap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPressureInterruptTaskVtable {
    pub destroy: unsafe fn(*mut MemoryPressureInterruptTask),
    pub delete: unsafe fn(*mut MemoryPressureInterruptTask),
    pub run: unsafe fn(*mut MemoryPressureInterruptTask),
    pub run_internal: unsafe fn(*mut MemoryPressureInterruptTask),
}

pub static MEMORY_PRESSURE_INTERRUPT_TASK_VTABLE: rt::Const<(
    rt::VTable<MemoryPressureInterruptTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemoryPressureInterruptTaskVtable {
            destroy: MemoryPressureInterruptTask::destroy,
            delete: |p0| unsafe {
                MemoryPressureInterruptTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: MemoryPressureInterruptTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MemoryPressureInterruptTask, base.base_task) as isize),
        type_info: std::ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                MemoryPressureInterruptTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(MemoryPressureInterruptTask, base.base_task))
                        as *mut MemoryPressureInterruptTask,
                )
            },
            delete: |p0| unsafe {
                MemoryPressureInterruptTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(MemoryPressureInterruptTask, base.base_task))
                        as *mut MemoryPressureInterruptTask,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(MemoryPressureInterruptTask, base.base_task)) as *mut rt::c_void
                );
            },
            run: |p0| unsafe {
                CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
            },
        },
    },
));

impl Construct<Heap> for MemoryPressureInterruptTask {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, heap: *mut Heap) { MemoryPressureInterruptTask::construct(this, heap) }
}

impl Heap {
    pub unsafe fn check_memory_pressure(this: *mut Self) {
        if Self::high_memory_pressure(this) {
            free_caches_on_memory_pressure(Self::isolate(this), GarbageCollectionReason::MemoryPressure);
        }
        // Reset the memory pressure level to avoid recursive GCs triggered by
        // check_memory_pressure from AdjustAmountOfExternalMemory called by
        // the finalizers.
        let memory_pressure_level = AtomicBaseMemoryPressureLevel::exchange(
            &raw mut (*this).memory_pressure_level.base,
            MemoryPressureLevel::None,
            MEMORY_ORDER_RELAXED,
        );
        if matches!(memory_pressure_level, MemoryPressureLevel::Critical) {
            Self::collect_garbage_on_memory_pressure(this);
        } else if matches!(memory_pressure_level, MemoryPressureLevel::Moderate) {
            if (*V8_FLAGS.p()).incremental_marking.to_bool()
                && IncrementalMarking::is_stopped(Self::incremental_marking(this))
            {
                Self::start_incremental_marking(
                    this,
                    <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::ReduceMemoryFootprint),
                    GarbageCollectionReason::MemoryPressure,
                    NO_GC_CALLBACK_FLAGS,
                    GarbageCollector::MARK_COMPACTOR,
                    c"missing reason".as_ptr(),
                );
            }
        }
    }

    pub unsafe fn collect_garbage_on_memory_pressure(this: *mut Self) {
        let garbage_threshold_in_bytes: i32 = 8 * MB;
        let garbage_threshold_as_fraction_of_total_memory: f64 = 0.1;
        // This constant is the maximum response time in RAIL performance model.
        let max_memory_pressure_pause_ms: f64 = 1e02;
        let gc_reason = GarbageCollectionReason::MemoryPressure;
        let start = Self::monotonically_increasing_time_in_ms(this);
        Self::collect_all_garbage(
            this,
            <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::ReduceMemoryFootprint),
            gc_reason,
            GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE,
            StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
        );
        Self::complete_array_buffer_sweeping(this);
        let end = Self::monotonically_increasing_time_in_ms(this);
        // Estimate how much memory we can free.
        let potential_garbage = Self::committed_memory(this)
            .wrapping_sub(Self::size_of_objects(this))
            .wrapping_add(Self::external_memory(this)) as isize;
        // If we can potentially free large amount of memory, then start GC right
        // away instead of waiting for memory reducer.
        if potential_garbage >= garbage_threshold_in_bytes as isize
            && potential_garbage as f64
                >= Self::committed_memory(this) as f64 * garbage_threshold_as_fraction_of_total_memory
        {
            // If we spent less than half of the time budget, then perform full GC
            // Otherwise, start incremental marking.
            if end - start < max_memory_pressure_pause_ms / 2.0 {
                Self::collect_all_garbage(
                    this,
                    <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::ReduceMemoryFootprint),
                    gc_reason,
                    GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE,
                    StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
                );
            } else if (*V8_FLAGS.p()).incremental_marking.to_bool()
                && IncrementalMarking::is_stopped(Self::incremental_marking(this))
            {
                Self::start_incremental_marking(
                    this,
                    <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::ReduceMemoryFootprint),
                    gc_reason,
                    NO_GC_CALLBACK_FLAGS,
                    GarbageCollector::MARK_COMPACTOR,
                    c"missing reason".as_ptr(),
                );
            }
        }
    }

    pub unsafe fn memory_pressure_notification(this: *mut Self, level_: MemoryPressureLevel, is_isolate_locked: bool) {
        let previous = AtomicBaseMemoryPressureLevel::exchange(
            &raw mut (*this).memory_pressure_level.base,
            level_,
            MEMORY_ORDER_RELAXED,
        );
        if (!matches!(previous, MemoryPressureLevel::Critical) && matches!(level_, MemoryPressureLevel::Critical))
            || (matches!(previous, MemoryPressureLevel::None) && matches!(level_, MemoryPressureLevel::Moderate))
        {
            if is_isolate_locked {
                Self::check_memory_pressure(this);
            } else {
                let _access = rt::scoped(ExecutionAccess::new(Self::isolate(this)));
                StackGuard::request_gc(Isolate::stack_guard(Self::isolate(this)));
                TaskRunner::post_task(
                    (*this).task_runner.arrow(),
                    UniquePtrTask::from_unique_ptr_memory_pressure_interrupt_task(
                        &mut rt::scoped(make_unique_4::<Self, MemoryPressureInterruptTask>(this)).0,
                    ),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_231_VALUE.p() }),
                );
            }
        }
    }

    pub unsafe fn add_near_heap_limit_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>,
        data: *mut rt::c_void,
    ) {
        let max_callbacks: usize = 100;
        check_lt_3!(
            VectorFnPairAllocator::size(&raw const (*this).near_heap_limit_callbacks),
            max_callbacks,
            c"near_heap_limit_callbacks_.size() < kMaxCallbacks"
        );
        for callback_data in rt::values(
            VectorFnPairAllocator::begin(&raw mut (*this).near_heap_limit_callbacks).__i,
            VectorFnPairAllocator::end(&raw mut (*this).near_heap_limit_callbacks).__i,
        ) {
            let _cmp = cmp_ne_impl_fn(callback_data.first, callback);
            rt::check!(_cmp, v8_fatal, c"callback_data.first != callback");
        }
        VectorFnPairAllocator::push_back_move_move(
            &raw mut (*this).near_heap_limit_callbacks,
            make_pair::<Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>, *mut rt::c_void>(callback, data),
        );
    }

    pub unsafe fn remove_near_heap_limit_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>,
        heap_limit: usize,
    ) {
        let mut i: usize = 0;
        while i < VectorFnPairAllocator::size(&raw const (*this).near_heap_limit_callbacks) {
            if rt::fn_address((*VectorFnPairAllocator::index(&raw mut (*this).near_heap_limit_callbacks, i)).first)
                == rt::fn_address(callback)
            {
                VectorFnPairAllocator::erase_pair_ptr___wrap_iter(
                    &raw mut (*this).near_heap_limit_callbacks,
                    __wrap_iter::<*const PairFn>::from_ptr(
                        VectorFnPairAllocator::begin(&raw mut (*this).near_heap_limit_callbacks).add(i as isize),
                    ),
                );
                if heap_limit != 0 {
                    Self::restore_heap_limit(this, heap_limit);
                }
                return;
            }
            i += 1;
        }
        unreachable!()
    }

    pub unsafe fn append_array_buffer_extension(this: *mut Self, extension: *mut ArrayBufferExtension) {
        // ArrayBufferSweeper is managing all counters and updating Heap counters.
        ArrayBufferSweeper::append((*this).array_buffer_sweeper.arrow(), extension);
    }

    pub unsafe fn resize_array_buffer_extension(this: *mut Self, extension: *mut ArrayBufferExtension, delta: isize) {
        // ArrayBufferSweeper is managing all counters and updating Heap counters.
        ArrayBufferSweeper::resize((*this).array_buffer_sweeper.arrow(), extension, delta);
    }

    pub unsafe fn detach_array_buffer_extension(this: *mut Self, extension: *mut ArrayBufferExtension) {
        // ArrayBufferSweeper is managing all counters and updating Heap counters.
        ArrayBufferSweeper::detach((*this).array_buffer_sweeper.arrow(), extension);
    }

    pub unsafe fn account_marked_array_buffer_extension(this: *mut Self, bytes: usize) {
        ArrayBufferSweeper::account_marked_extension((*this).array_buffer_sweeper.arrow(), bytes);
    }

    pub unsafe fn automatically_restore_initial_heap_limit(this: *mut Self, threshold_percent: f64) {
        (*this).initial_max_old_generation_size_threshold = rt::f64_to_usize(
            HeapLimits::initial_max_old_generation_size(Self::limits(this)) as f64 * threshold_percent,
        );
    }

    pub unsafe fn invoke_near_heap_limit_callback(this: *mut Self) -> bool {
        check!(Self::is_main_thread(this), c"IsMainThread()");
        if !VectorFnPairAllocator::empty(&raw const (*this).near_heap_limit_callbacks) {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Self::tracer(this),
                ScopeId::HEAP_EXTERNAL_NEAR_HEAP_LIMIT,
                ThreadKind::Main,
            ));
            let _callback_state = rt::scoped(VMState::<{ StateTag::EXTERNAL as u16 }>::new(Self::isolate(this)));
            let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
            let callback = (*VectorFnPairAllocator::back(&raw mut (*this).near_heap_limit_callbacks)).first;
            let data = (*VectorFnPairAllocator::back(&raw mut (*this).near_heap_limit_callbacks)).second;
            let heap_limit: usize = rt::known(callback)(
                data,
                HeapLimits::max_old_generation_size(Self::limits(this)),
                HeapLimits::initial_max_old_generation_size(Self::limits(this)),
            );
            if heap_limit > HeapLimits::max_old_generation_size(Self::limits(this)) {
                HeapLimits::set_maximum_sizes(
                    Self::limits(this),
                    heap_limit.min(Self::ALLOCATOR_LIMIT_ON_MAX_OLD_GENERATION_SIZE),
                    Self::physical_memory(this),
                );
                return true;
            }
        }
        false
    }

    pub unsafe fn measure_memory(
        this: *mut Self,
        mut delegate: UniquePtrMeasureMemoryDelegate,
        execution: MeasureMemoryExecution,
    ) -> bool {
        let _delegate = rt::guard(&raw mut delegate);
        let _handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        rt::object!(VectorNativeContext, contexts = Self::find_all_native_contexts(this));
        rt::scoped!(VectorNativeContext, to_measure = VectorNativeContext::new());
        for current in rt::each(VectorNativeContext::begin(contexts).__i, VectorNativeContext::end(contexts).__i) {
            let object = delegate.arrow();
            if ((**(object as *const *const MeasureMemoryDelegateVtable)).should_measure)(
                object,
                rt::same_bytes(Utils::to_local::<NativeContext, v8_context::Context>(*current)),
            ) {
                VectorNativeContext::push_back(&raw mut to_measure, *current);
            }
        }
        MemoryMeasurement::enqueue_request(
            (*this).memory_measurement.arrow(),
            UniquePtrMeasureMemoryDelegate::new_move(&raw mut delegate),
            execution,
            &raw const to_measure,
        )
    }

    pub unsafe fn create_default_measure_memory_delegate(
        this: *mut Self,
        context: Local<v8_context::Context>,
        promise: Local<PromiseResolver>,
        mode: MeasureMemoryMode,
    ) -> UniquePtrMeasureMemoryDelegate {
        MemoryMeasurement::default_delegate((*this).isolate as *mut v8_isolate::Isolate, context, promise, mode)
    }

    // ===========================================================================
    // Code statistics.
    // ==========================================================
    // ===========================================================================

    /// Collect code (Code and BytecodeArray objects) statistics.
    pub unsafe fn collect_code_statistics(this: *mut Self) {
        rt::object!(
            safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                Self::isolate(this),
                GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
            )
        );
        Self::make_heap_iterable(this, CompleteSweepingReason::CollectCodeStatistics);
        CodeStatistics::reset_code_and_metadata_statistics(Self::isolate(this));
        // We do not look for code in new space, or map space.  If code
        // somehow ends up in those spaces, we would miss it here.
        CodeStatistics::collect_code_statistics((*this).code_space as *mut PagedSpace, Self::isolate(this));
        CodeStatistics::collect_code_statistics((*this).old_space as *mut PagedSpace, Self::isolate(this));
        CodeStatistics::collect_code_statistics_old_large_object_space(
            (*this).code_lo_space as *mut OldLargeObjectSpace,
            Self::isolate(this),
        );
        CodeStatistics::collect_code_statistics((*this).trusted_space as *mut PagedSpace, Self::isolate(this));
        CodeStatistics::collect_code_statistics_old_large_object_space(
            (*this).trusted_lo_space as *mut OldLargeObjectSpace,
            Self::isolate(this),
        );
    }

    pub unsafe fn contains(this: *const Self, value: TaggedHeapObject) -> bool {
        if HeapLayout::in_read_only_space(value) {
            return false;
        }
        if HeapLayout::in_writable_shared_space(value) && !Isolate::is_shared_space_isolate(Self::isolate(this)) {
            return false;
        }
        check!(Self::has_been_set_up(this), c"HasBeenSetUp()");
        // Must be somewhere on the heap.
        check!(
            !MemoryAllocator::is_outside_allocated_space(Self::memory_allocator_const(this), value.address()),
            c"!memory_allocator()->IsOutsideAllocatedSpace(value.address())"
        );
        let space = BasePage::owner_identity(MemoryChunk::metadata_with_isolate(
            MemoryChunk::from_heap_object_heap_object(value),
            Self::isolate(this),
        ));
        match space {
            AllocationSpace::NEW_SPACE => ((**((*this).new_space as *const *const NewSpaceVtable)).contains)(
                (*this).new_space,
                rt::same_bytes(value),
            ),
            AllocationSpace::OLD_SPACE => PagedSpaceBase::contains(
                (*this).old_space as *const PagedSpaceBase,
                TaggedObject::from_tagged_impl(value.base),
            ),
            AllocationSpace::CODE_SPACE => PagedSpaceBase::contains(
                (*this).code_space as *const PagedSpaceBase,
                TaggedObject::from_tagged_impl(value.base),
            ),
            AllocationSpace::SHARED_SPACE => PagedSpaceBase::contains(
                (*this).shared_space as *const PagedSpaceBase,
                TaggedObject::from_tagged_impl(value.base),
            ),
            AllocationSpace::TRUSTED_SPACE => PagedSpaceBase::contains(
                (*this).trusted_space as *const PagedSpaceBase,
                TaggedObject::from_tagged_impl(value.base),
            ),
            AllocationSpace::SHARED_TRUSTED_SPACE => PagedSpaceBase::contains(
                (*this).shared_trusted_space as *const PagedSpaceBase,
                TaggedObject::from_tagged_impl(value.base),
            ),
            AllocationSpace::LO_SPACE => LargeObjectSpace::contains((*this).lo_space as *const LargeObjectSpace, value),
            AllocationSpace::CODE_LO_SPACE => {
                LargeObjectSpace::contains((*this).code_lo_space as *const LargeObjectSpace, value)
            }
            AllocationSpace::NEW_LO_SPACE => {
                LargeObjectSpace::contains((*this).new_lo_space as *const LargeObjectSpace, value)
            }
            AllocationSpace::SHARED_LO_SPACE => {
                LargeObjectSpace::contains((*this).shared_lo_space as *const LargeObjectSpace, value)
            }
            AllocationSpace::SHARED_TRUSTED_LO_SPACE => {
                LargeObjectSpace::contains((*this).shared_trusted_lo_space as *const LargeObjectSpace, value)
            }
            AllocationSpace::TRUSTED_LO_SPACE => {
                LargeObjectSpace::contains((*this).trusted_lo_space as *const LargeObjectSpace, value)
            }
            AllocationSpace::RO_SPACE => unreachable!(),
        }
    }

    pub unsafe fn contains_code(this: *const Self, value: TaggedHeapObject) -> bool {
        // TODO(v8:11880): support external code space.
        if MemoryAllocator::is_outside_allocated_space_with_executable(
            Self::memory_allocator_const(this),
            value.address(),
            Executability::EXECUTABLE,
        ) {
            return false;
        }
        Self::has_been_set_up(this)
            && (PagedSpaceBase::contains(
                (*this).code_space as *const PagedSpaceBase,
                TaggedObject::from_tagged_impl(value.base),
            ) || LargeObjectSpace::contains((*this).code_lo_space as *const LargeObjectSpace, value))
    }

    pub unsafe fn shared_heap_contains(this: *const Self, value: TaggedHeapObject) -> bool {
        if !(*this).shared_allocation_space.is_null() {
            if PagedSpaceBase::contains(
                (*this).shared_allocation_space as *const PagedSpaceBase,
                TaggedObject::from_tagged_impl(value.base),
            ) {
                return true;
            }
            if LargeObjectSpace::contains((*this).shared_lo_allocation_space as *const LargeObjectSpace, value) {
                return true;
            }
            if PagedSpaceBase::contains(
                (*this).shared_trusted_allocation_space as *const PagedSpaceBase,
                TaggedObject::from_tagged_impl(value.base),
            ) {
                return true;
            }
            if LargeObjectSpace::contains((*this).shared_trusted_lo_allocation_space as *const LargeObjectSpace, value)
            {
                return true;
            }
        }
        false
    }

    pub unsafe fn must_be_in_shared_old_space(this: *mut Self, value: TaggedHeapObject) -> bool {
        if Isolate::owns_string_tables(Self::isolate(this)) {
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

    pub unsafe fn in_space(this: *const Self, value: TaggedHeapObject, space: AllocationSpace) -> bool {
        if MemoryAllocator::is_outside_allocated_space_with_executable(
            Self::memory_allocator_const(this),
            value.address(),
            if is_any_code_space(space) { Executability::EXECUTABLE } else { Executability::NOT_EXECUTABLE },
        ) {
            return false;
        }
        if !Self::has_been_set_up(this) {
            return false;
        }
        match space {
            AllocationSpace::NEW_SPACE => ((**((*this).new_space as *const *const NewSpaceVtable)).contains)(
                (*this).new_space,
                rt::same_bytes(value),
            ),
            AllocationSpace::OLD_SPACE => PagedSpaceBase::contains(
                (*this).old_space as *const PagedSpaceBase,
                TaggedObject::from_tagged_impl(value.base),
            ),
            AllocationSpace::CODE_SPACE => PagedSpaceBase::contains(
                (*this).code_space as *const PagedSpaceBase,
                TaggedObject::from_tagged_impl(value.base),
            ),
            AllocationSpace::SHARED_SPACE => PagedSpaceBase::contains(
                (*this).shared_space as *const PagedSpaceBase,
                TaggedObject::from_tagged_impl(value.base),
            ),
            AllocationSpace::TRUSTED_SPACE => PagedSpaceBase::contains(
                (*this).trusted_space as *const PagedSpaceBase,
                TaggedObject::from_tagged_impl(value.base),
            ),
            AllocationSpace::SHARED_TRUSTED_SPACE => PagedSpaceBase::contains(
                (*this).shared_trusted_space as *const PagedSpaceBase,
                TaggedObject::from_tagged_impl(value.base),
            ),
            AllocationSpace::LO_SPACE => LargeObjectSpace::contains((*this).lo_space as *const LargeObjectSpace, value),
            AllocationSpace::CODE_LO_SPACE => {
                LargeObjectSpace::contains((*this).code_lo_space as *const LargeObjectSpace, value)
            }
            AllocationSpace::NEW_LO_SPACE => {
                LargeObjectSpace::contains((*this).new_lo_space as *const LargeObjectSpace, value)
            }
            AllocationSpace::SHARED_LO_SPACE => {
                LargeObjectSpace::contains((*this).shared_lo_space as *const LargeObjectSpace, value)
            }
            AllocationSpace::SHARED_TRUSTED_LO_SPACE => {
                LargeObjectSpace::contains((*this).shared_trusted_lo_space as *const LargeObjectSpace, value)
            }
            AllocationSpace::TRUSTED_LO_SPACE => {
                LargeObjectSpace::contains((*this).trusted_lo_space as *const LargeObjectSpace, value)
            }
            AllocationSpace::RO_SPACE => ReadOnlyHeap::contains_heap_object(value),
        }
    }

    pub unsafe fn in_space_slow(this: *const Self, addr: usize, space: AllocationSpace) -> bool {
        if MemoryAllocator::is_outside_allocated_space_with_executable(
            Self::memory_allocator_const(this),
            addr,
            if is_any_code_space(space) { Executability::EXECUTABLE } else { Executability::NOT_EXECUTABLE },
        ) {
            return false;
        }
        if !Self::has_been_set_up(this) {
            return false;
        }
        match space {
            AllocationSpace::NEW_SPACE => {
                ((**((*this).new_space as *const *const NewSpaceVtable)).contains_slow)((*this).new_space, addr)
            }
            AllocationSpace::OLD_SPACE => {
                PagedSpaceBase::contains_slow((*this).old_space as *const PagedSpaceBase, addr)
            }
            AllocationSpace::CODE_SPACE => {
                PagedSpaceBase::contains_slow((*this).code_space as *const PagedSpaceBase, addr)
            }
            AllocationSpace::SHARED_SPACE => {
                PagedSpaceBase::contains_slow((*this).shared_space as *const PagedSpaceBase, addr)
            }
            AllocationSpace::TRUSTED_SPACE => {
                PagedSpaceBase::contains_slow((*this).trusted_space as *const PagedSpaceBase, addr)
            }
            AllocationSpace::SHARED_TRUSTED_SPACE => {
                PagedSpaceBase::contains_slow((*this).shared_trusted_space as *const PagedSpaceBase, addr)
            }
            AllocationSpace::LO_SPACE => {
                LargeObjectSpace::contains_slow((*this).lo_space as *const LargeObjectSpace, addr)
            }
            AllocationSpace::CODE_LO_SPACE => {
                LargeObjectSpace::contains_slow((*this).code_lo_space as *const LargeObjectSpace, addr)
            }
            AllocationSpace::NEW_LO_SPACE => {
                LargeObjectSpace::contains_slow((*this).new_lo_space as *const LargeObjectSpace, addr)
            }
            AllocationSpace::SHARED_LO_SPACE => {
                LargeObjectSpace::contains_slow((*this).shared_lo_space as *const LargeObjectSpace, addr)
            }
            AllocationSpace::SHARED_TRUSTED_LO_SPACE => {
                LargeObjectSpace::contains_slow((*this).shared_trusted_lo_space as *const LargeObjectSpace, addr)
            }
            AllocationSpace::TRUSTED_LO_SPACE => {
                LargeObjectSpace::contains_slow((*this).trusted_lo_space as *const LargeObjectSpace, addr)
            }
            AllocationSpace::RO_SPACE => ReadOnlySpace::contains_slow((*this).read_only_space, addr),
        }
    }

    pub unsafe fn can_reference_heap_object(this: *mut Self, obj: TaggedHeapObject) -> bool {
        let chunk = MemoryChunk::from_heap_object_heap_object(obj);
        // Objects in read-only space are allowed to be used in any isolate.
        if MemoryChunk::in_read_only_space(chunk) {
            return true;
        }
        // `heap()` below is not necessarily `this` as the object may be on a shared
        // page.
        let metadata = MemoryChunk::metadata_with_isolate(chunk, Self::isolate(this));
        let obj_heap = BasePage::heap(metadata);
        let expected_heap: *mut Self = if BasePage::is_writable_shared(metadata) {
            Isolate::heap(Isolate::shared_space_isolate(Self::isolate(this)))
        } else {
            this
        };
        obj_heap == expected_heap
    }

    /// Iterates over weak string tables.
    pub unsafe fn iterate_weak_roots(this: *mut Self, v: *mut RootVisitor, options: EnumSet<SkipRoot>) {
        if !options.contains_2(SkipRoot::Unserializable) {
            // Isolate::topmost_script_having_context_address is treated weakly.
            ((**(v as *const *const RootVisitorVtable)).visit_root_pointer)(
                v,
                Root::WeakRoots as i32,
                std::ptr::null::<i8>(),
                rt::same_bytes(FullObjectSlot::with_object(
                    &raw mut (*Isolate::topmost_script_having_context_address(Self::isolate(this))).base.base,
                )),
            );
            // enqueue_microtask cache: weak so the GC can clear it if the
            // NativeContext becomes unreachable.
            ((**(v as *const *const RootVisitorVtable)).visit_root_pointer)(
                v,
                Root::WeakRoots as i32,
                std::ptr::null::<i8>(),
                rt::same_bytes(FullObjectSlot::with_ptr(Isolate::current_microtask_native_context_address(
                    Self::isolate(this),
                ))),
            );
        }
        if !options.contains_2(SkipRoot::OldGeneration)
            && !options.contains_2(SkipRoot::Unserializable)
            && Isolate::owns_string_tables(Self::isolate(this))
        {
            // Do not visit for the following reasons.
            // - Serialization, since the string table is custom serialized.
            // - If we are skipping old generation, since all internalized strings
            //   are in old space.
            // - If the string table is shared and this is not the shared heap,
            //   since all internalized strings are in the shared heap.
            StringTable::iterate_elements(Isolate::string_table(Self::isolate(this)), v);
        }
        ((**(v as *const *const RootVisitorVtable)).synchronize)(v, SyncTag::StringTable as u32);
        if !options.contains_2(SkipRoot::ExternalStringTable) && !options.contains_2(SkipRoot::Unserializable) {
            // Scavenge collections have special processing for this.
            // Do not visit for serialization, since the external string table will
            // be populated from scratch upon deserialization.
            ExternalStringTable::iterate(&raw mut (*this).external_string_table, v);
        }
        ((**(v as *const *const RootVisitorVtable)).synchronize)(v, SyncTag::ExternalStringsTable as u32);
    }

    /// Iterates over entries in the smi roots list.  Only interesting to the
    /// serializer/deserializer, since GC does not care about smis.
    pub unsafe fn iterate_smi_roots(this: *mut Self, v: *mut RootVisitor) {
        // Acquire execution access since we are going to read stack limit values.
        let _access = rt::scoped(ExecutionAccess::new(Self::isolate(this)));
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointers)(
            v,
            Root::SmiRootList as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(RootsTable::smi_roots_begin(Self::roots_table(this))),
            rt::same_bytes(RootsTable::smi_roots_end(Self::roots_table(this))),
        );
        ((**(v as *const *const RootVisitorVtable)).synchronize)(v, SyncTag::SmiRootList as u32);
    }
}

impl ClearStaleLeftTrimmedPointerVisitor {
    #[inline]
    pub unsafe fn clear_left_trimmed_or_forward(
        this: *mut Self,
        root: Root,
        description: *const i8,
        p: FullObjectSlot,
    ) {
        if !is_heap_object(p.deref()) {
            return;
        }
        if Self::is_left_trimmed(this, p) {
            // Overwrite stale slots with decompressed Smi 0 (the upper 32-bit point
            // into the cage). This ensures we remain in the sandbox for stores like
            // `base + index * 8`. If base would be 0 here, we could write to an address
            // outside the sandbox (address 0 to 32GB). If base is the
            // cage base instead, the store can't escape the 1 TB sandbox.
            p.store(TaggedObject::with_o(V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(
                Smi::zero().base.ptr() as u32,
            )));
        } else {
            ((**((*this).visitor as *const *const RootVisitorVtable)).visit_root_pointer)(
                (*this).visitor,
                root as i32,
                description,
                rt::same_bytes(p),
            );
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
    pub unsafe fn is_left_trimmed(this: *mut Self, p: FullObjectSlot) -> bool {
        let mut current = TaggedHeapObject::new();
        if !try_cast::<TaggedObject, TaggedHeapObject, HeapObject, Object, (), (), (), (), (), (), false>(
            p.deref(),
            &raw mut current,
        ) {
            return false;
        }
        if is_inaccessible(current) {
            return false;
        }
        // Using MapWord instead of `current` directly defends against concurrent
        // Scavenge tasks installing forward pointers on `current`.
        let map_word = HeapObject::map_word(current.arrow(), RELAXED_LOAD);
        if !is_interesting_object_start(map_word) { true } else { false }
    }

    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, visitor: *mut RootVisitor) {
        *(this as *mut RootVisitor) = RootVisitor::new();
        (*this).base.vptr = &raw const CLEAR_STALE_LEFT_TRIMMED_POINTER_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
        (*this).visitor = visitor;
        (*this).cage_base = PtrComprCageBase::from_isolate(Heap::isolate(heap));
    }

    pub unsafe fn visit_root_pointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        Self::clear_left_trimmed_or_forward(this, root, description, p);
    }

    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.base.lt(end.base) {
            Self::clear_left_trimmed_or_forward(this, root, description, p);
            SlotBaseFullObjectSlot::inc_2(&raw mut p.base);
        }
    }

    pub unsafe fn visit_running_code(
        this: *mut Self,
        code_slot: FullObjectSlot,
        istream_or_smi_zero_slot: FullObjectSlot,
    ) {
        // Directly forward to actual visitor here. Code objects and instruction
        // stream will not be left-trimmed.
        ((**((*this).visitor as *const *const RootVisitorVtable)).visit_running_code)(
            (*this).visitor,
            rt::same_bytes(code_slot),
            rt::same_bytes(istream_or_smi_zero_slot),
        );
    }
}

impl Heap {
    // None of these methods iterate over the read-only roots. To do this use
    // ReadOnlyRoots::iterate. Read-only root iteration is not necessary for
    // garbage collection and is usually only performed as part of
    // (de)serialization or heap verification.

    /// Iterates over the strong roots and the weak roots.
    pub unsafe fn iterate_roots(
        this: *mut Self,
        v: *mut RootVisitor,
        options: EnumSet<SkipRoot>,
        roots_mode: IterateRootsMode,
    ) {
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointers)(
            v,
            Root::StrongRootList as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(RootsTable::strong_roots_begin(Self::roots_table(this))),
            rt::same_bytes(RootsTable::strong_roots_end(Self::roots_table(this))),
        );
        ((**(v as *const *const RootVisitorVtable)).synchronize)(v, SyncTag::StrongRootList as u32);
        Bootstrapper::iterate(Isolate::bootstrapper((*this).isolate), v);
        ((**(v as *const *const RootVisitorVtable)).synchronize)(v, SyncTag::Bootstrapper as u32);
        Relocatable::iterate_isolate((*this).isolate, v);
        ((**(v as *const *const RootVisitorVtable)).synchronize)(v, SyncTag::Relocatable as u32);
        Debug::iterate(Isolate::debug((*this).isolate), v);
        ((**(v as *const *const RootVisitorVtable)).synchronize)(v, SyncTag::Debug as u32);
        CompilationCache::iterate(Isolate::compilation_cache((*this).isolate), v);
        ((**(v as *const *const RootVisitorVtable)).synchronize)(v, SyncTag::CompilationCache as u32);
        let first_builtin = TaggedObject::with_o(*Isolate::builtin_table((*this).isolate).add(0));
        // Prior to ReadOnlyPromotion, builtins may be on the mutable heap.
        let skip_iterate_builtins = options.contains_2(SkipRoot::OldGeneration)
            || (Builtins::kCodeObjectsAreInROSpace
                && options.contains_2(SkipRoot::ReadOnlyBuiltins)
                && is_heap_object(first_builtin)
                && HeapLayout::in_read_only_space(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                    first_builtin,
                )));
        if !skip_iterate_builtins {
            Self::iterate_builtins(this, v);
            ((**(v as *const *const RootVisitorVtable)).synchronize)(v, SyncTag::Builtins as u32);
        }
        // Iterate over pointers being held by inactive threads.
        ThreadManager::iterate(Isolate::thread_manager((*this).isolate), v);
        ((**(v as *const *const RootVisitorVtable)).synchronize)(v, SyncTag::ThreadManager as u32);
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
        if !options.contains_2(SkipRoot::Unserializable) {
            if !options.contains_2(SkipRoot::TracedHandles) {
                // Young GCs always skip traced handles and visit them manually.
                TracedHandles::iterate(Isolate::traced_handles((*this).isolate), v);
            }
            if !options.contains_2(SkipRoot::GlobalHandles) {
                // Young GCs always skip global handles and visit them manually.
                if options.contains_2(SkipRoot::Weak) {
                    GlobalHandles::iterate_strong_roots(Isolate::global_handles((*this).isolate), v);
                } else {
                    GlobalHandles::iterate_all_roots(Isolate::global_handles((*this).isolate), v);
                }
            }
            ((**(v as *const *const RootVisitorVtable)).synchronize)(v, SyncTag::GlobalHandles as u32);
            if !options.contains_2(SkipRoot::Stack) {
                rt::local!(left_trim_visitor = ClearStaleLeftTrimmedPointerVisitor::construct(this, v));
                Self::iterate_stack_roots(this, left_trim_visitor as *mut RootVisitor);
                if !options.contains_2(SkipRoot::ConservativeStack) {
                    Self::iterate_conservative_stack_roots(this, v, roots_mode);
                }
                ((**(v as *const *const RootVisitorVtable)).synchronize)(v, SyncTag::StackRoots as u32);
            }
            // Iterate over main thread handles in handle scopes.
            if !options.contains_2(SkipRoot::MainThreadHandles) {
                // Clear main thread handles with stale references to left-trimmed
                // objects. The GC would crash on such stale references.
                rt::local!(left_trim_visitor = ClearStaleLeftTrimmedPointerVisitor::construct(this, v));
                HandleScopeImplementer::iterate(
                    Isolate::handle_scope_implementer((*this).isolate),
                    left_trim_visitor as *mut RootVisitor,
                );
            }
            // Iterate local handles for all local heaps.
            IsolateSafepoint::iterate((*this).safepoint.arrow(), v);
            // Iterates all persistent handles.
            PersistentHandlesList::iterate(Isolate::persistent_handles_list((*this).isolate), v, (*this).isolate);
            ((**(v as *const *const RootVisitorVtable)).synchronize)(v, SyncTag::HandleScope as u32);
            if options.contains_2(SkipRoot::OldGeneration) {
                EternalHandles::iterate_young_roots(Isolate::eternal_handles((*this).isolate), v);
            } else {
                EternalHandles::iterate_all_roots(Isolate::eternal_handles((*this).isolate), v);
            }
            ((**(v as *const *const RootVisitorVtable)).synchronize)(v, SyncTag::EternalHandles as u32);
            // Iterate over pending Microtasks stored in MicrotaskQueues.
            let range = Isolate::microtask_queues((*this).isolate);
            for weak_ptr in
                rt::each(VectorMicrotaskQueue::begin_const(range).__i, VectorMicrotaskQueue::end_const(range).__i)
            {
                if BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::to_bool(weak_ptr) {
                    MicrotaskQueue::iterate_microtasks(
                        BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::arrow(weak_ptr),
                        v,
                    );
                }
            }
            ((**(v as *const *const RootVisitorVtable)).synchronize)(v, SyncTag::MicroTasks as u32);
            // Iterate over other strong roots (currently only identity maps and
            // deoptimization entries).
            let mut current = (*this).strong_roots_head;
            while !current.is_null() {
                ((**(v as *const *const RootVisitorVtable)).visit_root_pointers)(
                    v,
                    Root::StrongRoots as i32,
                    (*current).label,
                    rt::same_bytes((*current).start),
                    rt::same_bytes((*current).end),
                );
                current = (*current).next;
            }
            ((**(v as *const *const RootVisitorVtable)).synchronize)(v, SyncTag::StrongRoots as u32);
            for provider in rt::values(
                <SmallVector<*mut GCRootsProvider, 4>>::begin(&raw mut (*this).global_gc_roots_providers),
                <SmallVector<*mut GCRootsProvider, 4>>::end(&raw mut (*this).global_gc_roots_providers),
            ) {
                ((**(provider as *const *const GCRootsProviderVtable)).iterate)(provider, v);
            }
            ((**(v as *const *const RootVisitorVtable)).synchronize)(v, SyncTag::StrongRoots as u32);
            // Iterate over the startup and shared heap object caches unless
            // serializing or deserializing.
            SerializerDeserializer::iterate_startup_object_cache((*this).isolate, v);
            ((**(v as *const *const RootVisitorVtable)).synchronize)(v, SyncTag::StartupObjectCache as u32);
            // Iterate over shared heap object cache when the isolate owns this data
            // structure. Isolates which own the shared heap object cache are:
            //   * All isolates when not using --shared-string-table.
            //   * Shared space/main isolate with --shared-string-table.
            //
            // Isolates which do not own the shared heap object cache should not iterate
            // it.
            if Isolate::owns_string_tables((*this).isolate) {
                SerializerDeserializer::iterate_shared_heap_object_cache((*this).isolate, v);
                ((**(v as *const *const RootVisitorVtable)).synchronize)(v, SyncTag::SharedHeapObjectCache as u32);
            }
        }
        if !options.contains_2(SkipRoot::Weak) {
            Self::iterate_weak_roots(this, v, options);
        }
    }

    pub unsafe fn iterate_roots_including_clients(this: *mut Self, v: *mut RootVisitor, options: EnumSet<SkipRoot>) {
        Self::iterate_roots(this, v, options, IterateRootsMode::MainIsolate);
        if Isolate::is_shared_space_isolate(Self::isolate(this)) {
            let mut client_root_visitor = ClientRootVisitor::new(v);
            GlobalSafepoint::iterate_client_isolates::<IterateRootsIncludingClientsClosure>(
                Isolate::global_safepoint(Self::isolate(this)),
                IterateRootsIncludingClientsClosure { v: &raw mut client_root_visitor, options },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterateRootsIncludingClientsClosure {
    pub v: *mut ClientRootVisitor,
    pub options: EnumSet<SkipRoot>,
}

impl IterateRootsIncludingClientsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        Heap::iterate_roots(
            Isolate::heap(client),
            (*this).v as *mut RootVisitor,
            (*this).options,
            IterateRootsMode::ClientIsolate,
        );
    }
}

impl Call for IterateRootsIncludingClientsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, client: *mut Isolate) { IterateRootsIncludingClientsClosure::call(this, client) }
}

impl Heap {
    pub unsafe fn iterate_builtins(this: *mut Self, v: *mut RootVisitor) {
        let builtins = Isolate::builtins(Self::isolate(this));
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            let name = Builtins::name(builtin);
            ((**(v as *const *const RootVisitorVtable)).visit_root_pointer)(
                v,
                Root::Builtins as i32,
                name,
                rt::same_bytes(Builtins::builtin_slot(builtins, builtin)),
            );
            inc(&raw mut builtin);
        }
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLastTier0 {
            ((**(v as *const *const RootVisitorVtable)).visit_root_pointer)(
                v,
                Root::Builtins as i32,
                Builtins::name(builtin),
                rt::same_bytes(Builtins::builtin_tier0_slot(builtins, builtin)),
            );
            inc(&raw mut builtin);
        }
        // The entry table doesn't need to be updated since all builtins are embedded.
    }

    pub unsafe fn iterate_stack_roots(this: *mut Self, v: *mut RootVisitor) { Isolate::iterate((*this).isolate, v); }

    pub unsafe fn iterate_conservative_stack_roots(
        this: *mut Self,
        root_visitor: *mut RootVisitor,
        roots_mode: IterateRootsMode,
    ) {
        let stack_scan_mode = Self::conservative_stack_scanning_mode_for_major_gc(this);
        if matches!(stack_scan_mode, StackScanMode::None) || !Self::is_gc_with_stack(this) {
            return;
        }
        // In case of a shared GC, we're interested in the main isolate for CSS.
        let main_isolate: *mut Isolate = if matches!(roots_mode, IterateRootsMode::ClientIsolate) {
            Isolate::shared_space_isolate(Self::isolate(this))
        } else {
            Self::isolate(this)
        };
        let mut stack_visitor = ConservativeStackVisitor::new(main_isolate, root_visitor);
        Self::iterate_conservative_stack_roots_stack_visitor(this, &raw mut stack_visitor.base.base, stack_scan_mode);
    }

    pub unsafe fn iterate_conservative_stack_roots_stack_visitor(
        this: *mut Self,
        stack_visitor: *mut StackVisitor,
        stack_scan_mode: StackScanMode,
    ) {
        if matches!(stack_scan_mode, StackScanMode::Selective) {
            Stack::iterate_pointers_from_address_until_marker(
                Self::stack(this),
                stack_visitor,
                *optional::<*const rt::c_void>::value_mut(&raw mut (*this).selective_stack_scan_start_address),
            );
            return;
        }
        if Self::is_gc_with_main_thread_stack(this) {
            Stack::iterate_pointers_until_marker(Self::stack(this), stack_visitor);
        }
        Stack::iterate_background_stacks(Self::stack(this), stack_visitor);
    }

    pub unsafe fn iterate_roots_for_precise_pinning(this: *mut Self, visitor: *mut RootVisitor) {
        Self::iterate_stack_roots(this, visitor);
        HandleScopeImplementer::iterate(Isolate::handle_scope_implementer(Self::isolate(this)), visitor);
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
        round_up_x_i32(512 * KB, NormalPage::PAGE_SIZE as isize) as usize
    }

    pub unsafe fn default_max_semi_space_size(physical_memory: usize) -> usize {
        if (*V8_FLAGS.p()).minor_ms.to_bool() {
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
        if (*V8_FLAGS.p()).minor_ms.to_bool() {
            // default_max_semi_space_size() = 72MB would give a ratio of 3.55
            return 4;
        }
        // default_max_semi_space_size() = 32MB
        32
    }

    // ===========================================================================
    // Initialization. ===========================================================
    // ===========================================================================

    pub unsafe fn configure_heap(this: *mut Self, constraints: *const ResourceConstraints, cpp_heap: *mut CppHeap) {
        check!(!(*this).configured, c"!configured_");
        (*this).physical_memory = ResourceConstraints::physical_memory_size_in_bytes(constraints);
        // Initialize max_semi_space_size.
        (*this).max_semi_space_size =
            Self::default_max_semi_space_size(ResourceConstraints::physical_memory_size_in_bytes(constraints));
        if ResourceConstraints::max_young_generation_size_in_bytes(constraints) > 0 {
            (*this).max_semi_space_size = Self::semi_space_size_from_young_generation_size(
                ResourceConstraints::max_young_generation_size_in_bytes(constraints),
            );
        }
        if (*V8_FLAGS.p()).max_semi_space_size.to_usize() > 0 {
            (*this).max_semi_space_size = (*V8_FLAGS.p()).max_semi_space_size.to_usize().wrapping_mul(MB as usize);
        } else if (*V8_FLAGS.p()).max_heap_size.to_usize() > 0 {
            let max_heap_size = (*V8_FLAGS.p()).max_heap_size.to_usize().wrapping_mul(MB as usize);
            let mut young_generation_size: usize = 0;
            let mut old_generation_size: usize = 0;
            if (*V8_FLAGS.p()).max_old_space_size.to_usize() > 0 {
                old_generation_size = (*V8_FLAGS.p()).max_old_space_size.to_usize().wrapping_mul(MB as usize);
                young_generation_size = if max_heap_size > old_generation_size {
                    max_heap_size.wrapping_sub(old_generation_size)
                } else {
                    0
                };
            } else {
                Self::generation_sizes_from_heap_size(
                    ResourceConstraints::physical_memory_size_in_bytes(constraints),
                    max_heap_size,
                    &raw mut young_generation_size,
                    &raw mut old_generation_size,
                );
            }
            (*this).max_semi_space_size = Self::semi_space_size_from_young_generation_size(young_generation_size);
        }
        if (*V8_FLAGS.p()).stress_compaction.to_bool() {
            // This will cause more frequent GCs when stressing.
            (*this).max_semi_space_size = MB as usize;
        }
        if !(*V8_FLAGS.p()).minor_ms.to_bool() {
            // TODO(dinfuehr): Rounding to a power of 2 is technically no longer
            // needed but yields best performance on Pixel2.
            (*this).max_semi_space_size = bit_ceil::<usize>((*this).max_semi_space_size);
        }
        (*this).max_semi_space_size =
            *max::<usize>(&raw const (*this).max_semi_space_size, &Self::default_min_semi_space_size());
        (*this).max_semi_space_size = round_down_262144((*this).max_semi_space_size);
        // Check that the semi space size doesn't exceed the max possible size of
        // the heap. In Scavenger, 2 semi space are needed so semi space should not
        // exceed half the max heap size.
        let max_possible_semi_space_size =
            MAX_POSSIBLE_HEAP_SIZE / if (*V8_FLAGS.p()).minor_ms.to_bool() { 1i32 } else { 2i32 } as usize;
        (*this).max_semi_space_size = (*this).max_semi_space_size.min(max_possible_semi_space_size);
        if !((*V8_FLAGS.p()).max_heap_size.to_usize() == 0
            || (*V8_FLAGS.p()).max_semi_space_size.to_usize() == 0
            || (*V8_FLAGS.p()).max_old_space_size.to_usize() == 0)
        {
            fatal_no_security_impact(
                c"v8_flags.max_heap_size == 0 || v8_flags.max_semi_space_size == 0 || v8_flags.max_old_space_size == 0"
                    .as_ptr(),
                rt::va!(),
            );
        }
        // Initialize min_semispace_size.
        (*this).min_semi_space_size = Self::default_min_semi_space_size();
        if !(*V8_FLAGS.p()).optimize_for_size.to_bool() {
            // Start with at least 1*MB semi-space on machines with a lot of memory.
            (*this).min_semi_space_size = (*this).min_semi_space_size.max((1 * MB) as usize);
        }
        if (*V8_FLAGS.p()).min_semi_space_size.to_usize() > 0 {
            (*this).min_semi_space_size = (*V8_FLAGS.p()).min_semi_space_size.to_usize().wrapping_mul(MB as usize);
        }
        (*this).min_semi_space_size = (*this).min_semi_space_size.min((*this).max_semi_space_size);
        (*this).min_semi_space_size = round_down_262144((*this).min_semi_space_size);
        // Initialize initial_semispace_size.
        (*this).initial_semispace_size = (*this).min_semi_space_size;
        if ResourceConstraints::initial_young_generation_size_in_bytes(constraints) > 0 {
            (*this).initial_semispace_size = Self::semi_space_size_from_young_generation_size(
                ResourceConstraints::initial_young_generation_size_in_bytes(constraints),
            );
        }
        if (*V8_FLAGS.p()).initial_heap_size.to_usize() > 0 {
            let mut young_generation: usize = 0;
            let mut old_generation: usize = 0;
            Self::generation_sizes_from_heap_size(
                ResourceConstraints::physical_memory_size_in_bytes(constraints),
                (*V8_FLAGS.p()).initial_heap_size.to_usize().wrapping_mul(MB as usize),
                &raw mut young_generation,
                &raw mut old_generation,
            );
            (*this).initial_semispace_size = Self::semi_space_size_from_young_generation_size(young_generation);
        }
        (*this).initial_semispace_size = (*this).initial_semispace_size.min((*this).max_semi_space_size);
        (*this).initial_semispace_size = (*this).initial_semispace_size.max((*this).min_semi_space_size);
        (*this).initial_semispace_size = round_down_262144((*this).initial_semispace_size);
        if (*V8_FLAGS.p()).lazy_new_space_shrinking.to_bool() {
            (*this).initial_semispace_size = (*this).max_semi_space_size;
        }
        // Initialize max_old_generation_size and max_global_memory.
        let mut max_old_generation_size: usize = 700 * (SYSTEM_POINTER_SIZE / 4) as usize * MB as usize;
        if ResourceConstraints::max_old_generation_size_in_bytes(constraints) > 0 {
            max_old_generation_size = ResourceConstraints::max_old_generation_size_in_bytes(constraints);
        }
        if (*V8_FLAGS.p()).max_old_space_size.to_usize() > 0 {
            max_old_generation_size = (*V8_FLAGS.p()).max_old_space_size.to_usize().wrapping_mul(MB as usize);
        } else if (*V8_FLAGS.p()).max_heap_size.to_usize() > 0 {
            let max_heap_size = (*V8_FLAGS.p()).max_heap_size.to_usize().wrapping_mul(MB as usize);
            let mut young_generation_size =
                Self::young_generation_size_from_semi_space_size((*this).max_semi_space_size);
            max_old_generation_size = if max_heap_size > young_generation_size {
                max_heap_size.wrapping_sub(young_generation_size)
            } else {
                0
            };
        }
        max_old_generation_size = *clamp::<usize>(
            &raw const max_old_generation_size,
            &Self::min_old_generation_size(),
            ALLOCATOR_LIMIT_ON_MAX_OLD_GENERATION_SIZE_STATIC.p(),
        );
        max_old_generation_size = round_down_262144(max_old_generation_size);
        // Initialize initial_old_space_size.
        let mut initial_old_generation_size = ConfigureHeapClosure::call(&ConfigureHeapClosure { this_: this });
        if initial_old_generation_size.base.base.base.base.base.has_value() {
            (*this).initial_size_overwritten = true;
        } else if (*V8_FLAGS.p()).preconfigured_old_space_size.to_usize() > 0 {
            (*this).initial_size_overwritten = true;
            initial_old_generation_size = optional::<usize>::from_v(
                (*V8_FLAGS.p()).preconfigured_old_space_size.to_usize().wrapping_mul(MB as usize),
            );
            (*this).preconfigured_old_generation_size = true;
        } else {
            initial_old_generation_size = optional::<usize>::from_v(Self::default_initial_old_generation_size(
                ResourceConstraints::physical_memory_size_in_bytes(constraints),
            ));
            if ResourceConstraints::initial_old_generation_size_in_bytes(constraints) > 0 {
                initial_old_generation_size =
                    optional::<usize>::from_v(ResourceConstraints::initial_old_generation_size_in_bytes(constraints));
            }
        }
        initial_old_generation_size = optional::<usize>::from_v_2(
            (*optional::<usize>::deref_mut(&raw mut initial_old_generation_size)).min(max_old_generation_size / 2),
        );
        initial_old_generation_size = optional::<usize>::from_v(round_down_262144(*optional::<usize>::deref_mut(
            &raw mut initial_old_generation_size,
        )));
        let p = rt::operator_new(size_of::<HeapLimits>()) as *mut HeapLimits;
        HeapLimits::construct(
            p,
            this,
            constraints,
            max_old_generation_size,
            *optional::<usize>::deref_mut(&raw mut initial_old_generation_size),
        );
        UniquePtrHeapLimits::reset_ptr(&raw mut (*this).limits, p);
        if (*this).initial_size_overwritten && !(*this).preconfigured_old_generation_size {
            // If the embedder pre-configures the initial old generation size,
            // then allow V8 to skip full GCs below that threshold.
            HeapLimits::set_minimum_sizes(
                Self::limits(this),
                *optional::<usize>::deref_mut(&raw mut initial_old_generation_size),
                ResourceConstraints::physical_memory_size_in_bytes(constraints),
            );
        }
        // We rely on being able to allocate new arrays in paged spaces.
        (*this).code_range_size = ResourceConstraints::code_range_size_in_bytes(constraints);
        UniquePtrHeapProfiler::assign_move::<(), ()>(
            &raw mut (*this).heap_profiler,
            &mut rt::scoped(make_unique_4::<Self, HeapProfiler>(this)).0,
        );
        Self::attach_cpp_heap(this, cpp_heap);
        UniquePtrCppHeap_2::reset_cpp_heap(&raw mut (*this).owning_cpp_heap, cpp_heap::CppHeap::from(cpp_heap));
        let mut stack_start_marker = HeapBase::stack_start_marker(cpp_heap::CppHeap::from(cpp_heap) as *mut HeapBase);
        if stack_start_marker.to_bool() {
            (*this).stack_start_marker =
                (*optional::<StackStartMarker>::arrow_mut_2(&raw mut stack_start_marker)).stack_start();
        }
        Self::set_stack_start(this);
        (*this).configured = true;
    }
}

pub const MAX_POSSIBLE_HEAP_SIZE: usize = PTR_COMPR_CAGE_RESERVATION_SIZE;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConfigureHeapClosure {
    pub this_: *mut Heap,
}

impl ConfigureHeapClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> optional<usize> {
        if (*V8_FLAGS.p()).initial_old_space_size.to_usize() > 0 {
            return optional::from_v((*V8_FLAGS.p()).initial_old_space_size.to_usize().wrapping_mul(MB as usize));
        }
        if (*V8_FLAGS.p()).initial_heap_size.to_usize() > 0 {
            let initial_heap_size = (*V8_FLAGS.p()).initial_heap_size.to_usize().wrapping_mul(MB as usize);
            let young_generation_size =
                Heap::young_generation_size_from_semi_space_size((*(*this).this_).initial_semispace_size);
            return optional::from_v(if initial_heap_size > young_generation_size {
                initial_heap_size.wrapping_sub(young_generation_size)
            } else {
                0
            });
        }
        optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
    }
}

impl Heap {
    pub unsafe fn add_to_ring_buffer(this: *mut Self, string: *const i8) {
        let first_part: usize =
            rt::strlen(string).min((Self::TRACE_RING_BUFFER_SIZE as usize).wrapping_sub((*this).ring_buffer_end));
        rt::memcpy(
            (&raw mut (*this).trace_ring_buffer as *mut i8).add((*this).ring_buffer_end) as *mut rt::c_void,
            string as *const rt::c_void,
            first_part,
        );
        (*this).ring_buffer_end = (*this).ring_buffer_end.wrapping_add(first_part);
        if first_part < rt::strlen(string) {
            (*this).ring_buffer_full = true;
            let second_part: usize = rt::strlen(string).wrapping_sub(first_part);
            rt::memcpy(
                &raw mut (*this).trace_ring_buffer as *mut rt::c_void,
                string.add(first_part) as *const rt::c_void,
                second_part,
            );
            (*this).ring_buffer_end = second_part;
        }
    }

    pub unsafe fn get_from_ring_buffer(this: *mut Self, buffer: *mut i8) {
        let mut copied: usize = 0;
        if (*this).ring_buffer_full {
            copied = (Self::TRACE_RING_BUFFER_SIZE as usize).wrapping_sub((*this).ring_buffer_end);
            rt::memcpy(
                buffer as *mut rt::c_void,
                (&raw mut (*this).trace_ring_buffer as *mut i8).add((*this).ring_buffer_end) as *const rt::c_void,
                copied,
            );
        }
        rt::memcpy(
            buffer.add(copied) as *mut rt::c_void,
            &raw mut (*this).trace_ring_buffer as *const rt::c_void,
            (*this).ring_buffer_end,
        );
    }

    pub unsafe fn configure_heap_default(this: *mut Self) {
        let constraints = ResourceConstraints::new();
        let cpp_heap = UniquePtrCppHeap::release(
            &mut rt::scoped(CppHeap::create(
                V8::get_current_platform(),
                &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(VectorCustomSpaceBase::new()).0)).0,
            ))
            .0,
        );
        Self::configure_heap(this, &raw const constraints, cpp_heap);
    }
}

pub unsafe fn record_stats_for_cage(cage: *mut VirtualMemoryCage, stats: *mut CageStats) {
    (*stats).start = StrongAlias::<HexAddressTag, usize>::from_move(VirtualMemoryCage::base(cage));
    (*stats).size = StrongAlias::<ByteSizeTag, usize>::from_move(VirtualMemoryCage::size(cage));
    let allocator_stats = BoundedPageAllocator::record_stats(VirtualMemoryCage::page_allocator(cage));
    (*stats).free_size = StrongAlias::<ByteSizeTag, usize>::new(allocator_stats.free_size);
    (*stats).largest_free_region = StrongAlias::<ByteSizeTag, usize>::new(allocator_stats.largest_free_region);
    (*stats).last_allocation_status = allocator_stats.allocation_status;
}

impl Heap {
    pub unsafe fn record_stats(this: *mut Self, stats: *mut HeapStats) {
        (*stats).start_marker = HeapStats::START_MARKER as isize;
        (*stats).end_marker = HeapStats::END_MARKER as isize;
        (*stats).ro_space_size =
            StrongAlias::<ByteSizeTag, usize>::from_move(ReadOnlySpace::size((*this).read_only_space));
        (*stats).ro_space_capacity =
            StrongAlias::<ByteSizeTag, usize>::from_move(ReadOnlySpace::capacity((*this).read_only_space));
        (*stats).new_space_size = StrongAlias::<ByteSizeTag, usize>::from_move(Self::new_space_size(this));
        (*stats).new_space_capacity = StrongAlias::<ByteSizeTag, usize>::from_move(Self::new_space_capacity(this));
        (*stats).old_space_size =
            StrongAlias::<ByteSizeTag, usize>::from_move(Space::size_of_objects((*this).old_space as *const Space));
        (*stats).old_space_capacity = StrongAlias::<ByteSizeTag, usize>::from_move(PagedSpaceBase::capacity(
            (*this).old_space as *const PagedSpaceBase,
        ));
        (*stats).code_space_size =
            StrongAlias::<ByteSizeTag, usize>::from_move(Space::size_of_objects((*this).code_space as *const Space));
        (*stats).code_space_capacity = StrongAlias::<ByteSizeTag, usize>::from_move(PagedSpaceBase::capacity(
            (*this).code_space as *const PagedSpaceBase,
        ));
        (*stats).map_space_size = StrongAlias::<ByteSizeTag, usize>::from_move(0);
        (*stats).map_space_capacity = StrongAlias::<ByteSizeTag, usize>::from_move(0);
        (*stats).lo_space_size = StrongAlias::<ByteSizeTag, usize>::from_move(LargeObjectSpace::size(
            (*this).lo_space as *const LargeObjectSpace,
        ));
        (*stats).code_lo_space_size = StrongAlias::<ByteSizeTag, usize>::from_move(LargeObjectSpace::size(
            (*this).code_lo_space as *const LargeObjectSpace,
        ));
        GlobalHandles::record_stats(Isolate::global_handles((*this).isolate), stats);
        let memory_allocator_size = MemoryAllocator::size(Self::memory_allocator(this));
        (*stats).memory_allocator_size = StrongAlias::<ByteSizeTag, usize>::new(memory_allocator_size);
        (*stats).memory_allocator_capacity = StrongAlias::<ByteSizeTag, usize>::from_move(
            memory_allocator_size.wrapping_add(MemoryAllocator::available(Self::memory_allocator(this))),
        );
        (*stats).isolate_count = IsolateGroup::get_isolate_count(Isolate::isolate_group((*this).isolate));
        (*stats).native_context_count = Self::number_of_native_contexts(this);
        (*stats).last_os_error = OS::get_last_error() as usize;
        let allocator_memory = AccountingAllocator::get_current_memory_usage(Isolate::allocator((*this).isolate))
            .wrapping_add(StringTable::get_current_memory_usage(Isolate::string_table((*this).isolate)));
        (*stats).malloced_memory = StrongAlias::<ByteSizeTag, usize>::new(allocator_memory);
        (*stats).is_main_isolate =
            IsolateGroup::main_isolate(Isolate::isolate_group((*this).isolate)) == (*this).isolate;
        record_stats_for_cage(
            IsolateGroup::get_ptr_compr_cage(Isolate::isolate_group((*this).isolate)),
            &raw mut (*stats).main_cage,
        );
        record_stats_for_cage(
            IsolateGroup::get_trusted_ptr_compr_cage(Isolate::isolate_group((*this).isolate)),
            &raw mut (*stats).trusted_cage,
        );
        let code_cage = IsolateGroup::get_code_range(Isolate::isolate_group((*this).isolate));
        if !code_cage.is_null() {
            record_stats_for_cage(code_cage as *mut VirtualMemoryCage, &raw mut (*stats).code_cage);
        }
        (*stats).malloced_memory = StrongAlias::<ByteSizeTag, usize>::from_move(
            (*StrongAlias::<ByteSizeTag, usize>::value(&raw mut (*stats).malloced_memory))
                .wrapping_add(AccountingAllocator::get_current_memory_usage(WasmEngine::allocator(get_wasm_engine()))),
        );
        (*stats).malloced_peak_memory = StrongAlias::<ByteSizeTag, usize>::from_move(
            AccountingAllocator::get_max_memory_usage(Isolate::allocator((*this).isolate)),
        );
        Self::get_from_ring_buffer(this, &raw mut (*stats).last_few_messages as *mut i8);
    }

    pub unsafe fn old_generation_size_of_objects(this: *const Self) -> usize {
        let mut total: usize = 0;
        if FlagValues::STICKY_MARK_BITS.to_bool() {
            total = total.wrapping_add(StickySpace::old_objects_size(Self::sticky_space(this)));
        } else {
            total = total.wrapping_add({
                let object = Self::old_space(this) as *const Space;
                Space::size_of_objects(object)
            });
        }
        total = total.wrapping_add({
            let object = Self::lo_space(this) as *const LargeObjectSpace;
            LargeObjectSpace::size_of_objects(object)
        });
        total = total.wrapping_add(Space::size_of_objects(Self::code_space(this) as *const Space));
        total = total.wrapping_add({
            let object = Self::code_lo_space(this) as *const LargeObjectSpace;
            LargeObjectSpace::size_of_objects(object)
        });
        if !Self::shared_space(this).is_null() {
            total = total.wrapping_add(Space::size_of_objects(Self::shared_space(this) as *const Space));
        }
        if !Self::shared_lo_space(this).is_null() {
            total = total.wrapping_add({
                let object = Self::shared_lo_space(this) as *const LargeObjectSpace;
                LargeObjectSpace::size_of_objects(object)
            });
        }
        total = total.wrapping_add(Space::size_of_objects(Self::trusted_space(this) as *const Space));
        total = total.wrapping_add({
            let object = Self::trusted_lo_space(this) as *const LargeObjectSpace;
            LargeObjectSpace::size_of_objects(object)
        });
        total
    }

    pub unsafe fn report_stats_as_crash_keys(this: *mut Self, heap_stats: *const HeapStats) {
        if !Isolate::has_crash_key_string_callbacks(Self::isolate(this)) {
            return;
        }
        let isolate = Self::isolate(this);
        let mut add_crash_key = OverloadReportStatsAsCrashKeysClosure::new(
            HeapReportStatsAsCrashKeysClosure { isolate },
            HeapReportStatsAsCrashKeysClosure_2 { isolate },
            HeapReportStatsAsCrashKeysClosure_3 { isolate },
            HeapReportStatsAsCrashKeysClosure_4 { isolate },
            HeapReportStatsAsCrashKeysClosure_5 { isolate },
            HeapReportStatsAsCrashKeysClosure_6 { isolate },
            HeapReportStatsAsCrashKeysClosure_7 { _empty: 0 },
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_33, HeapReportStatsAsCrashKeysClosure_15>::new(
            HeapReportStatsAsCrashKeysClosure_33 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_15 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_15::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).ro_space_size,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_54, HeapReportStatsAsCrashKeysClosure_61>::new(
            HeapReportStatsAsCrashKeysClosure_54 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_61 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_61::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).ro_space_capacity,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_36, HeapReportStatsAsCrashKeysClosure_58>::new(
            HeapReportStatsAsCrashKeysClosure_36 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_58 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_58::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).new_space_size,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_40, HeapReportStatsAsCrashKeysClosure_14>::new(
            HeapReportStatsAsCrashKeysClosure_40 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_14 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_14::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).new_space_capacity,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_35, HeapReportStatsAsCrashKeysClosure_29>::new(
            HeapReportStatsAsCrashKeysClosure_35 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_29 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_29::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).old_space_size,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_21, HeapReportStatsAsCrashKeysClosure_53>::new(
            HeapReportStatsAsCrashKeysClosure_21 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_53 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_53::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).old_space_capacity,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_25, HeapReportStatsAsCrashKeysClosure_34>::new(
            HeapReportStatsAsCrashKeysClosure_25 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_34 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_34::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).code_space_size,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_10, HeapReportStatsAsCrashKeysClosure_55>::new(
            HeapReportStatsAsCrashKeysClosure_10 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_55 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_55::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).code_space_capacity,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_12, HeapReportStatsAsCrashKeysClosure_60>::new(
            HeapReportStatsAsCrashKeysClosure_12 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_60 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_60::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).map_space_size,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_22, HeapReportStatsAsCrashKeysClosure_63>::new(
            HeapReportStatsAsCrashKeysClosure_22 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_63 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_63::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).map_space_capacity,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_16, HeapReportStatsAsCrashKeysClosure_44>::new(
            HeapReportStatsAsCrashKeysClosure_16 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_44 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_44::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).lo_space_size,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_45, HeapReportStatsAsCrashKeysClosure_31>::new(
            HeapReportStatsAsCrashKeysClosure_45 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_31 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_31::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).code_lo_space_size,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_42, HeapReportStatsAsCrashKeysClosure_28>::new(
            HeapReportStatsAsCrashKeysClosure_42 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_28 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_28::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).global_handle_count,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_20, HeapReportStatsAsCrashKeysClosure_8>::new(
            HeapReportStatsAsCrashKeysClosure_20 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_8 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_8::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).weak_global_handle_count,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_37, HeapReportStatsAsCrashKeysClosure_49>::new(
            HeapReportStatsAsCrashKeysClosure_37 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_49 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_49::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).pending_global_handle_count,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_41, HeapReportStatsAsCrashKeysClosure_27>::new(
            HeapReportStatsAsCrashKeysClosure_41 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_27 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_27::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).near_death_global_handle_count,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_50, HeapReportStatsAsCrashKeysClosure_39>::new(
            HeapReportStatsAsCrashKeysClosure_50 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_39 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_39::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).free_global_handle_count,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_51, HeapReportStatsAsCrashKeysClosure_59>::new(
            HeapReportStatsAsCrashKeysClosure_51 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_59 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_59::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).memory_allocator_size,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_52, HeapReportStatsAsCrashKeysClosure_26>::new(
            HeapReportStatsAsCrashKeysClosure_52 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_26 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_26::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).memory_allocator_capacity,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_48, HeapReportStatsAsCrashKeysClosure_24>::new(
            HeapReportStatsAsCrashKeysClosure_48 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_24 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_24::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).malloced_memory,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_13, HeapReportStatsAsCrashKeysClosure_46>::new(
            HeapReportStatsAsCrashKeysClosure_13 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_46 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_46::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).malloced_peak_memory,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_56, HeapReportStatsAsCrashKeysClosure_47>::new(
            HeapReportStatsAsCrashKeysClosure_56 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_47 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_47::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).isolate_count,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_64, HeapReportStatsAsCrashKeysClosure_19>::new(
            HeapReportStatsAsCrashKeysClosure_64 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_19 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_19::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).native_context_count,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_11, HeapReportStatsAsCrashKeysClosure_17>::new(
            HeapReportStatsAsCrashKeysClosure_11 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_17 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_17::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).last_os_error,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_62, HeapReportStatsAsCrashKeysClosure_18>::new(
            HeapReportStatsAsCrashKeysClosure_62 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_18 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_18::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).is_main_isolate,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_30, HeapReportStatsAsCrashKeysClosure_23>::new(
            HeapReportStatsAsCrashKeysClosure_30 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_23 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_30::call(&raw const visitor.base_closure, &raw const (*heap_stats).main_cage);
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_65, HeapReportStatsAsCrashKeysClosure_32>::new(
            HeapReportStatsAsCrashKeysClosure_65 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_32 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_65::call(
            &raw const visitor.base_closure,
            &raw const (*heap_stats).trusted_cage,
        );
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_43, HeapReportStatsAsCrashKeysClosure_9>::new(
            HeapReportStatsAsCrashKeysClosure_43 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_9 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_43::call(&raw const visitor.base_closure, &raw const (*heap_stats).code_cage);
        let visitor = Overload_2::<HeapReportStatsAsCrashKeysClosure_38, HeapReportStatsAsCrashKeysClosure_57>::new(
            HeapReportStatsAsCrashKeysClosure_38 { add_crash_key: &raw mut add_crash_key },
            HeapReportStatsAsCrashKeysClosure_57 { add_crash_key: &raw mut add_crash_key },
        );
        HeapReportStatsAsCrashKeysClosure_57::call(
            &raw const visitor.base_closure_,
            &raw const (*heap_stats).last_few_messages,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure {
    pub isolate: *mut Isolate,
}

impl HeapReportStatsAsCrashKeysClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, name: *const i8, value: *const StrongAlias<ByteSizeTag, usize>) {
        let buffer_size: usize = 32;
        rt::local!(buffer, [i8; 32]);
        let bytes = *StrongAlias::<ByteSizeTag, usize>::value_const(value);
        let len: usize = if bytes >= MB as usize {
            rt::snprintf(buffer as *mut i8, buffer_size, c"%.2fMB".as_ptr(), rt::va!(bytes as f64 / MB as f64)) as usize
        } else if bytes >= KB as usize {
            rt::snprintf(buffer as *mut i8, buffer_size, c"%.2fKB".as_ptr(), rt::va!(bytes as f64 / KB as f64)) as usize
        } else {
            rt::snprintf(buffer as *mut i8, buffer_size, c"%zuB".as_ptr(), rt::va!(bytes)) as usize
        };
        Isolate::add_crash_key_string(
            (*this).isolate,
            name,
            CrashKeySize::Size32,
            basic_string_view::<i8, CharTraitsI8>::with_s(buffer as *const i8, len),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_2 {
    pub isolate: *mut Isolate,
}

impl HeapReportStatsAsCrashKeysClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, name: *const i8, value: usize) {
        let buffer_size: usize = 32;
        rt::local!(buffer, [i8; 32]);
        let len = rt::snprintf(buffer as *mut i8, buffer_size, c"%zu".as_ptr(), rt::va!(value)) as usize;
        Isolate::add_crash_key_string(
            (*this).isolate,
            name,
            CrashKeySize::Size32,
            basic_string_view::<i8, CharTraitsI8>::with_s(buffer as *const i8, len),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_3 {
    pub isolate: *mut Isolate,
}

impl HeapReportStatsAsCrashKeysClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, name: *const i8, value: *const StrongAlias<HexAddressTag, usize>) {
        let buffer_size: usize = 32;
        rt::local!(buffer, [i8; 32]);
        let len = rt::snprintf(
            buffer as *mut i8,
            buffer_size,
            c"0x%zx".as_ptr(),
            rt::va!(*StrongAlias::<HexAddressTag, usize>::deref_const(value)),
        ) as usize;
        Isolate::add_crash_key_string(
            (*this).isolate,
            name,
            CrashKeySize::Size32,
            basic_string_view::<i8, CharTraitsI8>::with_s(buffer as *const i8, len),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_4 {
    pub isolate: *mut Isolate,
}

impl HeapReportStatsAsCrashKeysClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, name: *const i8, value: *const [i8; 513]) {
        let value_view =
            basic_string_view::<i8, CharTraitsI8>::with_s(value as *const i8, rt::strlen(value as *const i8));
        Isolate::add_crash_key_string((*this).isolate, name, CrashKeySize::Size1024, value_view);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_5 {
    pub isolate: *mut Isolate,
}

impl HeapReportStatsAsCrashKeysClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self, name: *const i8, value: bool) {
        Isolate::add_crash_key_string(
            (*this).isolate,
            name,
            CrashKeySize::Size32,
            if value {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"true".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"false".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                }
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_6 {
    pub isolate: *mut Isolate,
}

impl HeapReportStatsAsCrashKeysClosure_6 {
    #[inline]
    pub unsafe fn call(this: *const Self, name: *const i8, value: BoundedPageAllocatorAllocationStatus) {
        Isolate::add_crash_key_string(
            (*this).isolate,
            name,
            CrashKeySize::Size64,
            basic_string_view::<i8, CharTraitsI8>::from_s(bounded_page_allocator::to_string(value)),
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
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_9 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_10 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_11 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_12 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_13 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_14 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_15 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_16 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_17 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_18 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_19 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_20 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_21 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_22 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_23 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_24 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_25 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_26 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_27 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_28 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_29 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_30 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_31 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_32 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_33 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_34 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_35 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_36 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_37 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_38 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_39 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_40 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_41 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_42 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_43 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_44 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_45 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_46 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_47 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_48 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_49 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_50 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_51 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_52 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_53 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_54 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_55 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_56 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_57 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_58 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_59 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_60 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_61 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_62 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_63 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_64 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapReportStatsAsCrashKeysClosure_65 {
    pub add_crash_key: *mut OverloadReportStatsAsCrashKeysClosure,
}

impl HeapReportStatsAsCrashKeysClosure_30 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const CageStats) {
        HeapReportStatsAsCrashKeysClosure_3::call(
            &raw const (*(*this).add_crash_key).base_closure__,
            array::<i8, 23>::data_const(CRASH_KEY_MAIN_CAGE_START.p()),
            &raw const (*value).start,
        );
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 22>::data_const(CRASH_KEY_MAIN_CAGE_SIZE.p()),
            &raw const (*value).size,
        );
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 27>::data_const(CRASH_KEY_MAIN_CAGE_FREE_SIZE.p()),
            &raw const (*value).free_size,
        );
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 37>::data_const(CRASH_KEY_MAIN_CAGE_LARGEST_FREE_REGION.p()),
            &raw const (*value).largest_free_region,
        );
        HeapReportStatsAsCrashKeysClosure_6::call(
            &raw const (*(*this).add_crash_key).base_closure_____,
            array::<i8, 35>::data_const(CRASH_KEY_MAIN_CAGE_LAST_ALLOC_STATUS.p()),
            (*value).last_allocation_status,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_43 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const CageStats) {
        HeapReportStatsAsCrashKeysClosure_3::call(
            &raw const (*(*this).add_crash_key).base_closure__,
            array::<i8, 23>::data_const(CRASH_KEY_CODE_CAGE_START.p()),
            &raw const (*value).start,
        );
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 22>::data_const(CRASH_KEY_CODE_CAGE_SIZE.p()),
            &raw const (*value).size,
        );
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 27>::data_const(CRASH_KEY_CODE_CAGE_FREE_SIZE.p()),
            &raw const (*value).free_size,
        );
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 37>::data_const(CRASH_KEY_CODE_CAGE_LARGEST_FREE_REGION.p()),
            &raw const (*value).largest_free_region,
        );
        HeapReportStatsAsCrashKeysClosure_6::call(
            &raw const (*(*this).add_crash_key).base_closure_____,
            array::<i8, 35>::data_const(CRASH_KEY_CODE_CAGE_LAST_ALLOC_STATUS.p()),
            (*value).last_allocation_status,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_65 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const CageStats) {
        HeapReportStatsAsCrashKeysClosure_3::call(
            &raw const (*(*this).add_crash_key).base_closure__,
            array::<i8, 26>::data_const(CRASH_KEY_TRUSTED_CAGE_START.p()),
            &raw const (*value).start,
        );
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 25>::data_const(CRASH_KEY_TRUSTED_CAGE_SIZE.p()),
            &raw const (*value).size,
        );
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 30>::data_const(CRASH_KEY_TRUSTED_CAGE_FREE_SIZE.p()),
            &raw const (*value).free_size,
        );
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 40>::data_const(CRASH_KEY_TRUSTED_CAGE_LARGEST_FREE_REGION.p()),
            &raw const (*value).largest_free_region,
        );
        HeapReportStatsAsCrashKeysClosure_6::call(
            &raw const (*(*this).add_crash_key).base_closure_____,
            array::<i8, 38>::data_const(CRASH_KEY_TRUSTED_CAGE_LAST_ALLOC_STATUS.p()),
            (*value).last_allocation_status,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_18 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const bool) {
        HeapReportStatsAsCrashKeysClosure_5::call(
            &raw const (*(*this).add_crash_key).base_closure____,
            array::<i8, 23>::data_const(CRASH_KEY_IS_MAIN_ISOLATE.p()),
            *value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_57 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const [i8; 513]) {
        HeapReportStatsAsCrashKeysClosure_4::call(
            &raw const (*(*this).add_crash_key).base_closure___,
            array::<i8, 25>::data_const(CRASH_KEY_LAST_FEW_MESSAGES.p()),
            value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_8 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const usize) {
        HeapReportStatsAsCrashKeysClosure_2::call(
            &raw const (*(*this).add_crash_key).base_closure_,
            array::<i8, 32>::data_const(CRASH_KEY_WEAK_GLOBAL_HANDLE_COUNT.p()),
            *value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_17 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const usize) {
        HeapReportStatsAsCrashKeysClosure_2::call(
            &raw const (*(*this).add_crash_key).base_closure_,
            array::<i8, 21>::data_const(CRASH_KEY_LAST_OS_ERROR.p()),
            *value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_19 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const usize) {
        HeapReportStatsAsCrashKeysClosure_2::call(
            &raw const (*(*this).add_crash_key).base_closure_,
            array::<i8, 28>::data_const(CRASH_KEY_NATIVE_CONTEXT_COUNT.p()),
            *value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_27 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const usize) {
        HeapReportStatsAsCrashKeysClosure_2::call(
            &raw const (*(*this).add_crash_key).base_closure_,
            array::<i8, 38>::data_const(CRASH_KEY_NEAR_DEATH_GLOBAL_HANDLE_COUNT.p()),
            *value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_28 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const usize) {
        HeapReportStatsAsCrashKeysClosure_2::call(
            &raw const (*(*this).add_crash_key).base_closure_,
            array::<i8, 27>::data_const(CRASH_KEY_GLOBAL_HANDLE_COUNT.p()),
            *value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_39 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const usize) {
        HeapReportStatsAsCrashKeysClosure_2::call(
            &raw const (*(*this).add_crash_key).base_closure_,
            array::<i8, 32>::data_const(CRASH_KEY_FREE_GLOBAL_HANDLE_COUNT.p()),
            *value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_47 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const usize) {
        HeapReportStatsAsCrashKeysClosure_2::call(
            &raw const (*(*this).add_crash_key).base_closure_,
            array::<i8, 21>::data_const(CRASH_KEY_ISOLATE_COUNT.p()),
            *value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_49 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const usize) {
        HeapReportStatsAsCrashKeysClosure_2::call(
            &raw const (*(*this).add_crash_key).base_closure_,
            array::<i8, 35>::data_const(CRASH_KEY_PENDING_GLOBAL_HANDLE_COUNT.p()),
            *value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_14 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 26>::data_const(CRASH_KEY_NEW_SPACE_CAPACITY.p()),
            value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_15 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 21>::data_const(CRASH_KEY_RO_SPACE_SIZE.p()),
            value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_24 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 23>::data_const(CRASH_KEY_MALLOCED_MEMORY.p()),
            value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_26 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 33>::data_const(CRASH_KEY_MEMORY_ALLOCATOR_CAPACITY.p()),
            value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_29 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 22>::data_const(CRASH_KEY_OLD_SPACE_SIZE.p()),
            value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_31 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 26>::data_const(CRASH_KEY_CODE_LO_SPACE_SIZE.p()),
            value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_34 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 23>::data_const(CRASH_KEY_CODE_SPACE_SIZE.p()),
            value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_44 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 21>::data_const(CRASH_KEY_LO_SPACE_SIZE.p()),
            value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_46 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 28>::data_const(CRASH_KEY_MALLOCED_PEAK_MEMORY.p()),
            value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_53 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 26>::data_const(CRASH_KEY_OLD_SPACE_CAPACITY.p()),
            value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_55 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 27>::data_const(CRASH_KEY_CODE_SPACE_CAPACITY.p()),
            value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_58 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 22>::data_const(CRASH_KEY_NEW_SPACE_SIZE.p()),
            value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_59 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 29>::data_const(CRASH_KEY_MEMORY_ALLOCATOR_SIZE.p()),
            value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_60 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 22>::data_const(CRASH_KEY_MAP_SPACE_SIZE.p()),
            value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_61 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 25>::data_const(CRASH_KEY_RO_SPACE_CAPACITY.p()),
            value,
        );
    }
}

impl HeapReportStatsAsCrashKeysClosure_63 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        HeapReportStatsAsCrashKeysClosure::call(
            (*this).add_crash_key as *const HeapReportStatsAsCrashKeysClosure,
            array::<i8, 26>::data_const(CRASH_KEY_MAP_SPACE_CAPACITY.p()),
            value,
        );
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
    pub unsafe fn old_generation_wasted_bytes(this: *const Self) -> usize {
        let mut spaces = PagedSpaceIterator::new(this);
        let mut total: usize = 0;
        let mut space = PagedSpaceIterator::next(&raw mut spaces);
        while !space.is_null() {
            total = total.wrapping_add(PagedSpaceBase::waste(space as *const PagedSpaceBase));
            space = PagedSpaceIterator::next(&raw mut spaces);
        }
        total
    }

    pub unsafe fn old_generation_consumed_bytes(this: *const Self) -> usize {
        Self::old_generation_size_of_objects(this).wrapping_add(Self::old_generation_wasted_bytes(this))
    }

    pub unsafe fn young_generation_size_of_objects(this: *const Self) -> usize {
        if FlagValues::STICKY_MARK_BITS.to_bool() {
            return StickySpace::young_objects_size(Self::sticky_space(this)).wrapping_add({
                let object = Self::new_lo_space(this) as *const LargeObjectSpace;
                LargeObjectSpace::size_of_objects(object)
            });
        }
        let object = Self::new_space(this) as *const Space;
        ((**(object as *const *const SpaceVtable)).size_of_objects)(object).wrapping_add({
            let object_2 = Self::new_lo_space(this) as *const LargeObjectSpace;
            LargeObjectSpace::size_of_objects(object_2)
        })
    }

    pub unsafe fn young_generation_wasted_bytes(this: *const Self) -> usize {
        PagedSpaceBase::waste(PagedNewSpace::paged_space(Self::paged_new_space(this)) as *const PagedSpaceBase)
    }

    pub unsafe fn young_generation_consumed_bytes(this: *const Self) -> usize {
        if Self::new_space(this).is_null() {
            return 0;
        }
        if (*V8_FLAGS.p()).minor_ms.to_bool() {
            return Self::young_generation_size_of_objects(this)
                .wrapping_add(Self::young_generation_wasted_bytes(this));
        }
        // When using Scavenger, memory is compacted. Thus wasted space is always 0.
        // The diff between `new_space()->size_of_objects()` and
        // `new_space()->current_capacity_safe()` is less than one page. Using capacity
        // here is also easier for concurrency since this method is reachable from
        // background old allocations.
        SemiSpaceNewSpace::current_capacity_safe(Self::semi_space_new_space(this)).wrapping_add({
            let object = Self::new_lo_space(this) as *const LargeObjectSpace;
            LargeObjectSpace::size_of_objects(object)
        })
    }

    pub unsafe fn embedder_size_of_objects(this: *const Self) -> usize {
        cpp_heap::CppHeap::used_size(cpp_heap::CppHeap::from((*this).cpp_heap))
    }

    pub unsafe fn global_size_of_objects(this: *const Self) -> usize {
        Self::old_generation_size_of_objects(this)
            .wrapping_add(Self::embedder_size_of_objects(this))
            .wrapping_add(Self::external_memory(this))
    }

    pub unsafe fn global_wasted_bytes(this: *const Self) -> usize { Self::old_generation_wasted_bytes(this) }

    pub unsafe fn global_consumed_bytes(this: *const Self) -> usize {
        saturated_cast::<
            usize,
            usize,
            { SATURATE_FAST_OP_IS_SUPPORTED_2 },
            SaturateFastOp<usize, usize>,
            DstRangeRelationToSrcRangeImpl_2<usize, { IntegerRepresentation::Unsigned as i32 }>,
        >(Self::global_size_of_objects(this).wrapping_add(Self::global_wasted_bytes(this)))
    }

    pub unsafe fn old_generation_allocation_limit_for_testing(this: *const Self) -> usize {
        HeapLimits::old_generation_allocation_limit(Self::limits(this))
    }

    pub unsafe fn global_allocation_limit_for_testing(this: *const Self) -> usize {
        HeapLimits::global_allocation_limit(Self::limits(this))
    }

    pub unsafe fn allocated_external_memory_since_mark_compact(this: *const Self) -> usize {
        let total_bytes =
            AtomicBaseUsize::load(&raw const (*this).external_memory_total.base.base, MEMORY_ORDER_RELAXED);
        let low_since_mark_compact_bytes = HeapLimits::external_memory_low_since_last_gc(Self::limits(this));
        if total_bytes <= low_since_mark_compact_bytes {
            return 0;
        }
        total_bytes.wrapping_sub(low_since_mark_compact_bytes)
    }

    /// We allow incremental marking to overshoot the V8 and global allocation
    /// limit for performance reasons. If the overshoot is too large then we are
    /// more eager to finalize incremental marking.
    pub unsafe fn allocation_limit_overshot_by_large_margin(this: *const Self) -> bool {
        let mut old_generation_consumed = Self::old_generation_consumed_bytes(this);
        if IncrementalMarking::is_major_marking(Self::incremental_marking(this)) {
            // No interleaved GCs, so we count young gen as part of old gen.
            old_generation_consumed = old_generation_consumed.wrapping_add(Self::young_generation_consumed_bytes(this));
        }
        let global_consumed = Self::global_consumed_bytes(this);
        let old_generation_limit = HeapLimits::old_generation_allocation_limit(Self::limits(this));
        let global_limit = HeapLimits::global_allocation_limit(Self::limits(this));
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
        old_generation_overshoot >= HeapLimits::old_generation_overshoot_margin(Self::limits(this))
            || global_overshoot >= HeapLimits::global_overshoot_margin(Self::limits(this))
    }
}

pub unsafe fn get_fixed_margin_for_input_handling_bytes() -> usize {
    let fixed_margin: i32 = rt::clamp((*V8_FLAGS.p()).fixed_margin_for_input_handling.to_i32(), 0i32, 64i32);
    fixed_margin.wrapping_mul(MB) as usize
}

impl Heap {
    /// While handling input, we allow allocations to overshoot the limits by a
    /// fixed margin, to decrease the chances of running a GC during that window.
    pub unsafe fn allocation_limit_overshot_by_fixed_margin(this: *const Self, overshoot_margin: usize) -> bool {
        let mut old_generation_size = Self::old_generation_consumed_bytes(this);
        if IncrementalMarking::is_major_marking(Self::incremental_marking(this)) {
            // No interleaved GCs, so we count young gen as part of old gen.
            old_generation_size = old_generation_size.wrapping_add(Self::young_generation_consumed_bytes(this));
        }
        let old_gen_limit = HeapLimits::old_generation_allocation_limit(Self::limits(this));
        if old_generation_size > old_gen_limit.wrapping_add(overshoot_margin) {
            return true;
        }
        if Self::global_consumed_bytes(this)
            > HeapLimits::global_allocation_limit(Self::limits(this)).wrapping_add(overshoot_margin)
        {
            return true;
        }
        false
    }

    pub unsafe fn should_optimize_for_load_time(this: *const Self) -> bool {
        Self::is_loading(this) && !Self::allocation_limit_overshot_by_large_margin(this)
    }

    pub unsafe fn should_optimize_for_input_handling_responsiveness(this: *const Self) -> bool {
        if !(*V8_FLAGS.p()).optimize_for_input_handling.to_bool() {
            return false;
        }
        // TODO(crbug.com/444705203): The current implementation of input mode tracks
        // our state, regardless of if the flag is enabled or not. This is to allow us
        // to add metrics. If we end up not needing this for metrics, consider
        // simplifying the state here.
        Self::is_input_handling(this)
            && !(Self::allocation_limit_overshot_by_fixed_margin(this, get_fixed_margin_for_input_handling_bytes())
                || Self::allocation_limit_overshot_by_large_margin(this))
    }
}

impl GCHintState {
    pub unsafe fn is_initialized(this: *const Self) -> bool {
        let start_time = AtomicBaseF64::load(&raw const (*this).start_time_ms.base, MEMORY_ORDER_RELAXED);
        start_time != Self::INACTIVE
    }

    pub unsafe fn is_active(this: *const Self, heap: *const Heap) -> bool {
        let start_time = AtomicBaseF64::load(&raw const (*this).start_time_ms.base, MEMORY_ORDER_RELAXED);
        start_time != Self::INACTIVE
            && Heap::monotonically_increasing_time_in_ms(heap) < start_time + Self::max_time(this)
    }
}

impl Heap {
    pub unsafe fn is_loading(this: *const Self) -> bool {
        GCHintState::is_active(&raw const (*this).loading_state, this)
    }

    pub unsafe fn is_input_handling(this: *const Self) -> bool {
        GCHintState::is_active(&raw const (*this).input_handling_state, this)
    }

    pub unsafe fn is_loading_initialized(this: *const Self) -> bool {
        GCHintState::is_initialized(&raw const (*this).loading_state)
    }

    pub unsafe fn is_input_handling_initialized(this: *const Self) -> bool {
        GCHintState::is_initialized(&raw const (*this).input_handling_state)
    }

    /// This predicate is called when an old generation space cannot allocated from
    /// the free list and is about to add a new page. Returning false will cause a
    /// major GC. It happens when the old generation allocation limit is reached and
    /// - either we need to optimize for memory usage,
    /// - or the incremental marking is not in progress and we cannot start it.
    pub unsafe fn should_expand_old_generation_on_slow_allocation(
        this: *mut Self,
        local_heap: *mut LocalHeap,
        origin: AllocationOrigin,
    ) -> bool {
        if Self::always_allocate(this) {
            return true;
        }
        if Self::old_generation_space_available(this) > 0 && Self::global_space_available(this) > 0 {
            return true;
        }
        // We reached the old generation or global allocation limit.

        // Allocations in the GC should always succeed if possible.
        if matches!(origin, AllocationOrigin::GC) {
            return true;
        }
        // Background threads need to be allowed to allocate without GC after teardown
        // was initiated.
        if matches!(Self::gc_state(this), HeapState::TEAR_DOWN) {
            return true;
        }
        // Allocations need to succeed during isolate deserialization. With shared
        // heap allocations, a client isolate may perform shared heap allocations
        // during isolate deserialization as well.
        if !Self::deserialization_complete(this) || !Self::deserialization_complete(LocalHeap::heap(local_heap)) {
            return true;
        }
        // Make it more likely that retry of allocations succeeds.
        if LocalHeap::is_retry_of_failed_allocation(local_heap) {
            return true;
        }
        // Background thread requested GC, allocation should fail
        if Self::collection_requested(this) {
            return false;
        }
        if Self::should_optimize_for_load_time(this) {
            return true;
        }
        if Self::should_optimize_for_input_handling_responsiveness(this) {
            return true;
        }
        if IncrementalMarking::is_major_marking(Self::incremental_marking(this))
            && Self::allocation_limit_overshot_by_large_margin(this)
        {
            return false;
        }
        if IncrementalMarking::is_stopped(Self::incremental_marking(this)) {
            let limit = Self::incremental_marking_limit_reached(this).first;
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
    pub unsafe fn should_expand_young_generation_on_slow_allocation(this: *mut Self, allocation_size: usize) -> bool {
        if Self::always_allocate(this) {
            return true;
        }
        if matches!(Self::gc_state(this), HeapState::TEAR_DOWN) {
            return true;
        }
        if !Self::can_promote_young_and_expand_old_generation(this, allocation_size) {
            // Assuming all of new space is alive, doing a full GC and promoting all
            // objects should still succeed. Don't let new space grow if it means it
            // will exceed the available size of old space.
            return false;
        }
        if IncrementalMarking::is_major_marking(Self::incremental_marking(this))
            && !Self::allocation_limit_overshot_by_large_margin(this)
        {
            // Allocate a new page during full GC incremental marking to avoid
            // prematurely finalizing the incremental GC. Once the full GC is over, new
            // space will be empty and capacity will be reset.
            return true;
        }
        false
    }

    pub unsafe fn is_new_space_allowed_to_grow_above_target_capacity(this: *const Self) -> bool {
        Self::always_allocate(this)
            || matches!(Self::gc_state(this), HeapState::TEAR_DOWN)
            || IncrementalMarking::is_marking(Self::incremental_marking(this))
    }

    pub unsafe fn current_heap_growing_mode(this: *mut Self) -> HeapGrowingMode {
        if Self::should_reduce_memory(this) || (*V8_FLAGS.p()).stress_compaction.to_bool() {
            return HeapGrowingMode::Minimal;
        }
        if Self::should_optimize_for_memory_usage(this) {
            return HeapGrowingMode::Conservative;
        }
        if !Self::memory_reducer(this).is_null() && {
            let object = Self::memory_reducer(this);
            ((**(object as *const *const MemoryReducerBaseVtable)).should_grow_heap_slowly)(object)
        } {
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
    current_bytes as f64 * 1e02 / total_bytes as f64
}

impl Heap {
    pub unsafe fn percent_to_old_generation_limit(this: *const Self) -> f64 {
        percent_to_limit(
            HeapLimits::old_generation_consumed_bytes_at_last_gc(Self::limits(this)),
            Self::old_generation_consumed_bytes(this),
            HeapLimits::old_generation_allocation_limit(Self::limits(this)),
        )
    }

    pub unsafe fn percent_to_global_memory_limit(this: *const Self) -> f64 {
        percent_to_limit(
            HeapLimits::global_consumed_bytes_at_last_gc(Self::limits(this)),
            Self::global_consumed_bytes(this),
            HeapLimits::global_allocation_limit(Self::limits(this)),
        )
    }

    /// - NoLimit means that either incremental marking is disabled or it is too
    /// early to start incremental marking.
    /// - SoftLimit means that incremental marking should be started soon.
    /// - HardLimit means that incremental marking should be started immediately.
    /// - FallbackForEmbedderLimit means that incremental marking should be
    /// started as soon as the embedder does not allocate with high throughput
    /// anymore.
    pub unsafe fn incremental_marking_limit_reached(this: *mut Self) -> pair<IncrementalMarkingLimit, *const i8> {
        // InstructionStream using an AlwaysAllocateScope assumes that the GC state
        // does not change; that implies that no marking steps must be performed.
        if !IncrementalMarking::can_and_should_be_started(Self::incremental_marking(this))
            || Self::always_allocate(this)
        {
            // Incremental marking is disabled or it is too early to start.
            return make_pair_move_i8::<IncrementalMarkingLimit, 16>(
                IncrementalMarkingLimit::NoLimit,
                rt::literal(b"always allocate\0"),
            );
        }
        if (*V8_FLAGS.p()).stress_incremental_marking.to_bool() {
            return make_pair_move_i8::<IncrementalMarkingLimit, 27>(
                IncrementalMarkingLimit::HardLimit,
                rt::literal(b"stress incremental marking\0"),
            );
        }
        if IncrementalMarking::is_below_activation_thresholds(Self::incremental_marking(this)) {
            // Incremental marking is disabled or it is too early to start.
            return make_pair_move_i8::<IncrementalMarkingLimit, 27>(
                IncrementalMarkingLimit::NoLimit,
                rt::literal(b"below activation threshold\0"),
            );
        }
        if Self::should_stress_compaction(this) || Self::high_memory_pressure(this) {
            // If there is high memory pressure or stress testing is enabled, then
            // start marking immediately.
            return make_pair_move_i8::<IncrementalMarkingLimit, 21>(
                IncrementalMarkingLimit::HardLimit,
                rt::literal(b"high memory pressure\0"),
            );
        }
        if (*V8_FLAGS.p()).stress_marking.to_u32() > 0 {
            let current_percent: i32 = rt::f64_to_i32(rt::max(
                Self::percent_to_old_generation_limit(this),
                Self::percent_to_global_memory_limit(this),
            ));
            if current_percent > 0 {
                if (*V8_FLAGS.p()).trace_stress_marking.to_bool() {
                    Isolate::print_with_timestamp(
                        Self::isolate(this),
                        c"[IncrementalMarking] %d%% of the memory limit reached\n".as_ptr(),
                        rt::va!(current_percent),
                    );
                }
                if (*V8_FLAGS.p()).fuzzer_gc_analysis.to_bool() {
                    // Skips values >=100% since they already trigger marking.
                    if current_percent < 100 {
                        let mut max_marking_limit_reached = AtomicBaseF64::load(
                            &raw const (*this).max_marking_limit_reached.base,
                            MEMORY_ORDER_RELAXED,
                        );
                        while current_percent as f64 > max_marking_limit_reached {
                            AtomicBaseF64::compare_exchange_weak(
                                &raw mut (*this).max_marking_limit_reached.base,
                                &raw mut max_marking_limit_reached,
                                current_percent as f64,
                                MEMORY_ORDER_RELAXED,
                            );
                        }
                    }
                } else if current_percent >= (*this).stress_marking_percentage {
                    return make_pair_move_i8::<IncrementalMarkingLimit, 26>(
                        IncrementalMarkingLimit::HardLimit,
                        rt::literal(b"stress marking percentage\0"),
                    );
                }
            }
        }
        if (*V8_FLAGS.p()).incremental_marking_soft_trigger.to_i32() > 0
            || (*V8_FLAGS.p()).incremental_marking_hard_trigger.to_i32() > 0
        {
            let current_percent: i32 = rt::f64_to_i32(rt::max(
                Self::percent_to_old_generation_limit(this),
                Self::percent_to_global_memory_limit(this),
            ));
            if current_percent > (*V8_FLAGS.p()).incremental_marking_hard_trigger.to_i32()
                && (*V8_FLAGS.p()).incremental_marking_hard_trigger.to_i32() > 0
            {
                return make_pair_move_i8::<IncrementalMarkingLimit, 13>(
                    IncrementalMarkingLimit::HardLimit,
                    rt::literal(b"hard trigger\0"),
                );
            }
            if current_percent > (*V8_FLAGS.p()).incremental_marking_soft_trigger.to_i32()
                && (*V8_FLAGS.p()).incremental_marking_soft_trigger.to_i32() > 0
            {
                return make_pair_move_i8::<IncrementalMarkingLimit, 13>(
                    IncrementalMarkingLimit::SoftLimit,
                    rt::literal(b"soft trigger\0"),
                );
            }
            return make_pair_move_i8::<IncrementalMarkingLimit, 14>(
                IncrementalMarkingLimit::NoLimit,
                rt::literal(b"not triggered\0"),
            );
        }
        GCTracer::record_gc_size_counters(Self::tracer(this));
        let old_generation_space_available = Self::old_generation_space_available(this);
        let global_memory_available = Self::global_space_available(this);
        let new_space_target_capacity = Self::new_space_target_capacity(this);
        if old_generation_space_available > new_space_target_capacity
            && global_memory_available > new_space_target_capacity
        {
            if eq_2::<GCEpochTag>((*this).gc_count, INITIAL_GC_EPOCH)
                && HeapLimits::using_initial_limit(Self::limits(this))
                && !(*V8_FLAGS.p()).memory_reducer_limit_based.to_bool()
            {
                // At this point the embedder memory is above the activation
                // threshold. No GC happened so far and it's thus unlikely to get a
                // configured heap any time soon. Start a memory reducer in this case
                // which will wait until the allocation rate is low to trigger garbage
                // collection.
                return make_pair_move_i8::<IncrementalMarkingLimit, 28>(
                    IncrementalMarkingLimit::FallbackForEmbedderLimit,
                    rt::literal(b"fallback for embedder limit\0"),
                );
            }
            return make_pair_move_i8::<IncrementalMarkingLimit, 23>(
                IncrementalMarkingLimit::NoLimit,
                rt::literal(b"enough space available\0"),
            );
        }
        if Self::should_optimize_for_memory_usage(this) {
            return make_pair_move_i8::<IncrementalMarkingLimit, 20>(
                IncrementalMarkingLimit::HardLimit,
                rt::literal(b"optimize for memory\0"),
            );
        }
        if Self::should_optimize_for_load_time(this) {
            return make_pair_move_i8::<IncrementalMarkingLimit, 23>(
                IncrementalMarkingLimit::NoLimit,
                rt::literal(b"optimize for load time\0"),
            );
        }
        if Self::should_optimize_for_input_handling_responsiveness(this) {
            return make_pair_move_i8::<IncrementalMarkingLimit, 43>(
                IncrementalMarkingLimit::NoLimit,
                rt::literal(b"optimize for input handling responsiveness\0"),
            );
        }
        if old_generation_space_available == 0 {
            return make_pair_move_i8::<IncrementalMarkingLimit, 40>(
                IncrementalMarkingLimit::HardLimit,
                rt::literal(b"old generation allocation limit reached\0"),
            );
        }
        if global_memory_available == 0 {
            return make_pair_move_i8::<IncrementalMarkingLimit, 32>(
                IncrementalMarkingLimit::HardLimit,
                rt::literal(b"global allocation limit reached\0"),
            );
        }
        if global_memory_available > new_space_target_capacity {
            make_pair_move_i8::<IncrementalMarkingLimit, 44>(
                IncrementalMarkingLimit::SoftLimit,
                rt::literal(b"approaching old generation allocation limit\0"),
            )
        } else {
            make_pair_move_i8::<IncrementalMarkingLimit, 36>(
                IncrementalMarkingLimit::SoftLimit,
                rt::literal(b"approaching global allocation limit\0"),
            )
        }
    }

    pub unsafe fn should_stress_compaction(this: *const Self) -> bool {
        (*V8_FLAGS.p()).stress_compaction.to_bool()
            && (*StrongAlias::<GCEpochTag, u32>::value_const(&raw const (*this).gc_count) & 1) != 0
    }

    pub unsafe fn enable_inline_allocation(this: *mut Self) { (*this).inline_allocation_enabled = true; }

    pub unsafe fn disable_inline_allocation(this: *mut Self) {
        (*this).inline_allocation_enabled = false;
        Self::free_main_thread_linear_allocation_areas(this);
    }

    /// Prepares the heap, setting up for deserialization.
    pub unsafe fn set_up(this: *mut Self, main_thread_local_heap: *mut LocalHeap) {
        (*this).main_thread_local_heap = main_thread_local_heap;
        (*this).heap_allocator = &raw mut (*main_thread_local_heap).heap_allocator;
        UniquePtrYoungPendingAllocations::assign_move_unique_ptr_move(
            &raw mut (*this).young_pending_allocations,
            &mut rt::scoped(make_unique_4::<Self, YoungPendingAllocations>(this)).0,
        );
        // Set the stack start for the main thread that sets up the heap.
        Self::set_stack_start(this);
        HeapAllocator::update_allocation_timeout((*this).heap_allocator);
        // Initialize heap spaces and initial maps and objects.
        //
        // If the heap is not yet configured (e.g. through the API), configure it.
        // Configuration is based on the flags new-space-size (really the semispace
        // size) and old-space-size if set or the initial values of semispace_size
        // and old_generation_size otherwise.
        if !(*this).configured {
            Self::configure_heap_default(this);
        }
        (*this).mmap_region_base = get_random_mmap_addr() as usize & !Self::MMAP_REGION_MASK;
        let code_page_allocator: *mut PageAllocator = if Isolate::requires_code_range((*this).isolate)
            || (*this).code_range_size != 0
        {
            let requested_size: usize =
                if (*this).code_range_size == 0 { MAXIMAL_CODE_RANGE_SIZE } else { (*this).code_range_size };
            // When a target requires the code range feature, we put all code objects in
            // a contiguous range of virtual address space, so that they can call each
            // other with near calls.

            // When pointer compression is enabled, isolates in the same group share the
            // same CodeRange, owned by the IsolateGroup.
            (*this).code_range =
                IsolateGroup::ensure_code_range(Isolate::isolate_group((*this).isolate), requested_size);
            if (*V8_FLAGS.p()).log.to_bool() {
                V8FileLogger::new_event(
                    Isolate::v8_file_logger((*this).isolate),
                    c"CodeRange".as_ptr(),
                    VirtualMemory::address(VirtualMemoryCage::reservation((*this).code_range as *mut VirtualMemoryCage))
                        as *mut rt::c_void,
                    (*this).code_range_size,
                );
            }
            Isolate::add_code_range(
                (*this).isolate,
                (*VirtualMemory::region(VirtualMemoryCage::reservation((*this).code_range as *mut VirtualMemoryCage)))
                    .begin(),
                (*VirtualMemory::region(VirtualMemoryCage::reservation((*this).code_range as *mut VirtualMemoryCage)))
                    .size(),
            );
            VirtualMemoryCage::page_allocator((*this).code_range as *const VirtualMemoryCage) as *mut PageAllocator
        } else {
            Isolate::page_allocator((*this).isolate)
        };
        let trusted_page_allocator = VirtualMemoryCage::page_allocator(IsolateGroup::get_trusted_ptr_compr_cage(
            Isolate::isolate_group((*this).isolate),
        )) as *mut PageAllocator;
        <shared_ptr<TaskRunner>>::assign_move(
            &raw mut (*this).task_runner,
            &mut rt::scoped(Platform::get_foreground_task_runner(
                V8::get_current_platform(),
                Self::isolate(this) as *mut v8_isolate::Isolate,
            ))
            .0,
        );
        let p = rt::operator_new(size_of::<CollectionBarrier>()) as *mut CollectionBarrier;
        CollectionBarrier::construct(p, this, <shared_ptr<TaskRunner>>::new_copy((*this).task_runner));
        UniquePtrCollectionBarrier::reset::<()>(&raw mut (*this).collection_barrier, p);
        // Set up memory allocator.
        let p_2 = rt::operator_new(size_of::<MemoryAllocator>()) as *mut MemoryAllocator;
        MemoryAllocator::construct(
            p_2,
            (*this).isolate,
            code_page_allocator,
            trusted_page_allocator,
            IsolateGroup::memory_pool(Isolate::isolate_group((*this).isolate)),
            Self::max_reserved(this),
        );
        UniquePtrMemoryAllocator::reset::<()>(&raw mut (*this).memory_allocator, p_2);
        let p_3 = rt::operator_new(size_of::<Sweeper>()) as *mut Sweeper;
        Sweeper::construct(p_3, this);
        UniquePtrSweeper::reset::<()>(&raw mut (*this).sweeper, p_3);
        let p_4 = rt::operator_new(size_of::<MarkCompactCollector>()) as *mut MarkCompactCollector;
        MarkCompactCollector::construct(p_4, this);
        UniquePtrMarkCompactCollector::reset::<()>(&raw mut (*this).mark_compact_collector, p_4);
        let p_5 = rt::operator_new(size_of::<ScavengerCollector>()) as *mut ScavengerCollector;
        ScavengerCollector::construct(p_5, this);
        UniquePtrScavengerCollector::reset::<()>(&raw mut (*this).scavenger_collector, p_5);
        let p_6 = rt::operator_new(size_of::<MinorMarkSweepCollector>()) as *mut MinorMarkSweepCollector;
        MinorMarkSweepCollector::construct(p_6, this);
        UniquePtrMinorMarkSweepCollector::reset::<()>(&raw mut (*this).minor_mark_sweep_collector, p_6);
        let p_7 = rt::operator_new(size_of::<EphemeronRememberedSet>()) as *mut EphemeronRememberedSet;
        *p_7 = rt::zeroed!(EphemeronRememberedSet);
        EphemeronRememberedSet::construct(p_7);
        UniquePtrEphemeronRememberedSet::reset::<()>(&raw mut (*this).ephemeron_remembered_set, p_7);
        let p_8 = rt::operator_new(size_of::<IncrementalMarking>()) as *mut IncrementalMarking;
        IncrementalMarking::construct(
            p_8,
            this,
            MarkCompactCollector::weak_objects((*this).mark_compact_collector.arrow()),
        );
        UniquePtrIncrementalMarking::reset::<()>(&raw mut (*this).incremental_marking, p_8);
        if (*V8_FLAGS.p()).concurrent_marking.to_bool() || (*V8_FLAGS.p()).parallel_marking.to_bool() {
            let p_9 = rt::operator_new(size_of::<ConcurrentMarking>()) as *mut ConcurrentMarking;
            ConcurrentMarking::construct(
                p_9,
                this,
                MarkCompactCollector::weak_objects((*this).mark_compact_collector.arrow()),
            );
            UniquePtrConcurrentMarking::reset::<()>(&raw mut (*this).concurrent_marking, p_9);
        } else {
            let p_9 = rt::operator_new(size_of::<ConcurrentMarking>()) as *mut ConcurrentMarking;
            ConcurrentMarking::construct(p_9, this, std::ptr::null_mut::<WeakObjects>());
            UniquePtrConcurrentMarking::reset::<()>(&raw mut (*this).concurrent_marking, p_9);
        }
        // Set up layout tracing callback.
        if (*V8_FLAGS.p()).trace_gc_heap_layout.to_bool() {
            let mut gc_type = GC_TYPE_MARK_SWEEP_COMPACT;
            if !(*V8_FLAGS.p()).trace_gc_heap_layout_ignore_minor_gc.to_bool() {
                gc_type = gc_type | GC_TYPE_SCAVENGE | GC_TYPE_MINOR_MARK_SWEEP;
            }
            Self::add_gc_prologue_callback(
                this,
                Some(HeapLayoutTracer::gc_prologue_print_heap_layout),
                gc_type,
                std::ptr::null_mut::<rt::c_void>(),
            );
            Self::add_gc_epilogue_callback(
                this,
                Some(HeapLayoutTracer::gc_epilogue_print_heap_layout),
                gc_type,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
    }

    /// Sets read-only heap and space.
    pub unsafe fn set_up_from_read_only_heap(this: *mut Self, ro_heap: *mut ReadOnlyHeap) {
        (*this).read_only_space = ReadOnlyHeap::read_only_space(ro_heap);
        HeapAllocator::set_read_only_space((*this).heap_allocator, (*this).read_only_space);
    }

    pub unsafe fn replace_read_only_space(this: *mut Self, space: *mut SharedReadOnlySpace) {
        if !(*this).read_only_space.is_null() {
            ((**((*this).read_only_space as *const *const ReadOnlySpaceVtable)).tear_down)(
                (*this).read_only_space,
                Self::memory_allocator(this),
            );
            if !(*this).read_only_space.is_null() {
                ((**((*this).read_only_space as *const *const ReadOnlySpaceVtable)).delete)((*this).read_only_space);
            }
        }
        (*this).read_only_space = space as *mut ReadOnlySpace;
        HeapAllocator::set_read_only_space((*this).heap_allocator, (*this).read_only_space);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressConcurrentAllocationTask {
    pub base: CancelableTask,
    pub isolate: *mut Isolate,
}

impl StressConcurrentAllocationTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CancelableTask::destroy(this as *mut CancelableTask); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        CancelableTask::construct(this as *mut CancelableTask, isolate);
        (*this).base.base_cancelable.vptr =
            &raw const STRESS_CONCURRENT_ALLOCATION_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_task.vptr = &raw const STRESS_CONCURRENT_ALLOCATION_TASK_VTABLE.0.1.slots as *const rt::Table;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn run_internal(this: *mut Self) {
        let heap = Isolate::heap((*this).isolate);
        rt::object!(
            local_heap = LocalHeap::construct(
                heap,
                ThreadKind::Background,
                UniquePtrPersistentHandles::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                platform::Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    rt::frame_address()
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
            if matches!(Heap::gc_state(heap), HeapState::TEAR_DOWN) {
                return;
            }
            let mut result = LocalHeap::allocate_raw(
                local_heap,
                small_object_size,
                AllocationType::Old,
                AllocationOrigin::Runtime,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            );
            if !result.is_failure() {
                {
                    let mut t = rt::room!(WritableFreeSpace);
                    WritableFreeSpace::for_non_executable_memory(
                        &raw mut t,
                        result.to_address(),
                        small_object_size as usize,
                    );
                    Heap::create_filler_object_at_background(heap, &raw mut t);
                }
            } else {
                Heap::trigger_and_wait_for_gc_from_background_thread(heap, local_heap, requested_gc_kind::MAJOR);
            }
            result = LocalHeap::allocate_raw(
                local_heap,
                medium_object_size,
                AllocationType::Old,
                AllocationOrigin::Runtime,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            );
            if !result.is_failure() {
                {
                    let mut t = rt::room!(WritableFreeSpace);
                    WritableFreeSpace::for_non_executable_memory(
                        &raw mut t,
                        result.to_address(),
                        medium_object_size as usize,
                    );
                    Heap::create_filler_object_at_background(heap, &raw mut t);
                }
            } else {
                Heap::trigger_and_wait_for_gc_from_background_thread(heap, local_heap, requested_gc_kind::MAJOR);
            }
            result = LocalHeap::allocate_raw(
                local_heap,
                large_object_size,
                AllocationType::Old,
                AllocationOrigin::Runtime,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            );
            if !result.is_failure() {
                {
                    let mut t = rt::room!(WritableFreeSpace);
                    WritableFreeSpace::for_non_executable_memory(
                        &raw mut t,
                        result.to_address(),
                        large_object_size as usize,
                    );
                    Heap::create_filler_object_at_background(heap, &raw mut t);
                }
            } else {
                Heap::trigger_and_wait_for_gc_from_background_thread(heap, local_heap, requested_gc_kind::MAJOR);
            }
            LocalHeap::safepoint(local_heap);
        }
        Self::schedule((*this).isolate);
    }

    /// Schedules task on background thread
    #[inline]
    pub unsafe fn schedule(isolate: *mut Isolate) {
        rt::scoped!(UniquePtrStressConcurrentAllocationTask, task = make_unique_isolate::<Isolate, Self>(isolate));
        let delay_in_seconds: f64 = 0.1;
        Platform::post_delayed_task_on_worker_thread(
            V8::get_current_platform(),
            TaskPriority::UserVisible,
            UniquePtrTask::from_unique_ptr_stress_concurrent_allocation_task(&raw mut task),
            delay_in_seconds,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_297_VALUE.p() }),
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

pub static STRESS_CONCURRENT_ALLOCATION_TASK_VTABLE: rt::Const<(
    rt::VTable<StressConcurrentAllocationTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StressConcurrentAllocationTaskVtable {
            destroy: StressConcurrentAllocationTask::destroy,
            delete: |p0| unsafe {
                StressConcurrentAllocationTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: StressConcurrentAllocationTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(StressConcurrentAllocationTask, base.base_task) as isize),
        type_info: std::ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                StressConcurrentAllocationTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(StressConcurrentAllocationTask, base.base_task))
                        as *mut StressConcurrentAllocationTask,
                )
            },
            delete: |p0| unsafe {
                StressConcurrentAllocationTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(StressConcurrentAllocationTask, base.base_task))
                        as *mut StressConcurrentAllocationTask,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(StressConcurrentAllocationTask, base.base_task)) as *mut rt::c_void
                );
            },
            run: |p0| unsafe {
                CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
            },
        },
    },
));

impl baseline_batch_compiler::Construct<Isolate> for StressConcurrentAllocationTask {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        StressConcurrentAllocationTask::construct(this, isolate)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressConcurrentAllocationObserver {
    pub base: AllocationObserver,
    pub heap: *mut Heap,
}

impl StressConcurrentAllocationObserver {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AllocationObserver::destroy(this as *mut AllocationObserver); }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        let mut this = Self { base: AllocationObserver::new(1024), heap };
        this.base.vptr = &raw const STRESS_CONCURRENT_ALLOCATION_OBSERVER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn step(this: *mut Self, bytes_allocated: i32, p2: usize, p3: usize) {
        if (*V8_FLAGS.p()).stress_concurrent_allocation.to_bool() {
            // Only schedule task if --stress-concurrent-allocation is enabled. This
            // allows tests to disable flag even when Isolate was already initialized.
            StressConcurrentAllocationTask::schedule(Heap::isolate((*this).heap));
        }
        Heap::remove_allocation_observers_from_all_spaces(
            (*this).heap,
            this as *mut AllocationObserver,
            this as *mut AllocationObserver,
        );
        (*(*this).heap).need_to_remove_stress_concurrent_allocation_observer = false;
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
    type_info: std::ptr::null(),
    slots: StressConcurrentAllocationObserverVtable {
        destroy: StressConcurrentAllocationObserver::destroy,
        delete: |p0| unsafe {
            StressConcurrentAllocationObserver::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        step: StressConcurrentAllocationObserver::step,
        get_next_step_size: |p0| unsafe { AllocationObserver::get_next_step_size(p0 as *mut AllocationObserver) },
    },
},));

pub unsafe fn return_null() -> usize { 0 }

impl Heap {
    /// Sets up the heap memory without creating any objects.
    pub unsafe fn set_up_spaces(this: *mut Self) {
        // Ensure SetUpFromReadOnlySpace has been ran.
        if FlagValues::STICKY_MARK_BITS.to_bool() {
            UniquePtrSpace::assign::<StickySpace, default_delete<StickySpace>>(
                &raw mut (*this).space[2],
                &mut rt::scoped(make_unique_sticky_space(this)).0,
            );
            (*this).old_space = (*this).space[2].get() as *mut OldSpace;
        } else {
            UniquePtrSpace::assign::<OldSpace, default_delete<OldSpace>>(
                &raw mut (*this).space[2],
                &mut rt::scoped(make_unique_heap::<OldSpace>(this)).0,
            );
            (*this).old_space = (*this).space[2].get() as *mut OldSpace;
        }
        if !FlagValues::SINGLE_GENERATION.to_bool() {
            if !FlagValues::STICKY_MARK_BITS.to_bool() {
                if (*V8_FLAGS.p()).minor_ms.to_bool() {
                    UniquePtrSpace::assign::<PagedNewSpace, default_delete<PagedNewSpace>>(
                        &raw mut (*this).space[1],
                        &mut rt::scoped(make_unique_paged_new_space(
                            this,
                            (*this).initial_semispace_size,
                            (*this).min_semi_space_size,
                            (*this).max_semi_space_size,
                        ))
                        .0,
                    );
                } else {
                    UniquePtrSpace::assign::<SemiSpaceNewSpace, default_delete<SemiSpaceNewSpace>>(
                        &raw mut (*this).space[1],
                        &mut rt::scoped(make_unique_semi_space_new_space(
                            this,
                            (*this).initial_semispace_size,
                            (*this).min_semi_space_size,
                            (*this).max_semi_space_size,
                        ))
                        .0,
                    );
                }
                (*this).new_space = (*this).space[1].get() as *mut NewSpace;
            }
            UniquePtrSpace::assign::<NewLargeObjectSpace, default_delete<NewLargeObjectSpace>>(
                &raw mut (*this).space[7],
                &mut rt::scoped(make_unique_new_large_object_space(this, Self::new_space_capacity(this))).0,
            );
            (*this).new_lo_space = (*this).space[7].get() as *mut NewLargeObjectSpace;
        }
        UniquePtrSpace::assign::<CodeSpace, default_delete<CodeSpace>>(
            &raw mut (*this).space[3],
            &mut rt::scoped(make_unique_heap::<CodeSpace>(this)).0,
        );
        (*this).code_space = (*this).space[3].get() as *mut CodeSpace;
        UniquePtrSpace::assign::<OldLargeObjectSpace, default_delete<OldLargeObjectSpace>>(
            &raw mut (*this).space[8],
            &mut rt::scoped(make_unique_heap::<OldLargeObjectSpace>(this)).0,
        );
        (*this).lo_space = (*this).space[8].get() as *mut OldLargeObjectSpace;
        UniquePtrSpace::assign::<CodeLargeObjectSpace, default_delete<CodeLargeObjectSpace>>(
            &raw mut (*this).space[9],
            &mut rt::scoped(make_unique_heap::<CodeLargeObjectSpace>(this)).0,
        );
        (*this).code_lo_space = (*this).space[9].get() as *mut CodeLargeObjectSpace;
        UniquePtrSpace::assign::<TrustedSpace, default_delete<TrustedSpace>>(
            &raw mut (*this).space[5],
            &mut rt::scoped(make_unique_heap::<TrustedSpace>(this)).0,
        );
        (*this).trusted_space = (*this).space[5].get() as *mut TrustedSpace;
        UniquePtrSpace::assign::<TrustedLargeObjectSpace, default_delete<TrustedLargeObjectSpace>>(
            &raw mut (*this).space[12],
            &mut rt::scoped(make_unique_heap::<TrustedLargeObjectSpace>(this)).0,
        );
        (*this).trusted_lo_space = (*this).space[12].get() as *mut TrustedLargeObjectSpace;
        if Isolate::is_shared_space_isolate(Self::isolate(this)) {
            UniquePtrSpace::assign::<SharedSpace, default_delete<SharedSpace>>(
                &raw mut (*this).space[4],
                &mut rt::scoped(make_unique_heap::<SharedSpace>(this)).0,
            );
            (*this).shared_space = (*this).space[4].get() as *mut SharedSpace;
            UniquePtrSpace::assign::<SharedLargeObjectSpace, default_delete<SharedLargeObjectSpace>>(
                &raw mut (*this).space[10],
                &mut rt::scoped(make_unique_heap::<SharedLargeObjectSpace>(this)).0,
            );
            (*this).shared_lo_space = (*this).space[10].get() as *mut SharedLargeObjectSpace;
            UniquePtrSpace::assign::<SharedTrustedSpace, default_delete<SharedTrustedSpace>>(
                &raw mut (*this).space[6],
                &mut rt::scoped(make_unique_heap::<SharedTrustedSpace>(this)).0,
            );
            (*this).shared_trusted_space = (*this).space[6].get() as *mut SharedTrustedSpace;
            UniquePtrSpace::assign::<SharedTrustedLargeObjectSpace, default_delete<SharedTrustedLargeObjectSpace>>(
                &raw mut (*this).space[11],
                &mut rt::scoped(make_unique_heap::<SharedTrustedLargeObjectSpace>(this)).0,
            );
            (*this).shared_trusted_lo_space = (*this).space[11].get() as *mut SharedTrustedLargeObjectSpace;
        }
        if Isolate::has_shared_space(Self::isolate(this)) {
            let heap = Isolate::heap(Isolate::shared_space_isolate(Self::isolate(this)));
            (*this).shared_allocation_space = (*heap).shared_space as *mut PagedSpace;
            (*this).shared_lo_allocation_space = (*heap).shared_lo_space as *mut OldLargeObjectSpace;
            (*this).shared_trusted_allocation_space = (*heap).shared_trusted_space;
            (*this).shared_trusted_lo_allocation_space = (*heap).shared_trusted_lo_space;
        }
        LocalHeap::set_up_main_thread(Self::main_thread_local_heap(this));
        let startup_time = TimeTicks::now();
        let p = rt::operator_new(size_of::<GCTracer>()) as *mut GCTracer;
        GCTracer::construct(p, this, startup_time, GarbageCollectionReason::Unknown);
        UniquePtrGCTracer::reset::<()>(&raw mut (*this).tracer, p);
        let p_2 = rt::operator_new(size_of::<ArrayBufferSweeper>()) as *mut ArrayBufferSweeper;
        ArrayBufferSweeper::construct(p_2, this);
        UniquePtrArrayBufferSweeper::reset::<()>(&raw mut (*this).array_buffer_sweeper, p_2);
        let p_3 = rt::operator_new(size_of::<MemoryMeasurement>()) as *mut MemoryMeasurement;
        MemoryMeasurement::construct(p_3, Self::isolate(this));
        UniquePtrMemoryMeasurement::reset::<()>(&raw mut (*this).memory_measurement, p_3);
        if (*V8_FLAGS.p()).memory_reducer.to_bool() {
            UniquePtrMemoryReducerBase::assign_move::<(), ()>(
                &raw mut (*this).memory_reducer,
                &mut rt::scoped(MemoryReducerBase::create(this)).0,
            );
        }
        if TracingFlags::is_gc_stats_enabled() {
            let p_4 = rt::operator_new(size_of::<ObjectStats>()) as *mut ObjectStats;
            ObjectStats::construct(p_4, this);
            UniquePtrObjectStats::reset::<()>(&raw mut (*this).live_object_stats, p_4);
            let p_5 = rt::operator_new(size_of::<ObjectStats>()) as *mut ObjectStats;
            ObjectStats::construct(p_5, this);
            UniquePtrObjectStats::reset::<()>(&raw mut (*this).dead_object_stats, p_5);
        }
        if AllocationTrackerForDebugging::is_needed() {
            UniquePtrAllocationTrackerForDebugging::assign_move::<(), ()>(
                &raw mut (*this).allocation_tracker_for_debugging,
                &mut rt::scoped(make_unique_4::<Self, AllocationTrackerForDebugging>(this)).0,
            );
        }
        if (*V8_FLAGS.p()).log.to_bool() {
            V8FileLogger::int_ptr_t_event(
                Isolate::v8_file_logger((*this).isolate),
                c"heap-capacity".as_ptr(),
                Self::capacity(this) as isize,
            );
        }
        if (*V8_FLAGS.p()).log.to_bool() {
            V8FileLogger::int_ptr_t_event(
                Isolate::v8_file_logger((*this).isolate),
                c"heap-available".as_ptr(),
                Self::available(this) as isize,
            );
        }
        Self::set_get_externally_allocated_memory_in_bytes_callback(this, Some(return_null));
        if !Self::new_space(this).is_null() || FlagValues::STICKY_MARK_BITS.to_bool() {
            let p_4 = rt::operator_new(size_of::<MinorGCJob>()) as *mut MinorGCJob;
            MinorGCJob::construct(p_4, this);
            UniquePtrMinorGCJob::reset::<()>(&raw mut (*this).minor_gc_job, p_4);
        }
        if (*V8_FLAGS.p()).stress_marking.to_u32() > 0 {
            (*this).stress_marking_percentage = Self::next_stress_marking_limit(this);
        }
        if Self::is_stressing_scavenge(this) {
            let p_4 = rt::operator_new(size_of::<StressScavengeObserver>()) as *mut StressScavengeObserver;
            StressScavengeObserver::construct(p_4, this);
            (*this).stress_scavenge_observer = p_4;
            MainAllocator::add_allocation_observer(
                HeapAllocator::new_space_allocator(Self::allocator(this)),
                (*this).stress_scavenge_observer as *mut AllocationObserver,
            );
        }
        if (*V8_FLAGS.p()).memory_balancer.to_bool() {
            let p_4 = rt::operator_new(size_of::<MemoryBalancer>()) as *mut MemoryBalancer;
            MemoryBalancer::construct(p_4, this, startup_time);
            UniquePtrMemoryBalancer::reset_ptr(&raw mut (*this).mb, p_4);
        }
    }

    pub unsafe fn get_foreground_task_runner(this: *const Self, priority: TaskPriority) -> shared_ptr<TaskRunner> {
        let object = V8::get_current_platform();
        ((**(object as *const *const PlatformVtable)).get_foreground_task_runner)(
            object,
            Self::isolate(this) as *mut v8_isolate::Isolate,
            priority as u8,
        )
    }

    /// Invoked once for the process from V8::Initialize.
    pub unsafe fn initialize_once_per_process() {
        HeapAllocator::initialize_once_per_process();
        MemoryAllocator::initialize_once_per_process();
        if (*V8_FLAGS.p()).predictable.to_bool() {
            WorklistBase::enforce_predictable_order();
        }
    }

    pub unsafe fn print_max_marking_limit_reached(this: *mut Self) {
        print_f(
            c"\n### Maximum marking limit reached = %.02lf\n".as_ptr(),
            rt::va!(AtomicBaseF64::load(&raw const (*this).max_marking_limit_reached.base, MEMORY_ORDER_RELAXED)),
        );
    }

    pub unsafe fn print_max_new_space_size_reached(this: *mut Self) {
        print_f(
            c"\n### Maximum new space size reached = %.02lf\n".as_ptr(),
            rt::va!(StressScavengeObserver::max_new_space_size_reached((*this).stress_scavenge_observer)),
        );
    }

    pub unsafe fn next_stress_marking_limit(this: *mut Self) -> i32 {
        RandomNumberGenerator::next_int_with_max(
            Isolate::fuzzer_rng(Self::isolate(this)),
            (*V8_FLAGS.p()).stress_marking.to_u32().wrapping_add(1) as i32,
        )
    }

    /// Notifies the heap that is ok to start marking or other activities that
    /// should not happen during deserialization.
    pub unsafe fn notify_deserialization_complete(this: *mut Self) {
        // There are no concurrent/background threads yet.
        IsolateSafepoint::assert_main_thread_is_only_thread(Self::safepoint(this));
        Self::free_main_thread_linear_allocation_areas(this);
        if (*V8_FLAGS.p()).stress_concurrent_allocation.to_bool() {
            UniquePtrAllocationObserver::reset_allocation_observer(
                &raw mut (*this).stress_concurrent_allocation_observer,
                rt::new_at(
                    rt::operator_new(size_of::<StressConcurrentAllocationObserver>())
                        as *mut StressConcurrentAllocationObserver,
                    StressConcurrentAllocationObserver::new(this),
                ) as *mut AllocationObserver,
            );
            Self::add_allocation_observers_to_all_spaces(
                this,
                (*this).stress_concurrent_allocation_observer.get(),
                (*this).stress_concurrent_allocation_observer.get(),
            );
            (*this).need_to_remove_stress_concurrent_allocation_observer = true;
        }
        // Deserialization will never create objects in new space.
        (*this).deserialization_complete = true;
    }

    pub unsafe fn notify_bootstrap_complete(this: *mut Self) {
        // This function is invoked for each native context creation. We are
        // interested only in the first native context.
        if (*this).old_generation_capacity_after_bootstrap == 0 {
            (*this).old_generation_capacity_after_bootstrap = Self::old_generation_capacity(this);
        }
    }

    pub unsafe fn notify_old_generation_expansion(
        this: *mut Self,
        local_heap: *mut LocalHeap,
        space: AllocationSpace,
        chunk_metadata: *mut MutablePage,
        notification_origin: OldGenerationExpansionNotificationOrigin,
    ) {
        // Pages created during bootstrapping may contain immortal immovable objects.
        if !Self::deserialization_complete(this) {
            MutablePage::mark_never_evacuate(chunk_metadata);
        }
        if is_any_code_space(space) {
            Isolate::add_code_memory_chunk(Self::isolate(this), chunk_metadata);
        }
        // Don't notify MemoryReducer when calling from client heap as otherwise not
        // thread safe.
        let memory_reducer_activation_threshold = (1 * MB) as usize;
        if LocalHeap::is_main_thread_for(local_heap, this)
            && !Self::memory_reducer(this).is_null()
            && (*this).old_generation_capacity_after_bootstrap != 0
            && (*this).ms_count == 0
            && Self::old_generation_capacity(this)
                >= (*this).old_generation_capacity_after_bootstrap.wrapping_add(memory_reducer_activation_threshold)
            && matches!(notification_origin, OldGenerationExpansionNotificationOrigin::FromSameHeap)
            && (*V8_FLAGS.p()).memory_reducer_for_small_heaps.to_bool()
        {
            let object = Self::memory_reducer(this);
            ((**(object as *const *const MemoryReducerBaseVtable)).notify_possible_garbage)(object);
        }
    }

    pub unsafe fn set_embedder_roots_handler(this: *mut Self, handler: *mut EmbedderRootsHandler) {
        (*this).embedder_roots_handler = handler;
    }

    pub unsafe fn get_embedder_roots_handler(this: *const Self) -> *mut EmbedderRootsHandler {
        (*this).embedder_roots_handler
    }

    pub unsafe fn attach_cpp_heap(this: *mut Self, cpp_heap: *mut CppHeap) {
        // Only a single CppHeap can be attached at a time.
        check!(!(*this).owning_cpp_heap.to_bool(), c"!owning_cpp_heap_");
        rt::check!(
            Self::incremental_marking(this).is_null()
                || !IncrementalMarking::is_marking(Self::incremental_marking(this)),
            v8_fatal,
            c"incremental_marking() implies !incremental_marking()->IsMarking()"
        );
        cpp_heap::CppHeap::attach_isolate(cpp_heap::CppHeap::from(cpp_heap), Self::isolate(this));
        (*this).cpp_heap = cpp_heap;
    }

    /// Returns the isolate that the CppHeap which allocated the cppgc object
    /// `object` is attached to, or null once it's detached (e.g. in its final GC
    /// during the isolate's teardown).
    pub unsafe fn isolate_for_cpp_heap_finalizers(object: *const rt::c_void) -> *mut Isolate {
        let cpp_heap = (BasePageHandle::heap_handle_const(BasePageHandle::from_payload_2(object)) as *const u8)
            .sub(offset_of!(cpp_heap::CppHeap, base_heap_base.base_heap_handle))
            as *const cpp_heap::CppHeap;
        cpp_heap::CppHeap::isolate(cpp_heap)
    }

    pub unsafe fn overridden_stack_state(this: *const Self) -> optional<EmbedderStackState> {
        if !(*this).embedder_stack_state_origin.to_bool() {
            return optional::<EmbedderStackState>::new_embedder_stack_state();
        }
        optional::from_v_2((*this).embedder_stack_state)
    }

    pub unsafe fn set_stack_start(this: *mut Self) {
        // If no main thread local heap has been set up (we're still in the
        // deserialization process), we don't need to set the stack start.
        if (*this).main_thread_local_heap.is_null() {
            return;
        }
        let actual_stack_start = platform::Stack::get_effective_stack_start().to_void_ptr();
        let check_for_tls = Self::should_check_for_tls_on_stack(this);
        // Because of v8::Locker an isolate might be migrated between threads. In such
        // situations the provided stack start marker should only be used on the right
        // thread.
        if !(*this).stack_start_marker.is_null()
            && actual_stack_start as *const rt::c_void >= (*this).stack_start_marker
            && (*this).stack_start_marker as usize >= get_current_stack_position()
        {
            Stack::set_stack_start(Self::stack(this), (*this).stack_start_marker, check_for_tls);
        } else {
            Stack::set_stack_start(Self::stack(this), actual_stack_start, check_for_tls);
        }
    }

    pub unsafe fn stack(this: *mut Self) -> *mut Stack {
        check_not_null!((*this).main_thread_local_heap, c"(main_thread_local_heap_) != nullptr");
        &raw mut (*(*this).main_thread_local_heap).stack
    }

    pub unsafe fn stack_const(this: *const Self) -> *const Stack {
        check_not_null!((*this).main_thread_local_heap, c"(main_thread_local_heap_) != nullptr");
        &raw const (*(*this).main_thread_local_heap).stack
    }

    pub unsafe fn should_check_for_tls_on_stack(this: *const Self) -> bool {
        let cpp_heap = cpp_heap::CppHeap::from((*this).cpp_heap) as *const cpp_heap::CppHeap;
        if !cpp_heap.is_null() {
            return HeapBase::should_check_for_tls_on_stack(cpp_heap as *const HeapBase);
        }
        true
    }

    /// Sets the tear_down state, so no new GC tasks get posted.
    pub unsafe fn start_tear_down(this: *mut Self) {
        // This may invoke a GC in case marking is running to get us into a
        // well-defined state for tear down.
        cpp_heap::CppHeap::start_detaching_isolate(cpp_heap::CppHeap::from((*this).cpp_heap));
        // Stressing incremental marking should make it likely to force a GC here with
        // a CppHeap present. Stress compaction serves as a more deterministic way to
        // trigger such a GC.
        if (*V8_FLAGS.p()).stress_compaction.to_bool() {
            Self::collect_garbage(
                this,
                AllocationSpace::OLD_SPACE,
                GarbageCollectionReason::Testing,
                NO_GC_CALLBACK_FLAGS,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
                StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::from_move(true),
            );
        }
        // the heap during teardown.
        Self::complete_sweeping_full(this, CompleteSweepingReason::TearDown);
        if (*V8_FLAGS.p()).concurrent_marking.to_bool() {
            ConcurrentMarking::pause(Self::concurrent_marking(this));
        }
        Self::set_gc_state(this, HeapState::TEAR_DOWN);
        // Background threads may allocate and block until GC is performed. However
        // this might never happen when the main thread tries to quit and doesn't
        // process the event queue anymore. Avoid this deadlock by allowing all
        // allocations after tear down was requested to make sure all background
        // threads finish.
        CollectionBarrier::notify_shutdown_requested((*this).collection_barrier.arrow());
        // Main thread isn't going to allocate anymore.
        LocalHeap::free_linear_allocation_areas(Self::main_thread_local_heap(this));
        Self::free_main_thread_linear_allocation_areas(this);
    }

    /// Destroys all data that might require the shared heap.
    pub unsafe fn tear_down_with_shared_heap(this: *mut Self) {
        // Assert that there are no background threads left and no executable memory
        // chunks are unprotected.
        IsolateSafepoint::assert_main_thread_is_only_thread(Self::safepoint(this));
        // Now that all threads are stopped, verify the heap before tearing down the
        // heap/isolate.
        // Might use the external pointer which might be in the shared heap.
        ExternalStringTable::tear_down(&raw mut (*this).external_string_table);
        // Publish shared object worklist for the main thread if incremental marking
        // is enabled for the shared heap.
        MarkingBarrier::publish_shared_if_needed(LocalHeap::marking_barrier(Self::main_thread_local_heap(this)));
    }

    /// Destroys all memory allocated by the heap.
    pub unsafe fn tear_down(this: *mut Self) {
        // Assert that there are no background threads left and no executable memory
        // chunks are unprotected.
        IsolateSafepoint::assert_main_thread_is_only_thread(Self::safepoint(this));
        // It's too late for Heap::verify() here, as parts of the Isolate are
        // already gone by the time this is called.

        if (*V8_FLAGS.p()).fuzzer_gc_analysis.to_bool() {
            if (*V8_FLAGS.p()).stress_marking.to_u32() > 0 {
                Self::print_max_marking_limit_reached(this);
            }
            if Self::is_stressing_scavenge(this) {
                Self::print_max_new_space_size_reached(this);
            }
        }
        cpp_heap::CppHeap::detach_isolate(cpp_heap::CppHeap::from((*this).cpp_heap));
        (*this).cpp_heap = std::ptr::null_mut::<CppHeap>();
        Isolate::run_release_cpp_heap_callback(
            (*this).isolate,
            UniquePtrCppHeap::from_unique_ptr_cpp_heap(&raw mut (*this).owning_cpp_heap),
        );
        UniquePtrMinorGCJob::reset::<()>(&raw mut (*this).minor_gc_job, std::ptr::null_mut::<MinorGCJob>());
        if (*this).need_to_remove_stress_concurrent_allocation_observer {
            Self::remove_allocation_observers_from_all_spaces(
                this,
                (*this).stress_concurrent_allocation_observer.get(),
                (*this).stress_concurrent_allocation_observer.get(),
            );
        }
        UniquePtrAllocationObserver::reset_allocation_observer(
            &raw mut (*this).stress_concurrent_allocation_observer,
            std::ptr::null_mut::<AllocationObserver>(),
        );
        if Self::is_stressing_scavenge(this) {
            MainAllocator::remove_allocation_observer(
                HeapAllocator::new_space_allocator(Self::allocator(this)),
                (*this).stress_scavenge_observer as *mut AllocationObserver,
            );
            if !(*this).stress_scavenge_observer.is_null() {
                ((**((*this).stress_scavenge_observer as *const *const StressScavengeObserverVtable)).delete)(
                    (*this).stress_scavenge_observer,
                );
            }
            (*this).stress_scavenge_observer = std::ptr::null_mut::<StressScavengeObserver>();
        }
        if (*this).mark_compact_collector.to_bool() {
            MarkCompactCollector::tear_down((*this).mark_compact_collector.arrow());
            UniquePtrMarkCompactCollector::reset::<()>(
                &raw mut (*this).mark_compact_collector,
                std::ptr::null_mut::<MarkCompactCollector>(),
            );
        }
        if (*this).minor_mark_sweep_collector.to_bool() {
            MinorMarkSweepCollector::tear_down((*this).minor_mark_sweep_collector.arrow());
            UniquePtrMinorMarkSweepCollector::reset::<()>(
                &raw mut (*this).minor_mark_sweep_collector,
                std::ptr::null_mut::<MinorMarkSweepCollector>(),
            );
        }
        Sweeper::tear_down((*this).sweeper.arrow());
        UniquePtrSweeper::reset::<()>(&raw mut (*this).sweeper, std::ptr::null_mut::<Sweeper>());
        UniquePtrScavengerCollector::reset::<()>(
            &raw mut (*this).scavenger_collector,
            std::ptr::null_mut::<ScavengerCollector>(),
        );
        UniquePtrArrayBufferSweeper::reset::<()>(
            &raw mut (*this).array_buffer_sweeper,
            std::ptr::null_mut::<ArrayBufferSweeper>(),
        );
        UniquePtrIncrementalMarking::reset::<()>(
            &raw mut (*this).incremental_marking,
            std::ptr::null_mut::<IncrementalMarking>(),
        );
        UniquePtrConcurrentMarking::reset::<()>(
            &raw mut (*this).concurrent_marking,
            std::ptr::null_mut::<ConcurrentMarking>(),
        );
        UniquePtrMemoryMeasurement::reset::<()>(
            &raw mut (*this).memory_measurement,
            std::ptr::null_mut::<MemoryMeasurement>(),
        );
        UniquePtrAllocationTrackerForDebugging::reset_allocation_tracker_for_debugging(
            &raw mut (*this).allocation_tracker_for_debugging,
            std::ptr::null_mut::<AllocationTrackerForDebugging>(),
        );
        UniquePtrEphemeronRememberedSet::reset::<()>(
            &raw mut (*this).ephemeron_remembered_set,
            std::ptr::null_mut::<EphemeronRememberedSet>(),
        );
        if !eq_unique_ptr::<MemoryReducerBase, default_delete<MemoryReducerBase>>(
            (*this).memory_reducer,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            UniquePtrMemoryReducerBase::reset_memory_reducer_base(
                &raw mut (*this).memory_reducer,
                std::ptr::null_mut::<MemoryReducerBase>(),
            );
        }
        UniquePtrObjectStats::reset::<()>(&raw mut (*this).live_object_stats, std::ptr::null_mut::<ObjectStats>());
        UniquePtrObjectStats::reset::<()>(&raw mut (*this).dead_object_stats, std::ptr::null_mut::<ObjectStats>());
        (*this).embedder_roots_handler = std::ptr::null_mut::<EmbedderRootsHandler>();
        UniquePtrGCTracer::reset::<()>(&raw mut (*this).tracer, std::ptr::null_mut::<GCTracer>());
        let mut i = AllocationSpace::FIRST_MUTABLE_SPACE as i32;
        while i <= AllocationSpace::LAST_MUTABLE_SPACE as i32 {
            UniquePtrSpace::reset_space(
                (&raw mut (*this).space as *mut UniquePtrSpace).offset(i as isize),
                std::ptr::null_mut::<Space>(),
            );
            i += 1;
        }
        (*this).read_only_space = std::ptr::null_mut::<ReadOnlySpace>();
        MemoryAllocator::tear_down(Self::memory_allocator(this));
        let mut next: *mut StrongRootsEntry = std::ptr::null_mut::<StrongRootsEntry>();
        let mut current = (*this).strong_roots_head;
        while !current.is_null() {
            next = (*current).next;
            if !current.is_null() {
                rt::operator_delete(current as *mut rt::c_void);
            }
            current = next;
        }
        (*this).strong_roots_head = std::ptr::null_mut::<StrongRootsEntry>();
        UniquePtrMemoryAllocator::reset::<()>(
            &raw mut (*this).memory_allocator,
            std::ptr::null_mut::<MemoryAllocator>(),
        );
        UniquePtrHeapLimits::reset_ptr(&raw mut (*this).limits, std::ptr::null_mut::<HeapLimits>());
        UniquePtrHeapProfiler::reset_heap_profiler(
            &raw mut (*this).heap_profiler,
            std::ptr::null_mut::<HeapProfiler>(),
        );
    }

    pub unsafe fn is_free_space_valid(this: *const Self, object: *const FreeSpace) -> bool {
        let free_space_map = Isolate::root(Self::isolate(this), RootIndex::FreeSpaceMap);
        {
            rt::check!(
                !Self::deserialization_complete(this)
                    || HeapObject::map_slot(object as *const HeapObject).contains_map_value(free_space_map.base.ptr()),
                v8_fatal,
                c"!deserialization_complete() || object->map_slot().contains_map_value(free_space_map.ptr())"
            );
        }
        let _cmp = cmp_le_impl_usize_3(
            offset_of!(FreeSpace, next) + TAGGED_SIZE as usize,
            FreeSpace::size_with_relaxed_load_tag(object, RELAXED_LOAD),
        );
        rt::check!(_cmp, v8_fatal, c"__builtin_offsetof(FreeSpace, next_) + kTaggedSize <= object->size(kRelaxedLoad)");
        true
    }

    // ===========================================================================
    // Prologue/epilogue callback methods.========================================
    // ===========================================================================

    pub unsafe fn add_gc_prologue_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        gc_type: GCType,
        data: *mut rt::c_void,
    ) {
        GCCallbacks::add(
            &raw mut (*this).gc_prologue_callbacks,
            callback,
            Self::isolate(this) as *mut v8_isolate::Isolate,
            gc_type,
            data,
        );
    }

    pub unsafe fn remove_gc_prologue_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        GCCallbacks::remove(&raw mut (*this).gc_prologue_callbacks, callback, data);
    }

    pub unsafe fn add_gc_epilogue_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        gc_type: GCType,
        data: *mut rt::c_void,
    ) {
        GCCallbacks::add(
            &raw mut (*this).gc_epilogue_callbacks,
            callback,
            Self::isolate(this) as *mut v8_isolate::Isolate,
            gc_type,
            data,
        );
    }

    pub unsafe fn remove_gc_epilogue_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        GCCallbacks::remove(&raw mut (*this).gc_epilogue_callbacks, callback, data);
    }

    pub unsafe fn add_global_gc_roots_provider(this: *mut Self, provider: *mut GCRootsProvider) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).global_gc_roots_providers_mutex));
        <SmallVector<*mut GCRootsProvider, 4>>::push_back(&raw mut (*this).global_gc_roots_providers, provider);
    }

    pub unsafe fn remove_global_gc_roots_provider(this: *mut Self, provider: *mut GCRootsProvider) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).global_gc_roots_providers_mutex));
        let it = find_ptr::<*mut *mut GCRootsProvider, *const *mut GCRootsProvider, *mut GCRootsProvider>(
            <SmallVector<*mut GCRootsProvider, 4>>::begin(&raw mut (*this).global_gc_roots_providers),
            <SmallVector<*mut GCRootsProvider, 4>>::end(&raw mut (*this).global_gc_roots_providers),
            &raw const provider,
        );
        *it = *<SmallVector<*mut GCRootsProvider, 4>>::back(&raw mut (*this).global_gc_roots_providers);
        <SmallVector<*mut GCRootsProvider, 4>>::pop_back(&raw mut (*this).global_gc_roots_providers, 1);
    }
}

pub unsafe fn compact_weak_array_list(
    heap: *mut Heap,
    array: Handle<WeakArrayList>,
    allocation: AllocationType,
) -> Handle<WeakArrayList> {
    let array_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow().arrow()));
    if array_len == 0 {
        return array;
    }
    let new_length = WeakArrayList::count_live_weak_references(array.arrow().arrow());
    if new_length == array_len {
        return array;
    }
    let new_array = WeakArrayList::ensure_space(
        Heap::isolate(heap),
        Handle::<WeakArrayList>::from_handle::<ReadOnly<WeakArrayList>>(handle::<
            TaggedWeakArrayListReadOnly,
            ReadOnly<WeakArrayList>,
        >(
            ReadOnlyRoots::from_heap(heap).empty_weak_array_list(),
            Heap::isolate(heap),
        )),
        new_length,
        allocation,
    );
    // Allocation might have caused GC and turned some of the elements into
    // cleared weak heap objects. Count the number of live references again and
    // fill in the new array.
    let mut copy_to: u32 = 0;
    for i in 0..array_len {
        let element = WeakArrayList::get(array.arrow().arrow(), i);
        if element.base.is_cleared() {
            continue;
        }
        WeakArrayList::set_maybe_object(
            new_array.arrow().arrow(),
            copy_to,
            element,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        copy_to = copy_to.wrapping_add(1);
    }
    WeakArrayList::set_length(new_array.arrow().arrow(), copy_to);
    new_array
}

impl Heap {
    pub unsafe fn compact_weak_array_lists(this: *mut Self) {
        // Find known PrototypeUsers and compact them.
        rt::scoped!(VectorPrototypeInfo, prototype_infos = VectorPrototypeInfo::new());
        {
            rt::object!(iterator = HeapObjectIterator::construct(this, HeapObjectsFiltering::NoFiltering));
            let mut o = HeapObjectIterator::next(iterator);
            while !o.is_null() {
                if is_prototype_info_heap_object(o) {
                    let prototype_info = cast::<TaggedHeapObject, Tagged<PrototypeInfo>, PrototypeInfo, HeapObject>(o);
                    if is_weak_array_list(PrototypeInfo::prototype_users(prototype_info.arrow()).base) {
                        VectorPrototypeInfo::emplace_back_4::<__split_buffer<Handle<PrototypeInfo>>>(
                            &raw mut prototype_infos,
                            handle::<Tagged<PrototypeInfo>, PrototypeInfo>(prototype_info, Self::isolate(this)),
                        );
                    }
                }
                o = HeapObjectIterator::next(iterator);
            }
        }
        for prototype_info in rt::each(
            VectorPrototypeInfo::begin(&raw mut prototype_infos).__i,
            VectorPrototypeInfo::end(&raw mut prototype_infos).__i,
        ) {
            let array = DirectHandle::<WeakArrayList>::with_object(
                cast::<TaggedSmiUnionWeakArrayList, Tagged<WeakArrayList>, WeakArrayList, Union<Smi, WeakArrayList>>(
                    PrototypeInfo::prototype_users((*prototype_info).arrow().arrow()),
                ),
                Self::isolate(this),
            );
            let new_array = PrototypeUsers::compact(
                array,
                this,
                Some(JSObject::prototype_registry_compaction_callback_plain),
                AllocationType::Old,
            );
            PrototypeInfo::set_prototype_users(
                (*prototype_info).arrow().arrow(),
                TaggedSmiUnionWeakArrayList::from_tagged::<WeakArrayList>(new_array),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        // Find known WeakArrayLists and compact them.
        let mut scripts = Handle::<WeakArrayList>::with_object(Self::script_list(this), Self::isolate(this));
        scripts = compact_weak_array_list(this, scripts, AllocationType::Old);
        Self::set_script_list(this, scripts.deref());
    }

    pub unsafe fn add_retained_maps(
        this: *mut Self,
        context: DirectHandle<NativeContext>,
        maps: ConstVector<Handle<Map>>,
    ) {
        let mut number_of_new_maps: u32 = 0;
        for at_1 in rt::each(maps.begin(), maps.end()) {
            let map = DirectHandle::<Map>::from_handle(*at_1);
            if !Map::is_in_retained_map_list(map.arrow().arrow().arrow()) {
                number_of_new_maps = number_of_new_maps.wrapping_add(1);
            }
        }
        if number_of_new_maps == 0 {
            return;
        }
        let mut array = Handle::<WeakArrayList>::with_object(
            cast::<TaggedObject, Tagged<WeakArrayList>, WeakArrayList, Object>(Context::retained_maps(
                context.arrow().arrow().arrow() as *const Context,
            )),
            Self::isolate(this),
        );
        let array_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow().arrow()));
        let array_cap =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::capacity(array.arrow().arrow()));
        let new_maps_size = number_of_new_maps.wrapping_mul(Self::RETAIN_MAP_ENTRY_SIZE as u32);
        if array_len.wrapping_add(new_maps_size) > array_cap {
            Self::compact_retained_maps(this, array.deref());
        }
        let mut cur_length =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow().arrow()));
        array = WeakArrayList::ensure_space(
            Self::isolate(this),
            array,
            cur_length.wrapping_add(new_maps_size),
            AllocationType::Young,
        );
        if array.deref().base.base.ne(Context::retained_maps(context.arrow().arrow().arrow() as *const Context).base) {
            Context::set_retained_maps(
                context.arrow().arrow().arrow() as *mut Context,
                TaggedObject::from_tagged_impl(array.deref().base.base),
            );
        }
        let raw_array = array.deref();
        for at_2 in rt::each(maps.begin(), maps.end()) {
            let map = DirectHandle::<Map>::from_handle(*at_2);
            if Map::is_in_retained_map_list(map.arrow().arrow().arrow()) {
                continue;
            }
            WeakArrayList::set_maybe_object(
                raw_array.arrow(),
                cur_length,
                TaggedMaybeObject::from_tagged_weak::<Map>(make_weak::<Map>(map.deref())),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            WeakArrayList::set(
                raw_array.arrow(),
                cur_length.wrapping_add(1),
                Smi::from_int((*V8_FLAGS.p()).retain_maps_for_n_gc.to_i32()),
            );
            cur_length = cur_length.wrapping_add(Self::RETAIN_MAP_ENTRY_SIZE as u32);
            WeakArrayList::set_length(raw_array.arrow(), cur_length);
            Map::set_is_in_retained_map_list(map.arrow().arrow().arrow(), true);
        }
    }

    pub unsafe fn compact_retained_maps(this: *mut Self, retained_maps: Tagged<WeakArrayList>) {
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(retained_maps.arrow()));
        let mut new_length: u32 = 0;
        // This loop compacts the array by removing cleared weak cells.
        let mut i: u32 = 0;
        while i < length {
            'next: {
                let maybe_object = WeakArrayList::get(retained_maps.arrow(), i);
                if maybe_object.base.is_cleared() {
                    break 'next;
                }
                let age = WeakArrayList::get(retained_maps.arrow(), i + 1);
                if i != new_length {
                    WeakArrayList::set_maybe_object(
                        retained_maps.arrow(),
                        new_length,
                        maybe_object,
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    WeakArrayList::set_maybe_object(
                        retained_maps.arrow(),
                        new_length.wrapping_add(1),
                        age,
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
                new_length = new_length.wrapping_add(Self::RETAIN_MAP_ENTRY_SIZE as u32);
            }
            i = i.wrapping_add(Self::RETAIN_MAP_ENTRY_SIZE as u32);
        }
        let undefined = ReadOnlyRoots::from_heap(this).undefined_value().base.base;
        for i in new_length..length {
            WeakArrayList::set_maybe_object(
                retained_maps.arrow(),
                i,
                TaggedMaybeObject::from_tagged_heap_object(undefined),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        if new_length != length {
            WeakArrayList::set_length(retained_maps.arrow(), new_length);
        }
    }

    pub unsafe fn fatal_process_out_of_memory(this: *mut Self, location: *const i8) -> ! {
        V8::fatal_process_out_of_memory(Self::isolate(this), location, HEAP_OOM.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckHandleCountVisitor {
    pub base: RootVisitor,
    pub handle_count: isize,
}

impl CheckHandleCountVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: RootVisitor::new(), handle_count: 0 };
        this.base.vptr = &raw const CHECK_HANDLE_COUNT_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const CHECK_HANDLE_COUNT_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        let _cmp = cmp_gt_impl_i32(HandleScope::CHECK_HANDLE_THRESHOLD, (*this).handle_count);
        rt::check!(_cmp, v8_fatal, c"HandleScope::kCheckHandleThreshold > handle_count_");
        RootVisitor::destroy(this as *mut RootVisitor);
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        (*this).handle_count =
            (*this).handle_count.wrapping_add(end.base.sub::<{ SLOT_DATA_SIZE_USIZE }>(start.base) as isize);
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
    unsafe fn destroy(this: *mut CheckHandleCountVisitor) { CheckHandleCountVisitor::destroy(this) }
}

pub static CHECK_HANDLE_COUNT_VISITOR_VTABLE: rt::Const<(rt::VTable<CheckHandleCountVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CheckHandleCountVisitorVtable {
            destroy: CheckHandleCountVisitor::destroy,
            delete: |p0| unsafe {
                CheckHandleCountVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                CheckHandleCountVisitor::visit_root_pointers(
                    p0,
                    Root::root(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::visit_root_pointer(p0 as *mut RootVisitor, Root::root(p1), p2, rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::visit_compressed_root_pointers(
                    p0 as *mut RootVisitor,
                    Root::root(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0 as *mut RootVisitor, SyncTag::sync_tag(p1)) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        },
    },));

impl Heap {
    pub unsafe fn check_handle_count(this: *mut Self) {
        rt::scoped!(CheckHandleCountVisitor, v = CheckHandleCountVisitor::new());
        HandleScopeImplementer::iterate(
            Isolate::handle_scope_implementer((*this).isolate),
            &raw mut v as *mut RootVisitor,
        );
    }

    pub unsafe fn insert_into_remembered_set_from_code(chunk: *mut MutablePage, slot_offset: usize) -> i32 {
        // This is called during runtime by a builtin, therefore it is run in the main
        // thread.
        RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::insert::<
            { AccessMode::NON_ATOMIC as i32 },
            0,
            { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
            0,
        >(chunk, slot_offset);
        0
    }

    pub unsafe fn verify_skipped_write_barrier(object: usize, value: usize) { unreachable!() }

    pub unsafe fn verify_skipped_trusted_write_barrier(object: usize) { unreachable!() }

    pub unsafe fn clear_recorded_slot_range(this: *mut Self, start: usize, end: usize, mode: SlotClearingMode) {
        let chunk = MemoryChunk::from_address(start);
        if !(*chunk).in_young_generation() {
            let page = sbx_cast_ptr::<BasePage, NormalPage, CastTraitsNormalPage>(MemoryChunk::metadata(chunk));
            // This method will be invoked on objects in shared space for
            // internalization and string forwarding during GC.
            if matches!(mode, SlotClearingMode::Unconditional)
                || !MutablePage::sweeping_done(page as *const MutablePage)
            {
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::remove_range::<0>(
                    page as *mut MutablePage,
                    start,
                    end,
                    EmptyBucketMode::KEEP_EMPTY_BUCKETS,
                );
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::remove_range::<1>(
                    page as *mut MutablePage,
                    start,
                    end,
                    EmptyBucketMode::KEEP_EMPTY_BUCKETS,
                );
                RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::remove_range::<3>(
                    page as *mut MutablePage,
                    start,
                    end,
                    EmptyBucketMode::KEEP_EMPTY_BUCKETS,
                );
            }
        }
    }
}

impl PagedSpaceIterator {
    pub unsafe fn next(this: *mut Self) -> *mut PagedSpace {
        while (*this).counter <= AllocationSpace::LAST_GROWABLE_PAGED_SPACE as i32 {
            let space = Heap::paged_space((*this).heap, {
                let v = (*this).counter;
                (*this).counter = v.wrapping_add(1);
                v
            });
            if !space.is_null() {
                return space;
            }
        }
        std::ptr::null_mut::<PagedSpace>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectsFilter {
    pub vptr: *const rt::Table,
}

impl HeapObjectsFilter {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const HEAP_OBJECTS_FILTER_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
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
        type_info: std::ptr::null(),
        slots: HeapObjectsFilterVtable {
            destroy: HeapObjectsFilter::destroy,
            delete: |p0| unsafe {
                HeapObjectsFilter::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            skip_object: |p0, p1| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnreachableObjectsFilter {
    pub base: HeapObjectsFilter,
    pub heap: *mut Heap,
    pub reachable: UnorderedMapHeapObjectTaggedUnorderedSetUniquePtr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitor {
    pub base_object_visitor_with_cage_bases: ObjectVisitorWithCageBases,
    pub base_root_visitor: RootVisitor,
    pub filter: *mut UnreachableObjectsFilter,
    pub marking_stack: VectorHeapObjectTaggedAllocator,
}

impl MarkingVisitor {
    #[inline]
    pub unsafe fn new(filter: *mut UnreachableObjectsFilter) -> Self {
        let mut this = Self {
            base_object_visitor_with_cage_bases: ObjectVisitorWithCageBases::from_heap((*filter).heap),
            base_root_visitor: RootVisitor::new(),
            filter,
            marking_stack: VectorHeapObjectTaggedAllocator::new(),
        };
        this.base_object_visitor_with_cage_bases.base.vptr =
            &raw const MARKING_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this.base_root_visitor.vptr = &raw const MARKING_VISITOR_VTABLE.0.1.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn visit_map_pointer(this: *mut Self, object: TaggedHeapObject) {
        Self::mark_heap_object(this, unchecked_cast_2::<Map, Tagged<Map>>(HeapObject::map(object.arrow())).base);
    }

    #[inline]
    pub unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::mark_pointers_impl_compressed_object_slot(this, start, end);
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        Self::mark_pointers_impl_compressed_maybe_object_slot(this, start, end);
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(
        this: *mut Self,
        host: Tagged<Code>,
        slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
    ) {
        let maybe_code = slot
            .base
            .load_with_cage_base(ObjectVisitorWithCageBases::code_cage_base(this as *const ObjectVisitorWithCageBases));
        let mut heap_object = TaggedHeapObject::new();
        if maybe_code.base.get_heap_object_with_result(&raw mut heap_object) {
            Self::mark_heap_object(this, heap_object);
        }
    }

    #[inline]
    pub unsafe fn visit_code_target(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        let target = InstructionStream::from_target_address(RelocInfo::target_address(rinfo));
        Self::mark_heap_object(this, target.base);
    }

    #[inline]
    pub unsafe fn visit_embedded_pointer(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        Self::mark_heap_object(this, RelocInfo::target_object(rinfo));
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        Self::mark_pointers_impl_full_object_slot(this, start, end);
    }

    #[inline]
    pub unsafe fn visit_compressed_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
        end: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
    ) {
        Self::mark_pointers_impl_off_heap_object_slot(this, start, end);
    }

    #[inline]
    pub unsafe fn transitive_closure(this: *mut Self) {
        while !VectorHeapObjectTaggedAllocator::empty(&raw const (*this).marking_stack) {
            let obj = *VectorHeapObjectTaggedAllocator::back(&raw mut (*this).marking_stack);
            VectorHeapObjectTaggedAllocator::pop_back(&raw mut (*this).marking_stack);
            visit_object(
                Heap::isolate((*(*this).filter).heap),
                obj,
                &raw mut (*this).base_object_visitor_with_cage_bases.base,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn mark_pointers_impl_compressed_maybe_object_slot(
        this: *mut Self,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        // Treat weak references as strong.
        let mut p = start;
        while p.base.lt(end.base) {
            let object =
                p.load_with_cage_base(ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases));
            let mut heap_object = TaggedHeapObject::new();
            if object.base.get_heap_object_with_result(&raw mut heap_object) {
                Self::mark_heap_object(this, heap_object);
            }
            SlotBaseCompressedMaybeObjectSlot::inc(&raw mut p as *mut SlotBaseCompressedMaybeObjectSlot);
        }
    }

    #[inline(always)]
    pub unsafe fn mark_pointers_impl_compressed_object_slot(
        this: *mut Self,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        // Treat weak references as strong.
        let mut p = start;
        while p.base.lt(end.base) {
            let object =
                p.load_with_cage_base(ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases));
            let mut heap_object = TaggedHeapObject::new();
            if object.base.get_heap_object_with_result(&raw mut heap_object) {
                Self::mark_heap_object(this, heap_object);
            }
            SlotBaseCompressedObjectSlot::inc(&raw mut p as *mut SlotBaseCompressedObjectSlot);
        }
    }

    #[inline(always)]
    pub unsafe fn mark_pointers_impl_full_object_slot(this: *mut Self, start: FullObjectSlot, end: FullObjectSlot) {
        // Treat weak references as strong.
        let mut p = start;
        while p.base.lt(end.base) {
            let object =
                p.load_with_cage_base(ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases));
            let mut heap_object = TaggedHeapObject::new();
            if object.base.get_heap_object_with_result(&raw mut heap_object) {
                Self::mark_heap_object(this, heap_object);
            }
            SlotBaseFullObjectSlot::inc_2(&raw mut p as *mut SlotBaseFullObjectSlot);
        }
    }

    #[inline(always)]
    pub unsafe fn mark_pointers_impl_off_heap_object_slot(
        this: *mut Self,
        start: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
        end: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
    ) {
        // Treat weak references as strong.
        let mut p = start;
        while p.base.base.lt(end.base.base) {
            let object = p
                .base
                .load_with_cage_base(ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases));
            let mut heap_object = TaggedHeapObject::new();
            if object.base.get_heap_object_with_result(&raw mut heap_object) {
                Self::mark_heap_object(this, heap_object);
            }
            SlotBaseOffHeapObjectSlot::inc(&raw mut p as *mut SlotBaseOffHeapObjectSlot);
        }
    }

    #[inline(always)]
    pub unsafe fn mark_heap_object(this: *mut Self, heap_object: TaggedHeapObject) {
        if is_inaccessible(heap_object) {
            return;
        }
        if UnreachableObjectsFilter::mark_as_reachable((*this).filter, heap_object) {
            VectorHeapObjectTaggedAllocator::push_back(&raw mut (*this).marking_stack, heap_object);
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
    unsafe fn destroy(this: *mut MarkingVisitor) { MarkingVisitor::destroy(this) }
}

impl UnreachableObjectsFilter {
    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        *(this as *mut HeapObjectsFilter) = HeapObjectsFilter::new();
        (*this).base.vptr = &raw const UNREACHABLE_OBJECTS_FILTER_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
        (*this).reachable = UnorderedMapHeapObjectTaggedUnorderedSetUniquePtr::new();
        Self::mark_reachable_objects(this);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const UNREACHABLE_OBJECTS_FILTER_VTABLE.0.0.slots as *const rt::Table;
        UnorderedMapHeapObjectTaggedUnorderedSetUniquePtr::destroy_4(&raw mut (*this).reachable);
        HeapObjectsFilter::destroy(this as *mut HeapObjectsFilter);
    }

    #[inline]
    pub unsafe fn skip_object(this: *mut Self, object: TaggedHeapObject) -> bool {
        // Space object iterators should skip free space or filler objects.
        // If the bucket corresponding to the object's chunk does not exist, or the
        // object is not found in the bucket, return true.
        let chunk = BasePage::from_heap_object_isolate(Heap::isolate((*this).heap), object);
        let it = UnorderedMapHeapObjectTaggedUnorderedSetUniquePtr::find(&raw mut (*this).reachable, &raw const chunk);
        if unordered_map::eq::<*mut BasePage, UniquePtrHeapObjectTaggedUnorderedSet>(
            it,
            UnorderedMapHeapObjectTaggedUnorderedSetUniquePtr::end(&raw mut (*this).reachable),
        ) {
            return true;
        }
        !UnorderedSetHeapObject::contains((*it.arrow()).second.arrow(), &raw const object)
    }

    #[inline]
    pub unsafe fn mark_as_reachable(this: *mut Self, object: TaggedHeapObject) -> bool {
        // If the bucket corresponding to the object's chunk does not exist, then
        // create an empty bucket.
        let mut chunk = BasePage::from_heap_object_isolate(Heap::isolate((*this).heap), object);
        let mut it =
            UnorderedMapHeapObjectTaggedUnorderedSetUniquePtr::find(&raw mut (*this).reachable, &raw const chunk);
        if unordered_map::eq::<*mut BasePage, UniquePtrHeapObjectTaggedUnorderedSet>(
            it,
            UnorderedMapHeapObjectTaggedUnorderedSetUniquePtr::end(&raw mut (*this).reachable),
        ) {
            it = UnorderedMapHeapObjectTaggedUnorderedSetUniquePtr::emplace::<
                *mut *mut BasePage,
                *mut UniquePtrHeapObjectTaggedUnorderedSet,
                *mut *mut BasePage,
                UniquePtrHeapObjectTaggedUnorderedSet,
            >(
                &raw mut (*this).reachable,
                &raw mut chunk,
                &mut rt::scoped(make_unique::<UnorderedSetHeapObject>(UnorderedSetHeapObject::new())).0,
            )
            .first;
        }
        // Insert the object if not present; return whether it was indeed inserted.
        UnorderedSetHeapObject::insert_x((*it.arrow()).second.arrow(), &raw const object).second
    }
}

impl MarkingVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_object_visitor_with_cage_bases.base.vptr =
            &raw const MARKING_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_root_visitor.vptr = &raw const MARKING_VISITOR_VTABLE.0.1.slots as *const rt::Table;
        VectorHeapObjectTaggedAllocator::destroy(&raw mut (*this).marking_stack);
        RootVisitor::destroy(&raw mut (*this).base_root_visitor);
        ObjectVisitorWithCageBases::destroy(this as *mut ObjectVisitorWithCageBases);
    }
}

pub static MARKING_VISITOR_VTABLE: rt::Const<(rt::VTable<MarkingVisitorVtable>, rt::VTable<RootVisitorVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: MarkingVisitorVtable {
                destroy: MarkingVisitor::destroy,
                delete: |p0| unsafe {
                    MarkingVisitor::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                visit_pointers: |p0, p1, p2, p3| unsafe {
                    MarkingVisitor::visit_pointers(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
                },
                visit_pointers_2: |p0, p1, p2, p3| unsafe {
                    MarkingVisitor::visit_pointers_compressed_maybe_object_slot(
                        p0,
                        rt::same_bytes(p1),
                        rt::same_bytes(p2),
                        rt::same_bytes(p3),
                    )
                },
                visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                    MarkingVisitor::visit_instruction_stream_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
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
                    MarkingVisitor::visit_code_target(p0, rt::same_bytes(p1), p2)
                },
                visit_embedded_pointer: |p0, p1, p2| unsafe {
                    MarkingVisitor::visit_embedded_pointer(p0, rt::same_bytes(p1), p2)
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
                    ObjectVisitor::visit_cpp_heap_pointer(
                        p0 as *mut ObjectVisitor,
                        rt::same_bytes(p1),
                        rt::same_bytes(p2),
                    )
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
                    ObjectVisitor::visit_protected_pointer(
                        p0 as *mut ObjectVisitor,
                        rt::same_bytes(p1),
                        rt::same_bytes(p2),
                    )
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
                visit_map_pointer: |p0, p1| unsafe { MarkingVisitor::visit_map_pointer(p0, rt::same_bytes(p1)) },
                visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                    MarkingVisitor::visit_root_pointers(p0, Root::root(p1), p2, rt::same_bytes(p3), rt::same_bytes(p4))
                },
                visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                    MarkingVisitor::visit_compressed_root_pointers(
                        p0,
                        Root::root(p1),
                        p2,
                        rt::same_bytes(p3),
                        rt::same_bytes(p4),
                    )
                },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(MarkingVisitor, base_root_visitor) as isize),
            type_info: std::ptr::null(),
            slots: RootVisitorVtable {
                destroy: |p0| unsafe {
                    MarkingVisitor::destroy(
                        (p0 as *mut u8).sub(offset_of!(MarkingVisitor, base_root_visitor)) as *mut MarkingVisitor
                    )
                },
                delete: |p0| unsafe {
                    MarkingVisitor::destroy(
                        (p0 as *mut u8).sub(offset_of!(MarkingVisitor, base_root_visitor)) as *mut MarkingVisitor
                    );
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(MarkingVisitor, base_root_visitor)) as *mut rt::c_void
                    );
                },
                visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                    MarkingVisitor::visit_root_pointers(
                        (p0 as *mut u8).sub(offset_of!(MarkingVisitor, base_root_visitor)) as *mut MarkingVisitor,
                        Root::root(p1),
                        p2,
                        rt::same_bytes(p3),
                        rt::same_bytes(p4),
                    )
                },
                visit_root_pointer: |p0, p1, p2, p3| unsafe {
                    RootVisitor::visit_root_pointer(p0, Root::root(p1), p2, rt::same_bytes(p3))
                },
                visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                    MarkingVisitor::visit_compressed_root_pointers(
                        (p0 as *mut u8).sub(offset_of!(MarkingVisitor, base_root_visitor)) as *mut MarkingVisitor,
                        Root::root(p1),
                        p2,
                        rt::same_bytes(p3),
                        rt::same_bytes(p4),
                    )
                },
                visit_running_code: |p0, p1, p2| unsafe {
                    RootVisitor::visit_running_code(p0, rt::same_bytes(p1), rt::same_bytes(p2))
                },
                synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0, SyncTag::sync_tag(p1)) },
                collector: |p0| unsafe { RootVisitor::collector(p0) as i32 },
            },
        },
    ));

impl UnreachableObjectsFilter {
    #[inline]
    pub unsafe fn mark_reachable_objects(this: *mut Self) {
        rt::scoped!(MarkingVisitor, visitor = MarkingVisitor::new(this));
        Stack::set_marker_if_needed_and_callback_mark_reachable_objects_closure(
            Heap::stack((*this).heap),
            MarkReachableObjectsClosure { this_: this, visitor: &raw mut visitor },
        );
        MarkingVisitor::transitive_closure(&raw mut visitor);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkReachableObjectsClosure {
    pub this_: *mut UnreachableObjectsFilter,
    pub visitor: *mut MarkingVisitor,
}

impl MarkReachableObjectsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        Heap::iterate_roots(
            (*(*this).this_).heap,
            &raw mut (*(*this).visitor).base_root_visitor,
            <EnumSet<SkipRoot>>::new(),
            IterateRootsMode::MainIsolate,
        );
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
        type_info: std::ptr::null(),
        slots: UnreachableObjectsFilterVtable {
            destroy: UnreachableObjectsFilter::destroy,
            delete: |p0| unsafe {
                UnreachableObjectsFilter::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            skip_object: |p0, p1| unsafe { UnreachableObjectsFilter::skip_object(p0, rt::same_bytes(p1)) },
        },
    },));

impl Construct<Heap> for UnreachableObjectsFilter {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, heap: *mut Heap) { UnreachableObjectsFilter::construct(this, heap) }
}

impl HeapObjectIterator {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, filtering: HeapObjectsFiltering) {
        let p = rt::operator_new(size_of::<SafepointScope>()) as *mut SafepointScope;
        SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
            p,
            Heap::isolate(heap),
            GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE,
        );
        Self::construct_with_safepoint_scope_or_nullptr(this, heap, p, filtering);
    }

    /// .. when already in a SafepointScope:
    pub unsafe fn construct_with_safepoint_scope(
        this: *mut Self,
        heap: *mut Heap,
        safepoint_scope: *const SafepointScope,
        filtering: HeapObjectsFiltering,
    ) {
        Self::construct_with_safepoint_scope_or_nullptr(this, heap, std::ptr::null_mut::<SafepointScope>(), filtering);
    }

    pub unsafe fn construct_with_safepoint_scope_or_nullptr(
        this: *mut Self,
        heap: *mut Heap,
        safepoint_scope_or_nullptr: *mut SafepointScope,
        filtering: HeapObjectsFiltering,
    ) {
        (*this).heap = heap;
        (*this).safepoint_scope = UniquePtrSafepointScope::with_p(safepoint_scope_or_nullptr);
        (*this).filter = UniquePtrHeapObjectsFilter::new();
        SpaceIterator::construct(&raw mut (*this).space_iterator, (*this).heap);
        (*this).object_iterator = UniquePtrObjectIterator::new();
        Heap::make_heap_iterable((*this).heap, CompleteSweepingReason::HeapObjectIterator);
        match filtering {
            HeapObjectsFiltering::FilterUnreachable => {
                UniquePtrHeapObjectsFilter::assign::<UnreachableObjectsFilter, default_delete<UnreachableObjectsFilter>>(
                    &raw mut (*this).filter,
                    &mut rt::scoped(make_unique_4::<Heap, UnreachableObjectsFilter>((*this).heap)).0,
                );
            }
            _ => {}
        }
        // Start the iteration.
        check!(SpaceIterator::has_next(&raw mut (*this).space_iterator), c"space_iterator_.HasNext()");
        let object = SpaceIterator::next(&raw mut (*this).space_iterator);
        UniquePtrObjectIterator::assign_move::<(), ()>(
            &raw mut (*this).object_iterator,
            &mut rt::scoped(((**(object as *const *const SpaceVtable)).get_object_iterator)(object, (*this).heap)).0,
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrObjectIterator::destroy::<(), (), ()>(&raw mut (*this).object_iterator);
        SpaceIterator::destroy(&raw mut (*this).space_iterator);
        UniquePtrHeapObjectsFilter::destroy::<(), (), ()>(&raw mut (*this).filter);
        UniquePtrSafepointScope::destroy_2::<()>(&raw mut (*this).safepoint_scope);
    }

    pub unsafe fn next(this: *mut Self) -> TaggedHeapObject {
        if !(*this).filter.to_bool() {
            return Self::next_object(this);
        }
        let mut obj = Self::next_object(this);
        while !obj.is_null() && {
            let object = (*this).filter.arrow();
            UnreachableObjectsFilter::skip_object(object as *mut UnreachableObjectsFilter, obj)
        } {
            obj = Self::next_object(this);
        }
        obj
    }
}

impl Next for HeapObjectIterator {
    #[inline(always)]
    unsafe fn next(this: *mut Self) -> TaggedHeapObject { HeapObjectIterator::next(this) }
}

impl HeapObjectIterator {
    pub unsafe fn next_object(this: *mut Self) -> TaggedHeapObject {
        // No iterator means we are done.
        if !(*this).object_iterator.to_bool() {
            return TaggedHeapObject::new();
        }
        let object = (*this).object_iterator.arrow();
        let mut obj: TaggedHeapObject = ((**(object as *const *const ObjectIteratorVtable)).next)(object);
        // If the current iterator has more objects we are fine.
        if !obj.is_null() {
            return obj;
        }
        // Go though the spaces looking for one that has objects.
        while SpaceIterator::has_next(&raw mut (*this).space_iterator) {
            let object_2 = SpaceIterator::next(&raw mut (*this).space_iterator);
            UniquePtrObjectIterator::assign_move::<(), ()>(
                &raw mut (*this).object_iterator,
                &mut rt::scoped(((**(object_2 as *const *const SpaceVtable)).get_object_iterator)(
                    object_2,
                    (*this).heap,
                ))
                .0,
            );
            let object_3 = (*this).object_iterator.arrow();
            obj = ((**(object_3 as *const *const ObjectIteratorVtable)).next)(object_3);
            if !obj.is_null() {
                return obj;
            }
        }
        // Done with the last space.
        UniquePtrObjectIterator::reset_object_iterator(
            &raw mut (*this).object_iterator,
            std::ptr::null_mut::<ObjectIterator>(),
        );
        TaggedHeapObject::new()
    }
}

impl Heap {
    pub unsafe fn update_total_gc_time(this: *mut Self, duration: TimeDelta) {
        TimeDelta::add_assign(&raw mut (*this).total_gc_time_ms, duration);
    }

    pub unsafe fn get_external_strin_bytes_for_testing(this: *const Self) -> usize {
        ExternalStringTable::get_bytes(&raw const (*this).external_string_table)
    }
}

impl ExternalStringTable {
    /// Restores internal invariant and gets rid of collected strings. Must be
    /// called after each Iterate*() that modified the strings.
    pub unsafe fn clean_up(this: *mut Self) {
        let mut last: usize = 0;
        let mut bytes: usize = 0;
        let mut i: usize = 0;
        while i < VectorTaggedImpl::size(&raw const (*this).old_strings) {
            'next: {
                let o = TaggedObject::from_tagged_impl(*VectorTaggedImpl::index(&raw mut (*this).old_strings, i));
                if is_the_hole_object(o) {
                    break 'next;
                }
                // The real external string is already in one of these vectors and was or
                // will be processed. Re-processing it will add a duplicate to the vector.
                if is_thin_string(o) {
                    break 'next;
                }
                *VectorTaggedImpl::index(&raw mut (*this).old_strings, last) = o.base;
                last = last.wrapping_add(1);
                bytes = bytes.wrapping_add(String::length(
                    cast::<TaggedObject, Tagged<ExternalString>, ExternalString, Object>(o).arrow() as *const String,
                ) as usize);
            }
            i += 1;
        }
        VectorTaggedImpl::resize(&raw mut (*this).old_strings, last);
        (*this).bytes = bytes;
        if FlagValues::VERIFY_HEAP.to_bool() {
            Self::verify(this);
        }
    }

    /// Finalize all registered external strings and clear tables.
    pub unsafe fn tear_down(this: *mut Self) {
        // The resources must be unaccounted while the isolate is alive, which the
        // resource wrapper finalizers can't guarantee: the CppHeap may outlive it.
        // TODO(crbug.com/562847435): Find a better solution.
        let mut i: usize = 0;
        while i < VectorTaggedImpl::size(&raw const (*this).old_strings) {
            'next: {
                let o = TaggedObject::from_tagged_impl(*VectorTaggedImpl::index(&raw mut (*this).old_strings, i));
                // Dont finalize thin strings.
                if is_thin_string(o) {
                    break 'next;
                }
                let wrapper = ExternalString::resource_wrapper(
                    cast::<TaggedObject, Tagged<ExternalString>, ExternalString, Object>(o).arrow(),
                    Heap::isolate((*this).heap),
                );
                if !wrapper.is_null() {
                    ExternalStringResourceWrapper::dispose_resource(wrapper);
                }
            }
            i += 1;
        }
        VectorTaggedImpl::clear(&raw mut (*this).old_strings);
    }
}

impl Heap {
    /// For post mortem debugging.
    pub unsafe fn remember_unmapped_page(this: *mut Self, mut page: usize, compacted: bool) {
        // Tag the page pointer to make it findable in the dump file.
        if compacted {
            page ^= (0xC1EAD & (NormalPage::PAGE_SIZE - 1)) as usize; // Cleared.
        } else {
            page ^= (0x1D1ED & (NormalPage::PAGE_SIZE - 1)) as usize; // I died.
        }
        *(&raw mut (*this).remembered_unmapped_pages as *mut usize)
            .offset((*this).remembered_unmapped_pages_index as isize) = page;
        (*this).remembered_unmapped_pages_index = (*this).remembered_unmapped_pages_index.wrapping_add(1);
        (*this).remembered_unmapped_pages_index %= Self::REMEMBERED_UNMAPPED_PAGES;
    }

    pub unsafe fn update_external_memory(this: *mut Self, delta: isize) -> usize {
        let total_before = AtomicBaseTrue::<usize>::fetch_add(
            &raw mut (*this).external_memory_total.base,
            delta as usize,
            MEMORY_ORDER_RELAXED,
        );
        let _cmp = cmp_ge_impl_isize(total_before as isize, delta.wrapping_neg());
        rt::check!(_cmp, v8_fatal, c"static_cast<int64_t>(total_before) >= -delta");
        let total_after = total_before.wrapping_add(delta as usize);
        let low_since_mark_compact = HeapLimits::external_memory_low_since_last_gc(Self::limits(this));
        if total_after < low_since_mark_compact {
            HeapLimits::update_external_memory_low_since_last_gc(Self::limits(this), total_after);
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
        let space: AllocationSpace = if this == LocalHeap::heap(local_heap) {
            AllocationSpace::OLD_SPACE
        } else {
            AllocationSpace::SHARED_SPACE
        };
        if Self::reached_heap_limit(this) {
            Self::collect_garbage_with_retry(this, local_heap, space, GarbageCollectionReason::ExternalMemoryPressure);
        } else if total_after > Self::external_memory_limit_for_interrupt(this) {
            HeapLimits::update_external_memory_limit_for_interrupt(Self::limits(this), Self::external_memory(this));
            let gc_callback_flags_for_external_memory =
                GC_CALLBACK_FLAG_SYNCHRONOUS_PHANTOM_CALLBACK_PROCESSING | GC_CALLBACK_FLAG_COLLECT_ALL_EXTERNAL_MEMORY;
            Self::start_incremental_marking_if_allocation_limit_is_reached(
                this,
                local_heap,
                Self::gc_flags_for_incremental_marking(this),
                gc_callback_flags_for_external_memory,
            );
            if IncrementalMarking::is_major_marking(Self::incremental_marking(this))
                && Self::allocation_limit_overshot_by_large_margin(this)
            {
                Self::collect_garbage_with_retry(
                    this,
                    local_heap,
                    space,
                    GarbageCollectionReason::ExternalMemoryPressure,
                );
            }
        }
        total_after
    }

    pub unsafe fn backing_store_bytes(this: *const Self) -> usize {
        ExternalStringTable::get_bytes(&raw const (*this).external_string_table)
            .wrapping_add(ArrayBufferSweeper::get_bytes((*this).array_buffer_sweeper.arrow()))
    }

    pub unsafe fn register_strong_roots(
        this: *mut Self,
        label: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) -> *mut StrongRootsEntry {
        // We're either on the main thread, or in a background thread with an active
        // local heap.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).strong_roots_mutex));
        let entry = rt::new_at(
            rt::operator_new(size_of::<StrongRootsEntry>()) as *mut StrongRootsEntry,
            StrongRootsEntry::new(label),
        );
        (*entry).start = start;
        (*entry).end = end;
        (*entry).prev = std::ptr::null_mut::<StrongRootsEntry>();
        (*entry).next = (*this).strong_roots_head;
        if !(*this).strong_roots_head.is_null() {
            (*(*this).strong_roots_head).prev = entry;
        }
        (*this).strong_roots_head = entry;
        entry
    }

    pub unsafe fn update_strong_roots(
        this: *mut Self,
        entry: *mut StrongRootsEntry,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        (*entry).start = start;
        (*entry).end = end;
    }

    pub unsafe fn unregister_strong_roots(this: *mut Self, entry: *mut StrongRootsEntry) {
        // We're either on the main thread, or in a background thread with an active
        // local heap.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).strong_roots_mutex));
        let prev = (*entry).prev;
        let next = (*entry).next;
        if !prev.is_null() {
            (*prev).next = next;
        }
        if !next.is_null() {
            (*next).prev = prev;
        }
        if (*this).strong_roots_head == entry {
            (*this).strong_roots_head = next;
        }
        if !entry.is_null() {
            rt::operator_delete(entry as *mut rt::c_void);
        }
    }

    pub unsafe fn set_builtins_constants_table_2(this: *mut Self, cache: Tagged<FixedArray>) {
        Self::set_builtins_constants_table(this, cache);
    }

    pub unsafe fn set_detached_contexts_2(this: *mut Self, detached_contexts: Tagged<WeakArrayList>) {
        Self::set_detached_contexts(this, detached_contexts);
    }

    pub unsafe fn has_dirty_js_finalization_registries(this: *mut Self) -> bool {
        !is_undefined_object(Self::dirty_js_finalization_registries_list(this))
    }

    pub unsafe fn post_finalization_registry_cleanup_task_if_needed(this: *mut Self) {
        // Only one cleanup task is posted at a time.
        if !Self::has_dirty_js_finalization_registries(this) || (*this).is_finalization_registry_cleanup_task_posted {
            return;
        }
        rt::scoped!(
            UniquePtrFinalizationRegistryCleanupTask,
            task = make_unique_4::<Self, FinalizationRegistryCleanupTask>(this)
        );
        TaskRunner::post_non_nestable_task(
            (*this).task_runner.arrow(),
            UniquePtrTask::from_unique_ptr_finalization_registry_cleanup_task(&raw mut task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_174_VALUE.p() }),
        );
        (*this).is_finalization_registry_cleanup_task_posted = true;
    }

    pub unsafe fn enqueue_dirty_js_finalization_registry(
        this: *mut Self,
        finalization_registry: Tagged<JSFinalizationRegistry>,
        gc_notify_updated_slot: *mut function_106,
        write_barrier_mode: WriteBarrierMode,
    ) {
        // Add a FinalizationRegistry to the tail of the dirty list.
        JSFinalizationRegistry::set_scheduled_for_cleanup(finalization_registry.arrow(), true);
        if is_undefined_object(Self::dirty_js_finalization_registries_list_tail(this)) {
            Self::set_dirty_js_finalization_registries_list(
                this,
                TaggedObject::from_tagged_impl(finalization_registry.base.base),
            );
            // dirty_js_finalization_registries_list is rescanned by
            // process_weak_list_roots.
        } else {
            let tail = cast::<TaggedObject, Tagged<JSFinalizationRegistry>, JSFinalizationRegistry, Object>(
                Self::dirty_js_finalization_registries_list_tail(this),
            );
            JSFinalizationRegistry::set_next_dirty(
                tail.arrow(),
                TaggedJSFinalizationRegistry::from_tagged::<JSFinalizationRegistry>(finalization_registry),
                write_barrier_mode,
            );
            function_106::call_2(
                gc_notify_updated_slot,
                tail.base,
                HeapObject::raw_field(
                    tail.arrow() as *const HeapObject,
                    offset_of!(JSFinalizationRegistry, next_dirty) as i32,
                ),
                finalization_registry.base,
            );
        }
        Self::set_dirty_js_finalization_registries_list_tail(
            this,
            TaggedObject::from_tagged_impl(finalization_registry.base.base),
        );
        // dirty_js_finalization_registries_list_tail is rescanned by
        // process_weak_list_roots.
    }

    pub unsafe fn dequeue_dirty_js_finalization_registry(this: *mut Self) -> MaybeDirectHandle<JSFinalizationRegistry> {
        // Take a FinalizationRegistry from the head of the dirty list for fairness.
        if Self::has_dirty_js_finalization_registries(this) {
            let head = DirectHandle::<JSFinalizationRegistry>::with_object(
                cast::<TaggedObject, Tagged<JSFinalizationRegistry>, JSFinalizationRegistry, Object>(
                    Self::dirty_js_finalization_registries_list(this),
                ),
                Self::isolate(this),
            );
            Self::set_dirty_js_finalization_registries_list(
                this,
                TaggedObject::from_tagged_impl(
                    JSFinalizationRegistry::next_dirty(head.arrow().arrow().arrow()).base.base,
                ),
            );
            JSFinalizationRegistry::set_next_dirty(
                head.arrow().arrow().arrow(),
                TaggedJSFinalizationRegistry::from_tagged_read_only::<Undefined>(
                    ReadOnlyRoots::from_heap(this).undefined_value(),
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            if head.deref().base.base.eq(Self::dirty_js_finalization_registries_list_tail(this).base) {
                Self::set_dirty_js_finalization_registries_list_tail(
                    this,
                    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_heap(this).undefined_value().base.base.base),
                );
            }
            return MaybeDirectHandle::from_direct_handle(head);
        }
        MaybeDirectHandle::new()
    }

    /// Called from Heap::notify_context_disposed to remove all
    /// FinalizationRegistries with {context} from the dirty list when the context
    /// e.g. navigates away or is detached. If the dirty list is empty afterwards,
    /// the cleanup task is aborted if needed.
    pub unsafe fn remove_dirty_finalization_registries_on_context(this: *mut Self, context: Tagged<NativeContext>) {
        let isolate = Self::isolate(this);
        let mut prev =
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
        let mut current = Self::dirty_js_finalization_registries_list(this);
        while !is_undefined_object(current) {
            let finalization_registry =
                cast::<TaggedObject, Tagged<JSFinalizationRegistry>, JSFinalizationRegistry, Object>(current);
            if JSFinalizationRegistry::native_context(finalization_registry.arrow()).base.base.eq(context.base.base) {
                if is_undefined_object(prev) {
                    Self::set_dirty_js_finalization_registries_list(
                        this,
                        TaggedObject::from_tagged_impl(
                            JSFinalizationRegistry::next_dirty(finalization_registry.arrow()).base.base,
                        ),
                    );
                } else {
                    JSFinalizationRegistry::set_next_dirty(
                        cast::<TaggedObject, Tagged<JSFinalizationRegistry>, JSFinalizationRegistry, Object>(prev)
                            .arrow(),
                        JSFinalizationRegistry::next_dirty(finalization_registry.arrow()),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
                JSFinalizationRegistry::set_scheduled_for_cleanup(finalization_registry.arrow(), false);
                TaggedObject::assign(
                    &raw mut current,
                    JSFinalizationRegistry::next_dirty(finalization_registry.arrow()).base.base,
                );
                JSFinalizationRegistry::set_next_dirty(
                    finalization_registry.arrow(),
                    TaggedJSFinalizationRegistry::from_tagged_read_only::<Undefined>(
                        ReadOnlyRoots::from_isolate(isolate).undefined_value(),
                    ),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            } else {
                prev = current;
                TaggedObject::assign(
                    &raw mut current,
                    JSFinalizationRegistry::next_dirty(finalization_registry.arrow()).base.base,
                );
            }
        }
        Self::set_dirty_js_finalization_registries_list_tail(this, prev);
    }

    pub unsafe fn keep_during_job(this: *mut Self, target: DirectHandle<HeapObject>) {
        let mut table: Handle<OrderedHashSet> = if is_undefined(Self::weak_refs_keep_during_job(this)) {
            Factory::new_ordered_hash_set(Isolate::factory(Self::isolate(this)))
        } else {
            handle::<Tagged<OrderedHashSet>, OrderedHashSet>(
                cast::<TaggedHeapObject, Tagged<OrderedHashSet>, OrderedHashSet, HeapObject>(
                    Self::weak_refs_keep_during_job(this),
                ),
                Self::isolate(this),
            )
        };
        let maybe_table = OrderedHashSet::add_handle(
            Self::isolate(this),
            table,
            DirectHandle::<Object>::from_direct_handle_heap_object(target),
        );
        if !maybe_table.to_handle(&raw mut table) {
            Self::fatal_process_out_of_memory(this, c"Fatal JavaScript error: Too many distinct WeakRef objects created or dereferenced during single event loop turn.".as_ptr());
        }
        Self::set_weak_refs_keep_during_job(this, table.deref().base);
    }

    pub unsafe fn clear_kept_objects(this: *mut Self) {
        Self::set_weak_refs_keep_during_job(
            this,
            ReadOnlyRoots::from_isolate(Self::isolate(this)).undefined_value().base.base,
        );
    }

    // ===========================================================================
    // Object statistics tracking. ===============================================
    // ===========================================================================

    /// Returns the number of buckets used by object statistics tracking during a
    /// major GC. Note that the following methods fail gracefully when the bounds
    /// are exceeded though.
    pub unsafe fn number_of_tracked_heap_object_types(this: *mut Self) -> usize {
        ObjectStats::OBJECT_STATS_COUNT as usize
    }

    /// Returns object statistics about count and size at the last major GC.
    /// Objects are being grouped into buckets that roughly resemble existing
    /// instance types.
    pub unsafe fn object_count_at_last_gc(this: *mut Self, index: usize) -> usize {
        if eq_unique_ptr::<ObjectStats, default_delete<ObjectStats>>(
            (*this).live_object_stats,
            std::ptr::null_mut::<rt::c_void>(),
        ) || index >= ObjectStats::OBJECT_STATS_COUNT as usize
        {
            return 0;
        }
        ObjectStats::object_count_last_gc((*this).live_object_stats.arrow(), index)
    }

    pub unsafe fn object_size_at_last_gc(this: *mut Self, index: usize) -> usize {
        if eq_unique_ptr::<ObjectStats, default_delete<ObjectStats>>(
            (*this).live_object_stats,
            std::ptr::null_mut::<rt::c_void>(),
        ) || index >= ObjectStats::OBJECT_STATS_COUNT as usize
        {
            return 0;
        }
        ObjectStats::object_size_last_gc((*this).live_object_stats.arrow(), index)
    }

    /// Retrieves names of buckets used by object statistics tracking.
    pub unsafe fn get_object_type_name(
        this: *mut Self,
        index: usize,
        object_type: *mut *const i8,
        object_sub_type: *mut *const i8,
    ) -> bool {
        if index >= ObjectStats::OBJECT_STATS_COUNT as usize {
            return false;
        }
        match index as i32 {
            0 /* INTERNALIZED_TWO_BYTE_STRING_TYPE */ => {
                *object_type = c"INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2 /* EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE */ => {
                *object_type = c"EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            8 /* INTERNALIZED_ONE_BYTE_STRING_TYPE */ => {
                *object_type = c"INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            10 /* EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE */ => {
                *object_type = c"EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            18 /* UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE */ => {
                *object_type = c"UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            26 /* UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE */ => {
                *object_type = c"UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            64 /* SEQ_TWO_BYTE_STRING_TYPE */ => {
                *object_type = c"SEQ_TWO_BYTE_STRING_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            65 /* CONS_TWO_BYTE_STRING_TYPE */ => {
                *object_type = c"CONS_TWO_BYTE_STRING_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            66 /* EXTERNAL_TWO_BYTE_STRING_TYPE */ => {
                *object_type = c"EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            67 /* SLICED_TWO_BYTE_STRING_TYPE */ => {
                *object_type = c"SLICED_TWO_BYTE_STRING_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            69 /* THIN_TWO_BYTE_STRING_TYPE */ => {
                *object_type = c"THIN_TWO_BYTE_STRING_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            72 /* SEQ_ONE_BYTE_STRING_TYPE */ => {
                *object_type = c"SEQ_ONE_BYTE_STRING_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            73 /* CONS_ONE_BYTE_STRING_TYPE */ => {
                *object_type = c"CONS_ONE_BYTE_STRING_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            74 /* EXTERNAL_ONE_BYTE_STRING_TYPE */ => {
                *object_type = c"EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            75 /* SLICED_ONE_BYTE_STRING_TYPE */ => {
                *object_type = c"SLICED_ONE_BYTE_STRING_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            77 /* THIN_ONE_BYTE_STRING_TYPE */ => {
                *object_type = c"THIN_ONE_BYTE_STRING_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            82 /* UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE */ => {
                *object_type = c"UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            90 /* UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE */ => {
                *object_type = c"UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            96 /* SHARED_SEQ_TWO_BYTE_STRING_TYPE */ => {
                *object_type = c"SHARED_SEQ_TWO_BYTE_STRING_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            98 /* SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE */ => {
                *object_type = c"SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            104 /* SHARED_SEQ_ONE_BYTE_STRING_TYPE */ => {
                *object_type = c"SHARED_SEQ_ONE_BYTE_STRING_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            106 /* SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE */ => {
                *object_type = c"SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            114 /* SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE */ => {
                *object_type = c"SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            122 /* SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE */ => {
                *object_type = c"SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            128 /* SYMBOL_TYPE */ => {
                *object_type = c"SYMBOL_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            129 /* BIG_INT_BASE_TYPE */ => {
                *object_type = c"BIG_INT_BASE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            130 /* HEAP_NUMBER_TYPE */ => {
                *object_type = c"HEAP_NUMBER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            131 /* ODDBALL_TYPE */ => {
                *object_type = c"ODDBALL_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            132 /* PROMISE_FULFILL_REACTION_JOB_TASK_TYPE */ => {
                *object_type = c"PROMISE_FULFILL_REACTION_JOB_TASK_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            133 /* PROMISE_REJECT_REACTION_JOB_TASK_TYPE */ => {
                *object_type = c"PROMISE_REJECT_REACTION_JOB_TASK_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            134 /* ASYNC_RESUME_TASK_TYPE */ => {
                *object_type = c"ASYNC_RESUME_TASK_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            135 /* CALLABLE_TASK_TYPE */ => {
                *object_type = c"CALLABLE_TASK_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            136 /* CALLBACK_TASK_TYPE */ => {
                *object_type = c"CALLBACK_TASK_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            137 /* PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE */ => {
                *object_type = c"PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            138 /* LOAD_HANDLER_TYPE */ => {
                *object_type = c"LOAD_HANDLER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            139 /* STORE_HANDLER_TYPE */ => {
                *object_type = c"STORE_HANDLER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            140 /* ACCESS_CHECK_INFO_TYPE */ => {
                *object_type = c"ACCESS_CHECK_INFO_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            141 /* ACCESSOR_PAIR_TYPE */ => {
                *object_type = c"ACCESSOR_PAIR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            142 /* ALIASED_ARGUMENTS_ENTRY_TYPE */ => {
                *object_type = c"ALIASED_ARGUMENTS_ENTRY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            143 /* ARRAY_BOILERPLATE_DESCRIPTION_TYPE */ => {
                *object_type = c"ARRAY_BOILERPLATE_DESCRIPTION_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            144 /* ASYNC_GENERATOR_REQUEST_TYPE */ => {
                *object_type = c"ASYNC_GENERATOR_REQUEST_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            145 /* BREAK_POINT_TYPE */ => {
                *object_type = c"BREAK_POINT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            146 /* BREAK_POINT_INFO_TYPE */ => {
                *object_type = c"BREAK_POINT_INFO_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            147 /* BYTECODE_WRAPPER_TYPE */ => {
                *object_type = c"BYTECODE_WRAPPER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            148 /* CALL_SITE_INFO_TYPE */ => {
                *object_type = c"CALL_SITE_INFO_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            149 /* CLASS_BOILERPLATE_TYPE */ => {
                *object_type = c"CLASS_BOILERPLATE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            150 /* CLASS_POSITIONS_TYPE */ => {
                *object_type = c"CLASS_POSITIONS_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            151 /* CODE_WRAPPER_TYPE */ => {
                *object_type = c"CODE_WRAPPER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            152 /* DEBUG_SCRIPT_SCOPE_INFO_TYPE */ => {
                *object_type = c"DEBUG_SCRIPT_SCOPE_INFO_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            153 /* ENUM_CACHE_TYPE */ => {
                *object_type = c"ENUM_CACHE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            154 /* ERROR_STACK_DATA_TYPE */ => {
                *object_type = c"ERROR_STACK_DATA_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            155 /* FEEDBACK_CELL_TYPE */ => {
                *object_type = c"FEEDBACK_CELL_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            156 /* FOR_IN_ENUMERATOR_HOLDER_TYPE */ => {
                *object_type = c"FOR_IN_ENUMERATOR_HOLDER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            157 /* FUNCTION_TEMPLATE_RARE_DATA_TYPE */ => {
                *object_type = c"FUNCTION_TEMPLATE_RARE_DATA_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            158 /* MODULE_REQUEST_TYPE */ => {
                *object_type = c"MODULE_REQUEST_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            159 /* PROMISE_CAPABILITY_TYPE */ => {
                *object_type = c"PROMISE_CAPABILITY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            160 /* PROMISE_REACTION_TYPE */ => {
                *object_type = c"PROMISE_REACTION_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            161 /* PROPERTY_DESCRIPTOR_OBJECT_TYPE */ => {
                *object_type = c"PROPERTY_DESCRIPTOR_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            162 /* PROTOTYPE_INFO_TYPE */ => {
                *object_type = c"PROTOTYPE_INFO_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            163 /* PROTOTYPE_SHARED_CLOSURE_INFO_TYPE */ => {
                *object_type = c"PROTOTYPE_SHARED_CLOSURE_INFO_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            164 /* REG_EXP_BOILERPLATE_DESCRIPTION_TYPE */ => {
                *object_type = c"REG_EXP_BOILERPLATE_DESCRIPTION_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            165 /* REG_EXP_DATA_WRAPPER_TYPE */ => {
                *object_type = c"REG_EXP_DATA_WRAPPER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            166 /* SCRIPT_TYPE */ => {
                *object_type = c"SCRIPT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            167 /* SCRIPT_OR_MODULE_TYPE */ => {
                *object_type = c"SCRIPT_OR_MODULE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            168 /* SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE */ => {
                *object_type = c"SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            169 /* STACK_FRAME_INFO_TYPE */ => {
                *object_type = c"STACK_FRAME_INFO_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            170 /* STACK_TRACE_INFO_TYPE */ => {
                *object_type = c"STACK_TRACE_INFO_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            171 /* TEMPLATE_OBJECT_DESCRIPTION_TYPE */ => {
                *object_type = c"TEMPLATE_OBJECT_DESCRIPTION_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            172 /* TUPLE2_TYPE */ => {
                *object_type = c"TUPLE2_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            173 /* WASM_EXCEPTION_TAG_TYPE */ => {
                *object_type = c"WASM_EXCEPTION_TAG_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            174 /* UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE */ => {
                *object_type = c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            175 /* UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE */ => {
                *object_type = c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            176 /* UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE */ => {
                *object_type = c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            177 /* UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE */ => {
                *object_type = c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            178 /* REG_EXP_DATA_TYPE */ => {
                *object_type = c"REG_EXP_DATA_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            179 /* ATOM_REG_EXP_DATA_TYPE */ => {
                *object_type = c"ATOM_REG_EXP_DATA_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            180 /* IR_REG_EXP_DATA_TYPE */ => {
                *object_type = c"IR_REG_EXP_DATA_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            181 /* WASM_FUNCTION_DATA_TYPE */ => {
                *object_type = c"WASM_FUNCTION_DATA_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            182 /* WASM_CAPI_FUNCTION_DATA_TYPE */ => {
                *object_type = c"WASM_CAPI_FUNCTION_DATA_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            183 /* WASM_EXPORTED_FUNCTION_DATA_TYPE */ => {
                *object_type = c"WASM_EXPORTED_FUNCTION_DATA_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            184 /* BYTECODE_ARRAY_TYPE */ => {
                *object_type = c"BYTECODE_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            185 /* CODE_TYPE */ => {
                *object_type = c"CODE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            186 /* DEBUG_INFO_TYPE */ => {
                *object_type = c"DEBUG_INFO_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            187 /* INTERPRETER_DATA_TYPE */ => {
                *object_type = c"INTERPRETER_DATA_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            188 /* WASM_DISPATCH_TABLE_TYPE */ => {
                *object_type = c"WASM_DISPATCH_TABLE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            189 /* WASM_INTERNAL_FUNCTION_TYPE */ => {
                *object_type = c"WASM_INTERNAL_FUNCTION_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            190 /* WASM_SUSPENDER_OBJECT_TYPE */ => {
                *object_type = c"WASM_SUSPENDER_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            191 /* WASM_TRUSTED_INSTANCE_DATA_TYPE */ => {
                *object_type = c"WASM_TRUSTED_INSTANCE_DATA_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            192 /* PROTECTED_FIXED_ARRAY_TYPE */ => {
                *object_type = c"PROTECTED_FIXED_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            193 /* PROTECTED_WEAK_FIXED_ARRAY_TYPE */ => {
                *object_type = c"PROTECTED_WEAK_FIXED_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            194 /* TRUSTED_BYTE_ARRAY_TYPE */ => {
                *object_type = c"TRUSTED_BYTE_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            195 /* TRUSTED_FIXED_ARRAY_TYPE */ => {
                *object_type = c"TRUSTED_FIXED_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            196 /* TRUSTED_WEAK_FIXED_ARRAY_TYPE */ => {
                *object_type = c"TRUSTED_WEAK_FIXED_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            197 /* INSTRUCTION_STREAM_TYPE */ => {
                *object_type = c"INSTRUCTION_STREAM_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            198 /* SHARED_FUNCTION_INFO_WRAPPER_TYPE */ => {
                *object_type = c"SHARED_FUNCTION_INFO_WRAPPER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            199 /* TRUSTED_FOREIGN_TYPE */ => {
                *object_type = c"TRUSTED_FOREIGN_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            200 /* WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE */ => {
                *object_type = c"WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            201 /* WASM_IMPORT_DATA_TYPE */ => {
                *object_type = c"WASM_IMPORT_DATA_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            202 /* MAP_TYPE */ => {
                *object_type = c"MAP_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            203 /* WASM_CUSTOM_MAP_TYPE */ => {
                *object_type = c"WASM_CUSTOM_MAP_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            204 /* FOREIGN_TYPE */ => {
                *object_type = c"FOREIGN_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            205 /* FIXED_ARRAY_TYPE */ => {
                *object_type = c"FIXED_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            206 /* HASH_TABLE_TYPE */ => {
                *object_type = c"HASH_TABLE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            207 /* EPHEMERON_HASH_TABLE_TYPE */ => {
                *object_type = c"EPHEMERON_HASH_TABLE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            208 /* GLOBAL_DICTIONARY_TYPE */ => {
                *object_type = c"GLOBAL_DICTIONARY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            209 /* NAME_DICTIONARY_TYPE */ => {
                *object_type = c"NAME_DICTIONARY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            210 /* NAME_TO_INDEX_HASH_TABLE_TYPE */ => {
                *object_type = c"NAME_TO_INDEX_HASH_TABLE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            211 /* NUMBER_DICTIONARY_TYPE */ => {
                *object_type = c"NUMBER_DICTIONARY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            212 /* REGISTERED_SYMBOL_TABLE_TYPE */ => {
                *object_type = c"REGISTERED_SYMBOL_TABLE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            213 /* SIMPLE_NAME_DICTIONARY_TYPE */ => {
                *object_type = c"SIMPLE_NAME_DICTIONARY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            214 /* SIMPLE_NUMBER_DICTIONARY_TYPE */ => {
                *object_type = c"SIMPLE_NUMBER_DICTIONARY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            215 /* ORDERED_HASH_MAP_TYPE */ => {
                *object_type = c"ORDERED_HASH_MAP_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            216 /* ORDERED_HASH_SET_TYPE */ => {
                *object_type = c"ORDERED_HASH_SET_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            217 /* ORDERED_NAME_DICTIONARY_TYPE */ => {
                *object_type = c"ORDERED_NAME_DICTIONARY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            218 /* WEAK_FIXED_ARRAY_TYPE */ => {
                *object_type = c"WEAK_FIXED_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            219 /* TRANSITION_ARRAY_TYPE */ => {
                *object_type = c"TRANSITION_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            220 /* BYTE_ARRAY_TYPE */ => {
                *object_type = c"BYTE_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            221 /* CLOSURE_FEEDBACK_CELL_ARRAY_TYPE */ => {
                *object_type = c"CLOSURE_FEEDBACK_CELL_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            222 /* FIXED_DOUBLE_ARRAY_TYPE */ => {
                *object_type = c"FIXED_DOUBLE_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            223 /* OBJECT_BOILERPLATE_DESCRIPTION_TYPE */ => {
                *object_type = c"OBJECT_BOILERPLATE_DESCRIPTION_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            224 /* REG_EXP_MATCH_INFO_TYPE */ => {
                *object_type = c"REG_EXP_MATCH_INFO_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            225 /* SLOPPY_ARGUMENTS_ELEMENTS_TYPE */ => {
                *object_type = c"SLOPPY_ARGUMENTS_ELEMENTS_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            226 /* WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE */ => {
                *object_type = c"WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            227 /* AWAIT_CONTEXT_TYPE */ => {
                *object_type = c"AWAIT_CONTEXT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            228 /* BLOCK_CONTEXT_TYPE */ => {
                *object_type = c"BLOCK_CONTEXT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            229 /* CATCH_CONTEXT_TYPE */ => {
                *object_type = c"CATCH_CONTEXT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            230 /* DEBUG_EVALUATE_CONTEXT_TYPE */ => {
                *object_type = c"DEBUG_EVALUATE_CONTEXT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            231 /* EVAL_CONTEXT_TYPE */ => {
                *object_type = c"EVAL_CONTEXT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            232 /* FUNCTION_CONTEXT_TYPE */ => {
                *object_type = c"FUNCTION_CONTEXT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            233 /* MODULE_CONTEXT_TYPE */ => {
                *object_type = c"MODULE_CONTEXT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            234 /* NATIVE_CONTEXT_TYPE */ => {
                *object_type = c"NATIVE_CONTEXT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            235 /* SCRIPT_CONTEXT_TYPE */ => {
                *object_type = c"SCRIPT_CONTEXT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            236 /* WITH_CONTEXT_TYPE */ => {
                *object_type = c"WITH_CONTEXT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            237 /* TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE */ => {
                *object_type = c"TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            238 /* TURBOSHAFT_FLOAT64_SET_TYPE_TYPE */ => {
                *object_type = c"TURBOSHAFT_FLOAT64_SET_TYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            239 /* TURBOSHAFT_WORD32_RANGE_TYPE_TYPE */ => {
                *object_type = c"TURBOSHAFT_WORD32_RANGE_TYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            240 /* TURBOSHAFT_WORD32_SET_TYPE_TYPE */ => {
                *object_type = c"TURBOSHAFT_WORD32_SET_TYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            241 /* TURBOSHAFT_WORD64_RANGE_TYPE_TYPE */ => {
                *object_type = c"TURBOSHAFT_WORD64_RANGE_TYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            242 /* TURBOSHAFT_WORD64_SET_TYPE_TYPE */ => {
                *object_type = c"TURBOSHAFT_WORD64_SET_TYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            243 /* TURBOFAN_BITSET_TYPE_TYPE */ => {
                *object_type = c"TURBOFAN_BITSET_TYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            244 /* TURBOFAN_HEAP_CONSTANT_TYPE_TYPE */ => {
                *object_type = c"TURBOFAN_HEAP_CONSTANT_TYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            245 /* TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE */ => {
                *object_type = c"TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            246 /* TURBOFAN_RANGE_TYPE_TYPE */ => {
                *object_type = c"TURBOFAN_RANGE_TYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            247 /* TURBOFAN_UNION_TYPE_TYPE */ => {
                *object_type = c"TURBOFAN_UNION_TYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            248 /* SMALL_ORDERED_HASH_MAP_TYPE */ => {
                *object_type = c"SMALL_ORDERED_HASH_MAP_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            249 /* SMALL_ORDERED_HASH_SET_TYPE */ => {
                *object_type = c"SMALL_ORDERED_HASH_SET_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            250 /* SMALL_ORDERED_NAME_DICTIONARY_TYPE */ => {
                *object_type = c"SMALL_ORDERED_NAME_DICTIONARY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            251 /* FUNCTION_TEMPLATE_INFO_TYPE */ => {
                *object_type = c"FUNCTION_TEMPLATE_INFO_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            252 /* OBJECT_TEMPLATE_INFO_TYPE */ => {
                *object_type = c"OBJECT_TEMPLATE_INFO_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            253 /* DICTIONARY_TEMPLATE_INFO_TYPE */ => {
                *object_type = c"DICTIONARY_TEMPLATE_INFO_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            254 /* SOURCE_TEXT_MODULE_TYPE */ => {
                *object_type = c"SOURCE_TEXT_MODULE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            255 /* SYNTHETIC_MODULE_TYPE */ => {
                *object_type = c"SYNTHETIC_MODULE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            256 /* ACCESSOR_INFO_TYPE */ => {
                *object_type = c"ACCESSOR_INFO_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            257 /* ALLOCATION_SITE_TYPE */ => {
                *object_type = c"ALLOCATION_SITE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            258 /* ARRAY_LIST_TYPE */ => {
                *object_type = c"ARRAY_LIST_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            259 /* CELL_TYPE */ => {
                *object_type = c"CELL_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            260 /* CONTEXT_CELL_TYPE */ => {
                *object_type = c"CONTEXT_CELL_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            261 /* COVERAGE_INFO_TYPE */ => {
                *object_type = c"COVERAGE_INFO_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            262 /* CPP_GCMANAGED_BASE_TYPE */ => {
                *object_type = c"CPP_GCMANAGED_BASE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            263 /* CPP_HEAP_EXTERNAL_OBJECT_TYPE */ => {
                *object_type = c"CPP_HEAP_EXTERNAL_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            264 /* DESCRIPTOR_ARRAY_TYPE */ => {
                *object_type = c"DESCRIPTOR_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            265 /* DOUBLE_STRING_CACHE_TYPE */ => {
                *object_type = c"DOUBLE_STRING_CACHE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            266 /* EMBEDDER_DATA_ARRAY_TYPE */ => {
                *object_type = c"EMBEDDER_DATA_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            267 /* FEEDBACK_METADATA_TYPE */ => {
                *object_type = c"FEEDBACK_METADATA_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            268 /* FEEDBACK_VECTOR_TYPE */ => {
                *object_type = c"FEEDBACK_VECTOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            269 /* FILLER_TYPE */ => {
                *object_type = c"FILLER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            270 /* FREE_SPACE_TYPE */ => {
                *object_type = c"FREE_SPACE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            271 /* HASH_SEED_WRAPPER_TYPE */ => {
                *object_type = c"HASH_SEED_WRAPPER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            272 /* HOLE_TYPE */ => {
                *object_type = c"HOLE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            273 /* INTERCEPTOR_INFO_TYPE */ => {
                *object_type = c"INTERCEPTOR_INFO_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            274 /* MEGA_DOM_HANDLER_TYPE */ => {
                *object_type = c"MEGA_DOM_HANDLER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            275 /* ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE */ => {
                *object_type = c"ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            276 /* PREPARSE_DATA_TYPE */ => {
                *object_type = c"PREPARSE_DATA_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            277 /* PROPERTY_ARRAY_TYPE */ => {
                *object_type = c"PROPERTY_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            278 /* PROPERTY_CELL_TYPE */ => {
                *object_type = c"PROPERTY_CELL_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            279 /* SCOPE_INFO_TYPE */ => {
                *object_type = c"SCOPE_INFO_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            280 /* SCRIPT_CONTEXT_TABLE_TYPE */ => {
                *object_type = c"SCRIPT_CONTEXT_TABLE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            281 /* SHARED_FUNCTION_INFO_TYPE */ => {
                *object_type = c"SHARED_FUNCTION_INFO_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            282 /* SORT_STATE_TYPE */ => {
                *object_type = c"SORT_STATE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            283 /* SWISS_NAME_DICTIONARY_TYPE */ => {
                *object_type = c"SWISS_NAME_DICTIONARY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            284 /* UNINITIALIZED_HEAP_NUMBER_TYPE */ => {
                *object_type = c"UNINITIALIZED_HEAP_NUMBER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            285 /* WASM_CONTINUATION_OBJECT_TYPE */ => {
                *object_type = c"WASM_CONTINUATION_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            286 /* WASM_FAST_API_CALL_DATA_TYPE */ => {
                *object_type = c"WASM_FAST_API_CALL_DATA_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            287 /* WASM_FUNC_REF_TYPE */ => {
                *object_type = c"WASM_FUNC_REF_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            288 /* WASM_NULL_TYPE */ => {
                *object_type = c"WASM_NULL_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            289 /* WASM_RESUME_DATA_TYPE */ => {
                *object_type = c"WASM_RESUME_DATA_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            290 /* WASM_STACK_OBJECT_TYPE */ => {
                *object_type = c"WASM_STACK_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            291 /* WASM_STRING_VIEW_ITER_TYPE */ => {
                *object_type = c"WASM_STRING_VIEW_ITER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            292 /* WASM_TYPE_INFO_TYPE */ => {
                *object_type = c"WASM_TYPE_INFO_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            293 /* WEAK_ARRAY_LIST_TYPE */ => {
                *object_type = c"WEAK_ARRAY_LIST_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            294 /* WEAK_CELL_TYPE */ => {
                *object_type = c"WEAK_CELL_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            295 /* WASM_ARRAY_TYPE */ => {
                *object_type = c"WASM_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            296 /* WASM_STRUCT_TYPE */ => {
                *object_type = c"WASM_STRUCT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            297 /* JS_PROXY_TYPE */ => {
                *object_type = c"JS_PROXY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            1057 /* JS_OBJECT_TYPE */ => {
                *object_type = c"JS_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            298 /* JS_MODULE_NAMESPACE_TYPE */ => {
                *object_type = c"JS_MODULE_NAMESPACE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            299 /* JS_DEFERRED_MODULE_NAMESPACE_TYPE */ => {
                *object_type = c"JS_DEFERRED_MODULE_NAMESPACE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            300 /* JS_GLOBAL_OBJECT_TYPE */ => {
                *object_type = c"JS_GLOBAL_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            301 /* JS_GLOBAL_PROXY_TYPE */ => {
                *object_type = c"JS_GLOBAL_PROXY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            1040 /* JS_SPECIAL_API_OBJECT_TYPE */ => {
                *object_type = c"JS_SPECIAL_API_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            1041 /* JS_PRIMITIVE_WRAPPER_TYPE */ => {
                *object_type = c"JS_PRIMITIVE_WRAPPER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            1058 /* JS_API_OBJECT_TYPE */ => {
                *object_type = c"JS_API_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2058 /* JS_LAST_DUMMY_API_OBJECT_TYPE */ => {
                *object_type = c"JS_LAST_DUMMY_API_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2059 /* JS_DATA_VIEW_TYPE */ => {
                *object_type = c"JS_DATA_VIEW_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2060 /* JS_RAB_GSAB_DATA_VIEW_TYPE */ => {
                *object_type = c"JS_RAB_GSAB_DATA_VIEW_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2061 /* JS_TYPED_ARRAY_TYPE */ => {
                *object_type = c"JS_TYPED_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2062 /* JS_DETACHED_TYPED_ARRAY_TYPE */ => {
                *object_type = c"JS_DETACHED_TYPED_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2063 /* JS_ARRAY_BUFFER_TYPE */ => {
                *object_type = c"JS_ARRAY_BUFFER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2064 /* JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE */ => {
                *object_type = c"JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2065 /* JS_FUNCTION_WITH_PROTOTYPE_TYPE */ => {
                *object_type = c"JS_FUNCTION_WITH_PROTOTYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2066 /* BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type = c"BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2067 /* BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type = c"BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2068 /* FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type = c"FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2069 /* FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type = c"FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2070 /* FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type = c"FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2071 /* INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type = c"INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2072 /* INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type = c"INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2073 /* INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type = c"INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2074 /* UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type = c"UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2075 /* UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type = c"UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2076 /* UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type = c"UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2077 /* UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type = c"UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2078 /* JS_ARRAY_CONSTRUCTOR_TYPE */ => {
                *object_type = c"JS_ARRAY_CONSTRUCTOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2079 /* JS_PROMISE_CONSTRUCTOR_TYPE */ => {
                *object_type = c"JS_PROMISE_CONSTRUCTOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2080 /* JS_REG_EXP_CONSTRUCTOR_TYPE */ => {
                *object_type = c"JS_REG_EXP_CONSTRUCTOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2081 /* JS_CLASS_CONSTRUCTOR_TYPE */ => {
                *object_type = c"JS_CLASS_CONSTRUCTOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2082 /* JS_BOUND_FUNCTION_TYPE */ => {
                *object_type = c"JS_BOUND_FUNCTION_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2083 /* JS_WRAPPED_FUNCTION_TYPE */ => {
                *object_type = c"JS_WRAPPED_FUNCTION_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2084 /* JS_ARRAY_ITERATOR_PROTOTYPE_TYPE */ => {
                *object_type = c"JS_ARRAY_ITERATOR_PROTOTYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2085 /* JS_ITERATOR_PROTOTYPE_TYPE */ => {
                *object_type = c"JS_ITERATOR_PROTOTYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2086 /* JS_MAP_ITERATOR_PROTOTYPE_TYPE */ => {
                *object_type = c"JS_MAP_ITERATOR_PROTOTYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2087 /* JS_OBJECT_PROTOTYPE_TYPE */ => {
                *object_type = c"JS_OBJECT_PROTOTYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2088 /* JS_PROMISE_PROTOTYPE_TYPE */ => {
                *object_type = c"JS_PROMISE_PROTOTYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2089 /* JS_REG_EXP_PROTOTYPE_TYPE */ => {
                *object_type = c"JS_REG_EXP_PROTOTYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2090 /* JS_SET_ITERATOR_PROTOTYPE_TYPE */ => {
                *object_type = c"JS_SET_ITERATOR_PROTOTYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2091 /* JS_SET_PROTOTYPE_TYPE */ => {
                *object_type = c"JS_SET_PROTOTYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2092 /* JS_STRING_ITERATOR_PROTOTYPE_TYPE */ => {
                *object_type = c"JS_STRING_ITERATOR_PROTOTYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2093 /* JS_TYPED_ARRAY_PROTOTYPE_TYPE */ => {
                *object_type = c"JS_TYPED_ARRAY_PROTOTYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2094 /* JS_ITERATOR_CONCAT_HELPER_TYPE */ => {
                *object_type = c"JS_ITERATOR_CONCAT_HELPER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2095 /* JS_ITERATOR_DROP_HELPER_TYPE */ => {
                *object_type = c"JS_ITERATOR_DROP_HELPER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2096 /* JS_ITERATOR_FILTER_HELPER_TYPE */ => {
                *object_type = c"JS_ITERATOR_FILTER_HELPER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2097 /* JS_ITERATOR_FLAT_MAP_HELPER_TYPE */ => {
                *object_type = c"JS_ITERATOR_FLAT_MAP_HELPER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2098 /* JS_ITERATOR_MAP_HELPER_TYPE */ => {
                *object_type = c"JS_ITERATOR_MAP_HELPER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2099 /* JS_ITERATOR_TAKE_HELPER_TYPE */ => {
                *object_type = c"JS_ITERATOR_TAKE_HELPER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2100 /* JS_ITERATOR_ZIP_HELPER_TYPE */ => {
                *object_type = c"JS_ITERATOR_ZIP_HELPER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2101 /* JS_ITERATOR_ZIP_KEYED_HELPER_TYPE */ => {
                *object_type = c"JS_ITERATOR_ZIP_KEYED_HELPER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2102 /* JS_MAP_KEY_ITERATOR_TYPE */ => {
                *object_type = c"JS_MAP_KEY_ITERATOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2103 /* JS_MAP_KEY_VALUE_ITERATOR_TYPE */ => {
                *object_type = c"JS_MAP_KEY_VALUE_ITERATOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2104 /* JS_MAP_VALUE_ITERATOR_TYPE */ => {
                *object_type = c"JS_MAP_VALUE_ITERATOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2105 /* JS_SET_KEY_VALUE_ITERATOR_TYPE */ => {
                *object_type = c"JS_SET_KEY_VALUE_ITERATOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2106 /* JS_SET_VALUE_ITERATOR_TYPE */ => {
                *object_type = c"JS_SET_VALUE_ITERATOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2107 /* JS_DISPOSABLE_STACK_BASE_TYPE */ => {
                *object_type = c"JS_DISPOSABLE_STACK_BASE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2108 /* JS_ASYNC_DISPOSABLE_STACK_TYPE */ => {
                *object_type = c"JS_ASYNC_DISPOSABLE_STACK_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2109 /* JS_SYNC_DISPOSABLE_STACK_TYPE */ => {
                *object_type = c"JS_SYNC_DISPOSABLE_STACK_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2110 /* JS_GENERATOR_OBJECT_TYPE */ => {
                *object_type = c"JS_GENERATOR_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2111 /* JS_ASYNC_FUNCTION_OBJECT_TYPE */ => {
                *object_type = c"JS_ASYNC_FUNCTION_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2112 /* JS_ASYNC_GENERATOR_OBJECT_TYPE */ => {
                *object_type = c"JS_ASYNC_GENERATOR_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2113 /* JS_MAP_TYPE */ => {
                *object_type = c"JS_MAP_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2114 /* JS_SET_TYPE */ => {
                *object_type = c"JS_SET_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2115 /* JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE */ => {
                *object_type = c"JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2116 /* JS_PROMISE_TYPE */ => {
                *object_type = c"JS_PROMISE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2117 /* JS_WEAK_MAP_TYPE */ => {
                *object_type = c"JS_WEAK_MAP_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2118 /* JS_WEAK_SET_TYPE */ => {
                *object_type = c"JS_WEAK_SET_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2119 /* JS_ARGUMENTS_OBJECT_TYPE */ => {
                *object_type = c"JS_ARGUMENTS_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2120 /* JS_ARRAY_TYPE */ => {
                *object_type = c"JS_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2121 /* JS_ARRAY_ITERATOR_TYPE */ => {
                *object_type = c"JS_ARRAY_ITERATOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2122 /* JS_ASYNC_FROM_SYNC_ITERATOR_TYPE */ => {
                *object_type = c"JS_ASYNC_FROM_SYNC_ITERATOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2123 /* JS_COLLATOR_TYPE */ => {
                *object_type = c"JS_COLLATOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2124 /* JS_CONTEXT_EXTENSION_OBJECT_TYPE */ => {
                *object_type = c"JS_CONTEXT_EXTENSION_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2125 /* JS_DATE_TYPE */ => {
                *object_type = c"JS_DATE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2126 /* JS_DATE_TIME_FORMAT_TYPE */ => {
                *object_type = c"JS_DATE_TIME_FORMAT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2127 /* JS_DISPLAY_NAMES_TYPE */ => {
                *object_type = c"JS_DISPLAY_NAMES_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2128 /* JS_DURATION_FORMAT_TYPE */ => {
                *object_type = c"JS_DURATION_FORMAT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2129 /* JS_ERROR_TYPE */ => {
                *object_type = c"JS_ERROR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2130 /* JS_EXTERNAL_OBJECT_TYPE */ => {
                *object_type = c"JS_EXTERNAL_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2131 /* JS_FINALIZATION_REGISTRY_TYPE */ => {
                *object_type = c"JS_FINALIZATION_REGISTRY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2132 /* JS_LIST_FORMAT_TYPE */ => {
                *object_type = c"JS_LIST_FORMAT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2133 /* JS_LOCALE_TYPE */ => {
                *object_type = c"JS_LOCALE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2134 /* JS_MESSAGE_OBJECT_TYPE */ => {
                *object_type = c"JS_MESSAGE_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2135 /* JS_NUMBER_FORMAT_TYPE */ => {
                *object_type = c"JS_NUMBER_FORMAT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2136 /* JS_PLURAL_RULES_TYPE */ => {
                *object_type = c"JS_PLURAL_RULES_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2137 /* JS_RAW_JSON_TYPE */ => {
                *object_type = c"JS_RAW_JSON_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2138 /* JS_REG_EXP_TYPE */ => {
                *object_type = c"JS_REG_EXP_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2139 /* JS_REG_EXP_STRING_ITERATOR_TYPE */ => {
                *object_type = c"JS_REG_EXP_STRING_ITERATOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2140 /* JS_RELATIVE_TIME_FORMAT_TYPE */ => {
                *object_type = c"JS_RELATIVE_TIME_FORMAT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2141 /* JS_SEGMENT_ITERATOR_TYPE */ => {
                *object_type = c"JS_SEGMENT_ITERATOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2142 /* JS_SEGMENTER_TYPE */ => {
                *object_type = c"JS_SEGMENTER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2143 /* JS_SEGMENTS_TYPE */ => {
                *object_type = c"JS_SEGMENTS_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2144 /* JS_SHADOW_REALM_TYPE */ => {
                *object_type = c"JS_SHADOW_REALM_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2145 /* JS_STRING_ITERATOR_TYPE */ => {
                *object_type = c"JS_STRING_ITERATOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2146 /* JS_TEMPORAL_DURATION_TYPE */ => {
                *object_type = c"JS_TEMPORAL_DURATION_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2147 /* JS_TEMPORAL_INSTANT_TYPE */ => {
                *object_type = c"JS_TEMPORAL_INSTANT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2148 /* JS_TEMPORAL_PLAIN_DATE_TYPE */ => {
                *object_type = c"JS_TEMPORAL_PLAIN_DATE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2149 /* JS_TEMPORAL_PLAIN_DATE_TIME_TYPE */ => {
                *object_type = c"JS_TEMPORAL_PLAIN_DATE_TIME_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2150 /* JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE */ => {
                *object_type = c"JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2151 /* JS_TEMPORAL_PLAIN_TIME_TYPE */ => {
                *object_type = c"JS_TEMPORAL_PLAIN_TIME_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2152 /* JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE */ => {
                *object_type = c"JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2153 /* JS_TEMPORAL_ZONED_DATE_TIME_TYPE */ => {
                *object_type = c"JS_TEMPORAL_ZONED_DATE_TIME_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2154 /* JS_V8_BREAK_ITERATOR_TYPE */ => {
                *object_type = c"JS_V8_BREAK_ITERATOR_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2155 /* JS_VALID_ITERATOR_WRAPPER_TYPE */ => {
                *object_type = c"JS_VALID_ITERATOR_WRAPPER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2156 /* JS_WEAK_REF_TYPE */ => {
                *object_type = c"JS_WEAK_REF_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2157 /* WASM_CUSTOM_MAP_WRAPPER_TYPE */ => {
                *object_type = c"WASM_CUSTOM_MAP_WRAPPER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2158 /* WASM_EXCEPTION_PACKAGE_TYPE */ => {
                *object_type = c"WASM_EXCEPTION_PACKAGE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2159 /* WASM_GLOBAL_OBJECT_TYPE */ => {
                *object_type = c"WASM_GLOBAL_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2160 /* WASM_INSTANCE_OBJECT_TYPE */ => {
                *object_type = c"WASM_INSTANCE_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2161 /* WASM_MEMORY_OBJECT_TYPE */ => {
                *object_type = c"WASM_MEMORY_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2162 /* WASM_MODULE_OBJECT_TYPE */ => {
                *object_type = c"WASM_MODULE_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2163 /* WASM_SUSPENDING_OBJECT_TYPE */ => {
                *object_type = c"WASM_SUSPENDING_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2164 /* WASM_TABLE_OBJECT_TYPE */ => {
                *object_type = c"WASM_TABLE_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2165 /* WASM_TAG_OBJECT_TYPE */ => {
                *object_type = c"WASM_TAG_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2166 /* WASM_VALUE_OBJECT_TYPE */ => {
                *object_type = c"WASM_VALUE_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2167 => {
                *object_type = c"BYTECODE_HANDLER".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2168 => {
                *object_type = c"FOR_TESTING".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2169 => {
                *object_type = c"FOR_TESTING_JS".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2170 => {
                *object_type = c"BUILTIN".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2171 => {
                *object_type = c"REGEXP".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2172 => {
                *object_type = c"WASM_FUNCTION".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2173 => {
                *object_type = c"WASM_TO_CAPI_FUNCTION".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2174 => {
                *object_type = c"WASM_TO_JS_FUNCTION".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2175 => {
                *object_type = c"JS_TO_WASM_FUNCTION".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2176 => {
                *object_type = c"C_WASM_ENTRY".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2177 => {
                *object_type = c"INTERPRETED_FUNCTION".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2178 => {
                *object_type = c"BASELINE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2179 => {
                *object_type = c"MAGLEV".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2180 => {
                *object_type = c"TURBOFAN_JS".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2181 => {
                *object_type = c"WASM_STACK_ENTRY".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2182 => {
                *object_type = c"ARRAY_BOILERPLATE_DESCRIPTION_ELEMENTS_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2183 => {
                *object_type = c"ARRAY_DICTIONARY_ELEMENTS_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2184 => {
                *object_type = c"ARRAY_ELEMENTS_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2185 => {
                *object_type = c"BOILERPLATE_ELEMENTS_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2186 => {
                *object_type = c"BOILERPLATE_PROPERTY_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2187 => {
                *object_type = c"BOILERPLATE_PROPERTY_DICTIONARY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2188 => {
                *object_type = c"BYTECODE_ARRAY_CONSTANT_POOL_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2189 => {
                *object_type = c"BYTECODE_ARRAY_HANDLER_TABLE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2190 => {
                *object_type = c"COW_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2191 => {
                *object_type = c"DEOPTIMIZATION_DATA_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2192 => {
                *object_type = c"DEPENDENT_CODE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2193 => {
                *object_type = c"DEPRECATED_DESCRIPTOR_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2194 => {
                *object_type = c"EMBEDDED_OBJECT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2195 => {
                *object_type = c"ENUM_KEYS_CACHE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2196 => {
                *object_type = c"ENUM_INDICES_CACHE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2197 => {
                *object_type = c"FEEDBACK_VECTOR_ENTRY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2198 => {
                *object_type = c"FEEDBACK_VECTOR_HEADER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2199 => {
                *object_type = c"FEEDBACK_VECTOR_SLOT_CALL_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2200 => {
                *object_type = c"FEEDBACK_VECTOR_SLOT_CALL_UNUSED_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2201 => {
                *object_type = c"FEEDBACK_VECTOR_SLOT_ENUM_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2202 => {
                *object_type = c"FEEDBACK_VECTOR_SLOT_LOAD_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2203 => {
                *object_type = c"FEEDBACK_VECTOR_SLOT_LOAD_UNUSED_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2204 => {
                *object_type = c"FEEDBACK_VECTOR_SLOT_OTHER_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2205 => {
                *object_type = c"FEEDBACK_VECTOR_SLOT_STORE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2206 => {
                *object_type = c"FEEDBACK_VECTOR_SLOT_STORE_UNUSED_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2207 => {
                *object_type = c"FUNCTION_TEMPLATE_INFO_ENTRIES_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2208 => {
                *object_type = c"GLOBAL_ELEMENTS_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2209 => {
                *object_type = c"GLOBAL_PROPERTIES_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2210 => {
                *object_type = c"JS_ARRAY_BOILERPLATE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2211 => {
                *object_type = c"JS_COLLECTION_TABLE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2212 => {
                *object_type = c"JS_OBJECT_BOILERPLATE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2213 => {
                *object_type = c"JS_UNCOMPILED_FUNCTION_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2214 => {
                *object_type = c"MAP_ABANDONED_PROTOTYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2215 => {
                *object_type = c"MAP_DEPRECATED_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2216 => {
                *object_type = c"MAP_DICTIONARY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2217 => {
                *object_type = c"MAP_PROTOTYPE_DICTIONARY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2218 => {
                *object_type = c"MAP_PROTOTYPE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2219 => {
                *object_type = c"MAP_STABLE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2220 => {
                *object_type = c"NUMBER_STRING_CACHE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2221 => {
                *object_type = c"OBJECT_DICTIONARY_ELEMENTS_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2222 => {
                *object_type = c"OBJECT_ELEMENTS_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2223 => {
                *object_type = c"OBJECT_PROPERTY_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2224 => {
                *object_type = c"OBJECT_PROPERTY_DICTIONARY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2225 => {
                *object_type = c"OBJECT_TO_CODE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2226 => {
                *object_type = c"OPTIMIZED_CODE_LITERALS_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2227 => {
                *object_type = c"OTHER_CONTEXT_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2228 => {
                *object_type = c"PROTOTYPE_DESCRIPTOR_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2229 => {
                *object_type = c"PROTOTYPE_PROPERTY_ARRAY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2230 => {
                *object_type = c"PROTOTYPE_PROPERTY_DICTIONARY_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2231 => {
                *object_type = c"PROTOTYPE_USERS_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2232 => {
                *object_type = c"REGEXP_MULTIPLE_CACHE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2233 => {
                *object_type = c"RELOC_INFO_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2234 => {
                *object_type = c"RETAINED_MAPS_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2235 => {
                *object_type = c"SCRIPT_LIST_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2236 => {
                *object_type = c"SCRIPT_INFOS_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2237 => {
                *object_type = c"SCRIPT_SOURCE_EXTERNAL_ONE_BYTE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2238 => {
                *object_type = c"SCRIPT_SOURCE_EXTERNAL_TWO_BYTE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2239 => {
                *object_type = c"SCRIPT_SOURCE_NON_EXTERNAL_ONE_BYTE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2240 => {
                *object_type = c"SCRIPT_SOURCE_NON_EXTERNAL_TWO_BYTE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2241 => {
                *object_type = c"SERIALIZED_OBJECTS_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2242 => {
                *object_type = c"STRING_SPLIT_CACHE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2243 => {
                *object_type = c"STRING_EXTERNAL_RESOURCE_ONE_BYTE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2244 => {
                *object_type = c"STRING_EXTERNAL_RESOURCE_TWO_BYTE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2245 => {
                *object_type = c"SOURCE_POSITION_TABLE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2246 => {
                *object_type = c"UNCOMPILED_SHARED_FUNCTION_INFO_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2247 => {
                *object_type = c"WASTED_DESCRIPTOR_ARRAY_DETAILS_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2248 => {
                *object_type = c"WASTED_DESCRIPTOR_ARRAY_VALUES_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            2249 => {
                *object_type = c"WEAK_NEW_SPACE_OBJECT_TO_CODE_TYPE".as_ptr();
                *object_sub_type = rt::EMPTY.as_ptr();
                return true;
            }
            _ => {}
        }
        false
    }

    /// The total number of native contexts object on the heap.
    pub unsafe fn number_of_native_contexts(this: *mut Self) -> usize {
        let mut result: i32 = 0;
        let mut context = Self::native_contexts_list(this);
        while !is_undefined_object(context) {
            result = result.wrapping_add(1);
            let native_context = cast::<TaggedObject, Tagged<Context>, Context, Object>(context);
            context = Context::next_context_link(native_context.arrow());
        }
        result as usize
    }

    pub unsafe fn find_all_native_contexts(ret: *mut VectorNativeContext, this: *mut Self) {
        *ret = VectorNativeContext::new();
        let _result = rt::guard(ret);
        let mut context = Self::native_contexts_list(this);
        while !is_undefined_object(context) {
            let native_context = cast::<TaggedObject, Tagged<NativeContext>, NativeContext, Object>(context);
            VectorNativeContext::push_back_move_move(
                ret,
                handle::<Tagged<NativeContext>, NativeContext>(native_context, Self::isolate(this)),
            );
            context = Context::next_context_link(native_context.arrow() as *const Context);
        }
        core::mem::forget(_result);
    }

    pub unsafe fn find_all_retained_maps(ret: *mut VectorWeakArrayList, this: *mut Self) {
        *ret = VectorWeakArrayList::new();
        let _result = rt::guard(ret);
        let mut context = Self::native_contexts_list(this);
        while !is_undefined_object(context) {
            let native_context = cast::<TaggedObject, Tagged<NativeContext>, NativeContext, Object>(context);
            VectorWeakArrayList::push_back_move_move(
                ret,
                cast::<TaggedObject, Tagged<WeakArrayList>, WeakArrayList, Object>(Context::retained_maps(
                    native_context.arrow() as *const Context,
                )),
            );
            context = Context::next_context_link(native_context.arrow() as *const Context);
        }
        core::mem::forget(_result);
    }

    /// The total number of native contexts that were detached but were not
    /// garbage collected yet.
    pub unsafe fn number_of_detached_contexts(this: *mut Self) -> usize {
        // The detached_contexts() array has two entries per detached context.
        (*StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(
            Self::detached_contexts(this).arrow(),
        )) / 2) as usize
    }

    /// Checks whether the given object is allowed to be migrated from its
    /// current space into the given destination space. Used for debugging.
    pub unsafe fn allowed_to_be_migrated(
        this: *mut Self,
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
        if map.base.base.eq(ReadOnlyRoots::from_heap(this).one_pointer_filler_map().base.base.base) {
            return false;
        }
        let type_ = Map::instance_type(map.arrow());
        let chunk = MutablePage::from_heap_object(Self::isolate(this), object);
        let src = BasePage::owner_identity(chunk as *const BasePage);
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

    pub unsafe fn embedder_allocation_counter(this: *const Self) -> usize {
        cpp_heap::CppHeap::allocated_size(cpp_heap::CppHeap::from((*this).cpp_heap))
    }

    pub unsafe fn external_allocation_counter(this: *const Self) -> usize {
        (*this)
            .external_allocation_counter_at_last_gc
            .wrapping_add(Self::allocated_external_memory_since_mark_compact(this))
    }

    /// Create ObjectStats if live_object_stats or dead_object_stats are nullptr.
    pub unsafe fn create_object_stats(this: *mut Self) {
        if !TracingFlags::is_gc_stats_enabled() {
            return;
        }
        if !(*this).live_object_stats.to_bool() {
            let p = rt::operator_new(size_of::<ObjectStats>()) as *mut ObjectStats;
            ObjectStats::construct(p, this);
            UniquePtrObjectStats::reset::<()>(&raw mut (*this).live_object_stats, p);
        }
        if !(*this).dead_object_stats.to_bool() {
            let p = rt::operator_new(size_of::<ObjectStats>()) as *mut ObjectStats;
            ObjectStats::construct(p, this);
            UniquePtrObjectStats::reset::<()>(&raw mut (*this).dead_object_stats, p);
        }
    }

    /// Returns the map of a HeapObject. Can be used during garbage collection,
    /// i.e. it supports a forwarded map.
    pub unsafe fn gc_safe_map_of_heap_object(this: *mut Self, object: TaggedHeapObject) -> Tagged<Map> {
        let map_word = HeapObject::map_word(object.arrow(), RELAXED_LOAD);
        if map_word.is_forwarding_address() {
            return HeapObject::map(map_word.to_forwarding_address(object).arrow());
        }
        map_word.to_map()
    }

    /// Casts a heap object to an InstructionStream, DCHECKs that the
    /// inner_pointer is within the object, and returns the attached Code object.
    pub unsafe fn gc_safe_get_code_from_instruction_stream(
        this: *mut Self,
        instruction_stream: TaggedHeapObject,
        inner_pointer: usize,
    ) -> Tagged<GcSafeCode> {
        let istream = unchecked_cast_heap_object::<Tagged<InstructionStream>>(instruction_stream);
        unchecked_cast_union_2::<Union<Smi, Code>, Tagged<GcSafeCode>>(InstructionStream::raw_code(
            istream.arrow(),
            ACQUIRE_LOAD,
        ))
    }

    /// Returns true if {addr} is contained within {instruction_stream} and false
    /// otherwise. Mostly useful for debugging.
    pub unsafe fn gc_safe_instruction_stream_contains(
        this: *mut Self,
        instruction_stream: Tagged<InstructionStream>,
        addr: usize,
    ) -> bool {
        let map = Self::gc_safe_map_of_heap_object(this, instruction_stream.base);
        let builtin_lookup_result = OffHeapInstructionStream::try_lookup_code(Self::isolate(this), addr);
        if Builtins::IsBuiltinId(builtin_lookup_result) {
            // Builtins don't have InstructionStream objects.
            return false;
        }
        let start = instruction_stream.base.address();
        let end = start
            .wrapping_add(HeapObject::size_from_map(instruction_stream.arrow() as *const HeapObject, map) as usize);
        start <= addr && addr < end
    }

    pub unsafe fn gc_safe_try_find_instruction_stream_for_inner_pointer(
        this: *mut Self,
        inner_pointer: usize,
    ) -> optional<Tagged<InstructionStream>> {
        let mut start =
            ThreadIsolation::start_of_jit_allocation_at(inner_pointer, JitAllocationType::InstructionStream);
        if start.base.base.base.base.base.has_value() {
            return optional::from_v(unchecked_cast_heap_object::<Tagged<InstructionStream>>(
                HeapObject::from_address(*optional::<usize>::deref_mut(&raw mut start)),
            ));
        }
        optional::new()
    }

    pub unsafe fn gc_safe_try_find_code_for_inner_pointer(
        this: *mut Self,
        inner_pointer: usize,
    ) -> optional<Tagged<GcSafeCode>> {
        let maybe_builtin = OffHeapInstructionStream::try_lookup_code(Self::isolate(this), inner_pointer);
        if Builtins::IsBuiltinId(maybe_builtin) {
            return optional::from_v(cast::<Tagged<Code>, Tagged<GcSafeCode>, GcSafeCode, Code>(Builtins::code(
                Isolate::builtins(Self::isolate(this)),
                maybe_builtin,
            )));
        }
        let mut maybe_istream = Self::gc_safe_try_find_instruction_stream_for_inner_pointer(this, inner_pointer);
        if !maybe_istream.to_bool() {
            return optional::new();
        }
        optional::from_v(Self::gc_safe_get_code_from_instruction_stream(
            this,
            (*optional::<Tagged<InstructionStream>>::deref_mut(&raw mut maybe_istream)).base,
            inner_pointer,
        ))
    }

    pub unsafe fn find_code_for_inner_pointer(this: *mut Self, inner_pointer: usize) -> Tagged<Code> {
        trusted_cast::<Tagged<GcSafeCode>, Tagged<Code>, Code, GcSafeCode>(Self::gc_safe_find_code_for_inner_pointer(
            this,
            inner_pointer,
        ))
    }

    /// Use the GcSafe family of functions if called while GC is in progress.
    pub unsafe fn gc_safe_find_code_for_inner_pointer(this: *mut Self, inner_pointer: usize) -> Tagged<GcSafeCode> {
        let mut maybe_code = Self::gc_safe_try_find_code_for_inner_pointer(this, inner_pointer);
        // Callers expect that the code object is found.
        check!(maybe_code.base.base.base.base.base.has_value(), c"maybe_code.has_value()");
        unchecked_cast_2::<GcSafeCode, Tagged<GcSafeCode>>(*optional::<Tagged<GcSafeCode>>::value_mut(
            &raw mut maybe_code,
        ))
    }

    /// Only intended for use from the `jco` gdb macro.
    pub unsafe fn try_find_code_for_inner_pointer_for_printing(
        this: *mut Self,
        inner_pointer: usize,
    ) -> optional<Tagged<Code>> {
        if Self::in_space_slow(this, inner_pointer, AllocationSpace::CODE_SPACE)
            || Self::in_space_slow(this, inner_pointer, AllocationSpace::CODE_LO_SPACE)
            || OffHeapInstructionStream::pc_is_off_heap(Self::isolate(this), inner_pointer)
        {
            let mut maybe_code = Self::gc_safe_try_find_code_for_inner_pointer(this, inner_pointer);
            if maybe_code.base.base.base.base.base.has_value() {
                return optional::from_v(trusted_cast::<Tagged<GcSafeCode>, Tagged<Code>, Code, GcSafeCode>(
                    *optional::<Tagged<GcSafeCode>>::value_mut(&raw mut maybe_code),
                ));
            }
        }
        optional::new()
    }

    pub unsafe fn is_stressing_scavenge(this: *mut Self) -> bool {
        (*V8_FLAGS.p()).stress_scavenge.to_u32() > 0 && !Self::new_space(this).is_null()
    }

    pub unsafe fn set_marking_flag(this: *mut Self, flag: IsolateMarkingFlag, value: bool) {
        IsolateData::set_marking_flag(Isolate::isolate_data_mut(Self::isolate(this)), flag, value);
    }

    pub unsafe fn set_is_marking_flag(this: *mut Self, value: bool) {
        Self::set_marking_flag(this, IsolateMarkingFlag::LocalMajorMarking, value);
    }

    // ===========================================================================
    // Remembered set API. =======================================================
    // ===========================================================================

    /// Used for query incremental marking status in generated code.
    pub unsafe fn is_marking_flag_address(this: *mut Self) -> *mut u8 {
        &raw mut (*Isolate::isolate_data_mut(Self::isolate(this))).is_marking_flag as *mut u8
    }

    pub unsafe fn set_is_minor_marking_flag(this: *mut Self, value: bool) {
        Self::set_marking_flag(this, IsolateMarkingFlag::LocalMinorMarking, value);
    }

    pub unsafe fn set_is_shared_marking_flag(this: *mut Self, value: bool) {
        Self::set_marking_flag(this, IsolateMarkingFlag::SharedMarking, value);
    }

    pub unsafe fn promoted_since_last_gc(this: *mut Self) -> usize {
        HeapLimits::promoted_since_last_gc(Self::limits(this), Self::old_generation_size_of_objects(this))
    }
}

impl StrongRootAllocatorBase {
    pub unsafe fn construct(this: *mut Self, heap: *mut LocalHeap) { *this = Self::new(LocalHeap::heap(heap)); }

    pub unsafe fn construct_from_isolate(this: *mut Self, isolate: *mut Isolate) {
        *this = Self::new(Isolate::heap(isolate));
    }

    pub unsafe fn construct_from_isolate_2(this: *mut Self, isolate: *mut v8_isolate::Isolate) {
        Self::construct_from_isolate(this, isolate as *mut Isolate);
    }

    pub unsafe fn construct_from_local_isolate(this: *mut Self, isolate: *mut LocalIsolate) {
        Self::construct(this, LocalIsolate::heap(isolate));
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
    pub unsafe fn allocate_impl(this: *mut Self, n: usize) -> *mut usize {
        let block = malloc(size_of::<*mut StrongRootsEntry>().wrapping_add(n.wrapping_mul(size_of::<usize>())));
        let header = block as *mut *mut StrongRootsEntry;
        let ret_ = (block as *mut i8).add(size_of::<*mut StrongRootsEntry>()) as *mut usize;
        rt::memset(ret_ as *mut rt::c_void, NULL_ADDRESS as i32, n.wrapping_mul(size_of::<usize>()));
        *header = Heap::register_strong_roots(
            (*this).heap(),
            c"StrongRootAllocator".as_ptr(),
            FullObjectSlot::with_ptr_ptr(ret_),
            FullObjectSlot::with_ptr_ptr(ret_.add(n)),
        );
        ret_
    }

    pub unsafe fn deallocate_impl(this: *mut Self, p: *mut usize, n: usize) {
        // The allocate method returns a pointer to Address 1, so the deallocate
        // method has to offset that pointer back by sizeof(StrongRootsEntry*).
        let block =
            (p as *mut i8).offset((size_of::<*mut StrongRootsEntry>() as isize).wrapping_neg()) as *mut rt::c_void;
        let header = block as *mut *mut StrongRootsEntry;
        Heap::unregister_strong_roots((*this).heap(), *header);
        free(block);
    }
}

impl Heap {
    // =============================================================================

    pub unsafe fn set_allocation_timeout(this: *mut Self, allocation_timeout: i32) {
        HeapAllocator::set_allocation_timeout((*this).heap_allocator, allocation_timeout);
    }

    pub unsafe fn reset_allocation_timeouts(this: *mut Self) {
        HeapAllocator::set_allocation_gc_interval((*V8_FLAGS.p()).gc_interval.to_i32());
        HeapAllocator::update_allocation_timeout((*this).heap_allocator);
        Self::set_dispatch_table_gc_interval(this, (*V8_FLAGS.p()).dispatch_table_gc_interval.to_i32());
        (*this).dispatch_table_allocations = 0;
    }

    /// Used on Minor GCs to finish sweeping for Major GCs if the sweeper tasks
    /// have run out of work. Finishes sweeping using ensure_sweeping_completed() -
    /// but this should be a no-op as all sweeping is already done.
    pub unsafe fn finish_sweeping_if_out_of_work(this: *mut Self, reason: CompleteSweepingReason) {
        if Sweeper::major_sweeping_in_progress(Self::sweeper(this))
            && Sweeper::using_major_sweeper_tasks(Self::sweeper(this))
            && !Sweeper::are_major_sweeper_tasks_running(Self::sweeper(this))
        {
            // At this point we know that all concurrent sweeping tasks have run
            // out of work and quit: all pages are swept. The main thread still needs
            // to complete sweeping though.
            Self::ensure_sweeping_completed(this, SweepingForcedFinalizationMode::V8Only, reason);
            if !HeapLimits::using_initial_limit(Self::limits(this)) {
                // Ensure that we don't update limits when starting incremental marking.
                // Shrinking limits there could lead to finalizing incremental marking
                // prematurely.
                // Make sure we don't increase heap limits here.
                let mut bounds = HeapLimits::at_most_current_limits(Self::limits(this));
                // But don't go below the soft limits for starting incremental marking.
                let new_space_capacity = Self::new_space_capacity(this);
                HeapLimitBounds::at_least(
                    &raw mut bounds,
                    Self::old_generation_consumed_bytes(this).wrapping_add(new_space_capacity),
                    Self::global_consumed_bytes(this).wrapping_add(new_space_capacity),
                );
                HeapLimits::update_allocation_limits(
                    Self::limits(this),
                    Self::current_heap_growing_mode(this),
                    &raw const bounds,
                    c"FinishSweepingIfOutOfWork".as_ptr(),
                );
            }
        }
        // Ensure that sweeping is also completed for the C++ managed heap if it's
        // out of work.
        cpp_heap::CppHeap::finish_sweeping_if_out_of_work(cpp_heap::CppHeap::from(Self::cpp_heap(this)));
    }

    pub unsafe fn ensure_sweeping_completed(
        this: *mut Self,
        mode: SweepingForcedFinalizationMode,
        reason: CompleteSweepingReason,
    ) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Self::tracer(this),
            ScopeId::HEAP_ENSURE_SWEEPING_COMPLETED,
            ThreadKind::Main,
        ));
        Self::complete_array_buffer_sweeping(this);
        Self::ensure_quarantined_pages_sweeping_completed(this);
        if Sweeper::sweeping_in_progress(Self::sweeper(this)) {
            let was_minor_sweeping_in_progress = Self::minor_sweeping_in_progress(this);
            let was_major_sweeping_in_progress = Self::major_sweeping_in_progress(this);
            Sweeper::ensure_major_completed(Self::sweeper(this));
            if was_major_sweeping_in_progress {
                let object = Self::old_space(this) as *mut PagedSpaceBase;
                PagedSpaceBase::refill_free_list(object);
                PagedSpaceBase::refill_free_list(Self::code_space(this) as *mut PagedSpaceBase);
                if !Self::shared_space(this).is_null() {
                    PagedSpaceBase::refill_free_list(Self::shared_space(this) as *mut PagedSpaceBase);
                    PagedSpaceBase::refill_free_list(Self::shared_trusted_space(this) as *mut PagedSpaceBase);
                }
                PagedSpaceBase::refill_free_list(Self::trusted_space(this) as *mut PagedSpaceBase);
            } else if FlagValues::STICKY_MARK_BITS.to_bool() {
                // With sticky markbits there is no separate young gen. Minor sweeping
                // will thus sweep pages in old space, so old space freelist should be
                // refilled.
                let object = Self::old_space(this) as *mut PagedSpaceBase;
                PagedSpaceBase::refill_free_list(object);
            }
            if !FlagValues::STICKY_MARK_BITS.to_bool()
                && (*V8_FLAGS.p()).minor_ms.to_bool()
                && Self::use_new_space(this)
                && was_minor_sweeping_in_progress
            {
                let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                    Self::tracer(this),
                    ScopeId::MINOR_MS_COMPLETE_SWEEPING,
                    ThreadKind::Main,
                ));
                PagedSpaceBase::refill_free_list(
                    PagedNewSpace::paged_space(Self::paged_new_space(this)) as *mut PagedSpaceBase
                );
            }
            GCTracer::notify_full_sweeping_completed_and_stop_cycle_if_finished(Self::tracer(this));
        }
        if matches!(mode, SweepingForcedFinalizationMode::UnifiedHeap) {
            // Ensure that sweeping is also completed for the C++ managed heap.
            cpp_heap::CppHeap::finish_sweeping_if_running(cpp_heap::CppHeap::from(Self::cpp_heap(this)));
        }
    }

    pub unsafe fn ensure_quarantined_pages_sweeping_completed(this: *mut Self) {
        if (*V8_FLAGS.p()).minor_ms.to_bool() {
            return;
        }
        ScavengerCollector::complete_sweeping_quarantined_pages_if_needed((*this).scavenger_collector.arrow());
    }

    pub unsafe fn ensure_young_sweeping_completed(this: *mut Self) {
        Self::complete_array_buffer_sweeping(this);
        Self::ensure_quarantined_pages_sweeping_completed(this);
        if !Sweeper::minor_sweeping_in_progress(Self::sweeper(this)) {
            return;
        }
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Self::tracer(this),
            ScopeId::MINOR_MS_COMPLETE_SWEEPING,
            ThreadKind::Main,
        ));
        Sweeper::ensure_minor_completed(Self::sweeper(this));
        PagedSpaceBase::refill_free_list(PagedNewSpace::paged_space(Self::paged_new_space(this)) as *mut PagedSpaceBase);
        GCTracer::notify_young_sweeping_completed_and_stop_cycle_if_finished(Self::tracer(this));
    }

    pub unsafe fn notify_loading_started(this: *mut Self) {
        GCHintState::notify_started(&raw mut (*this).loading_state, this);
    }

    pub unsafe fn notify_loading_ended(this: *mut Self, context: LeaveHeapState) {
        GCHintState::notify_ended(&raw mut (*this).loading_state, this);
        if matches!(context, LeaveHeapState::Notify) {
            let job = IncrementalMarking::incremental_marking_job(Self::incremental_marking(this));
            if !job.is_null() {
                // The task will start incremental marking (if needed not already started)
                // and advance marking if incremental marking is active.
                IncrementalMarkingJob::schedule_task(job);
            }
        } else {
            // Nothing to do here because we only trigger this from a GC.
        }
    }

    pub unsafe fn notify_input_handling_started(this: *mut Self) {
        if Self::is_input_handling(this) {
            return;
        }
        GCHintState::notify_started(&raw mut (*this).input_handling_state, this);
    }

    pub unsafe fn notify_input_handling_ended(this: *mut Self, context: LeaveHeapState) {
        if !Self::is_input_handling_initialized(this) {
            return;
        }
        GCHintState::notify_ended(&raw mut (*this).input_handling_state, this);
        // TODO(crbug.com/444705203): Merge this function with |notify_loading_ended|
        // once the feature flag is removed.
        if !(*V8_FLAGS.p()).optimize_for_input_handling.to_bool() {
            return;
        }
        if matches!(context, LeaveHeapState::Notify) {
            let job = IncrementalMarking::incremental_marking_job(Self::incremental_marking(this));
            if !job.is_null() {
                // The task will start incremental marking (if needed not already
                // started) and advance marking if incremental marking is active.
                IncrementalMarkingJob::schedule_task(job);
            }
        } else {
            // Nothing to do here because we only trigger this from a GC.
        }
    }
}

impl GCHintState {
    pub unsafe fn construct(
        this: *mut Self,
        max_time_ms: f64,
        track_name: *const i8,
        track_tag: *const i8,
        parent_track: *const NamedTrack,
    ) {
        (*this).start_time_ms = atomic_2::<f64>::new(Self::INACTIVE);
        (*this).max_time_ms = max_time_ms;
        (*this).track = make_unique::<NamedTrack>(NamedTrack::new::<StaticString>(StaticString::new(track_name)));
        (*this).tag = track_tag;
    }

    pub unsafe fn destroy(this: *mut Self) { UniquePtrNamedTrack::destroy_3(&raw mut (*this).track); }

    pub unsafe fn notify_started(this: *mut Self, heap: *mut Heap) {
        Self::is_initialized(this);
        let now_ms = Heap::monotonically_increasing_time_in_ms(heap);
        AtomicBaseF64::store(&raw mut (*this).start_time_ms.base, now_ms, MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn notify_ended(this: *mut Self, heap: *mut Heap) {
        AtomicBaseF64::store(&raw mut (*this).start_time_ms.base, Self::INACTIVE, MEMORY_ORDER_RELAXED);
    }
}

impl Heap {
    pub unsafe fn next_script_id(this: *mut Self) -> i32 {
        let last_script_id_slot =
            FullObjectSlot::with_ptr_ptr(RootsTable::index_mut(Self::roots_table(this), RootIndex::LastScriptId));
        let mut last_id = cast::<TaggedObject, TaggedSmi, Smi, Object>(last_script_id_slot.relaxed_load());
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
            last_id = cast::<TaggedObject, TaggedSmi, Smi, Object>(last_script_id_slot.relaxed_compare_and_swap(
                TaggedObject::from_tagged_impl(last_id.base),
                TaggedObject::from_tagged_impl(new_id.base),
            ));
            if !last_id.base.ne(last_id_before_cas.base) {
                break;
            }
        }
        new_id.value()
    }

    pub unsafe fn next_debugging_id(this: *mut Self) -> i32 {
        let mut last_id = Self::last_debugging_id(this).value();
        if last_id as u32 == BitFieldI32_4_20::MAX {
            last_id = DebugInfo::NO_DEBUGGING_ID;
        }
        last_id = last_id.wrapping_add(1);
        Self::set_last_debugging_id(this, Smi::from_int(last_id));
        last_id
    }

    pub unsafe fn next_stack_trace_id(this: *mut Self) -> i32 {
        let mut last_id = Self::last_stack_trace_id(this).value();
        if last_id == Smi::MAX_VALUE {
            last_id = 0;
        }
        last_id = last_id.wrapping_add(1);
        Self::set_last_stack_trace_id(this, Smi::from_int(last_id));
        last_id
    }

    pub unsafe fn get_total_allocated_bytes(this: *mut Self) -> usize {
        AtomicBaseUsize::load(&raw const (*this).total_allocated_bytes.base.base, MEMORY_ORDER_RELAXED)
    }
}

impl EmbedderStackStateScope {
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        origin: EmbedderStackStateOrigin,
        stack_state: EmbedderStackState,
    ) {
        (*this).heap = heap;
        (*this).old_stack_state = (*(*this).heap).embedder_stack_state;
        (*this).old_origin = (*heap).embedder_stack_state_origin;
        // Explicit scopes take precedence over implicit scopes.
        if matches!(origin, EmbedderStackStateOrigin::ExplicitInvocation)
            || ne_v_embedder_stack_state_origin(
                &raw const (*(*this).heap).embedder_stack_state_origin,
                &EmbedderStackStateOrigin::ExplicitInvocation,
            )
        {
            (*(*this).heap).embedder_stack_state = stack_state;
            (*(*this).heap).embedder_stack_state_origin = optional::<EmbedderStackStateOrigin>::from_v_ref(origin);
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*(*this).heap).embedder_stack_state = (*this).old_stack_state;
        (*(*this).heap).embedder_stack_state_origin = (*this).old_origin;
    }
}

impl Destroy<(), (), (), 0, 0, 0> for EmbedderStackStateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { EmbedderStackStateScope::destroy(this) }
}

impl CppClassNamesAsHeapObjectNameScope {
    pub unsafe fn construct(this: *mut Self, heap: *mut CppHeap) {
        (*this).scope =
            make_unique_4::<HeapBase, ClassNameAsHeapObjectNameScope>(cpp_heap::CppHeap::from(heap) as *mut HeapBase);
    }

    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrClassNameAsHeapObjectNameScope::destroy_2::<()>(&raw mut (*this).scope);
    }
}

impl CodePageMemoryModificationScopeForDebugging {
    /// When we zap newly allocated MemoryChunks, the chunk is not initialized yet
    /// and we can't use the regular CodePageMemoryModificationScope since it will
    /// access the page header. Hence, use the VirtualMemory for tracking instead.
    pub unsafe fn construct_with_heap(
        this: *mut Self,
        heap: *mut Heap,
        reservation: *mut VirtualMemory,
        region: AddressRegion,
    ) {
        _ = RwxMemoryWriteScope::new(c"Write access for zapping.".as_ptr());
        unreachable!()
    }

    pub unsafe fn construct(this: *mut Self, chunk: *mut BasePage) {
        _ = RwxMemoryWriteScope::new(c"Write access for zapping.".as_ptr());
        unreachable!()
    }

    pub unsafe fn destroy(this: *mut Self) { RwxMemoryWriteScope::destroy(&raw mut (*this).rwx_write_scope); }
}

impl ConservativePinningScope {
    /// `frame_address` is used an initial fast frame address. If it doesn't cover
    /// this scope, it will be ignored and replaced with a frame address that does
    /// include this scope.
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        (*this).heap = heap;
        // `frame_address` should be higher than `this`, but we observed that this
        // may not hold in some cases (e.g. due to missing inlining or unexpected
        // frame layouts). In such cases, we scan the stack either from the last
        // c_entry_fp or the whole stack.
        let c_entry_fp = *Isolate::c_entry_fp_address(Heap::isolate((*this).heap));
        let frame_address: *const rt::c_void = if c_entry_fp == NULL_ADDRESS {
            Stack::stack_start(Heap::stack((*this).heap))
        } else {
            c_entry_fp as *const rt::c_void
        };
        // The stack segment covered by this scope should include the scope itself.
        (*(*this).heap).selective_stack_scan_start_address = optional::<*const rt::c_void>::from_v_ref(frame_address);
    }

    pub unsafe fn destroy(this: *mut Self) {
        OptionalDestructBaseTrue::<*const rt::c_void>::reset(
            &raw mut (*(*this).heap).selective_stack_scan_start_address.base.base.base.base.base.base,
        );
    }
}

impl Heap {
    pub unsafe fn is_pending_allocation_slow(
        this: *mut Self,
        object: TaggedHeapObject,
        chunk: *mut MemoryChunk,
    ) -> bool {
        let base_space = BasePage::owner(MemoryChunk::metadata_with_isolate(chunk, Self::isolate(this)));
        let addr = object.address();
        match BaseSpace::identity(base_space) {
            AllocationSpace::NEW_SPACE | AllocationSpace::NEW_LO_SPACE => {
                YoungPendingAllocations::contains_synchronized((*this).young_pending_allocations.arrow(), addr)
            }
            AllocationSpace::OLD_SPACE => {
                MainAllocator::is_pending_allocation(HeapAllocator::old_space_allocator(Self::allocator(this)), addr)
            }
            AllocationSpace::CODE_SPACE => {
                MainAllocator::is_pending_allocation(HeapAllocator::code_space_allocator(Self::allocator(this)), addr)
            }
            AllocationSpace::TRUSTED_SPACE => MainAllocator::is_pending_allocation(
                HeapAllocator::trusted_space_allocator(Self::allocator(this)),
                addr,
            ),
            AllocationSpace::LO_SPACE | AllocationSpace::CODE_LO_SPACE | AllocationSpace::TRUSTED_LO_SPACE => {
                addr == HeapAllocator::pending_large_object(Self::allocator(this))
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
