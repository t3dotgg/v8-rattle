// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/heap-inl.h, src/heap/heap.cc, src/heap/heap.h

use crate::instance_types;
use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::imports::stdout;
use crate::include::cppgc::common::{EmbedderStackState, embedder_stack_state};
use crate::include::cppgc::heap::StackStartMarker;
use crate::include::cppgc::internal::base_page_handle::BasePageHandle;
use crate::include::cppgc::internal::persistent_node::{CrossThreadPersistentRegion, PersistentRegionBase};
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_array_buffer::{ArrayBuffer_Allocator, ArrayBuffer_Allocator_vtable};
use crate::include::v8_callbacks::{
    GCCallbackFlags, GCType, crash_key_size, kGCCallbackFlagCollectAllAvailableGarbage,
    kGCCallbackFlagCollectAllExternalMemory, kGCCallbackFlagForced, kGCCallbackFlagLastResort,
    kGCCallbackFlagSynchronousPhantomCallbackProcessing, kGCCallbackScheduleIdleGarbageCollection,
    kGCTypeIncrementalMarking, kGCTypeMarkSweepCompact, kGCTypeMinorMarkSweep, kGCTypeScavenge, kNoGCCallbackFlags,
};
use crate::include::v8_cppgc::{CppHeap, CppHeapCreateParams};
use crate::include::v8_embedder_heap::EmbedderRootsHandler;
use crate::include::v8_internal::{
    GB, KB, MB, StrongRootAllocatorBase, kHeapObjectTag, kNullAddress, kPtrComprCageReservationSize,
};
use crate::include::v8_isolate::{
    Isolate_UseCounterFeature, MemoryPressureLevel, ResourceConstraints, isolate_priority, memory_pressure_level,
};
use crate::include::v8_local_handle::Local;
use crate::include::v8_platform::{
    PageAllocator, Platform, Platform_vtable, TaskPriority, TaskRunner, TaskRunner_vtable, Task_vtable,
    TracingController_vtable, task_priority,
};
use crate::include::v8_promise::Promise_Resolver;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_statistics::{
    HeapSpaceStatistics, HeapStatistics, MeasureMemoryDelegate_vtable, MeasureMemoryExecution, MeasureMemoryMode,
};
use crate::lib::__algorithm::clamp::clamp_usize;
use crate::lib::__algorithm::find::__Cr_find_T_T_T_232_68ed5;
use crate::lib::__algorithm::max::max_usize;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_b8bb1, __Cr_atomic_93441, __Cr_atomic_d82f7, __atomic_base_ForceState_0, __atomic_base_f64_0,
    __atomic_base_i32_0, __atomic_base_usize_0, atomic_i32,
};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::lib::__bit::bit_ceil::bit_ceil_usize;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__functional::function::{__Cr_function_8eaa9, __Cr_function_fn_667c0};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_CppHeap_84e1f, __Cr_unique_ptr_CppHeap_ec652,
    __Cr_unique_ptr_MeasureMemoryDelegate_1f441, __Cr_unique_ptr_Task_abff1, make_unique_T_712, op_eq, unique_ptr_4834,
    unique_ptr_AllocationObserver, unique_ptr_AllocationTrackerForDebugging, unique_ptr_ArrayBufferSweeper,
    unique_ptr_ClassNameAsHeapObjectNameScope, unique_ptr_CollectionBarrier, unique_ptr_ConcurrentMarking,
    unique_ptr_EphemeronRememberedSet, unique_ptr_GCTracer, unique_ptr_HeapLimits, unique_ptr_HeapObjectsFilter,
    unique_ptr_HeapProfiler, unique_ptr_IncrementalMarking, unique_ptr_IsolateSafepoint,
    unique_ptr_MarkCompactCollector, unique_ptr_MemoryAllocator, unique_ptr_MemoryBalancer,
    unique_ptr_MemoryMeasurement, unique_ptr_MemoryReducerBase, unique_ptr_MinorGCJob,
    unique_ptr_MinorMarkSweepCollector, unique_ptr_NamedTrack, unique_ptr_ObjectIterator, unique_ptr_ObjectStats,
    unique_ptr_PersistentHandles, unique_ptr_SafepointScope, unique_ptr_ScavengerCollector, unique_ptr_Space,
    unique_ptr_Sweeper, unique_ptr_YoungPendingAllocations,
};
use crate::lib::__optional::comparison::op_ne;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr___optional_destruct_base_48189, __Cr_optional_15d95, __Cr_optional_695cf,
    __optional_move_base_OptionalTimedHistogramScope_0, __optional_move_base_SafepointScope_0,
    __optional_move_base_TimedHistogramScope_0, optional_MutexGuard, optional_Tagged_Code, optional_Tagged_GcSafeCode,
    optional_Tagged_InstructionStream,
};
use crate::lib::__ostream::basic_ostream::{op_shl_StdoutStream_fn_0, op_shl_StdoutStream_usize_0, op_shl_i8_array_ref};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tuple::ignore::{__ignore_type, ignore_};
use crate::lib::__utility::pair::{
    __Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, __Cr_make_pair_T_T_525_9be21, __Cr_pair_fn_void_ptr_0232b,
    make_pair_T_i8_array_ref_525, pair,
};
use crate::lib::__vector::erase::erase;
use crate::lib::__vector::vector::{
    __Cr_vector_Isolate_ptr_e5309, __Cr_vector_pair_fn_void_ptr_f3cfc, vector_ElementOfImplCorpusType,
    vector_Handle_NativeContext, vector_Handle_PrototypeInfo, vector_HeapObjectAllocationTracker_ptr,
    vector_TaggedImpl_1_usize, vector_Tagged_HeapObject, vector_Tagged_WeakArrayList, vector_fc75, vector_i32,
    vector_unique_ptr_CustomSpaceBase,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::iomanip::{__Cr_setprecision_i32_62ece, op_shl___iom_t5_ref, op_shl_i8_char_traits_i8, setw};
use crate::lib::ios::{dec, fixed, hex};
use crate::lib::source_location::{
    __Cr_source_location___impl_value_1e7c4, __Cr_source_location___impl_value_210a0,
    __Cr_source_location___impl_value_30363, __Cr_source_location___impl_value_6ae14,
    __Cr_source_location___impl_value_9cd80, __Cr_source_location___impl_value_ac807, source_location,
};
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::functional::overload::{Overload_Lambda_Lambda_13e6, absl_Overload_7a49b};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_BasePage_ptr_3855};
use crate::lib::unordered_set::unordered_set_Tagged_HeapObject_Hasher;
use crate::opaque::{
    AllowAllocationTag, ByteSizeTag, ClearFreedMemoryModeTag, ClearRecordedSlotsTag, GCEpochTag, HeapObjectSizeTag,
    HexAddressTag, InvalidateExternalPointerSlotsTag, InvalidateRecordedSlotsTag, PerformHeapLimitCheckTag,
    PerformIneffectiveMarkCompactCheckTag, VerifyNoSlotsRecordedTag,
};
use crate::src::api::api::Utils;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::atomicops::Relaxed_Store_i32;
use crate::src::base::bit_field::BitField_i32_4_20;
use crate::src::base::bounded_page_allocator::{BoundedPageAllocator, BoundedPageAllocator_AllocationStatus, ToString};
use crate::src::base::build_config::kPageSizeBits;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::{Flags, base_op_and_T_T_da37f};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::{CmpLTImpl_usize_usize, FatalNoSecurityImpact, V8_Fatal, base_CmpEQImpl_T_T_424_cba87};
use crate::src::base::macros::RoundUp_usize;
use crate::src::base::numerics::safe_conversions::saturated_cast_usize_eab3;
use crate::src::base::platform::memory::{Free, Malloc};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{OS, Stack_PreventNonDefaultParameters};
use crate::src::base::platform::time::{TimeConstants, TimeDelta, TimeTicks};
use crate::src::base::small_vector::{
    SmallVector_GCRootsProvider_ptr_4, SmallVector_u32_8, base_kInlineSize_b0ac7, base_kInlineSize_ff5f3,
};
use crate::src::base::strong_alias::{StrongAlias, base_op_eq_T_T_53011, base_op_eq_T_T_b5b25, op_shl};
use crate::src::base::thread_id::ThreadId;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{base_VectorOf_T_256_5c07f, base_Vector_d161b};
use crate::src::builtins::builtins::{Builtins, op_inc};
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::assert_scope::{
    DisallowJSObjectModification, DisallowJavascriptExecution, internal_PerThreadAssertScopeEmpty_a2f5d,
};
use crate::src::common::code_memory_access::{
    RwxMemoryWriteScope, ThreadIsolation, WritableFreeSpace, WritableJitPage, thread_isolation_jit_allocation_type,
};
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationSpace, AllocationType, CODE_LO_SPACE, CODE_SPACE, EXECUTABLE,
    FIRST_GROWABLE_PAGED_SPACE, FIRST_MUTABLE_SPACE, GarbageCollectionReason, GarbageCollector, HeapGrowingMode,
    IsAnyCodeSpace, IsolateMarkingFlag, LAST_GROWABLE_PAGED_SPACE, LAST_MUTABLE_SPACE, LAST_SPACE, LO_SPACE,
    NEW_LO_SPACE, NEW_SPACE, NOT_EXECUTABLE, OLD_SPACE, PtrComprCageBase, RO_SPACE, RequestedGCKind, SHARED_LO_SPACE,
    SHARED_SPACE, SHARED_TRUSTED_LO_SPACE, SHARED_TRUSTED_SPACE, TRUSTED_LO_SPACE, TRUSTED_SPACE,
    ToString_AllocationSpace, ToString_GarbageCollectionReason, TrustedPointerMode, allocation_type, blocking_behavior,
    garbage_collection_reason, garbage_collector, heap_growing_mode, isolate_marking_flag, kAcquireLoad,
    kClearedFreeMemoryValue, kDoubleSize, kExternalAllocationSoftLimit, kInitialGCEpoch, kMaximalCodeRangeSize,
    kRelaxedLoad, kRelaxedStore, kReleaseStore, kSystemPointerSize, kTaggedAligned, kTaggedSize, requested_gc_kind,
    thread_kind,
};
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, MainCage, V8HeapCompressionSchemeImpl};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher;
use crate::src::copies::base::logging::{
    CmpEQImpl_usize_i32, CmpGEImpl_isize_isize, CmpGTImpl_i32_isize, CmpLEImpl_usize_i32, CmpNEImpl_fn_fn,
};
use crate::src::copies::base::macros::{RoundDown_262144_usize, RoundUp_i32};
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_640f, make_unique_ActivateMemoryReducerTask_0, make_unique_AllocationTrackerForDebugging_0,
    make_unique_ClassNameAsHeapObjectNameScope_0, make_unique_CodeLargeObjectSpace_0, make_unique_CodeSpace_0,
    make_unique_HeapProfiler_0, make_unique_IsolateSafepoint_0, make_unique_MemoryPressureInterruptTask_0,
    make_unique_NewLargeObjectSpace_0, make_unique_OldLargeObjectSpace_0, make_unique_OldSpace_0,
    make_unique_PagedNewSpace_0, make_unique_SemiSpaceNewSpace_0, make_unique_SharedLargeObjectSpace_0,
    make_unique_SharedSpace_0, make_unique_SharedTrustedLargeObjectSpace_0, make_unique_SharedTrustedSpace_0,
    make_unique_StickySpace_0, make_unique_StressConcurrentAllocationTask_0, make_unique_TaskOnContextDispose_0,
    make_unique_TrustedLargeObjectSpace_0, make_unique_TrustedSpace_0, make_unique_UnreachableObjectsFilter_0,
    make_unique_YoungPendingAllocations_0,
};
use crate::src::debug::debug::Debug;
use crate::src::execution::embedder_state::EmbedderState;
use crate::src::execution::isolate::{ExecutionAccess, Isolate};
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::v8threads::ThreadManager;
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::global_handles::{EternalHandles, GlobalHandles};
use crate::src::handles::handle_scope_implementer::HandleScopeImplementer;
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, internal_handle_T_Isolate_ptr_72_3c72b, internal_handle_T_Isolate_ptr_72_9e799,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::handles::persistent_handles::PersistentHandlesList;
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::allocation_observer::{AllocationObserver, PauseAllocationObserversScope};
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult, allocation_origin};
use crate::src::heap::array_buffer_sweeper::ArrayBufferSweeper;
use crate::src::heap::base::basic_slot_set::KEEP_EMPTY_BUCKETS;
use crate::src::heap::base::stack::{Stack, StackVisitor};
use crate::src::heap::base::worklist::WorklistBase;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::{BaseSpace, BaseSpace_vtable};
use crate::src::heap::code_range::CodeRange;
use crate::src::heap::code_stats::CodeStatistics;
use crate::src::heap::collection_barrier::CollectionBarrier;
use crate::src::heap::concurrent_marking::ConcurrentMarking;
use crate::src::heap::conservative_stack_visitor::ConservativeStackVisitor;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::ephemeron_remembered_set::EphemeronRememberedSet;
use crate::src::heap::factory::Factory;
use crate::src::heap::free_list::{FreeList, FreeListCategory, kFirstCategory};
use crate::src::heap::gc_callbacks::{GCCallbacks, GCCallbacksInSafepoint, GCRootsProvider, GCRootsProvider_vtable};
use crate::src::heap::gc_tracer::{
    GCTracer, GCTracer_RecordGCPhasesInfo, GCTracer_Scope, GCTracer_Scope_ScopeId, gc_tracer_marking_type,
    kOnlyAtomicPause, kUpToAndIncludingAtomicPause,
};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::heap_controller::{HeapLimitBounds, HeapLimits};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_layout_tracer::HeapLayoutTracer;
use crate::src::heap::heap_visitor::{HeapVisitor, VisitWeakList_Context, VisitWeakList_JSFinalizationRegistry};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::incremental_marking_job::IncrementalMarkingJob;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::large_spaces::{
    CodeLargeObjectSpace, LargeObjectSpace, NewLargeObjectSpace, OldLargeObjectSpace, SharedLargeObjectSpace,
    SharedTrustedLargeObjectSpace, TrustedLargeObjectSpace,
};
use crate::src::heap::local_heap::{LocalHeap, LocalHeap_AtomicThreadState};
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
use crate::src::heap::memory_reducer::{MemoryReducerBase, MemoryReducerBase_vtable};
use crate::src::heap::minor_gc_job::MinorGCJob;
use crate::src::heap::minor_mark_sweep::MinorMarkSweepCollector;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::new_spaces::{NewSpace, NewSpace_vtable, PagedNewSpace, PagedSpaceForNewSpace, SemiSpaceNewSpace};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::object_lock::ObjectLock;
use crate::src::heap::object_stats::ObjectStats;
use crate::src::heap::paged_spaces::{
    CodeSpace, OldSpace, PagedSpace, PagedSpaceBase, SharedSpace, SharedTrustedSpace, StickySpace, TrustedSpace,
};
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::heap::pending_allocations::YoungPendingAllocations;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::heap::read_only_spaces::{ReadOnlySpace, ReadOnlySpace_vtable, SharedReadOnlySpace};
use crate::src::heap::remembered_set::RememberedSet;
use crate::src::heap::safepoint::{
    GlobalSafepoint, IsolateSafepoint, SafepointScope, kGlobalSafepointForSharedSpaceIsolate,
    kGlobalSafepointForSharedSpaceIsolate_,
};
use crate::src::heap::scavenger::ScavengerCollector;
use crate::src::heap::spaces::{
    ObjectIterator, ObjectIterator_vtable, PageIteratorImpl, Space, SpaceIterator, Space_vtable,
};
use crate::src::heap::stress_scavenge_observer::{StressScavengeObserver, StressScavengeObserver_vtable};
use crate::src::heap::sweeper::Sweeper;
use crate::src::heap::visit_object::VisitObject;
use crate::src::heap::weak_object_worklists::WeakObjects;
use crate::src::ic::stub_cache::StubCache;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::v8::{V8, V8_kHeapOOM};
use crate::src::logging::code_events::Logger;
use crate::src::logging::counters::{Counters, Histogram, StatsCounter};
use crate::src::logging::counters_scopes::{
    OptionalTimedHistogramScope, TimedHistogramScope, optional_timed_histogram_scope_mode,
};
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::tracing_flags::TracingFlags;
use crate::src::objects::allocation_site::AllocationSiteCache;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, Cast_Smi_Object_Tagged, SbxCast_MutablePage_BasePage, SbxCast_NormalPage_BasePage,
    SbxCast_NormalPage_MutablePage, TryCast_HeapObject_Object_Tagged, UncheckedCast_HeapObject_Object,
    UncheckedCast_Object_Object, UncheckedCast_Smi_Object, internal_Cast_T_SourceLocation_520_7b03b,
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_TrustedCast_T_SourceLocation_390_8b37f,
    internal_UncheckedCast_T_244_43efd, internal_UncheckedCast_T_244_a746d,
    internal_UncheckedCast_Tagged_HeapObject_244_eea31, internal_UncheckedCast_Tagged_Object_244_56155,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::{Code, GcSafeCode};
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot, OffHeapCompressedObjectSlot};
use crate::src::objects::contexts::{Context, ContextCell, NativeContext};
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{NameDictionary, NumberDictionary};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata};
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TaggedArrayBase_ArrayList_Object_HeapObject,
    TaggedArrayBase_FixedArray_Object, TaggedArrayBase_WeakFixedArray_MaybeObject, TrustedFixedArray,
    TrustedWeakFixedArray, WeakArrayList, WeakFixedArray, kElementSize,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{
    ByteArray, FixedDoubleArray, PrimitiveArrayBase_ByteArray_u8, PrimitiveArrayBase_FixedDoubleArray_f64,
    TrustedByteArray,
};
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::hash_seed_wrapper::HashSeedWrapper;
use crate::src::objects::hash_table::RegisteredSymbolTable;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, IsByteArray_Tagged_HeapObject, IsExternalString_Tagged_HeapObject, IsFixedArray_Tagged_HeapObject,
    IsFixedDoubleArray_Tagged_HeapObject, IsInternalizedString_Tagged_HeapObject, IsMap_Tagged_HeapObject,
    IsNativeContext_Tagged_HeapObject, IsPrototypeInfo_Tagged_HeapObject, IsSharedFunctionInfo_Tagged_HeapObject,
    IsThinString, IsWeakArrayList,
};
use crate::src::objects::hole::{
    ArgumentsMarker, BasicBlockCountersMarker, ExceptionHole, HashTableHole, OptimizedOut, PromiseHole,
    PropertyCellHole, SelfReferenceMarker, StaleRegister, TdzHole, TerminationException, TheHole, UninitializedHole,
};
use crate::src::objects::instance_type::IsFreeSpaceOrFiller;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array_buffer::ArrayBufferExtension;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_weak_refs::JSFinalizationRegistry;
use crate::src::objects::literal_objects::{ArrayBoilerplateDescription, ObjectBoilerplateDescription};
use crate::src::objects::lookup_cache::DescriptorLookupCache;
use crate::src::objects::map::Map;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::object_predicates::IsHeapObject;
use crate::src::objects::objects::{Object, Relocatable, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::{Boolean, False, Null, True, Undefined};
use crate::src::objects::oddball_predicates::{IsInaccessible, IsTheHole, IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::prototype_info::{PrototypeInfo, PrototypeUsers};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::{
    CppHeapPointerSlot, ExternalPointerSlot, FullObjectSlot, Relaxed_MemsetTagged_CompressedObjectSlot,
    SlotBase_AtomicSlot_u32_4, SlotBase_CompressedMaybeObjectSlot_u32_4, SlotBase_CompressedObjectSlot_u32_4,
    SlotBase_FullObjectSlot_usize_8, SlotBase_OffHeapObjectSlot_u32_4, TrustedPointerSlot,
    internal_kSlotDataSize_4d82c, internal_kSlotDataSize_e5c4a,
};
use crate::src::objects::slots_atomic::{AtomicSlot, AtomicSlot_Reference};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ExternalString, ExternalStringResourceWrapper, InternalizedString, String_};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{
    MakeWeak, ReadOnly, Tagged_142c, Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Tagged_Smi,
    Tagged_Union_Smi_WeakArrayList, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::TaggedField_Object;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::{FunctionTemplateInfo, TemplateInfo};
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::objects::visitors::{
    ClientRootVisitor, ObjectVisitor, ObjectVisitorWithCageBases, Root, RootVisitor, RootVisitor_vtable,
    VisitorSynchronization, VisitorSynchronization_SyncTag, root,
};
use crate::src::profiler::heap_profiler::HeapProfiler;
use crate::src::regexp::regexp::{ResultsCache, ResultsCache_MatchGlobalAtom};
use crate::src::roots::roots::{ReadOnlyRoots, RootsTable, root_index};
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTable_Space;
use crate::src::sandbox::external_entity_table::ExternalEntityTable_Space;
use crate::src::sandbox::external_pointer_table::ExternalPointerTable_Space;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
use crate::src::sandbox::trusted_pointer_scope::DisableTrustedPointerPublishingScope;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
use crate::src::snapshot::embedded::embedded_data::OffHeapInstructionStream;
use crate::src::snapshot::serializer_deserializer::SerializerDeserializer;
use crate::src::strings::string_hasher::RunningStringHasher;
use crate::src::tasks::cancelable_task::CancelableTask;
use crate::src::tracing::trace_event::TraceEventHelper;
use crate::src::tracing::trace_event_no_perfetto::{NamedTrack, StaticString, ThreadTrack, Track};
use crate::src::utils::allocation::{GetRandomMmapAddr, VirtualMemory, VirtualMemoryCage};
use crate::src::utils::memcopy::{CopyTagged, MemCopy, MemMove};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::{GetCurrentStackPosition, PrintF, PrintIsolate};
use crate::src::wasm::stacks::StackPool;
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_objects::{WasmDispatchTable, WasmNull};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use rt::offset_of;

impl Heap {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { Isolate::FromHeap(this) }

    /// Check if we run on isolate's main thread.
    #[inline]
    pub unsafe fn IsMainThread(this: *const Self) -> bool {
        Isolate::thread_id(Self::isolate(this)).op_eq(ThreadId::Current())
    }

    #[inline(always)]
    pub unsafe fn external_memory(this: *const Self) -> usize {
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).external_memory_total_.base.base,
            memory_order_relaxed,
        )
    }

    // ===========================================================================
    // Root set access. ==========================================================
    // ===========================================================================

    /// Shortcut to the roots table stored in the Isolate.
    #[inline(always)]
    pub unsafe fn roots_table(this: *mut Self) -> *mut RootsTable { Isolate::roots_table(Self::isolate(this)) }

    #[inline]
    pub unsafe fn api_private_symbol_table(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<RegisteredSymbolTable, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kApiPrivateSymbolTable,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<RegisteredSymbolTable>(obj)
    }

    #[inline]
    pub unsafe fn api_symbol_table(this: *mut Self) -> internal_Tagged_c3d49<RegisteredSymbolTable, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kApiSymbolTable));
        internal_UncheckedCast_Tagged_Object_244_56155::<RegisteredSymbolTable>(obj)
    }

    #[inline]
    pub unsafe fn arguments_iterator_accessor(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kArgumentsIteratorAccessor,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<AccessorInfo>(obj)
    }

    #[inline]
    pub unsafe fn array_buffer_detaching_protector(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kArrayBufferDetachingProtector,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<PropertyCell>(obj)
    }

    #[inline]
    pub unsafe fn array_buffer_mutable_protector(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kArrayBufferMutableProtector,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<PropertyCell>(obj)
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_fulfilled_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kArrayFromAsyncArrayLikeOnFulfilledSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_rejected_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kArrayFromAsyncArrayLikeOnRejectedSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_fulfilled_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kArrayFromAsyncIterableOnFulfilledSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_rejected_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kArrayFromAsyncIterableOnRejectedSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn array_iterator_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kArrayIteratorProtector,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<PropertyCell>(obj)
    }

    #[inline]
    pub unsafe fn array_length_accessor(this: *mut Self) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kArrayLengthAccessor));
        internal_UncheckedCast_Tagged_Object_244_56155::<AccessorInfo>(obj)
    }

    #[inline]
    pub unsafe fn array_species_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kArraySpeciesProtector,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<PropertyCell>(obj)
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_fulfilled_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kAsyncDisposableStackOnFulfilledSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_rejected_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kAsyncDisposableStackOnRejectedSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn async_dispose_from_sync_dispose_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kAsyncDisposeFromSyncDisposeSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn async_from_sync_iterator_close_sync_and_rethrow_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kAsyncFromSyncIteratorCloseSyncAndRethrowSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn async_function_await_reject_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kAsyncFunctionAwaitRejectClosureSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn async_function_await_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kAsyncFunctionAwaitResolveClosureSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn async_generator_await_reject_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kAsyncGeneratorAwaitRejectClosureSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn async_generator_await_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kAsyncGeneratorAwaitResolveClosureSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_reject_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kAsyncGeneratorReturnClosedRejectClosureSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kAsyncGeneratorReturnClosedResolveClosureSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn async_generator_return_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kAsyncGeneratorReturnResolveClosureSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn async_generator_yield_with_await_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kAsyncGeneratorYieldWithAwaitResolveClosureSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn async_iterator_prototype_async_dispose_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kAsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn async_iterator_value_unwrap_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kAsyncIteratorValueUnwrapSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn basic_block_profiling_data(this: *mut Self) -> internal_Tagged_c3d49<ArrayList, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kBasicBlockProfilingData,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<ArrayList>(obj)
    }

    #[inline]
    pub unsafe fn bound_function_length_accessor(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kBoundFunctionLengthAccessor,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<AccessorInfo>(obj)
    }

    #[inline]
    pub unsafe fn bound_function_name_accessor(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kBoundFunctionNameAccessor,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<AccessorInfo>(obj)
    }

    #[inline]
    pub unsafe fn builtins_constants_table(this: *mut Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kBuiltinsConstantsTable,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<FixedArray>(obj)
    }

    #[inline]
    pub unsafe fn cached_bigint_divisor(this: *mut Self) -> Tagged_Object {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kCachedBigIntDivisor));
        UncheckedCast_Object_Object(obj)
    }

    #[inline]
    pub unsafe fn construct_stub_create_deopt_pc_offset(this: *mut Self) -> Tagged_Smi {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kConstructStubCreateDeoptPCOffset,
        ));
        UncheckedCast_Smi_Object(obj)
    }

    #[inline]
    pub unsafe fn construct_stub_invoke_deopt_pc_offset(this: *mut Self) -> Tagged_Smi {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kConstructStubInvokeDeoptPCOffset,
        ));
        UncheckedCast_Smi_Object(obj)
    }

    #[inline]
    pub unsafe fn current_microtask(this: *mut Self) -> Tagged_HeapObject {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kCurrentMicrotask));
        UncheckedCast_HeapObject_Object(obj)
    }

    #[inline]
    pub unsafe fn deopt_pc_offset_after_adapt_shadow_stack(this: *mut Self) -> Tagged_Smi {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kDeoptPCOffsetAfterAdaptShadowStack,
        ));
        UncheckedCast_Smi_Object(obj)
    }

    #[inline]
    pub unsafe fn detached_contexts(this: *mut Self) -> internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject> {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kDetachedContexts));
        internal_UncheckedCast_Tagged_Object_244_56155::<WeakArrayList>(obj)
    }

    #[inline]
    pub unsafe fn double_string_cache(this: *mut Self) -> internal_Tagged_c3d49<DoubleStringCache, Tagged_HeapObject> {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kDoubleStringCache));
        internal_UncheckedCast_Tagged_Object_244_56155::<DoubleStringCache>(obj)
    }

    #[inline]
    pub unsafe fn empty_protected_fixed_array(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<ProtectedFixedArray, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kEmptyProtectedFixedArray,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<ProtectedFixedArray>(obj)
    }

    #[inline]
    pub unsafe fn empty_protected_weak_fixed_array(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<ProtectedWeakFixedArray, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kEmptyProtectedWeakFixedArray,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<ProtectedWeakFixedArray>(obj)
    }

    #[inline]
    pub unsafe fn empty_script(this: *mut Self) -> internal_Tagged_c3d49<Script, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kEmptyScript));
        internal_UncheckedCast_Tagged_Object_244_56155::<Script>(obj)
    }

    #[inline]
    pub unsafe fn empty_trusted_byte_array(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kEmptyTrustedByteArray,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<TrustedByteArray>(obj)
    }

    #[inline]
    pub unsafe fn empty_trusted_fixed_array(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<TrustedFixedArray, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kEmptyTrustedFixedArray,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<TrustedFixedArray>(obj)
    }

    #[inline]
    pub unsafe fn empty_trusted_weak_fixed_array(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<TrustedWeakFixedArray, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kEmptyTrustedWeakFixedArray,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<TrustedWeakFixedArray>(obj)
    }

    #[inline]
    pub unsafe fn empty_wasm_dispatch_table(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<WasmDispatchTable, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kEmptyWasmDispatchTable,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<WasmDispatchTable>(obj)
    }

    #[inline]
    pub unsafe fn error_stack_getter_fun_template(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<FunctionTemplateInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kErrorStackGetterSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<FunctionTemplateInfo>(obj)
    }

    #[inline]
    pub unsafe fn error_stack_setter_fun_template(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<FunctionTemplateInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kErrorStackSetterSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<FunctionTemplateInfo>(obj)
    }

    #[inline]
    pub unsafe fn feedback_vectors_for_profiling_tools(this: *mut Self) -> Tagged_Object {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kFeedbackVectorsForProfilingTools,
        ));
        UncheckedCast_Object_Object(obj)
    }

    #[inline]
    pub unsafe fn function_length_accessor(this: *mut Self) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kFunctionLengthAccessor,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<AccessorInfo>(obj)
    }

    #[inline]
    pub unsafe fn function_name_accessor(this: *mut Self) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kFunctionNameAccessor));
        internal_UncheckedCast_Tagged_Object_244_56155::<AccessorInfo>(obj)
    }

    #[inline]
    pub unsafe fn function_prototype_accessor(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kFunctionPrototypeAccessor,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<AccessorInfo>(obj)
    }

    #[inline]
    pub unsafe fn functions_marked_for_disabled_eager_inlining(this: *mut Self) -> Tagged_Object {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kFunctionsMarkedForDisabledEagerInlining,
        ));
        UncheckedCast_Object_Object(obj)
    }

    #[inline]
    pub unsafe fn functions_marked_for_manual_optimization(this: *mut Self) -> Tagged_Object {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kFunctionsMarkedForManualOptimization,
        ));
        UncheckedCast_Object_Object(obj)
    }

    #[inline]
    pub unsafe fn interpreter_entry_return_pc_offset(this: *mut Self) -> Tagged_Smi {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kInterpreterEntryReturnPCOffset,
        ));
        UncheckedCast_Smi_Object(obj)
    }

    #[inline]
    pub unsafe fn is_concat_spreadable_protector(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kIsConcatSpreadableProtector,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<PropertyCell>(obj)
    }

    #[inline]
    pub unsafe fn js_to_wasm_wrappers(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<ProtectedWeakFixedArray, Tagged_HeapObject> {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kJSToWasmWrappers));
        internal_UncheckedCast_Tagged_Object_244_56155::<ProtectedWeakFixedArray>(obj)
    }

    #[inline]
    pub unsafe fn last_debugging_id(this: *mut Self) -> Tagged_Smi {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kLastDebuggingId));
        UncheckedCast_Smi_Object(obj)
    }

    #[inline]
    pub unsafe fn last_script_id(this: *mut Self) -> Tagged_Smi {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kLastScriptId));
        UncheckedCast_Smi_Object(obj)
    }

    #[inline]
    pub unsafe fn last_stack_trace_id(this: *mut Self) -> Tagged_Smi {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kLastStackTraceId));
        UncheckedCast_Smi_Object(obj)
    }

    #[inline]
    pub unsafe fn lazy_closure_accessor(this: *mut Self) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kInstantiateLazyClosureAccessor,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<AccessorInfo>(obj)
    }

    #[inline]
    pub unsafe fn locals_block_list_cache(this: *mut Self) -> Tagged_HeapObject {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kDebugLocalsBlockListCache,
        ));
        UncheckedCast_HeapObject_Object(obj)
    }

    #[inline]
    pub unsafe fn map_iterator_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kMapIteratorProtector));
        internal_UncheckedCast_Tagged_Object_244_56155::<PropertyCell>(obj)
    }

    #[inline]
    pub unsafe fn materialized_objects(this: *mut Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kMaterializedObjects));
        internal_UncheckedCast_Tagged_Object_244_56155::<FixedArray>(obj)
    }

    #[inline]
    pub unsafe fn mega_dom_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kMegaDOMProtector));
        internal_UncheckedCast_Tagged_Object_244_56155::<PropertyCell>(obj)
    }

    #[inline]
    pub unsafe fn message_listeners(this: *mut Self) -> internal_Tagged_c3d49<ArrayList, Tagged_HeapObject> {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kMessageListeners));
        internal_UncheckedCast_Tagged_Object_244_56155::<ArrayList>(obj)
    }

    #[inline]
    pub unsafe fn module_namespace_property_accessor(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kModuleNamespaceEntryAccessor,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<AccessorInfo>(obj)
    }

    #[inline]
    pub unsafe fn next_cached_bigint_divisor(this: *mut Self) -> Tagged_Object {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kNextCachedBigIntDivisor,
        ));
        UncheckedCast_Object_Object(obj)
    }

    #[inline]
    pub unsafe fn next_template_serial_number(this: *mut Self) -> Tagged_Smi {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kNextTemplateSerialNumber,
        ));
        UncheckedCast_Smi_Object(obj)
    }

    #[inline]
    pub unsafe fn no_date_time_configuration_change_protector(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kNoDateTimeConfigurationChangeProtector,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<PropertyCell>(obj)
    }

    #[inline]
    pub unsafe fn no_elements_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kNoElementsProtector));
        internal_UncheckedCast_Tagged_Object_244_56155::<PropertyCell>(obj)
    }

    #[inline]
    pub unsafe fn no_profiling_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kNoProfilingProtector));
        internal_UncheckedCast_Tagged_Object_244_56155::<PropertyCell>(obj)
    }

    #[inline]
    pub unsafe fn no_undetectable_objects_protector(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kNoUndetectableObjectsProtector,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<PropertyCell>(obj)
    }

    #[inline]
    pub unsafe fn number_string_not_regexp_like_protector(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kNumberStringNotRegexpLikeProtector,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<PropertyCell>(obj)
    }

    #[inline]
    pub unsafe fn promise_all_resolve_element_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kPromiseAllResolveElementClosureSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn promise_all_settled_reject_element_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kPromiseAllSettledRejectElementClosureSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn promise_all_settled_resolve_element_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kPromiseAllSettledResolveElementClosureSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn promise_any_reject_element_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kPromiseAnyRejectElementClosureSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn promise_capability_default_reject_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kPromiseCapabilityDefaultRejectSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn promise_capability_default_resolve_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kPromiseCapabilityDefaultResolveSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn promise_catch_finally_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kPromiseCatchFinallySharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn promise_get_capabilities_executor_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kPromiseGetCapabilitiesExecutorSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn promise_hook_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kPromiseHookProtector));
        internal_UncheckedCast_Tagged_Object_244_56155::<PropertyCell>(obj)
    }

    #[inline]
    pub unsafe fn promise_resolve_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kPromiseResolveProtector,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<PropertyCell>(obj)
    }

    #[inline]
    pub unsafe fn promise_species_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kPromiseSpeciesProtector,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<PropertyCell>(obj)
    }

    #[inline]
    pub unsafe fn promise_then_finally_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kPromiseThenFinallySharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn promise_then_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kPromiseThenProtector));
        internal_UncheckedCast_Tagged_Object_244_56155::<PropertyCell>(obj)
    }

    #[inline]
    pub unsafe fn promise_thrower_finally_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kPromiseThrowerFinallySharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn promise_value_thunk_finally_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kPromiseValueThunkFinallySharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn proxy_revoke_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kProxyRevokeSharedFun));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn public_symbol_table(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<RegisteredSymbolTable, Tagged_HeapObject> {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kPublicSymbolTable));
        internal_UncheckedCast_Tagged_Object_244_56155::<RegisteredSymbolTable>(obj)
    }

    #[inline]
    pub unsafe fn regexp_match_global_atom_cache(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kRegExpMatchGlobalAtomCache,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<FixedArray>(obj)
    }

    #[inline]
    pub unsafe fn regexp_multiple_cache(this: *mut Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kRegExpMultipleCache));
        internal_UncheckedCast_Tagged_Object_244_56155::<FixedArray>(obj)
    }

    #[inline]
    pub unsafe fn regexp_species_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kRegExpSpeciesProtector,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<PropertyCell>(obj)
    }

    #[inline]
    pub unsafe fn regexp_split_cache(this: *mut Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kRegExpSplitCache));
        internal_UncheckedCast_Tagged_Object_244_56155::<FixedArray>(obj)
    }

    #[inline]
    pub unsafe fn script_list(this: *mut Self) -> internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kScriptList));
        internal_UncheckedCast_Tagged_Object_244_56155::<WeakArrayList>(obj)
    }

    #[inline]
    pub unsafe fn serialized_global_proxy_sizes(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kSerializedGlobalProxySizes,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<FixedArray>(obj)
    }

    #[inline]
    pub unsafe fn serialized_objects(this: *mut Self) -> Tagged_HeapObject {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kSerializedObjects));
        UncheckedCast_HeapObject_Object(obj)
    }

    #[inline]
    pub unsafe fn set_iterator_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kSetIteratorProtector));
        internal_UncheckedCast_Tagged_Object_244_56155::<PropertyCell>(obj)
    }

    #[inline]
    pub unsafe fn shadow_realm_import_value_fulfilled_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kShadowRealmImportValueFulfilledSharedFun,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn shared_wasm_memories(this: *mut Self) -> internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject> {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kSharedWasmMemories));
        internal_UncheckedCast_Tagged_Object_244_56155::<WeakArrayList>(obj)
    }

    #[inline]
    pub unsafe fn smi_string_cache(this: *mut Self) -> internal_Tagged_c3d49<SmiStringCache, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kSmiStringCache));
        internal_UncheckedCast_Tagged_Object_244_56155::<SmiStringCache>(obj)
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_fulfilled_sfi(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kSourceTextModuleExecuteAsyncModuleFulfilledSFI,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_rejected_sfi(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kSourceTextModuleExecuteAsyncModuleRejectedSFI,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(obj)
    }

    #[inline]
    pub unsafe fn string_iterator_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kStringIteratorProtector,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<PropertyCell>(obj)
    }

    #[inline]
    pub unsafe fn string_length_accessor(this: *mut Self) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kStringLengthAccessor));
        internal_UncheckedCast_Tagged_Object_244_56155::<AccessorInfo>(obj)
    }

    #[inline]
    pub unsafe fn string_length_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kStringLengthProtector,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<PropertyCell>(obj)
    }

    #[inline]
    pub unsafe fn string_split_cache(this: *mut Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kStringSplitCache));
        internal_UncheckedCast_Tagged_Object_244_56155::<FixedArray>(obj)
    }

    #[inline]
    pub unsafe fn string_wrapper_to_primitive_protector(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kStringWrapperToPrimitiveProtector,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<PropertyCell>(obj)
    }

    #[inline]
    pub unsafe fn typed_array_species_protector(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kTypedArraySpeciesProtector,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<PropertyCell>(obj)
    }

    #[inline]
    pub unsafe fn value_unavailable_accessor(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kValueUnavailableAccessor,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<AccessorInfo>(obj)
    }

    #[inline]
    pub unsafe fn wasm_canonical_rtts(this: *mut Self) -> internal_Tagged_c3d49<WeakFixedArray, Tagged_HeapObject> {
        let obj =
            Tagged_Object::new_usize(*RootsTable::op_index(Self::roots_table(this), root_index::kWasmCanonicalRtts));
        internal_UncheckedCast_Tagged_Object_244_56155::<WeakFixedArray>(obj)
    }

    #[inline]
    pub unsafe fn wasm_shared_canonical_rtts(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<WeakFixedArray, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kWasmSharedCanonicalRtts,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<WeakFixedArray>(obj)
    }

    #[inline]
    pub unsafe fn weak_refs_keep_during_job(this: *mut Self) -> Tagged_HeapObject {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kWeakRefsKeepDuringJob,
        ));
        UncheckedCast_HeapObject_Object(obj)
    }

    #[inline]
    pub unsafe fn wrapped_function_length_accessor(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kWrappedFunctionLengthAccessor,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<AccessorInfo>(obj)
    }

    #[inline]
    pub unsafe fn wrapped_function_name_accessor(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        let obj = Tagged_Object::new_usize(*RootsTable::op_index(
            Self::roots_table(this),
            root_index::kWrappedFunctionNameAccessor,
        ));
        internal_UncheckedCast_Tagged_Object_244_56155::<AccessorInfo>(obj)
    }

    #[inline]
    pub unsafe fn set_accessor_info_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kAccessorInfoMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_api_private_symbol_table(
        this: *mut Self,
        value: internal_Tagged_c3d49<RegisteredSymbolTable, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kApiPrivateSymbolTable) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_api_symbol_table(
        this: *mut Self,
        value: internal_Tagged_c3d49<RegisteredSymbolTable, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kApiSymbolTable) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_arguments_marker(
        this: *mut Self,
        value: internal_Tagged_c3d49<ArgumentsMarker, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kArgumentsMarker) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_buffer_detaching_protector(
        this: *mut Self,
        value: internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kArrayBufferDetachingProtector) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_buffer_mutable_protector(
        this: *mut Self,
        value: internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kArrayBufferMutableProtector) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_from_async_array_like_on_fulfilled_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kArrayFromAsyncArrayLikeOnFulfilledSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_from_async_array_like_on_rejected_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kArrayFromAsyncArrayLikeOnRejectedSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_from_async_iterable_on_fulfilled_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kArrayFromAsyncIterableOnFulfilledSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_from_async_iterable_on_rejected_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kArrayFromAsyncIterableOnRejectedSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_iterator_protector(
        this: *mut Self,
        value: internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kArrayIteratorProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_list_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kArrayListMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_array_species_protector(
        this: *mut Self,
        value: internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kArraySpeciesProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_disposable_stack_on_fulfilled_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kAsyncDisposableStackOnFulfilledSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_disposable_stack_on_rejected_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kAsyncDisposableStackOnRejectedSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_dispose_from_sync_dispose_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kAsyncDisposeFromSyncDisposeSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_from_sync_iterator_close_sync_and_rethrow_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(
            Self::roots_table(this),
            root_index::kAsyncFromSyncIteratorCloseSyncAndRethrowSharedFun,
        ) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_function_await_reject_closure_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kAsyncFunctionAwaitRejectClosureSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_function_await_resolve_closure_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kAsyncFunctionAwaitResolveClosureSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_generator_await_reject_closure_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kAsyncGeneratorAwaitRejectClosureSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_generator_await_resolve_closure_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kAsyncGeneratorAwaitResolveClosureSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_generator_return_closed_reject_closure_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kAsyncGeneratorReturnClosedRejectClosureSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_generator_return_closed_resolve_closure_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(
            Self::roots_table(this),
            root_index::kAsyncGeneratorReturnClosedResolveClosureSharedFun,
        ) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_generator_return_resolve_closure_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kAsyncGeneratorReturnResolveClosureSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_generator_yield_with_await_resolve_closure_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(
            Self::roots_table(this),
            root_index::kAsyncGeneratorYieldWithAwaitResolveClosureSharedFun,
        ) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_iterator_prototype_async_dispose_resolve_closure_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(
            Self::roots_table(this),
            root_index::kAsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun,
        ) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_async_iterator_value_unwrap_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kAsyncIteratorValueUnwrapSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_atom_regexp_data_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kAtomRegExpDataMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_basic_block_counters_marker(
        this: *mut Self,
        value: internal_Tagged_c3d49<BasicBlockCountersMarker, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kBasicBlockCountersMarker) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_basic_block_profiling_data(
        this: *mut Self,
        value: internal_Tagged_c3d49<ArrayList, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kBasicBlockProfilingData) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_bigint_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kBigIntMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_boolean_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kBooleanMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_builtins_constants_table(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kBuiltinsConstantsTable) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_byte_array_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kByteArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_bytecode_array_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kBytecodeArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_cached_bigint_divisor(this: *mut Self, value: Tagged_Object) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kCachedBigIntDivisor) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_cell_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kCellMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_closure_feedback_cell_array_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kClosureFeedbackCellArrayMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_code_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kCodeMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_construct_stub_create_deopt_pc_offset(this: *mut Self, value: Tagged_Smi) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kConstructStubCreateDeoptPCOffset) =
            value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_construct_stub_invoke_deopt_pc_offset(this: *mut Self, value: Tagged_Smi) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kConstructStubInvokeDeoptPCOffset) =
            value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_context_cell_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kContextCellMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_coverage_info_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kCoverageInfoMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_cpp_gc_managed_base_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kCppGCManagedBaseMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_cpp_heap_external_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kCppHeapExternalMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_current_microtask(this: *mut Self, value: Tagged_HeapObject) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kCurrentMicrotask) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_debug_info_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kDebugInfoMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_deopt_pc_offset_after_adapt_shadow_stack(this: *mut Self, value: Tagged_Smi) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kDeoptPCOffsetAfterAdaptShadowStack) =
            value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_descriptor_array_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kDescriptorArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_detached_contexts(
        this: *mut Self,
        value: internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kDetachedContexts) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_dictionary_template_info_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kDictionaryTemplateInfoMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_double_string_cache(
        this: *mut Self,
        value: internal_Tagged_c3d49<DoubleStringCache, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kDoubleStringCache) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_double_string_cache_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kDoubleStringCacheMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_embedder_data_array_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmbedderDataArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_array_boilerplate_description(
        this: *mut Self,
        value: internal_Tagged_c3d49<ArrayBoilerplateDescription, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyArrayBoilerplateDescription) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_array_list(this: *mut Self, value: internal_Tagged_c3d49<ArrayList, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyArrayList) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_byte_array(this: *mut Self, value: internal_Tagged_c3d49<ByteArray, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyByteArray) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_closure_feedback_cell_array(
        this: *mut Self,
        value: internal_Tagged_c3d49<ClosureFeedbackCellArray, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyClosureFeedbackCellArray) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_descriptor_array(
        this: *mut Self,
        value: internal_Tagged_c3d49<DescriptorArray, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyDescriptorArray) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_enum_cache(this: *mut Self, value: internal_Tagged_c3d49<EnumCache, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyEnumCache) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_feedback_metadata(
        this: *mut Self,
        value: internal_Tagged_c3d49<FeedbackMetadata, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyFeedbackMetadata) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_fixed_array(this: *mut Self, value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyFixedArray) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_function_scope_info(
        this: *mut Self,
        value: internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyFunctionScopeInfo) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_object_boilerplate_description(
        this: *mut Self,
        value: internal_Tagged_c3d49<ObjectBoilerplateDescription, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyObjectBoilerplateDescription) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_ordered_hash_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<OrderedHashMap, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyOrderedHashMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_ordered_hash_set(
        this: *mut Self,
        value: internal_Tagged_c3d49<OrderedHashSet, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyOrderedHashSet) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_ordered_property_dictionary(
        this: *mut Self,
        value: internal_Tagged_c3d49<OrderedNameDictionary, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyOrderedPropertyDictionary) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_property_array(
        this: *mut Self,
        value: internal_Tagged_c3d49<PropertyArray, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyPropertyArray) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_property_dictionary(
        this: *mut Self,
        value: internal_Tagged_c3d49<NameDictionary, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyPropertyDictionary) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_protected_fixed_array(
        this: *mut Self,
        value: internal_Tagged_c3d49<ProtectedFixedArray, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyProtectedFixedArray) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_protected_weak_fixed_array(
        this: *mut Self,
        value: internal_Tagged_c3d49<ProtectedWeakFixedArray, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyProtectedWeakFixedArray) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_scope_info(this: *mut Self, value: internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyScopeInfo) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_script(this: *mut Self, value: internal_Tagged_c3d49<Script, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyScript) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_slow_element_dictionary(
        this: *mut Self,
        value: internal_Tagged_c3d49<NumberDictionary, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptySlowElementDictionary) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_string(
        this: *mut Self,
        value: internal_Tagged_c3d49<InternalizedString, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kempty_string) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_swiss_property_dictionary(
        this: *mut Self,
        value: internal_Tagged_c3d49<SwissNameDictionary, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptySwissPropertyDictionary) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_symbol_table(
        this: *mut Self,
        value: internal_Tagged_c3d49<RegisteredSymbolTable, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptySymbolTable) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_trusted_byte_array(
        this: *mut Self,
        value: internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyTrustedByteArray) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_trusted_fixed_array(
        this: *mut Self,
        value: internal_Tagged_c3d49<TrustedFixedArray, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyTrustedFixedArray) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_trusted_weak_fixed_array(
        this: *mut Self,
        value: internal_Tagged_c3d49<TrustedWeakFixedArray, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyTrustedWeakFixedArray) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_wasm_dispatch_table(
        this: *mut Self,
        value: internal_Tagged_c3d49<WasmDispatchTable, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyWasmDispatchTable) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_weak_array_list(
        this: *mut Self,
        value: internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyWeakArrayList) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_empty_weak_fixed_array(
        this: *mut Self,
        value: internal_Tagged_c3d49<WeakFixedArray, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEmptyWeakFixedArray) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_ephemeron_hash_table_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kEphemeronHashTableMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_error_stack_getter_fun_template(
        this: *mut Self,
        value: internal_Tagged_c3d49<FunctionTemplateInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kErrorStackGetterSharedFun) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_error_stack_setter_fun_template(
        this: *mut Self,
        value: internal_Tagged_c3d49<FunctionTemplateInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kErrorStackSetterSharedFun) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_exception(this: *mut Self, value: internal_Tagged_c3d49<ExceptionHole, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kException) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_external_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kExternalMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_false_value(this: *mut Self, value: internal_Tagged_c3d49<False, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kFalseValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_feedback_metadata_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kFeedbackMetadataArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_feedback_vector_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kFeedbackVectorMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_feedback_vectors_for_profiling_tools(this: *mut Self, value: Tagged_Object) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kFeedbackVectorsForProfilingTools) =
            value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_fixed_array_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kFixedArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_fixed_cow_array_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kFixedCOWArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_fixed_double_array_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kFixedDoubleArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_foreign_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kForeignMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_free_space_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kFreeSpaceMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_function_template_info_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kFunctionTemplateInfoMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_functions_marked_for_disabled_eager_inlining(this: *mut Self, value: Tagged_Object) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kFunctionsMarkedForDisabledEagerInlining) =
            value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_functions_marked_for_manual_optimization(this: *mut Self, value: Tagged_Object) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kFunctionsMarkedForManualOptimization) =
            value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_global_dictionary_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kGlobalDictionaryMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_global_property_cell_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kGlobalPropertyCellMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_global_this_binding_scope_info(
        this: *mut Self,
        value: internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kGlobalThisBindingScopeInfo) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_hash_seed(this: *mut Self, value: internal_Tagged_c3d49<HashSeedWrapper, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kHashSeed) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_hash_seed_wrapper_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kHashSeedWrapperMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_hash_table_hole_value(
        this: *mut Self,
        value: internal_Tagged_c3d49<HashTableHole, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kHashTableHoleValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_hash_table_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kHashTableMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_heap_number_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kHeapNumberMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_hole_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kHoleMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_hole_nan_value(this: *mut Self, value: internal_Tagged_c3d49<HeapNumber, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kHoleNanValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_infinity_value(this: *mut Self, value: internal_Tagged_c3d49<HeapNumber, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kInfinityValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_instruction_stream_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kInstructionStreamMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_interceptor_info_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kInterceptorInfoMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_interpreter_data_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kInterpreterDataMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_interpreter_entry_return_pc_offset(this: *mut Self, value: Tagged_Smi) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kInterpreterEntryReturnPCOffset) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_invalid_prototype_validity_cell(
        this: *mut Self,
        value: internal_Tagged_c3d49<Cell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kInvalidPrototypeValidityCell) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_ir_regexp_data_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kIrRegExpDataMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_is_concat_spreadable_protector(
        this: *mut Self,
        value: internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kIsConcatSpreadableProtector) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_js_to_wasm_wrappers(
        this: *mut Self,
        value: internal_Tagged_c3d49<ProtectedWeakFixedArray, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kJSToWasmWrappers) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_last_debugging_id(this: *mut Self, value: Tagged_Smi) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kLastDebuggingId) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_last_script_id(this: *mut Self, value: Tagged_Smi) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kLastScriptId) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_last_stack_trace_id(this: *mut Self, value: Tagged_Smi) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kLastStackTraceId) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_locals_block_list_cache(this: *mut Self, value: Tagged_HeapObject) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kDebugLocalsBlockListCache) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_many_closures_cell(
        this: *mut Self,
        value: internal_Tagged_c3d49<FeedbackCell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kManyClosuresCell) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_many_closures_cell_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kManyClosuresCellMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_map_iterator_protector(
        this: *mut Self,
        value: internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kMapIteratorProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_materialized_objects(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kMaterializedObjects) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_max_safe_integer(this: *mut Self, value: internal_Tagged_c3d49<HeapNumber, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kMaxSafeInteger) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_max_uint_32(this: *mut Self, value: internal_Tagged_c3d49<HeapNumber, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kMaxUInt32) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_mega_dom_handler_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kMegaDomHandlerMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_mega_dom_protector(
        this: *mut Self,
        value: internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kMegaDOMProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_message_listeners(this: *mut Self, value: internal_Tagged_c3d49<ArrayList, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kMessageListeners) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_message_object_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kJSMessageObjectMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_meta_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kMetaMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_minus_infinity_value(
        this: *mut Self,
        value: internal_Tagged_c3d49<HeapNumber, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kMinusInfinityValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_minus_zero_value(this: *mut Self, value: internal_Tagged_c3d49<HeapNumber, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kMinusZeroValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_module_info_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kModuleInfoMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_name_dictionary_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kNameDictionaryMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_name_to_index_hash_table_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kNameToIndexHashTableMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_nan_value(this: *mut Self, value: internal_Tagged_c3d49<HeapNumber, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kNanValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_native_scope_info(this: *mut Self, value: internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kNativeScopeInfo) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_next_cached_bigint_divisor(this: *mut Self, value: Tagged_Object) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kNextCachedBigIntDivisor) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_next_template_serial_number(this: *mut Self, value: Tagged_Smi) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kNextTemplateSerialNumber) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_no_closures_cell_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kNoClosuresCellMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_no_date_time_configuration_change_protector(
        this: *mut Self,
        value: internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kNoDateTimeConfigurationChangeProtector) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_no_elements_protector(
        this: *mut Self,
        value: internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kNoElementsProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_no_profiling_protector(
        this: *mut Self,
        value: internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kNoProfilingProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_no_undetectable_objects_protector(
        this: *mut Self,
        value: internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kNoUndetectableObjectsProtector) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_noop_indexed_interceptor_info(
        this: *mut Self,
        value: internal_Tagged_c3d49<InterceptorInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kNoOpIndexedInterceptorInfo) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_noop_named_interceptor_info(
        this: *mut Self,
        value: internal_Tagged_c3d49<InterceptorInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kNoOpNamedInterceptorInfo) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_null_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kNullMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_null_value(this: *mut Self, value: internal_Tagged_c3d49<Null, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kNullValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_number_dictionary_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kNumberDictionaryMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_number_string_not_regexp_like_protector(
        this: *mut Self,
        value: internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kNumberStringNotRegexpLikeProtector) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_object_boilerplate_description_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kObjectBoilerplateDescriptionMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_object_template_info_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kObjectTemplateInfoMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_on_heap_basic_block_profiler_data_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kOnHeapBasicBlockProfilerDataMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_one_closure_cell_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kOneClosureCellMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_one_pointer_filler_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kOnePointerFillerMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_optimized_out(this: *mut Self, value: internal_Tagged_c3d49<OptimizedOut, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kOptimizedOut) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_ordered_hash_map_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kOrderedHashMapMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_ordered_hash_set_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kOrderedHashSetMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_ordered_name_dictionary_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kOrderedNameDictionaryMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_preallocated_number_string_table(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kPreallocatedNumberStringTable) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_preparse_data_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kPreparseDataMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_all_resolve_element_closure_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kPromiseAllResolveElementClosureSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_all_settled_reject_element_closure_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kPromiseAllSettledRejectElementClosureSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_all_settled_resolve_element_closure_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kPromiseAllSettledResolveElementClosureSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_any_reject_element_closure_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kPromiseAnyRejectElementClosureSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_capability_default_reject_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kPromiseCapabilityDefaultRejectSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_capability_default_resolve_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kPromiseCapabilityDefaultResolveSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_catch_finally_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kPromiseCatchFinallySharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_get_capabilities_executor_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kPromiseGetCapabilitiesExecutorSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_hole_value(
        this: *mut Self,
        value: internal_Tagged_c3d49<PromiseHole, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kPromiseHoleValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_hook_protector(
        this: *mut Self,
        value: internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kPromiseHookProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_resolve_protector(
        this: *mut Self,
        value: internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kPromiseResolveProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_species_protector(
        this: *mut Self,
        value: internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kPromiseSpeciesProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_then_finally_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kPromiseThenFinallySharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_then_protector(
        this: *mut Self,
        value: internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kPromiseThenProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_thrower_finally_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kPromiseThrowerFinallySharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_promise_value_thunk_finally_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kPromiseValueThunkFinallySharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_property_array_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kPropertyArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_property_cell_hole_value(
        this: *mut Self,
        value: internal_Tagged_c3d49<PropertyCellHole, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kPropertyCellHoleValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_protected_fixed_array_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kProtectedFixedArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_protected_weak_fixed_array_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kProtectedWeakFixedArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_proxy_revoke_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kProxyRevokeSharedFun) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_public_symbol_table(
        this: *mut Self,
        value: internal_Tagged_c3d49<RegisteredSymbolTable, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kPublicSymbolTable) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_regexp_data_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kRegExpDataMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_regexp_match_global_atom_cache(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kRegExpMatchGlobalAtomCache) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_regexp_match_info_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kRegExpMatchInfoMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_regexp_multiple_cache(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kRegExpMultipleCache) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_regexp_species_protector(
        this: *mut Self,
        value: internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kRegExpSpeciesProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_regexp_split_cache(this: *mut Self, value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kRegExpSplitCache) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_registered_symbol_table_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kRegisteredSymbolTableMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_scope_info_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kScopeInfoMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_script_context_table_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kScriptContextTableMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_script_list(this: *mut Self, value: internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kScriptList) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_self_reference_marker(
        this: *mut Self,
        value: internal_Tagged_c3d49<SelfReferenceMarker, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kSelfReferenceMarker) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_serialized_global_proxy_sizes(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kSerializedGlobalProxySizes) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_serialized_objects(this: *mut Self, value: Tagged_HeapObject) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kSerializedObjects) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn set_set_iterator_protector(
        this: *mut Self,
        value: internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kSetIteratorProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_shadow_realm_import_value_fulfilled_shared_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kShadowRealmImportValueFulfilledSharedFun) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_shadow_realm_scope_info(
        this: *mut Self,
        value: internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kShadowRealmScopeInfo) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_shared_function_info_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kSharedFunctionInfoMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_shared_function_info_wrapper_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kSharedFunctionInfoWrapperMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_shared_wasm_memories(
        this: *mut Self,
        value: internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kSharedWasmMemories) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_simple_name_dictionary_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kSimpleNameDictionaryMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_simple_number_dictionary_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kSimpleNumberDictionaryMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_sloppy_arguments_elements_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kSloppyArgumentsElementsMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_small_ordered_hash_map_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kSmallOrderedHashMapMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_small_ordered_hash_set_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kSmallOrderedHashSetMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_small_ordered_name_dictionary_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kSmallOrderedNameDictionaryMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_smi_max_value_plus_one(
        this: *mut Self,
        value: internal_Tagged_c3d49<HeapNumber, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kSmiMaxValuePlusOne) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_smi_min_value(this: *mut Self, value: internal_Tagged_c3d49<HeapNumber, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kSmiMinValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_smi_string_cache(
        this: *mut Self,
        value: internal_Tagged_c3d49<SmiStringCache, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kSmiStringCache) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_sort_state_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kSortStateMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_source_text_module_execute_async_module_fulfilled_sfi(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kSourceTextModuleExecuteAsyncModuleFulfilledSFI) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_source_text_module_execute_async_module_rejected_sfi(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kSourceTextModuleExecuteAsyncModuleRejectedSFI) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_source_text_module_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kSourceTextModuleMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_stale_register(this: *mut Self, value: internal_Tagged_c3d49<StaleRegister, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kStaleRegister) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_string_iterator_protector(
        this: *mut Self,
        value: internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kStringIteratorProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_string_length_protector(
        this: *mut Self,
        value: internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kStringLengthProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_string_split_cache(this: *mut Self, value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kStringSplitCache) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_string_wrapper_to_primitive_protector(
        this: *mut Self,
        value: internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kStringWrapperToPrimitiveProtector) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_swiss_name_dictionary_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kSwissNameDictionaryMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_symbol_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kSymbolMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_synthetic_module_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kSyntheticModuleMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_tdz_hole_value(this: *mut Self, value: internal_Tagged_c3d49<TdzHole, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kTdzHoleValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_termination_exception(
        this: *mut Self,
        value: internal_Tagged_c3d49<TerminationException, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kTerminationException) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_the_hole_value(this: *mut Self, value: internal_Tagged_c3d49<TheHole, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kTheHoleValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_transition_array_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kTransitionArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_true_value(this: *mut Self, value: internal_Tagged_c3d49<True, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kTrueValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_trusted_byte_array_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kTrustedByteArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_trusted_fixed_array_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kTrustedFixedArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_trusted_foreign_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kTrustedForeignMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_trusted_weak_fixed_array_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kTrustedWeakFixedArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turbofan_bitset_type_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kTurbofanBitsetTypeMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turbofan_heap_constant_type_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kTurbofanHeapConstantTypeMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turbofan_other_number_constant_type_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kTurbofanOtherNumberConstantTypeMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turbofan_range_type_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kTurbofanRangeTypeMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turbofan_union_type_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kTurbofanUnionTypeMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turboshaft_float64range_type_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kTurboshaftFloat64RangeTypeMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turboshaft_float64set_type_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kTurboshaftFloat64SetTypeMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turboshaft_word32range_type_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kTurboshaftWord32RangeTypeMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turboshaft_word32set_type_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kTurboshaftWord32SetTypeMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turboshaft_word64range_type_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kTurboshaftWord64RangeTypeMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_turboshaft_word64set_type_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kTurboshaftWord64SetTypeMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_two_pointer_filler_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kTwoPointerFillerMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_typed_array_species_protector(
        this: *mut Self,
        value: internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kTypedArraySpeciesProtector) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_uncompiled_data_with_preparse_data_and_job_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kUncompiledDataWithPreparseDataAndJobMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_uncompiled_data_with_preparse_data_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kUncompiledDataWithPreparseDataMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_uncompiled_data_without_preparse_data_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kUncompiledDataWithoutPreparseDataMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_uncompiled_data_without_preparse_data_with_job_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kUncompiledDataWithoutPreparseDataWithJobMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_undefined_context_cell(
        this: *mut Self,
        value: internal_Tagged_c3d49<ContextCell, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kUndefinedContextCell) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_undefined_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kUndefinedMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_undefined_nan_value(
        this: *mut Self,
        value: internal_Tagged_c3d49<HeapNumber, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kUndefinedNanValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_undefined_value(this: *mut Self, value: internal_Tagged_c3d49<Undefined, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kUndefinedValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_uninitialized_heap_number_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kUninitializedHeapNumberMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_uninitialized_value(
        this: *mut Self,
        value: internal_Tagged_c3d49<UninitializedHole, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kUninitializedValue) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_canonical_rtts(
        this: *mut Self,
        value: internal_Tagged_c3d49<WeakFixedArray, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kWasmCanonicalRtts) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_capi_function_data_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kWasmCapiFunctionDataMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_continuation_object_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kWasmContinuationObjectMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_dispatch_table_for_imports_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kWasmDispatchTableForImportsMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_dispatch_table_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kWasmDispatchTableMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_exported_function_data_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kWasmExportedFunctionDataMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_fast_api_call_data_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kWasmFastApiCallDataMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_func_ref_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kWasmFuncRefMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_import_data_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kWasmImportDataMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_internal_function_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kWasmInternalFunctionMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_null(this: *mut Self, value: internal_Tagged_c3d49<WasmNull, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kWasmNull) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_null_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kWasmNullMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_resume_data_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kWasmResumeDataMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_shared_canonical_rtts(
        this: *mut Self,
        value: internal_Tagged_c3d49<WeakFixedArray, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kWasmSharedCanonicalRtts) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_stack_object_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kWasmStackObjectMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_string_view_iter_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kWasmStringViewIterMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_suspender_object_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kWasmSuspenderObjectMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_trusted_instance_data_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kWasmTrustedInstanceDataMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_wasm_type_info_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kWasmTypeInfoMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_weak_array_list_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kWeakArrayListMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_weak_cell_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kWeakCellMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_weak_fixed_array_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kWeakFixedArrayMap) = value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_weak_homomorphic_fixed_array_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kWeakHomomorphicFixedArrayMap) =
            value.base.base.ptr();
    }

    #[inline]
    pub unsafe fn set_weak_refs_keep_during_job(this: *mut Self, value: Tagged_HeapObject) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kWeakRefsKeepDuringJob) = value.base.ptr();
    }

    #[inline(always)]
    pub unsafe fn SetRootMaterializedObjects(
        this: *mut Self,
        objects: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
    ) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kMaterializedObjects) = objects.base.base.ptr();
    }

    #[inline(always)]
    pub unsafe fn SetRootScriptList(this: *mut Self, value: Tagged_Object) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kScriptList) = value.base.ptr();
    }

    #[inline(always)]
    pub unsafe fn SetMessageListeners(this: *mut Self, value: internal_Tagged_c3d49<ArrayList, Tagged_HeapObject>) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kMessageListeners) = value.base.base.ptr();
    }

    #[inline(always)]
    pub unsafe fn SetFunctionsMarkedForManualOptimization(this: *mut Self, hash_table: Tagged_Object) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kFunctionsMarkedForManualOptimization) =
            hash_table.base.ptr();
    }

    #[inline(always)]
    pub unsafe fn SetFunctionsMarkedForDisabledEagerInlining(this: *mut Self, hash_table: Tagged_Object) {
        *RootsTable::op_index(Self::roots_table(this), root_index::kFunctionsMarkedForDisabledEagerInlining) =
            hash_table.base.ptr();
    }

    #[inline(always)]
    pub unsafe fn SetSmiStringCache(this: *mut Self, cache: internal_Tagged_c3d49<SmiStringCache, Tagged_HeapObject>) {
        Self::set_smi_string_cache(this, cache);
    }

    #[inline(always)]
    pub unsafe fn SetDoubleStringCache(
        this: *mut Self,
        cache: internal_Tagged_c3d49<DoubleStringCache, Tagged_HeapObject>,
    ) {
        Self::set_double_string_cache(this, cache);
    }

    #[inline(always)]
    pub unsafe fn SetCachedBigIntDivisor(this: *mut Self, divisor: internal_Tagged_c3d49<BigInt, Tagged_HeapObject>) {
        Self::set_cached_bigint_divisor(this, Tagged_Object::new_TaggedImpl_1_usize(divisor.base.base));
    }

    #[inline(always)]
    pub unsafe fn SetNextCachedBigIntDivisor(
        this: *mut Self,
        divisor: internal_Tagged_c3d49<BigInt, Tagged_HeapObject>,
    ) {
        Self::set_next_cached_bigint_divisor(this, Tagged_Object::new_TaggedImpl_1_usize(divisor.base.base));
    }

    #[inline(always)]
    pub unsafe fn SetRegExpSplitCache(this: *mut Self, cache: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>) {
        Self::set_regexp_split_cache(this, cache);
    }

    #[inline(always)]
    pub unsafe fn SetWasmCanonicalRtts(
        this: *mut Self,
        rtts: internal_Tagged_c3d49<WeakFixedArray, Tagged_HeapObject>,
    ) {
        Self::set_wasm_canonical_rtts(this, rtts);
    }

    #[inline(always)]
    pub unsafe fn SetWasmSharedCanonicalRtts(
        this: *mut Self,
        rtts: internal_Tagged_c3d49<WeakFixedArray, Tagged_HeapObject>,
    ) {
        Self::set_wasm_shared_canonical_rtts(this, rtts);
    }

    #[inline(always)]
    pub unsafe fn SetJSToWasmWrappers(
        this: *mut Self,
        js_to_wasm_wrappers: internal_Tagged_c3d49<ProtectedWeakFixedArray, Tagged_HeapObject>,
    ) {
        Self::set_js_to_wasm_wrappers(this, js_to_wasm_wrappers);
    }

    #[inline]
    pub unsafe fn paged_space(this: *const Self, index: i32) -> *mut PagedSpace {
        (*(&raw const (*this).space_ as *const unique_ptr_Space).offset(index as isize)).get() as *mut PagedSpace
    }

    #[inline]
    pub unsafe fn space(this: *const Self, index: i32) -> *mut Space {
        (*(&raw const (*this).space_ as *const unique_ptr_Space).offset(index as isize)).get()
    }

    #[inline]
    pub unsafe fn space_AllocationSpace(this: *const Self, allocation_space: AllocationSpace) -> *mut Space {
        Self::space(this, allocation_space as i32)
    }

    /// The potentially overreserved address space region reserved by the code
    /// range if it exists or empty region otherwise.
    #[inline]
    pub unsafe fn code_region(this: *mut Self) -> *const AddressRegion {
        if !(*this).code_range_.is_null() {
            VirtualMemory::region(VirtualMemoryCage::reservation((*this).code_range_ as *mut VirtualMemoryCage))
        } else {
            Heap_code_region_kEmptyRegion_.p()
        }
    }
}

pub const Heap_code_region_kEmptyRegion: AddressRegion = AddressRegion { address_: 0, size_: 0 };

pub static Heap_code_region_kEmptyRegion_: rt::Const<AddressRegion> = rt::Const::new(Heap_code_region_kEmptyRegion);

impl Heap {
    /// The base of the code range if it exists or null address.
    #[inline]
    pub unsafe fn code_range_base(this: *mut Self) -> usize {
        if !(*this).code_range_.is_null() {
            VirtualMemoryCage::base((*this).code_range_ as *const VirtualMemoryCage)
        } else {
            kNullAddress
        }
    }

    /// Return the maximum size objects can be before having to allocate them as
    /// large objects.
    #[inline]
    pub unsafe fn MaxRegularHeapObjectSize(this: *mut Self, allocation: AllocationType) -> i32 {
        HeapAllocator::MaxRegularHeapObjectSize((*this).heap_allocator_, allocation)
    }

    /// Allocate an uninitialized object.  The memory is non-executable if the
    /// hardware and OS allow.  This is the single choke-point for allocations
    /// performed by the runtime and should not be bypassed (to extend this to
    /// inlined allocations, use the Heap::DisableInlineAllocation() support).
    #[inline(always)]
    pub unsafe fn AllocateRaw(
        this: *mut Self,
        size_in_bytes: i32,
        type_: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
    ) -> AllocationResult {
        HeapAllocator::AllocateRaw_AllocationType(
            (*this).heap_allocator_,
            size_in_bytes,
            type_,
            origin,
            alignment,
            AllocationHint::new(),
        )
    }

    /// Call AllocateRawWith with kRetryOrFail. Matches the method in LocalHeap.
    #[inline]
    pub unsafe fn AllocateRawOrFail(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
    ) -> usize {
        HeapAllocator::AllocateRawWith::<1>(
            (*this).heap_allocator_,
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
    pub unsafe fn RegisterExternalString(this: *mut Self, string: internal_Tagged_c3d49<String_, Tagged_HeapObject>) {
        Heap_ExternalStringTable::AddString(&raw mut (*this).external_string_table_, string);
    }

    // ===========================================================================
    // Getters for spaces. =======================================================
    // ===========================================================================

    #[inline(always)]
    pub unsafe fn NewSpaceTop(this: *mut Self) -> usize {
        if !(*this).new_space_.is_null() || FlagValues::sticky_mark_bits.to_bool() {
            MainAllocator::top(HeapAllocator::new_space_allocator(Self::allocator(this)))
        } else {
            kNullAddress
        }
    }

    #[inline(always)]
    pub unsafe fn NewSpaceLimit(this: *mut Self) -> usize {
        if !(*this).new_space_.is_null() || FlagValues::sticky_mark_bits.to_bool() {
            MainAllocator::limit(HeapAllocator::new_space_allocator(Self::allocator(this)))
        } else {
            kNullAddress
        }
    }

    // ===========================================================================
    // Methods checking/returning the space of a given object/address. ===========
    // ===========================================================================

    /// Returns whether the object resides in new space.
    #[inline]
    pub unsafe fn InFromPage(object: Tagged_Object) -> bool {
        IsHeapObject(object)
            && Self::InFromPage_Tagged_HeapObject(Cast_HeapObject_Object_Tagged(
                object,
                SourceLocation::CurrentIfDebug(),
            ))
    }

    #[inline]
    pub unsafe fn InFromPage_Tagged_MaybeObject(object: Tagged_MaybeObject) -> bool {
        let mut heap_object = Tagged_HeapObject::new();
        object.base.GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
            &raw mut heap_object,
        ) && Self::InFromPage_Tagged_HeapObject(heap_object)
    }

    #[inline]
    pub unsafe fn InFromPage_Tagged_HeapObject(heap_object: Tagged_HeapObject) -> bool {
        MemoryChunk::IsFromPage(MemoryChunk::FromHeapObject_HeapObject(heap_object))
    }

    #[inline]
    pub unsafe fn InToPage_Tagged_MaybeObject(object: Tagged_MaybeObject) -> bool {
        let mut heap_object = Tagged_HeapObject::new();
        object.base.GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
            &raw mut heap_object,
        ) && Self::InToPage(heap_object)
    }

    #[inline]
    pub unsafe fn InToPage(heap_object: Tagged_HeapObject) -> bool {
        MemoryChunk::IsToPage(MemoryChunk::FromHeapObject_HeapObject(heap_object))
    }

    /// Returns whether the object resides in old space.
    #[inline]
    pub unsafe fn InOldSpace(this: *mut Self, object: Tagged_Object) -> bool {
        PagedSpaceBase::Contains((*this).old_space_ as *const PagedSpaceBase, object)
            && (!FlagValues::sticky_mark_bits.to_bool() || !HeapLayout::InYoungGeneration(object))
    }

    #[inline]
    pub unsafe fn FromWritableHeapObject(obj: Tagged_HeapObject) -> *mut Self {
        // TODO(leszeks): It's probably not right to use the current Isolate to infer
        // the current heap from an object, rather than reading the heap from the
        // current isolate directly.
        let chunk = BasePage::FromHeapObject_Isolate_ptr(Isolate::Current(), obj);
        // RO_SPACE can be shared between heaps, so we can't use RO_SPACE objects to
        // find a heap. The exception is when the ReadOnlySpace is writeable, during
        // bootstrapping, so explicitly allow this case.
        let heap = BasePage::heap(chunk);
        heap
    }

    /// Copy block of memory from src to dst. Size of block should be aligned
    /// by tagged size.
    #[inline]
    pub unsafe fn CopyBlock(dst: usize, src: usize, mut byte_size: StrongAlias<HeapObjectSizeTag, u32>) {
        CopyTagged(
            dst,
            src,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut byte_size) / kTaggedSize as u32,
        );
    }

    /// Helper for IsPendingAllocation.
    #[inline]
    pub unsafe fn IsPendingAllocationInternal(this: *mut Self, object: Tagged_HeapObject) -> bool {
        let chunk = MemoryChunk::FromHeapObject_HeapObject(object);
        if MemoryChunk::InReadOnlySpace(chunk) {
            return false;
        }
        Self::IsPendingAllocationSlow(this, object, chunk)
    }

    /// Check if the given object was recently allocated and its fields may appear
    /// as uninitialized to background threads.
    /// This predicate may be invoked from a background thread.
    #[inline]
    pub unsafe fn IsPendingAllocation_Tagged_HeapObject(this: *mut Self, object: Tagged_HeapObject) -> bool {
        let result = Self::IsPendingAllocationInternal(this, object);
        if (*v8_flags.p()).trace_pending_allocations.to_bool() && result {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                op_shl_i8_array_ref::<StdoutStream, 2>(
                    op_shl_StdoutStream_fn_0(
                        op_shl_StdoutStream_usize_0(
                            op_shl_i8_array_ref::<StdoutStream, 3>(
                                op_shl_StdoutStream_fn_0(
                                    op_shl_i8_array_ref::<StdoutStream, 21>(
                                        t_1.live(),
                                        c"Pending allocation: ".as_ptr() as *const [i8; 21],
                                    ),
                                    Some(hex),
                                ),
                                c"0x".as_ptr() as *const [i8; 3],
                            ),
                            object.base.ptr(),
                        ),
                        Some(dec),
                    ),
                    c"\n".as_ptr() as *const [i8; 2],
                );
            }
        }
        result
    }

    #[inline]
    pub unsafe fn IsPendingAllocation(this: *mut Self, object: Tagged_Object) -> bool {
        IsHeapObject(object)
            && Self::IsPendingAllocation_Tagged_HeapObject(
                this,
                Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug()),
            )
    }
}

impl Heap_ExternalStringTable {
    /// Registers an external string.
    #[inline]
    pub unsafe fn AddString(this: *mut Self, string: internal_Tagged_c3d49<String_, Tagged_HeapObject>) {
        let mut guard = optional_MutexGuard::__Cr_new_5e35f();
        let _guard = rt::guard(&raw mut guard);
        // With --shared-string-table client isolates may insert into the main
        // isolate's table concurrently.
        if FlagValues::shared_string_table.to_bool() && Isolate::is_shared_space_isolate(Heap::isolate((*this).heap_)) {
            optional_MutexGuard::emplace_Mutex_ptr_ref(&raw mut guard, &mut &raw mut (*this).mutex_);
        }
        vector_TaggedImpl_1_usize::__Cr_push_back_T_7444b(&raw mut (*this).old_strings_, string.base.base);
        (*this).bytes_ = (*this).bytes_.wrapping_add(String_::length(string.op_arrow()) as usize);
    }
}

impl Heap {
    /// Converts the given boolean condition to JavaScript boolean value.
    #[inline]
    pub unsafe fn ToBoolean(this: *mut Self, condition: bool) -> internal_Tagged_c3d49<Boolean, Tagged_HeapObject> {
        let roots = ReadOnlyRoots::new(this);
        internal_Tagged_c3d49::<Boolean, Tagged_HeapObject>::internal_new_T_768_ad19d::<Boolean>(
            roots.boolean_value(condition),
        )
    }

    #[inline]
    pub unsafe fn GetNextTemplateSerialNumber(this: *mut Self) -> u32 {
        let mut next_serial_number = Self::next_template_serial_number(this).value() as u32;
        if next_serial_number < Smi::kMaxValue as u32 {
            next_serial_number = next_serial_number.wrapping_add(1);
        } else {
            // In case of overflow, restart from a range where it's ok for serial
            // numbers to be non-unique.
            next_serial_number = TemplateInfo::kFirstNonUniqueSerialNumber as u32;
        }
        Self::set_next_template_serial_number(this, Smi::FromInt(next_serial_number as i32));
        next_serial_number
    }
}

impl AlwaysAllocateScope {
    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        let this = Self { heap_: heap };
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
            &raw mut (*this.heap_).always_allocate_scope_count_.base,
            0,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_dec_i32_5636d(
            &raw mut (*(*this).heap_).always_allocate_scope_count_.base,
            0,
        );
    }
}

impl AlwaysAllocateScopeForTesting {
    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self { Self { scope_: AlwaysAllocateScope::new(heap) } }
}

impl Heap {
    #[inline]
    pub unsafe fn paged_new_space(this: *const Self) -> *mut PagedNewSpace {
        PagedNewSpace::From(Self::new_space(this))
    }

    #[inline]
    pub unsafe fn semi_space_new_space(this: *const Self) -> *mut SemiSpaceNewSpace {
        SemiSpaceNewSpace::From(Self::new_space(this))
    }

    #[inline]
    pub unsafe fn sticky_space(this: *const Self) -> *mut StickySpace { StickySpace::From(Self::old_space(this)) }
}

impl IgnoreLocalGCRequests {
    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        let this = Self { heap_: heap };
        (*this.heap_).ignore_local_gc_requests_depth_ = (*this.heap_).ignore_local_gc_requests_depth_.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*(*this).heap_).ignore_local_gc_requests_depth_ =
            (*(*this).heap_).ignore_local_gc_requests_depth_.wrapping_sub(1);
    }
}

// Has to be the last include (doesn't have include guards):

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_AllocationTrackerForDebugging_vtable {
    pub AllocationEvent: unsafe fn(*mut Heap_AllocationTrackerForDebugging, usize, i32),
    pub MoveEvent: unsafe fn(*mut Heap_AllocationTrackerForDebugging, usize, usize, i32),
    pub UpdateObjectSizeEvent: unsafe fn(*mut Heap_AllocationTrackerForDebugging, usize, i32),
    pub destroy: unsafe fn(*mut Heap_AllocationTrackerForDebugging),
    pub delete: unsafe fn(*mut Heap_AllocationTrackerForDebugging),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_AllocationTrackerForDebugging {
    pub base: HeapObjectAllocationTracker,
    pub heap_: *mut Heap,
    /// Count of all allocations performed through C++ bottlenecks. This needs to
    /// be atomic as objects are moved in parallel in the GC which counts as
    /// allocations.
    pub allocations_count_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// Running hash over allocations performed.
    pub raw_allocations_hash_: RunningStringHasher,
}

pub static Heap_AllocationTrackerForDebugging_VTABLE: rt::Const<(
    rt::VTable<Heap_AllocationTrackerForDebugging_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Heap_AllocationTrackerForDebugging_vtable {
        AllocationEvent: Heap_AllocationTrackerForDebugging::AllocationEvent,
        MoveEvent: Heap_AllocationTrackerForDebugging::MoveEvent,
        UpdateObjectSizeEvent: Heap_AllocationTrackerForDebugging::UpdateObjectSizeEvent,
        destroy: Heap_AllocationTrackerForDebugging::dtor,
        delete: |p0| unsafe {
            Heap_AllocationTrackerForDebugging::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl Heap_AllocationTrackerForDebugging {
    #[inline]
    pub unsafe fn IsNeeded() -> bool {
        FlagValues::verify_predictable.to_bool()
            || (*v8_flags.p()).fuzzer_gc_analysis.to_bool()
            || (*v8_flags.p()).trace_allocation_stack_interval.to_i32() > 0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        *(this as *mut HeapObjectAllocationTracker) = HeapObjectAllocationTracker::new();
        (*this).base.vptr = &raw const Heap_AllocationTrackerForDebugging_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).allocations_count_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        (*this).raw_allocations_hash_ = RunningStringHasher::new(0);
        rt::check!(Self::IsNeeded(), V8_Fatal, c"IsNeeded()");
        Heap::AddHeapObjectAllocationTracker((*this).heap_, this as *mut HeapObjectAllocationTracker);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Heap::RemoveHeapObjectAllocationTracker((*this).heap_, this as *mut HeapObjectAllocationTracker);
        if FlagValues::verify_predictable.to_bool() || (*v8_flags.p()).fuzzer_gc_analysis.to_bool() {
            Self::PrintAllocationsHash(this);
        }
        HeapObjectAllocationTracker::dtor(this as *mut HeapObjectAllocationTracker);
    }

    #[inline]
    pub unsafe fn AllocationEvent(this: *mut Self, addr: usize, size: i32) {
        if FlagValues::verify_predictable.to_bool() {
            __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
                &raw mut (*this).allocations_count_.base,
                1,
                memory_order_relaxed,
            );
            // Advance synthetic time by making a time request.
            Heap::MonotonicallyIncreasingTimeInMs((*this).heap_);
            Self::UpdateAllocationsHash_Tagged_HeapObject(this, HeapObject::FromAddress(addr));
            Self::UpdateAllocationsHash(this, size as u32);
            if rt::rem(
                __atomic_base_usize_0::to_usize(&raw const (*this).allocations_count_.base.base),
                FlagValues::dump_allocations_digest_at_alloc.to_i32() as usize,
            ) == 0
            {
                Self::PrintAllocationsHash(this);
            }
        } else if (*v8_flags.p()).fuzzer_gc_analysis.to_bool() {
            __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
                &raw mut (*this).allocations_count_.base,
                1,
                memory_order_relaxed,
            );
        } else if (*v8_flags.p()).trace_allocation_stack_interval.to_i32() > 0 {
            __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
                &raw mut (*this).allocations_count_.base,
                1,
                memory_order_relaxed,
            );
            if rt::rem(
                __atomic_base_usize_0::to_usize(&raw const (*this).allocations_count_.base.base),
                (*v8_flags.p()).trace_allocation_stack_interval.to_i32() as usize,
            ) == 0
            {
                Isolate::PrintStack(
                    Heap::isolate((*this).heap_),
                    *stdout.p(),
                    Isolate::kPrintStackConcise,
                    StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(false),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn MoveEvent(this: *mut Self, source: usize, target: usize, size: i32) {
        if FlagValues::verify_predictable.to_bool() {
            __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
                &raw mut (*this).allocations_count_.base,
                1,
                memory_order_relaxed,
            );
            // Advance synthetic time by making a time request.
            Heap::MonotonicallyIncreasingTimeInMs((*this).heap_);
            Self::UpdateAllocationsHash_Tagged_HeapObject(this, HeapObject::FromAddress(source));
            Self::UpdateAllocationsHash_Tagged_HeapObject(this, HeapObject::FromAddress(target));
            Self::UpdateAllocationsHash(this, size as u32);
            if rt::rem(
                __atomic_base_usize_0::to_usize(&raw const (*this).allocations_count_.base.base),
                FlagValues::dump_allocations_digest_at_alloc.to_i32() as usize,
            ) == 0
            {
                Self::PrintAllocationsHash(this);
            }
        } else if (*v8_flags.p()).fuzzer_gc_analysis.to_bool() {
            __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
                &raw mut (*this).allocations_count_.base,
                1,
                memory_order_relaxed,
            );
        }
    }

    #[inline]
    pub unsafe fn UpdateObjectSizeEvent(this: *mut Self, p1: usize, p2: i32) {}

    #[inline]
    pub unsafe fn UpdateAllocationsHash_Tagged_HeapObject(this: *mut Self, object: Tagged_HeapObject) {
        let object_address = object.address();
        let memory_chunk = MemoryChunk::FromAddress(object_address);
        let allocation_space = BasePage::owner_identity(SbxCast_MutablePage_BasePage(
            MemoryChunk::Metadata(memory_chunk),
            SourceLocation::CurrentIfDebug(),
        ) as *const BasePage);
        let value = MemoryChunk::Offset(memory_chunk, object_address) as u32
            | allocation_space.wrapping_shl(kPageSizeBits as u32);
        Self::UpdateAllocationsHash(this, value);
    }

    #[inline]
    pub unsafe fn UpdateAllocationsHash(this: *mut Self, value: u32) {
        let c1 = value as u16;
        let c2 = (value >> 16) as u16;
        RunningStringHasher::AddCharacter(&raw mut (*this).raw_allocations_hash_, c1);
        RunningStringHasher::AddCharacter(&raw mut (*this).raw_allocations_hash_, c2);
    }

    #[inline]
    pub unsafe fn PrintAllocationsHash(this: *mut Self) {
        let hash = RunningStringHasher::Finalize(&raw mut (*this).raw_allocations_hash_);
        PrintF(
            c"\n### Allocations = %zu, hash = 0x%08x\n".as_ptr(),
            rt::va!(
                __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                    &raw const (*this).allocations_count_.base.base,
                    memory_order_relaxed
                ),
                hash
            ),
        );
    }
}

impl Heap {
    // ===========================================================================
    // Deoptimization support API. ===============================================
    // ===========================================================================

    /// Setters for code offsets of well-known deoptimization targets.
    pub unsafe fn SetConstructStubCreateDeoptPCOffset(this: *mut Self, pc_offset: i32) {
        Self::set_construct_stub_create_deopt_pc_offset(this, Smi::FromInt(pc_offset));
    }

    pub unsafe fn SetConstructStubInvokeDeoptPCOffset(this: *mut Self, pc_offset: i32) {
        Self::set_construct_stub_invoke_deopt_pc_offset(this, Smi::FromInt(pc_offset));
    }

    pub unsafe fn SetDeoptPCOffsetAfterAdaptShadowStack(this: *mut Self, pc_offset: i32) {
        Self::set_deopt_pc_offset_after_adapt_shadow_stack(this, Smi::FromInt(pc_offset));
    }

    pub unsafe fn SetInterpreterEntryReturnPCOffset(this: *mut Self, pc_offset: i32) {
        Self::set_interpreter_entry_return_pc_offset(this, Smi::FromInt(pc_offset));
    }

    pub unsafe fn SetSerializedObjects(this: *mut Self, objects: Tagged_HeapObject) {
        Self::set_serialized_objects(this, objects);
    }

    pub unsafe fn SetSerializedGlobalProxySizes(
        this: *mut Self,
        sizes: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
    ) {
        Self::set_serialized_global_proxy_sizes(this, sizes);
    }

    pub unsafe fn SetBasicBlockProfilingData(this: *mut Self, list: DirectHandle<ArrayList>) {
        Self::set_basic_block_profiling_data(this, list.internal_op_deref_const_6bcd5());
    }

    pub unsafe fn ctor(this: *mut Self) {
        (*this).external_memory_total_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        (*this).isolate_ = Self::isolate(this);
        (*this).heap_allocator_ = std::ptr::null_mut::<HeapAllocator>();
        (*this).code_range_size_ = 0;
        (*this).max_semi_space_size_ = 0;
        (*this).min_semi_space_size_ = 0;
        (*this).initial_semispace_size_ = 0;
        (*this).initial_max_old_generation_size_threshold_ = 0;
        (*this).initial_size_overwritten_ = false;
        (*this).preconfigured_old_generation_size_ = false;
        (*this).high_young_generation_survival_rate_ = false;
        (*this).old_generation_capacity_after_bootstrap_ = 0;
        (*this).survived_since_last_expansion_ = 0;
        (*this).always_allocate_scope_count_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        (*this).memory_pressure_level_ =
            __Cr_atomic_d82f7::<i32, __atomic_base_i32_0>::__Cr_new_T_e4ee5(memory_pressure_level::kNone);
        (*this).near_heap_limit_callbacks_ = __Cr_vector_pair_fn_void_ptr_f3cfc::new();
        (*this).contexts_disposed_ = 0;
        (*this).new_space_ = std::ptr::null_mut::<NewSpace>();
        (*this).old_space_ = std::ptr::null_mut::<OldSpace>();
        (*this).code_space_ = std::ptr::null_mut::<CodeSpace>();
        (*this).shared_space_ = std::ptr::null_mut::<SharedSpace>();
        (*this).lo_space_ = std::ptr::null_mut::<OldLargeObjectSpace>();
        (*this).code_lo_space_ = std::ptr::null_mut::<CodeLargeObjectSpace>();
        (*this).new_lo_space_ = std::ptr::null_mut::<NewLargeObjectSpace>();
        (*this).shared_lo_space_ = std::ptr::null_mut::<SharedLargeObjectSpace>();
        (*this).read_only_space_ = std::ptr::null_mut::<ReadOnlySpace>();
        (*this).trusted_space_ = std::ptr::null_mut::<TrustedSpace>();
        (*this).shared_trusted_space_ = std::ptr::null_mut::<SharedTrustedSpace>();
        (*this).trusted_lo_space_ = std::ptr::null_mut::<TrustedLargeObjectSpace>();
        (*this).shared_trusted_lo_space_ = std::ptr::null_mut::<SharedTrustedLargeObjectSpace>();
        (*this).shared_allocation_space_ = std::ptr::null_mut::<PagedSpace>();
        (*this).shared_lo_allocation_space_ = std::ptr::null_mut::<OldLargeObjectSpace>();
        (*this).shared_trusted_allocation_space_ = std::ptr::null_mut::<SharedTrustedSpace>();
        (*this).shared_trusted_lo_allocation_space_ = std::ptr::null_mut::<SharedTrustedLargeObjectSpace>();
        rt::construct_array(
            &raw mut (*this).space_ as *mut unique_ptr_Space,
            rt::len(&raw const (*this).space_),
            |e_1| *e_1 = unique_ptr_Space::new_157(),
        );
        ExternalPointerTable_Space::ctor(&raw mut (*this).young_external_pointer_space_);
        ExternalPointerTable_Space::ctor(&raw mut (*this).old_external_pointer_space_);
        ExternalPointerTable_Space::ctor(&raw mut (*this).read_only_external_pointer_space_);
        CppHeapPointerTable_Space::ctor(&raw mut (*this).cpp_heap_pointer_space_);
        ExternalEntityTable_Space::<TrustedPointerTableEntry, 67108864>::ctor(&raw mut (*this).trusted_pointer_space_);
        ExternalEntityTable_Space::<TrustedPointerTableEntry, 67108864>::ctor(
            &raw mut (*this).read_only_trusted_pointer_space_,
        );
        ExternalEntityTable_Space::<JSDispatchEntry, 536870912>::ctor(&raw mut (*this).js_dispatch_table_space_);
        ExternalEntityTable_Space::<JSDispatchEntry, 536870912>::ctor(
            &raw mut (*this).read_only_js_dispatch_table_space_,
        );
        (*this).main_thread_local_heap_ = std::ptr::null_mut::<LocalHeap>();
        (*this).gc_state_ = __Cr_atomic_d82f7::<u32, __atomic_base_ForceState_0>::__Cr_new_T_e4ee5(Self::NOT_IN_GC);
        (*this).stress_marking_percentage_ = 0;
        (*this).stress_scavenge_observer_ = std::ptr::null_mut::<StressScavengeObserver>();
        (*this).max_marking_limit_reached_ = __Cr_atomic_93441::<f64>::new(0.0);
        (*this).ms_count_ = 0;
        (*this).gc_count_ = kInitialGCEpoch;
        (*this).consecutive_ineffective_mark_compacts_ = atomic_i32::__Cr_new_T_c444d(0);
        (*this).mmap_region_base_ = 0;
        (*this).remembered_unmapped_pages_index_ = 0;
        (*this).native_contexts_list_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_7b0b1();
        (*this).dirty_js_finalization_registries_list_ = Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
        (*this).dirty_js_finalization_registries_list_tail_ = Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
        (*this).gc_prologue_callbacks_ = GCCallbacks::new();
        (*this).gc_epilogue_callbacks_ = GCCallbacks::new();
        Mutex::ctor(&raw mut (*this).global_gc_roots_providers_mutex_);
        SmallVector_GCRootsProvider_ptr_4::ctor::<{ base_kInlineSize_b0ac7 }>(
            &raw mut (*this).global_gc_roots_providers_,
        );
        SmallVector_u32_8::ctor::<{ base_kInlineSize_ff5f3 }>(&raw mut (*this).deferred_counters_);
        (*this).promoted_objects_size_ = 0;
        (*this).promotion_ratio_ = 0.0;
        (*this).promotion_rate_ = 0.0;
        (*this).new_space_surviving_object_size_ = 0;
        (*this).previous_new_space_surviving_object_size_ = 0;
        (*this).new_space_surviving_rate_ = 0.0;
        (*this).nodes_died_in_new_space_ = 0;
        (*this).nodes_copied_in_new_space_ = 0;
        (*this).nodes_promoted_ = 0;
        (*this).total_gc_time_ms_ = TimeDelta::new();
        (*this).last_gc_time_ = 0.0;
        (*this).tracer_ = unique_ptr_GCTracer::new_157();
        (*this).sweeper_ = unique_ptr_Sweeper::new_157();
        (*this).mark_compact_collector_ = unique_ptr_MarkCompactCollector::new_157();
        (*this).minor_mark_sweep_collector_ = unique_ptr_MinorMarkSweepCollector::new_157();
        (*this).scavenger_collector_ = unique_ptr_ScavengerCollector::new_157();
        (*this).array_buffer_sweeper_ = unique_ptr_ArrayBufferSweeper::new_157();
        (*this).memory_allocator_ = unique_ptr_MemoryAllocator::new_157();
        (*this).limits_ = unique_ptr_HeapLimits::new_157();
        (*this).incremental_marking_ = unique_ptr_IncrementalMarking::new_157();
        (*this).concurrent_marking_ = unique_ptr_ConcurrentMarking::new_157();
        (*this).memory_measurement_ = unique_ptr_MemoryMeasurement::new_157();
        (*this).memory_reducer_ = unique_ptr_MemoryReducerBase::new_157();
        (*this).live_object_stats_ = unique_ptr_ObjectStats::new_157();
        (*this).dead_object_stats_ = unique_ptr_ObjectStats::new_157();
        (*this).minor_gc_job_ = unique_ptr_MinorGCJob::new_157();
        (*this).stress_concurrent_allocation_observer_ = unique_ptr_AllocationObserver::new_157();
        (*this).allocation_tracker_for_debugging_ = unique_ptr_AllocationTrackerForDebugging::new_157();
        (*this).ephemeron_remembered_set_ = unique_ptr_EphemeronRememberedSet::new_157();
        (*this).heap_profiler_ = unique_ptr_HeapProfiler::new_157();
        (*this).task_runner_ = shared_ptr::<TaskRunner, *mut TaskRunner>::__Cr_new_2f63b();
        (*this).young_pending_allocations_ = unique_ptr_YoungPendingAllocations::new_157();
        (*this).code_range_ = std::ptr::null_mut::<CodeRange>();
        (*this).owning_cpp_heap_ = __Cr_unique_ptr_CppHeap_84e1f::new_157();
        (*this).cpp_heap_ = std::ptr::null_mut::<CppHeap>();
        (*this).embedder_roots_handler_ = std::ptr::null_mut::<EmbedderRootsHandler>();
        (*this).embedder_stack_state_ = embedder_stack_state::kMayContainHeapPointers;
        (*this).embedder_stack_state_origin_ = __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        (*this).stack_start_marker_ = std::ptr::null::<rt::c_void>();
        (*this).strong_roots_head_ = std::ptr::null_mut::<StrongRootsEntry>();
        Mutex::ctor(&raw mut (*this).strong_roots_mutex_);
        Mutex::ctor(&raw mut (*this).heap_expansion_mutex_);
        (*this).need_to_remove_stress_concurrent_allocation_observer_ = false;
        (*this).new_space_allocation_counter_ = 0;
        (*this).old_generation_allocation_counter_at_last_gc_ = 0;
        (*this).external_allocation_counter_at_last_gc_ = 0;
        (*this).ring_buffer_full_ = false;
        (*this).ring_buffer_end_ = 0;
        (*this).configured_ = false;
        (*this).current_gc_flags_ = Flags::<u8, u8>::base_new_T_a7beb(gc_flag::kNoFlags);
        (*this).current_gc_callback_flags_ = kNoGCCallbackFlags;
        (*this).safepoint_ = make_unique_IsolateSafepoint_0(this);
        (*this).is_current_gc_forced_ = false;
        (*this).is_current_gc_for_heap_profiler_ = false;
        (*this).current_or_last_garbage_collector_ = garbage_collector::SCAVENGER;
        Heap_ExternalStringTable::ctor(&raw mut (*this).external_string_table_, this);
        (*this).allocation_type_for_in_place_internalizable_strings_ =
            if FlagValues::shared_string_table.to_bool() { allocation_type::kSharedOld } else { allocation_type::kOld };
        (*this).collection_barrier_ = unique_ptr_CollectionBarrier::new_157();
        (*this).ignore_local_gc_requests_depth_ = 0;
        (*this).gc_callbacks_depth_ = 0;
        (*this).deserialization_complete_ = false;
        (*this).inline_allocation_enabled_ = true;
        (*this).pause_allocation_observers_depth_ = 0;
        (*this).force_oom_ = false;
        (*this).force_gc_on_next_allocation_ = false;
        (*this).delay_sweeper_tasks_for_testing_ = false;
        (*this).dispatch_table_allocations_ = 0;
        (*this).dispatch_table_gc_interval_ = (*v8_flags.p()).dispatch_table_gc_interval.to_i32();
        (*this).allocation_trackers_ = vector_HeapObjectAllocationTracker_ptr::new();
        (*this).is_finalization_registry_cleanup_task_posted_ = false;
        (*this).marking_state_ = MarkingState::new((*this).isolate_);
        (*this).non_atomic_marking_state_ = NonAtomicMarkingState::new((*this).isolate_);
        (*this).resize_new_space_mode_ = heap_resize_new_space_mode::kNone;
        (*this).mb_ = unique_ptr_MemoryBalancer::new_157();
        (*this).tracing_track_ = make_unique_T_712::<NamedTrack>(NamedTrack::disable_sibling_merge(
            &mut NamedTrack::FromPointer_const_i8_ptr(
                c"v8::Heap".as_ptr(),
                this as *const rt::c_void,
                *(&mut ThreadTrack::Current() as *mut ThreadTrack as *mut Track),
            ),
        ));
        Heap_GCHintState::ctor(
            &raw mut (*this).loading_state_,
            Self::kMaxLoadTimeMs as f64,
            c"Loading".as_ptr(),
            c"IsLoading".as_ptr(),
            (*this).tracing_track_.op_deref(),
        );
        Heap_GCHintState::ctor(
            &raw mut (*this).input_handling_state_,
            Self::kMaxInputHandlingTimeMs as f64,
            c"InputHandling".as_ptr(),
            c"IsInputHandling".as_ptr(),
            (*this).tracing_track_.op_deref(),
        );
        (*this).selective_stack_scan_start_address_ = __Cr_optional_15d95::<*const rt::c_void>::__Cr_new_686c3();
        (*this).total_allocated_bytes_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        let this_2 = TraceEventHelper::GetTracingController();
        (*this).gc_tracing_category_enabled_ = ((**(this_2 as *const *const TracingController_vtable))
            .GetCategoryGroupEnabled)(
            this_2, c"disabled-by-default-v8.gc".as_ptr()
        );
        let this_3 = TraceEventHelper::GetTracingController();
        (*this).gc_extra_tracing_category_enabled_ = ((**(this_3 as *const *const TracingController_vtable))
            .GetCategoryGroupEnabled)(
            this_3, c"disabled-by-default-v8.gc_extra".as_ptr()
        );
        (*this).notify_context_disposed_counter_ = 1;
        Self::set_native_contexts_list(this, Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base));
        // Put a dummy entry in the remembered pages so we can find the list the
        // minidump even if there are no real unmapped pages.
        Self::RememberUnmappedPage(this, kNullAddress, false);
    }

    pub unsafe fn dtor(this: *mut Self) {
        Heap_GCHintState::dtor(&raw mut (*this).input_handling_state_);
        Heap_GCHintState::dtor(&raw mut (*this).loading_state_);
        unique_ptr_NamedTrack::__Cr_dtor_e449d(&raw mut (*this).tracing_track_);
        unique_ptr_MemoryBalancer::__Cr_dtor_e449d(&raw mut (*this).mb_);
        vector_HeapObjectAllocationTracker_ptr::__Cr_dtor_6810b(&raw mut (*this).allocation_trackers_);
        unique_ptr_CollectionBarrier::__Cr_dtor_dafc7(&raw mut (*this).collection_barrier_);
        Heap_ExternalStringTable::dtor(&raw mut (*this).external_string_table_);
        unique_ptr_IsolateSafepoint::__Cr_dtor_1f832(&raw mut (*this).safepoint_);
        Mutex::dtor(&raw mut (*this).heap_expansion_mutex_);
        Mutex::dtor(&raw mut (*this).strong_roots_mutex_);
        __Cr_unique_ptr_CppHeap_84e1f::__Cr_dtor_89a94(&raw mut (*this).owning_cpp_heap_);
        unique_ptr_YoungPendingAllocations::__Cr_dtor_5be88(&raw mut (*this).young_pending_allocations_);
        shared_ptr::<TaskRunner, *mut TaskRunner>::dtor(&raw mut (*this).task_runner_);
        unique_ptr_HeapProfiler::__Cr_dtor_b7c8d(&raw mut (*this).heap_profiler_);
        unique_ptr_EphemeronRememberedSet::__Cr_dtor_e0889(&raw mut (*this).ephemeron_remembered_set_);
        unique_ptr_AllocationTrackerForDebugging::__Cr_dtor_cf295(&raw mut (*this).allocation_tracker_for_debugging_);
        unique_ptr_AllocationObserver::__Cr_dtor_2dc9b(&raw mut (*this).stress_concurrent_allocation_observer_);
        unique_ptr_MinorGCJob::__Cr_dtor_c64c6(&raw mut (*this).minor_gc_job_);
        unique_ptr_ObjectStats::__Cr_dtor_5c842(&raw mut (*this).dead_object_stats_);
        unique_ptr_ObjectStats::__Cr_dtor_5c842(&raw mut (*this).live_object_stats_);
        unique_ptr_MemoryReducerBase::__Cr_dtor_9e1ee(&raw mut (*this).memory_reducer_);
        unique_ptr_MemoryMeasurement::__Cr_dtor_2ae4d(&raw mut (*this).memory_measurement_);
        unique_ptr_ConcurrentMarking::__Cr_dtor_b8f81(&raw mut (*this).concurrent_marking_);
        unique_ptr_IncrementalMarking::__Cr_dtor_21501(&raw mut (*this).incremental_marking_);
        unique_ptr_HeapLimits::__Cr_dtor_e449d(&raw mut (*this).limits_);
        unique_ptr_MemoryAllocator::__Cr_dtor_e009f(&raw mut (*this).memory_allocator_);
        unique_ptr_ArrayBufferSweeper::__Cr_dtor_dc7b7(&raw mut (*this).array_buffer_sweeper_);
        unique_ptr_ScavengerCollector::__Cr_dtor_ca004(&raw mut (*this).scavenger_collector_);
        unique_ptr_MinorMarkSweepCollector::__Cr_dtor_38a8a(&raw mut (*this).minor_mark_sweep_collector_);
        unique_ptr_MarkCompactCollector::__Cr_dtor_ebf05(&raw mut (*this).mark_compact_collector_);
        unique_ptr_Sweeper::__Cr_dtor_79999(&raw mut (*this).sweeper_);
        unique_ptr_GCTracer::__Cr_dtor_0faf8(&raw mut (*this).tracer_);
        SmallVector_u32_8::base_dtor_3888b(&raw mut (*this).deferred_counters_);
        SmallVector_GCRootsProvider_ptr_4::base_dtor_3888b(&raw mut (*this).global_gc_roots_providers_);
        Mutex::dtor(&raw mut (*this).global_gc_roots_providers_mutex_);
        GCCallbacks::dtor(&raw mut (*this).gc_epilogue_callbacks_);
        GCCallbacks::dtor(&raw mut (*this).gc_prologue_callbacks_);
        ExternalEntityTable_Space::<JSDispatchEntry, 536870912>::dtor(
            &raw mut (*this).read_only_js_dispatch_table_space_,
        );
        ExternalEntityTable_Space::<JSDispatchEntry, 536870912>::dtor(&raw mut (*this).js_dispatch_table_space_);
        ExternalEntityTable_Space::<TrustedPointerTableEntry, 67108864>::dtor(
            &raw mut (*this).read_only_trusted_pointer_space_,
        );
        ExternalEntityTable_Space::<TrustedPointerTableEntry, 67108864>::dtor(&raw mut (*this).trusted_pointer_space_);
        CppHeapPointerTable_Space::dtor(&raw mut (*this).cpp_heap_pointer_space_);
        ExternalPointerTable_Space::dtor(&raw mut (*this).read_only_external_pointer_space_);
        ExternalPointerTable_Space::dtor(&raw mut (*this).old_external_pointer_space_);
        ExternalPointerTable_Space::dtor(&raw mut (*this).young_external_pointer_space_);
        rt::destroy_array(&raw mut (*this).space_ as *mut unique_ptr_Space, rt::len(&raw const (*this).space_));
        __Cr_vector_pair_fn_void_ptr_f3cfc::__Cr_dtor_6810b(&raw mut (*this).near_heap_limit_callbacks_);
    }

    pub unsafe fn MaxReserved(this: *const Self) -> usize {
        let kMaxNewLargeObjectSpaceSize = (*this).max_semi_space_size_;
        (if (*v8_flags.p()).minor_ms.to_bool() { 1i32 } else { 2i32 } as usize)
            .wrapping_mul((*this).max_semi_space_size_)
            .wrapping_add(kMaxNewLargeObjectSpaceSize)
            .wrapping_add(HeapLimits::max_old_generation_size(Self::limits(this)))
    }

    pub unsafe fn YoungGenerationSizeFromPhysicalMemory(physical_memory: usize) -> usize {
        // `physical_memory / kPhysicalMemoryToOldGenerationRatio` is not the actual
        // heap size, but achieves desires scaling w.r.t. `physical_memory`.
        let target_heap_size = physical_memory / Self::kPhysicalMemoryToOldGenerationRatio;
        let capped_heap_size = saturated_cast_usize_eab3(target_heap_size);
        Self::YoungGenerationSizeFromHeapSize(physical_memory, capped_heap_size)
    }

    pub unsafe fn YoungGenerationSizeFromHeapSize(physical_memory: usize, heap_size: usize) -> usize {
        // Compute the semi space size and cap it.
        let mut semi_space: usize = rt::div(heap_size, Self::HeapSizeToSemiSpaceRatio(physical_memory));
        semi_space = RoundUp_usize(
            *clamp_usize(&raw const semi_space, &((2 * MB) as usize), &Self::DefaultMaxSemiSpaceSize(physical_memory)),
            NormalPage::kPageSize as isize,
        );
        Self::YoungGenerationSizeFromSemiSpaceSize(semi_space)
    }

    pub unsafe fn OldGenerationSizeFromPhysicalMemory(physical_memory: usize) -> usize {
        // On 64-bit 8GB of physical memory is enough for the maximum of 4GB.
        let mut old_generation = physical_memory / Heap_OldGenerationSizeFromPhysicalMemory_kRatio;
        old_generation = rt::clamp(old_generation, Self::kDefaultMinHeapSize, Self::kDefaultMaxHeapSize);
        RoundUp_usize(old_generation, NormalPage::kPageSize as isize)
    }
}

/// On 64-bit 8GB of physical memory is enough for the maximum of 4GB.
pub const Heap_OldGenerationSizeFromPhysicalMemory_kRatio: usize = 2;

impl Heap {
    pub unsafe fn GenerationSizesFromHeapSize(
        physical_memory: usize,
        heap_size: usize,
        young_generation_size: *mut usize,
        old_generation_size: *mut usize,
    ) {
        // Initialize values for the case when the given heap size is too small.
        *young_generation_size =
            RoundUp_usize(Self::YoungGenerationSizeFromHeapSize(physical_memory, heap_size), MB as isize);
        if *young_generation_size < heap_size {
            *old_generation_size = heap_size.wrapping_sub(*young_generation_size);
        } else {
            *young_generation_size = 0;
            *old_generation_size = 0;
        }
    }

    pub unsafe fn MinYoungGenerationSize() -> usize {
        Self::YoungGenerationSizeFromSemiSpaceSize(Self::DefaultMinSemiSpaceSize())
    }

    pub unsafe fn MinOldGenerationSize() -> usize {
        let paged_space_count = (LAST_GROWABLE_PAGED_SPACE as i32 - FIRST_GROWABLE_PAGED_SPACE as i32 + 1) as usize;
        paged_space_count.wrapping_mul(NormalPage::kPageSize as usize)
    }

    pub unsafe fn MaxOldGenerationSize(this: *mut Self) -> usize {
        HeapLimits::max_old_generation_size(Self::limits(this))
    }
}

pub unsafe fn NumberOfSemiSpaces() -> i32 { if (*v8_flags.p()).minor_ms.to_bool() { 1 } else { 2 } }

impl Heap {
    pub unsafe fn YoungGenerationSizeFromSemiSpaceSize(semi_space_size: usize) -> usize {
        semi_space_size
            .wrapping_mul((NumberOfSemiSpaces() as usize).wrapping_add(Self::kNewLargeObjectSpaceToSemiSpaceRatio))
    }

    pub unsafe fn SemiSpaceSizeFromYoungGenerationSize(young_generation_size: usize) -> usize {
        rt::div(
            young_generation_size,
            (NumberOfSemiSpaces() as usize).wrapping_add(Self::kNewLargeObjectSpaceToSemiSpaceRatio),
        )
    }

    /// Returns the capacity of the heap in bytes w/o growing. Heap grows when
    /// more spaces are needed until it reaches the limit.
    pub unsafe fn Capacity(this: *mut Self) -> usize {
        if !Self::HasBeenSetUp(this) {
            return 0;
        }
        Self::NewSpaceCapacity(this).wrapping_add(Self::OldGenerationCapacity(this))
    }

    pub unsafe fn OldGenerationCapacity(this: *const Self) -> usize {
        if !Self::HasBeenSetUp(this) {
            return 0;
        }
        let mut spaces = PagedSpaceIterator::new(this);
        let mut total: usize = 0;
        let mut space = PagedSpaceIterator::Next(&raw mut spaces);
        while !space.is_null() {
            total = total.wrapping_add(PagedSpaceBase::Capacity(space as *const PagedSpaceBase));
            space = PagedSpaceIterator::Next(&raw mut spaces);
        }
        if !(*this).shared_lo_space_.is_null() {
            total = total
                .wrapping_add(LargeObjectSpace::SizeOfObjects((*this).shared_lo_space_ as *const LargeObjectSpace));
        }
        total
            .wrapping_add(LargeObjectSpace::SizeOfObjects((*this).lo_space_ as *const LargeObjectSpace))
            .wrapping_add(LargeObjectSpace::SizeOfObjects((*this).code_lo_space_ as *const LargeObjectSpace))
            .wrapping_add(LargeObjectSpace::SizeOfObjects((*this).trusted_lo_space_ as *const LargeObjectSpace))
    }

    /// Returns the amount of memory currently committed for the old space.
    pub unsafe fn CommittedOldGenerationMemory(this: *mut Self) -> usize {
        if !Self::HasBeenSetUp(this) {
            return 0;
        }
        let mut spaces = PagedSpaceIterator::new(this);
        let mut total: usize = 0;
        let mut space = PagedSpaceIterator::Next(&raw mut spaces);
        while !space.is_null() {
            total = total.wrapping_add(BaseSpace::CommittedMemory(space as *const BaseSpace));
            space = PagedSpaceIterator::Next(&raw mut spaces);
        }
        if !(*this).shared_lo_space_.is_null() {
            total = total.wrapping_add(LargeObjectSpace::Size((*this).shared_lo_space_ as *const LargeObjectSpace));
        }
        total
            .wrapping_add(LargeObjectSpace::Size((*this).lo_space_ as *const LargeObjectSpace))
            .wrapping_add(LargeObjectSpace::Size((*this).code_lo_space_ as *const LargeObjectSpace))
            .wrapping_add(LargeObjectSpace::Size((*this).trusted_lo_space_ as *const LargeObjectSpace))
    }

    /// Returns the amount of memory currently committed for the heap.
    pub unsafe fn CommittedMemory(this: *mut Self) -> usize {
        if !Self::HasBeenSetUp(this) {
            return 0;
        }
        let new_space_committed: usize = if !(*this).new_space_.is_null() {
            ((**((*this).new_space_ as *const *const BaseSpace_vtable)).CommittedMemory)(
                (*this).new_space_ as *const BaseSpace,
            )
        } else {
            0
        };
        let new_lo_space_committed: usize = if !(*this).new_lo_space_.is_null() {
            LargeObjectSpace::Size((*this).new_lo_space_ as *const LargeObjectSpace)
        } else {
            0
        };
        new_space_committed.wrapping_add(new_lo_space_committed).wrapping_add(Self::CommittedOldGenerationMemory(this))
    }

    /// Returns the amount of physical memory currently committed for the heap.
    pub unsafe fn CommittedPhysicalMemory(this: *mut Self) -> usize {
        if !Self::HasBeenSetUp(this) {
            return 0;
        }
        let mut total: usize = 0;
        {
            rt::local!(it, SpaceIterator);
            SpaceIterator::ctor(it, this);
            let _it = rt::guard(it);
            while SpaceIterator::HasNext(it) {
                total = total.wrapping_add({
                    let this_1 = SpaceIterator::Next(it) as *const BaseSpace;
                    ((**(this_1 as *const *const BaseSpace_vtable)).CommittedPhysicalMemory)(this_1)
                });
            }
        }
        total
    }

    /// Returns the amount of executable memory currently committed for the heap.
    pub unsafe fn CommittedMemoryExecutable(this: *mut Self) -> usize {
        if !Self::HasBeenSetUp(this) {
            return 0;
        }
        MemoryAllocator::SizeExecutable(Self::memory_allocator(this))
    }

    /// Returns the available bytes in space w/o growing.
    /// Heap doesn't guarantee that it can allocate an object that requires
    /// all available bytes. Check MaxHeapObjectSize() instead.
    pub unsafe fn Available(this: *mut Self) -> usize {
        if !Self::HasBeenSetUp(this) {
            return 0;
        }
        let mut total: usize = 0;
        {
            rt::local!(it, SpaceIterator);
            SpaceIterator::ctor(it, this);
            let _it = rt::guard(it);
            while SpaceIterator::HasNext(it) {
                total = total.wrapping_add({
                    let this_1 = SpaceIterator::Next(it) as *const Space;
                    ((**(this_1 as *const *const Space_vtable)).Available)(this_1)
                });
            }
        }
        total = total.wrapping_add(MemoryAllocator::Available(Self::memory_allocator(this)));
        total
    }

    pub unsafe fn CanExpandOldGeneration(this: *const Self, size: usize) -> bool {
        if (*this).force_oom_ || (*this).force_gc_on_next_allocation_ {
            return false;
        }
        if Self::OldGenerationCapacity(this).wrapping_add(size)
            > HeapLimits::max_old_generation_size(Self::limits(this))
        {
            return false;
        }
        // Stay below `MaxReserved()` such that it is more likely that committing the
        // second semi space at the beginning of a GC succeeds.
        MemoryAllocator::Size(Self::memory_allocator_const(this)).wrapping_add(size) <= Self::MaxReserved(this)
    }

    pub unsafe fn IsOldGenerationExpansionAllowed(
        this: *const Self,
        size: usize,
        expansion_mutex_witness: *const LockGuard<Mutex>,
    ) -> bool {
        Self::OldGenerationCapacity(this).wrapping_add(size) <= HeapLimits::max_old_generation_size(Self::limits(this))
    }

    pub unsafe fn CanPromoteYoungAndExpandOldGeneration(this: *const Self, size: usize) -> bool {
        if FlagValues::sticky_mark_bits.to_bool() {
            let new_space_capacity = PagedSpaceBase::Capacity(Self::sticky_space(this) as *const PagedSpaceBase)
                .wrapping_sub(StickySpace::young_objects_size(Self::sticky_space(this)));
            let new_lo_space_capacity: usize = if !(*this).new_lo_space_.is_null() {
                LargeObjectSpace::Size((*this).new_lo_space_ as *const LargeObjectSpace)
            } else {
                0
            };
            return Self::CanExpandOldGeneration(
                this,
                size.wrapping_add(new_space_capacity).wrapping_add(new_lo_space_capacity),
            );
        }
        if Self::new_space(this).is_null() {
            return Self::CanExpandOldGeneration(this, size);
        }
        let this_1 = Self::new_space(this) as *const NewSpace;
        let new_space_capacity: usize = ((**(this_1 as *const *const NewSpace_vtable)).Capacity)(this_1)
            .wrapping_add({
                let this_2 = Self::new_lo_space(this) as *const LargeObjectSpace;
                LargeObjectSpace::Size(this_2)
            })
            .wrapping_add(if (*v8_flags.p()).minor_ms.to_bool() {
                0
            } else {
                SemiSpaceNewSpace::QuarantinedPageCount(Self::semi_space_new_space(this))
                    .wrapping_mul(NormalPage::kPageSize as usize)
            });
        // Over-estimate the new space size using capacity to allow some slack.
        Self::CanExpandOldGeneration(this, size.wrapping_add(new_space_capacity))
    }

    /// Returns whether SetUp has been called.
    pub unsafe fn HasBeenSetUp(this: *const Self) -> bool {
        // We will always have an old space when the heap is set up.
        !(*this).old_space_.is_null()
    }

    pub unsafe fn ShouldUseBackgroundThreads(this: *const Self) -> bool {
        !(*v8_flags.p()).single_threaded_gc_in_background.to_bool()
            || !Isolate::EfficiencyModeEnabled(Self::isolate(this))
    }

    pub unsafe fn ShouldUseIncrementalMarking(this: *const Self) -> bool {
        if (*v8_flags.p()).single_threaded_gc_in_background.to_bool()
            && Isolate::EfficiencyModeEnabled(Self::isolate(this))
        {
            (*v8_flags.p()).incremental_marking_for_gc_in_background.to_bool()
        } else {
            true
        }
    }

    pub unsafe fn ShouldOptimizeForBattery(this: *const Self) -> bool {
        (*v8_flags.p()).optimize_gc_for_battery.to_bool() || Isolate::BatterySaverModeEnabled(Self::isolate(this))
    }

    /// Checks whether a global GC is necessary
    pub unsafe fn SelectGarbageCollector(
        this: *const Self,
        space: AllocationSpace,
        gc_reason: GarbageCollectionReason,
        reason: *mut *const i8,
    ) -> GarbageCollector {
        if gc_reason == garbage_collection_reason::kFinalizeMinorMSForMajorGC {
            *reason = c"MinorMS finalization for starting major GC".as_ptr();
            return garbage_collector::MINOR_MARK_SWEEPER;
        }
        if gc_reason == garbage_collection_reason::kFinalizeConcurrentMinorMS {
            *reason = c"Concurrent MinorMS needs finalization".as_ptr();
            return garbage_collector::MINOR_MARK_SWEEPER;
        }
        // Is global GC requested?
        if space != NEW_SPACE && space != NEW_LO_SPACE {
            StatsCounter::Increment(Counters::gc_compactor_caused_by_request(Isolate::counters((*this).isolate_)), 1);
            *reason = c"GC in old space requested".as_ptr();
            return garbage_collector::MARK_COMPACTOR;
        }
        if (*v8_flags.p()).gc_global.to_bool() || !Self::use_new_space(this) {
            *reason = c"GC in old space forced by flags".as_ptr();
            return garbage_collector::MARK_COMPACTOR;
        }
        if IncrementalMarking::IsMajorMarking(Self::incremental_marking(this)) {
            *reason = c"Incremental marking forced finalization".as_ptr();
            return garbage_collector::MARK_COMPACTOR;
        }
        if !Self::CanPromoteYoungAndExpandOldGeneration(this, 0) {
            StatsCounter::Increment(
                Counters::gc_compactor_caused_by_oldspace_exhaustion(Isolate::counters((*this).isolate_)),
                1,
            );
            *reason = c"scavenge might not succeed".as_ptr();
            return garbage_collector::MARK_COMPACTOR;
        }
        // Default
        *reason = std::ptr::null::<i8>();
        Self::YoungGenerationCollector()
    }

    pub unsafe fn SetGCState(this: *mut Self, state: Heap_HeapState) {
        __atomic_base_ForceState_0::store(&raw mut (*this).gc_state_.base, state, memory_order_relaxed);
    }

    pub unsafe fn IsGCWithMainThreadStack(this: *const Self) -> bool {
        (*this).embedder_stack_state_ == embedder_stack_state::kMayContainHeapPointers
    }

    pub unsafe fn IsGCWithStack(this: *const Self) -> bool {
        Self::IsGCWithMainThreadStack(this) || Stack::HasBackgroundStacks(Self::stack_const(this))
    }

    pub unsafe fn CanShortcutStringsDuringGC(this: *const Self, collector: GarbageCollector) -> bool {
        if !(*v8_flags.p()).shortcut_strings_with_stack.to_bool() && Self::IsGCWithStack(this) {
            return false;
        }
        match collector {
            garbage_collector::MINOR_MARK_SWEEPER => {
                if !FlagValues::minor_ms_shortcut_strings.to_bool() {
                    return false;
                }
                // Minor MS cannot short cut strings during concurrent marking.
                if IncrementalMarking::IsMinorMarking(Self::incremental_marking(this)) {
                    return false;
                }
                // Minor MS uses static roots to check for strings to shortcut.
            }
            garbage_collector::SCAVENGER => {
                // Scavenger cannot short cut strings during incremental marking.
                if Isolate::has_shared_space(Self::isolate(this))
                    && !Isolate::is_shared_space_isolate(Self::isolate(this))
                    && IncrementalMarking::IsMarking(Self::incremental_marking(Isolate::heap(
                        Isolate::shared_space_isolate(Self::isolate(this)),
                    )))
                {
                    return false;
                }
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        true
    }

    /// Print short heap statistics.
    pub unsafe fn PrintShortHeapStatistics(this: *mut Self) {
        if !(*v8_flags.p()).trace_gc_verbose.to_bool() {
            return;
        }
        PrintIsolate(
            (*this).isolate_ as *mut rt::c_void,
            c"Memory allocator,           used: %6zu KB, available:  %7zu KB\n".as_ptr(),
            rt::va!(
                MemoryAllocator::Size(Self::memory_allocator(this)) / KB as usize,
                MemoryAllocator::Available(Self::memory_allocator(this)) / KB as usize
            ),
        );
        PrintIsolate(
            (*this).isolate_ as *mut rt::c_void,
            c"Read-only space,            used: %6zu KB, available:  %7zu KB, committed: %6zu KB\n".as_ptr(),
            rt::va!(
                ReadOnlySpace::Size((*this).read_only_space_) / KB as usize,
                0usize,
                BaseSpace::CommittedMemory((*this).read_only_space_ as *const BaseSpace) / KB as usize
            ),
        );
        PrintIsolate(
            (*this).isolate_ as *mut rt::c_void,
            c"New space,                  used: %6zu KB, available:%c %7zu KB, committed: %6zu KB\n".as_ptr(),
            rt::va!(
                Self::NewSpaceSize(this) / KB as usize,
                if (*v8_flags.p()).minor_ms.to_bool() && Self::minor_sweeping_in_progress(this) {
                    b'*' as i8
                } else {
                    b' ' as i8
                } as i32,
                ((**((*this).new_space_ as *const *const Space_vtable)).Available)((*this).new_space_ as *const Space)
                    / KB as usize,
                ((**((*this).new_space_ as *const *const BaseSpace_vtable)).CommittedMemory)(
                    (*this).new_space_ as *const BaseSpace
                ) / KB as usize
            ),
        );
        PrintIsolate(
            (*this).isolate_ as *mut rt::c_void,
            c"New large object space,     used: %6zu KB, available:  %7zu KB, committed: %6zu KB\n".as_ptr(),
            rt::va!(
                LargeObjectSpace::SizeOfObjects((*this).new_lo_space_ as *const LargeObjectSpace) / KB as usize,
                NewLargeObjectSpace::Available((*this).new_lo_space_) / KB as usize,
                BaseSpace::CommittedMemory((*this).new_lo_space_ as *const BaseSpace) / KB as usize
            ),
        );
        PrintIsolate(
            (*this).isolate_ as *mut rt::c_void,
            c"Old space,                  used: %6zu KB, available:%c %7zu KB, committed: %6zu KB\n".as_ptr(),
            rt::va!(
                Space::SizeOfObjects((*this).old_space_ as *const Space) / KB as usize,
                if Self::major_sweeping_in_progress(this) { b'*' as i8 } else { b' ' as i8 } as i32,
                PagedSpaceBase::Available((*this).old_space_ as *const PagedSpaceBase) / KB as usize,
                BaseSpace::CommittedMemory((*this).old_space_ as *const BaseSpace) / KB as usize
            ),
        );
        PrintIsolate(
            (*this).isolate_ as *mut rt::c_void,
            c"Code space,                 used: %6zu KB, available:%c %7zu KB, committed: %6zu KB\n".as_ptr(),
            rt::va!(
                Space::SizeOfObjects((*this).code_space_ as *const Space) / KB as usize,
                if Self::major_sweeping_in_progress(this) { b'*' as i8 } else { b' ' as i8 } as i32,
                PagedSpaceBase::Available((*this).code_space_ as *const PagedSpaceBase) / KB as usize,
                BaseSpace::CommittedMemory((*this).code_space_ as *const BaseSpace) / KB as usize
            ),
        );
        PrintIsolate(
            (*this).isolate_ as *mut rt::c_void,
            c"Large object space,         used: %6zu KB, available:  %7zu KB, committed: %6zu KB\n".as_ptr(),
            rt::va!(
                LargeObjectSpace::SizeOfObjects((*this).lo_space_ as *const LargeObjectSpace) / KB as usize,
                LargeObjectSpace::Available((*this).lo_space_ as *const LargeObjectSpace) / KB as usize,
                BaseSpace::CommittedMemory((*this).lo_space_ as *const BaseSpace) / KB as usize
            ),
        );
        PrintIsolate(
            (*this).isolate_ as *mut rt::c_void,
            c"Code large object space,    used: %6zu KB, available:  %7zu KB, committed: %6zu KB\n".as_ptr(),
            rt::va!(
                LargeObjectSpace::SizeOfObjects((*this).code_lo_space_ as *const LargeObjectSpace) / KB as usize,
                LargeObjectSpace::Available((*this).code_lo_space_ as *const LargeObjectSpace) / KB as usize,
                BaseSpace::CommittedMemory((*this).code_lo_space_ as *const BaseSpace) / KB as usize
            ),
        );
        PrintIsolate(
            (*this).isolate_ as *mut rt::c_void,
            c"Trusted space,              used: %6zu KB, available:%c %7zu KB, committed: %6zu KB\n".as_ptr(),
            rt::va!(
                Space::SizeOfObjects((*this).trusted_space_ as *const Space) / KB as usize,
                if Self::major_sweeping_in_progress(this) { b'*' as i8 } else { b' ' as i8 } as i32,
                PagedSpaceBase::Available((*this).trusted_space_ as *const PagedSpaceBase) / KB as usize,
                BaseSpace::CommittedMemory((*this).trusted_space_ as *const BaseSpace) / KB as usize
            ),
        );
        PrintIsolate(
            (*this).isolate_ as *mut rt::c_void,
            c"Trusted large object space, used: %6zu KB, available:  %7zu KB, committed: %6zu KB\n".as_ptr(),
            rt::va!(
                LargeObjectSpace::SizeOfObjects((*this).trusted_lo_space_ as *const LargeObjectSpace) / KB as usize,
                LargeObjectSpace::Available((*this).trusted_lo_space_ as *const LargeObjectSpace) / KB as usize,
                BaseSpace::CommittedMemory((*this).trusted_lo_space_ as *const BaseSpace) / KB as usize
            ),
        );
        let ro_space = (*this).read_only_space_;
        PrintIsolate(
            (*this).isolate_ as *mut rt::c_void,
            c"All spaces,                 used: %6zu KB, available:%c %7zu KB, committed: %6zu KB\n".as_ptr(),
            rt::va!(
                Self::SizeOfObjects(this).wrapping_add(ReadOnlySpace::Size(ro_space)) / KB as usize,
                if Self::sweeping_in_progress(this) { b'*' as i8 } else { b' ' as i8 } as i32,
                Self::Available(this) / KB as usize,
                Self::CommittedMemory(this).wrapping_add(BaseSpace::CommittedMemory(ro_space as *const BaseSpace))
                    / KB as usize
            ),
        );
        let chunks = MemoryAllocator::GetPooledChunksCount(Self::memory_allocator(this));
        PrintIsolate(
            (*this).isolate_ as *mut rt::c_void,
            c"Pool buffering %4zu chunk(s) of committed: %7zu KB\n".as_ptr(),
            rt::va!(chunks, chunks.wrapping_mul(NormalPage::kPageSize as usize) / KB as usize),
        );
        PrintIsolate(
            (*this).isolate_ as *mut rt::c_void,
            c"External memory reported:                  %7ld KB\n".as_ptr(),
            rt::va!(Self::external_memory(this) / KB as usize),
        );
        PrintIsolate(
            (*this).isolate_ as *mut rt::c_void,
            c"Backing store memory:                      %7lu KB\n".as_ptr(),
            rt::va!(Self::backing_store_bytes(this) / KB as usize),
        );
        PrintIsolate(
            (*this).isolate_ as *mut rt::c_void,
            c"External memory global:                    %7zu KB\n".as_ptr(),
            rt::va!(rt::known((*this).external_memory_callback_)() / KB as usize),
        );
        PrintIsolate(
            (*this).isolate_ as *mut rt::c_void,
            c"Total time spent in GC:                    %7.1f ms\n".as_ptr(),
            rt::va!(TimeDelta::InMillisecondsF(&raw const (*this).total_gc_time_ms_)),
        );
        if Self::sweeping_in_progress(this) {
            PrintIsolate(
                (*this).isolate_ as *mut rt::c_void,
                c"(*) Sweeping is still in progress, making available sizes inaccurate.\n".as_ptr(),
                rt::va!(),
            );
        }
    }

    /// Print statistics of freelists of old_space:
    ///  with v8_flags.trace_gc_freelists: summary of each FreeListCategory.
    ///  with v8_flags.trace_gc_freelists_verbose: also prints the statistics of
    ///  each FreeListCategory of each page.
    pub unsafe fn PrintFreeListsStats(this: *mut Self) {
        if (*v8_flags.p()).trace_gc_freelists_verbose.to_bool() {
            PrintIsolate(
                (*this).isolate_ as *mut rt::c_void,
                c"Freelists statistics per Page: [category: length || total free bytes]\n".as_ptr(),
                rt::va!(),
            );
        }
        rt::local!(categories_lengths, vector_i32);
        vector_i32::__Cr_ctor_usize_T_653eb(categories_lengths, FreeList::kNumberOfCategories as usize, &0);
        let _categories_lengths = rt::guard(categories_lengths);
        rt::local!(categories_sums, vector_ElementOfImplCorpusType);
        vector_ElementOfImplCorpusType::__Cr_ctor_usize_T_653eb(
            categories_sums,
            FreeList::kNumberOfCategories as usize,
            &0,
        );
        let _categories_sums = rt::guard(categories_sums);
        let mut pageCnt: u32 = 0;
        // This loops computes freelists lengths and sum.
        // If v8_flags.trace_gc_freelists_verbose is enabled, it also prints
        // the stats of each FreeListCategory of each Page.
        let range_1 = Self::old_space(this);
        let mut begin_1 = PagedSpaceBase::begin(range_1 as *mut PagedSpaceBase);
        let end_1 = PagedSpaceBase::end(range_1 as *mut PagedSpaceBase);
        while begin_1.internal_op_ne_T_const_55b61(end_1) {
            {
                let page = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_1);
                rt::local!(out_str, ostringstream);
                ostringstream::ctor(out_str);
                let _out_str = rt::guard(out_str);
                if (*v8_flags.p()).trace_gc_freelists_verbose.to_bool() {
                    ostream::op_shl_u32(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(out_str as *mut ostream, c"Page ".as_ptr()),
                            setw(4),
                        ),
                        pageCnt,
                    );
                }
                let mut cat = kFirstCategory;
                while cat <= FreeList::kLastCategory {
                    let free_list = NormalPage::free_list_category(page, cat);
                    let length = FreeListCategory::FreeListLength(free_list);
                    let sum = FreeListCategory::SumFreeList(free_list);
                    if (*v8_flags.p()).trace_gc_freelists_verbose.to_bool() {
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_usize(
                                    op_shl_i8_char_traits_i8(
                                        op_shl_char_traits_i8_i8_ptr(
                                            ostream::op_shl_i32(
                                                op_shl_i8_char_traits_i8(
                                                    op_shl_char_traits_i8_i8_ptr(
                                                        ostream::op_shl_i32(
                                                            op_shl_char_traits_i8_i8_ptr(
                                                                out_str as *mut ostream,
                                                                c"[".as_ptr(),
                                                            ),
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
                            if cat == FreeList::kLastCategory { c"\n".as_ptr() } else { c", ".as_ptr() },
                        );
                    }
                    let p_1 = vector_i32::op_index(categories_lengths, cat as usize);
                    *p_1 = (*p_1).wrapping_add(length);
                    let p_2 = vector_ElementOfImplCorpusType::op_index(categories_sums, cat as usize);
                    *p_2 = (*p_2).wrapping_add(sum);
                    cat = cat.wrapping_add(1);
                }
                if (*v8_flags.p()).trace_gc_freelists_verbose.to_bool() {
                    {
                        rt::temp!(t_3, string);
                        PrintIsolate(
                            (*this).isolate_ as *mut rt::c_void,
                            c"%s".as_ptr(),
                            rt::va!(string::__Cr_c_str_const_e0295({
                                ostringstream::str__const(t_3.p(), out_str);
                                t_3.live()
                            })),
                        );
                    }
                }
                pageCnt = pageCnt.wrapping_add(1);
            }
            PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_1);
        }
        // Print statistics about old_space (pages, free/wasted/used memory...).
        PrintIsolate(
            (*this).isolate_ as *mut rt::c_void,
            c"%d pages. Free space: %.1f MB (waste: %.2f). Usage: %.1f/%.1f (MB) -> %.2f%%.\n".as_ptr(),
            rt::va!(
                pageCnt,
                PagedSpaceBase::Available((*this).old_space_ as *const PagedSpaceBase) as f64 / MB as f64,
                PagedSpaceBase::Waste((*this).old_space_ as *const PagedSpaceBase) as f64 / MB as f64,
                PagedSpaceBase::Size((*this).old_space_ as *const PagedSpaceBase) as f64 / MB as f64,
                PagedSpaceBase::Capacity((*this).old_space_ as *const PagedSpaceBase) as f64 / MB as f64,
                PagedSpaceBase::Size((*this).old_space_ as *const PagedSpaceBase) as f64
                    / PagedSpaceBase::Capacity((*this).old_space_ as *const PagedSpaceBase) as f64
                    * 1e02
            ),
        );
        // Print global statistics of each FreeListCategory (length & sum).
        PrintIsolate(
            (*this).isolate_ as *mut rt::c_void,
            c"FreeLists global statistics: [category: length || total free KB]\n".as_ptr(),
            rt::va!(),
        );
        rt::local!(out_str, ostringstream);
        ostringstream::ctor(out_str);
        let _out_str_2 = rt::guard(out_str);
        let mut cat = kFirstCategory;
        while cat <= FreeList::kLastCategory {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_f64(
                        op_shl___iom_t5_ref(
                            ostream::__Cr_op_shl_fn_912af(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_i32(
                                        op_shl_char_traits_i8_i8_ptr(
                                            ostream::op_shl_i32(
                                                op_shl_char_traits_i8_i8_ptr(out_str as *mut ostream, c"[".as_ptr()),
                                                cat,
                                            ),
                                            c": ".as_ptr(),
                                        ),
                                        *vector_i32::op_index(categories_lengths, cat as usize),
                                    ),
                                    c" || ".as_ptr(),
                                ),
                                Some(fixed),
                            ),
                            __Cr_setprecision_i32_62ece(2),
                        ),
                        *vector_ElementOfImplCorpusType::op_index(categories_sums, cat as usize) as f64 / KB as f64,
                    ),
                    c" KB]".as_ptr(),
                ),
                if cat == FreeList::kLastCategory { c"\n".as_ptr() } else { c", ".as_ptr() },
            );
            cat = cat.wrapping_add(1);
        }
        {
            rt::temp!(t_4, string);
            PrintIsolate(
                (*this).isolate_ as *mut rt::c_void,
                c"%s".as_ptr(),
                rt::va!(string::__Cr_c_str_const_e0295({
                    ostringstream::str__const(t_4.p(), out_str);
                    t_4.live()
                })),
            );
        }
    }

    /// Dump heap statistics in JSON format.
    pub unsafe fn DumpJSONHeapStatistics(this: *mut Self, stream: *mut stringstream) {
        rt::local!(stats, HeapStatistics);
        HeapStatistics::ctor(stats);
        crate::include::v8_isolate::Isolate::GetHeapStatistics(
            Self::isolate(this) as *mut crate::include::v8_isolate::Isolate,
            stats,
        );
        // clang-format off

        let SpaceStatistics = Heap_DumpJSONHeapStatistics_Lambda { this_: this };
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            rt::temp!(t_6, string);
            rt::temp!(t_7, string);
            rt::temp!(t_8, string);
            rt::temp!(t_9, string);
            op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_f64(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl::<GCEpochTag>(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_void_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr((stream as *mut u8).add(16) as *mut ostream, c"{".as_ptr()), c"\"".as_ptr()), c"isolate".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), c"\"".as_ptr()), Self::isolate(this) as *const rt::c_void), c"\"".as_ptr()), c",\"".as_ptr()), c"id".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), &Self::gc_count(this)), c",\"".as_ptr()), c"time_ms".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), Isolate::time_millis_since_init(Self::isolate(this))), c",\"".as_ptr()), c"total_heap_size".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapStatistics::total_heap_size(stats)), c",\"".as_ptr()), c"total_heap_size_executable".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapStatistics::total_heap_size_executable(stats)), c",\"".as_ptr()), c"total_physical_size".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapStatistics::total_physical_size(stats)), c",\"".as_ptr()), c"total_available_size".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapStatistics::total_available_size(stats)), c",\"".as_ptr()), c"used_heap_size".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapStatistics::used_heap_size(stats)), c",\"".as_ptr()), c"heap_size_limit".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapStatistics::heap_size_limit(stats)), c",\"".as_ptr()), c"malloced_memory".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapStatistics::malloced_memory(stats)), c",\"".as_ptr()), c"external_memory".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapStatistics::external_memory(stats)), c",\"".as_ptr()), c"peak_malloced_memory".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapStatistics::peak_malloced_memory(stats)), c",\"".as_ptr()), c"spaces".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), c"[".as_ptr()), {
                Heap_DumpJSONHeapStatistics_Lambda::call(t_1.p(), &raw const SpaceStatistics, RO_SPACE as i32);
                t_1.live()
            }), c",".as_ptr()), {
                Heap_DumpJSONHeapStatistics_Lambda::call(t_2.p(), &raw const SpaceStatistics, NEW_SPACE as i32);
                t_2.live()
            }), c",".as_ptr()), {
                Heap_DumpJSONHeapStatistics_Lambda::call(t_3.p(), &raw const SpaceStatistics, OLD_SPACE as i32);
                t_3.live()
            }), c",".as_ptr()), {
                Heap_DumpJSONHeapStatistics_Lambda::call(t_4.p(), &raw const SpaceStatistics, CODE_SPACE as i32);
                t_4.live()
            }), c",".as_ptr()), {
                Heap_DumpJSONHeapStatistics_Lambda::call(t_5.p(), &raw const SpaceStatistics, LO_SPACE as i32);
                t_5.live()
            }), c",".as_ptr()), {
                Heap_DumpJSONHeapStatistics_Lambda::call(t_6.p(), &raw const SpaceStatistics, CODE_LO_SPACE as i32);
                t_6.live()
            }), c",".as_ptr()), {
                Heap_DumpJSONHeapStatistics_Lambda::call(t_7.p(), &raw const SpaceStatistics, NEW_LO_SPACE as i32);
                t_7.live()
            }), c",".as_ptr()), {
                Heap_DumpJSONHeapStatistics_Lambda::call(t_8.p(), &raw const SpaceStatistics, TRUSTED_SPACE as i32);
                t_8.live()
            }), c",".as_ptr()), {
                Heap_DumpJSONHeapStatistics_Lambda::call(t_9.p(), &raw const SpaceStatistics, TRUSTED_LO_SPACE as i32);
                t_9.live()
            }), c"]".as_ptr()), c"}".as_ptr());
        }
        // clang-format on
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_DumpJSONHeapStatistics_Lambda {
    pub this_: *mut Heap,
}

impl Heap_DumpJSONHeapStatistics_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut string, this: *const Self, space_index: i32) {
        rt::local!(space_stats, HeapSpaceStatistics);
        HeapSpaceStatistics::ctor(space_stats);
        crate::include::v8_isolate::Isolate::GetHeapSpaceStatistics(
            Heap::isolate((*this).this_) as *mut crate::include::v8_isolate::Isolate,
            space_stats,
            space_index as usize,
        );
        rt::local!(stream, stringstream);
        stringstream::ctor(stream);
        let _stream = rt::guard(stream);
        op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr((stream as *mut u8).add(16) as *mut ostream, c"{".as_ptr()), c"\"".as_ptr()), c"name".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), c"\"".as_ptr()), ToString_AllocationSpace(space_index as AllocationSpace)), c"\"".as_ptr()), c",\"".as_ptr()), c"size".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapSpaceStatistics::space_size(space_stats)), c",\"".as_ptr()), c"used_size".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapSpaceStatistics::space_used_size(space_stats)), c",\"".as_ptr()), c"available_size".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapSpaceStatistics::space_available_size(space_stats)), c",\"".as_ptr()), c"physical_size".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), HeapSpaceStatistics::physical_space_size(space_stats)), c"}".as_ptr());
        stringstream::str__const(ret, stream);
    }
}

impl Heap {
    /// Record statistics after garbage collection.
    pub unsafe fn ReportStatisticsAfterGC(this: *mut Self) {
        if SmallVector_u32_8::empty(&raw const (*this).deferred_counters_) {
            return;
        }
        // Move the contents into a new SmallVector first, in case
        // {Isolate::CountUsage} puts the counters into {deferred_counters_} again.
        rt::local!(to_report, SmallVector_u32_8);
        SmallVector_u32_8::base_ctor_T_d3893::<{ base_kInlineSize_ff5f3 }>(
            to_report,
            &raw mut (*this).deferred_counters_,
        );
        let _to_report = rt::guard(to_report);
        Isolate::CountUsage_Vector_const_UseCounterFeature(
            Self::isolate(this),
            base_VectorOf_T_256_5c07f::<Isolate_UseCounterFeature, 8, 32>(to_report)
                .to_Vector_const_UseCounterFeature_UseCounterFeature(),
        );
    }

    pub unsafe fn AddHeapObjectAllocationTracker(this: *mut Self, tracker: *mut HeapObjectAllocationTracker) {
        if vector_HeapObjectAllocationTracker_ptr::empty(&raw const (*this).allocation_trackers_)
            && (*v8_flags.p()).inline_new.to_bool()
        {
            Self::DisableInlineAllocation(this);
        }
        vector_HeapObjectAllocationTracker_ptr::__Cr_push_back_T_7444b(&raw mut (*this).allocation_trackers_, tracker);
        if vector_HeapObjectAllocationTracker_ptr::size(&raw const (*this).allocation_trackers_) == 1 {
            Isolate::UpdateLogObjectRelocation((*this).isolate_);
        }
    }

    pub unsafe fn RemoveHeapObjectAllocationTracker(this: *mut Self, tracker: *mut HeapObjectAllocationTracker) {
        erase::<HeapObjectAllocationTracker>(&raw mut (*this).allocation_trackers_, &raw const tracker);
        if vector_HeapObjectAllocationTracker_ptr::empty(&raw const (*this).allocation_trackers_) {
            Isolate::UpdateLogObjectRelocation((*this).isolate_);
        }
        if vector_HeapObjectAllocationTracker_ptr::empty(&raw const (*this).allocation_trackers_)
            && (*v8_flags.p()).inline_new.to_bool()
        {
            Self::EnableInlineAllocation(this);
        }
    }

    pub unsafe fn IncrementDeferredCounts(this: *mut Self, features: base_Vector_d161b<u32>) {
        SmallVector_u32_8::base_insert_T_T_T_255_82bd3(
            &raw mut (*this).deferred_counters_,
            SmallVector_u32_8::end(&raw mut (*this).deferred_counters_),
            features.begin(),
            features.end(),
        );
    }

    // ===========================================================================
    // Actual GC. ================================================================
    // ===========================================================================

    /// Code that should be run before and after each GC.  Includes
    /// some reporting/verification activities when compiled with DEBUG set.
    pub unsafe fn GarbageCollectionPrologue(
        this: *mut Self,
        gc_reason: GarbageCollectionReason,
        gc_callback_flags: GCCallbackFlags,
    ) {
        let _gc_tracer_scope0 =
            rt::scoped(GCTracer_Scope::new(Self::tracer(this), GCTracer_Scope::HEAP_PROLOGUE, thread_kind::kMain));
        (*this).is_current_gc_forced_ = (gc_callback_flags & kGCCallbackFlagForced) as i32 != 0
            || base_op_and_T_T_da37f((*this).current_gc_flags_, gc_flag::kForced).base_to_u8_const_a53a3() != 0
            || (*this).force_gc_on_next_allocation_;
        (*this).is_current_gc_for_heap_profiler_ = gc_reason == garbage_collection_reason::kHeapProfiler;
        if (*this).force_gc_on_next_allocation_ {
            (*this).force_gc_on_next_allocation_ = false;
        }
        HeapAllocator::UpdateAllocationTimeout((*this).heap_allocator_);
        if !Self::minor_gc_job(this).is_null() {
            MinorGCJob::CancelTaskIfScheduled(Self::minor_gc_job(this));
        }
        // Reset GC statistics.
        (*this).promoted_objects_size_ = 0;
        (*this).previous_new_space_surviving_object_size_ = (*this).new_space_surviving_object_size_;
        (*this).new_space_surviving_object_size_ = 0;
        (*this).nodes_died_in_new_space_ = 0;
        (*this).nodes_copied_in_new_space_ = 0;
        (*this).nodes_promoted_ = 0;
    }

    pub unsafe fn GarbageCollectionPrologueInSafepoint(this: *mut Self, collector: GarbageCollector) {
        let _gc_tracer_scope1 = rt::scoped(GCTracer_Scope::new(
            Self::tracer(this),
            GCTracer_Scope::HEAP_PROLOGUE_SAFEPOINT,
            thread_kind::kMain,
        ));
        AllocationSiteCache::Clear(Isolate::allocation_site_cache((*this).isolate_));
        (*this).gc_count_ = StrongAlias::<GCEpochTag, u32>::base_new_T_68e01(
            (*StrongAlias::<GCEpochTag, u32>::base_value_bcff7(&raw mut (*this).gc_count_)).wrapping_add(1),
        );
        (*this).new_space_allocation_counter_ = Self::NewSpaceAllocationCounter(this);
        // We provide a fallback for the case when the page pool timeout is disabled.
        // This is to prevent unbounded growth of the pool for the non-default
        // configuration.
        if (*v8_flags.p()).memory_pool_timeout.to_usize() == 0 && collector == garbage_collector::MARK_COMPACTOR {
            let memory_pool = IsolateGroup::memory_pool(Isolate::isolate_group((*this).isolate_));
            if !memory_pool.is_null() {
                MemoryPool::ReleaseImmediately(memory_pool, (*this).isolate_);
            }
        }
    }

    pub unsafe fn NewSpaceAllocationCounter(this: *const Self) -> usize {
        let mut counter = (*this).new_space_allocation_counter_;
        if !(*this).new_space_.is_null() {
            counter = counter.wrapping_add({
                let this_1 = Self::new_space(this) as *const NewSpace;
                ((**(this_1 as *const *const NewSpace_vtable)).AllocatedSinceLastGC)(this_1)
            });
        }
        counter
    }

    pub unsafe fn SizeOfObjects(this: *mut Self) -> usize {
        let mut total: usize = 0;
        {
            rt::local!(it, SpaceIterator);
            SpaceIterator::ctor(it, this);
            let _it = rt::guard(it);
            while SpaceIterator::HasNext(it) {
                total = total.wrapping_add({
                    let this_1 = SpaceIterator::Next(it) as *const Space;
                    ((**(this_1 as *const *const Space_vtable)).SizeOfObjects)(this_1)
                });
            }
        }
        total
    }

    pub unsafe fn TotalGlobalHandlesSize(this: *mut Self) -> usize {
        GlobalHandles::TotalSize(Isolate::global_handles((*this).isolate_))
            .wrapping_add(TracedHandles::total_size_bytes(Isolate::traced_handles((*this).isolate_)))
    }

    pub unsafe fn UsedGlobalHandlesSize(this: *mut Self) -> usize {
        GlobalHandles::UsedSize(Isolate::global_handles((*this).isolate_))
            .wrapping_add(TracedHandles::used_size_bytes(Isolate::traced_handles((*this).isolate_)))
    }

    // ===========================================================================
    // Allocation tracking. ======================================================
    // ===========================================================================

    /// Adds {new_space_observer} to new space and {observer} to any other space.
    pub unsafe fn AddAllocationObserversToAllSpaces(
        this: *mut Self,
        observer: *mut AllocationObserver,
        new_space_observer: *mut AllocationObserver,
    ) {
        Self::FreeMainThreadLinearAllocationAreas(this);
        HeapAllocator::AddAllocationObserver(Self::allocator(this), observer, new_space_observer);
    }

    /// Removes {new_space_observer} from new space and {observer} from any other
    /// space.
    pub unsafe fn RemoveAllocationObserversFromAllSpaces(
        this: *mut Self,
        observer: *mut AllocationObserver,
        new_space_observer: *mut AllocationObserver,
    ) {
        HeapAllocator::RemoveAllocationObserver(Self::allocator(this), observer, new_space_observer);
    }

    pub unsafe fn PublishMainThreadPendingAllocations(this: *mut Self) {
        HeapAllocator::PublishPendingAllocations(Self::allocator(this));
    }
}

pub unsafe fn GetGCTypeFromGarbageCollector(collector: GarbageCollector) -> GCType {
    match collector {
        garbage_collector::MARK_COMPACTOR => kGCTypeMarkSweepCompact,
        garbage_collector::SCAVENGER => kGCTypeScavenge,
        garbage_collector::MINOR_MARK_SWEEPER => kGCTypeMinorMarkSweep,
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

impl Heap {
    pub unsafe fn GarbageCollectionEpilogueInSafepoint(this: *mut Self, collector: GarbageCollector) {
        let _gc_tracer_scope2 = rt::scoped(GCTracer_Scope::new(
            Self::tracer(this),
            GCTracer_Scope::HEAP_EPILOGUE_SAFEPOINT,
            thread_kind::kMain,
        ));
        // Invoke GCEpilogueCallbacks for all involved LocalHeaps.
        // Allows handle derefs for all threads/isolates from this thread.
        IsolateSafepoint::internal_IterateLocalHeaps_Lambda_Lambda_40_39217(
            Self::safepoint(this),
            Heap_GarbageCollectionEpilogueInSafepoint_Lambda_1050 { _empty: 0 },
        );
        if collector == garbage_collector::MARK_COMPACTOR && Isolate::is_shared_space_isolate(Self::isolate(this)) {
            GlobalSafepoint::internal_IterateClientIsolates_Lambda_Lambda_195_5d331(
                Isolate::global_safepoint(Self::isolate(this)),
                Heap_GarbageCollectionEpilogueInSafepoint_Lambda_1057 { _empty: 0 },
            );
        }
        // Invoke global GCRootsProviders for all involved Heap.
        let gc_type = GetGCTypeFromGarbageCollector(collector);
        for provider in rt::values(
            SmallVector_GCRootsProvider_ptr_4::begin(&raw mut (*this).global_gc_roots_providers_),
            SmallVector_GCRootsProvider_ptr_4::end(&raw mut (*this).global_gc_roots_providers_),
        ) {
            ((**(provider as *const *const GCRootsProvider_vtable)).GCEpilogueInSafepoint)(provider, gc_type);
        }
        if collector == garbage_collector::MARK_COMPACTOR && Isolate::is_shared_space_isolate(Self::isolate(this)) {
            GlobalSafepoint::internal_IterateClientIsolates_Lambda_Lambda_195_5fe4f(
                Isolate::global_safepoint(Self::isolate(this)),
                Heap_GarbageCollectionEpilogueInSafepoint_Lambda_1077 { gc_type },
            );
        }
        if !Self::new_space(this).is_null() {
            StatsCounter::Set(Counters::new_space_bytes_available(Isolate::counters((*this).isolate_)), {
                let this_1 = Self::new_space(this) as *const Space;
                ((**(this_1 as *const *const Space_vtable)).Available)(this_1)
            }
                as i32);
            StatsCounter::Set(Counters::new_space_bytes_committed(Isolate::counters((*this).isolate_)), {
                let this_2 = Self::new_space(this) as *const BaseSpace;
                ((**(this_2 as *const *const BaseSpace_vtable)).CommittedMemory)(this_2)
            }
                as i32);
            StatsCounter::Set(Counters::new_space_bytes_used(Isolate::counters((*this).isolate_)), {
                let this_3 = Self::new_space(this) as *const Space;
                ((**(this_3 as *const *const Space_vtable)).SizeOfObjects)(this_3)
            }
                as i32);
        }
        StatsCounter::Set(Counters::old_space_bytes_available(Isolate::counters((*this).isolate_)), {
            let this_4 = Self::old_space(this) as *const PagedSpaceBase;
            PagedSpaceBase::Available(this_4)
        } as i32);
        StatsCounter::Set(Counters::old_space_bytes_committed(Isolate::counters((*this).isolate_)), {
            let this_5 = Self::old_space(this) as *const BaseSpace;
            BaseSpace::CommittedMemory(this_5)
        } as i32);
        StatsCounter::Set(Counters::old_space_bytes_used(Isolate::counters((*this).isolate_)), {
            let this_6 = Self::old_space(this) as *const Space;
            Space::SizeOfObjects(this_6)
        } as i32);
        StatsCounter::Set(
            Counters::code_space_bytes_available(Isolate::counters((*this).isolate_)),
            PagedSpaceBase::Available(Self::code_space(this) as *const PagedSpaceBase) as i32,
        );
        StatsCounter::Set(
            Counters::code_space_bytes_committed(Isolate::counters((*this).isolate_)),
            BaseSpace::CommittedMemory(Self::code_space(this) as *const BaseSpace) as i32,
        );
        StatsCounter::Set(
            Counters::code_space_bytes_used(Isolate::counters((*this).isolate_)),
            Space::SizeOfObjects(Self::code_space(this) as *const Space) as i32,
        );
        StatsCounter::Set(Counters::lo_space_bytes_available(Isolate::counters((*this).isolate_)), {
            let this_7 = Self::lo_space(this) as *const LargeObjectSpace;
            LargeObjectSpace::Available(this_7)
        } as i32);
        StatsCounter::Set(Counters::lo_space_bytes_committed(Isolate::counters((*this).isolate_)), {
            let this_8 = Self::lo_space(this) as *const BaseSpace;
            BaseSpace::CommittedMemory(this_8)
        } as i32);
        StatsCounter::Set(Counters::lo_space_bytes_used(Isolate::counters((*this).isolate_)), {
            let this_9 = Self::lo_space(this) as *const LargeObjectSpace;
            LargeObjectSpace::SizeOfObjects(this_9)
        } as i32);
        // Young generation GCs only run with  memory reducing flags during
        // interleaved GCs.
        if collector == garbage_collector::MARK_COMPACTOR {
            __atomic_base_i32_0::store(
                &raw mut (*this).memory_pressure_level_.base,
                memory_pressure_level::kNone,
                memory_order_relaxed,
            );
            if (*v8_flags.p()).stress_marking.to_u32() > 0 {
                (*this).stress_marking_percentage_ = Self::NextStressMarkingLimit(this);
            }
            // Discard memory if the GC was requested to reduce memory.
            if Self::ShouldReduceMemory(this) {
                MemoryAllocator::ReleasePooledChunksImmediately((*this).memory_allocator_.op_arrow());
                StackPool::ReleaseFinishedStacks(Isolate::stack_pool((*this).isolate_));
            }
        }
        // Remove CollectionRequested flag from main thread state, as the collection
        // was just performed.
        let old_state = LocalHeap_AtomicThreadState::ClearCollectionRequested(
            &raw mut (*Self::main_thread_local_heap(this)).state_,
        );
        rt::check!(old_state.IsRunning(), V8_Fatal, c"old_state.IsRunning()");
        // Resume all threads waiting for the GC.
        CollectionBarrier::ResumeThreadsAwaitingCollection(
            (*this).collection_barrier_.op_arrow(),
            requested_gc_kind::kMajor,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_GarbageCollectionEpilogueInSafepoint_Lambda_1050 {
    pub _empty: u8,
}

impl Heap_GarbageCollectionEpilogueInSafepoint_Lambda_1050 {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        LocalHeap::InvokeGCEpilogueCallbacksInSafepoint(local_heap, GCCallbacksInSafepoint::kLocal);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_GarbageCollectionEpilogueInSafepoint_Lambda_1057 {
    pub _empty: u8,
}

impl Heap_GarbageCollectionEpilogueInSafepoint_Lambda_1057 {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        IsolateSafepoint::internal_IterateLocalHeaps_Lambda_Lambda_40_3d06b(
            Heap::safepoint(Isolate::heap(client)),
            Heap_GarbageCollectionEpilogueInSafepoint_Lambda_call_Lambda { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_GarbageCollectionEpilogueInSafepoint_Lambda_call_Lambda {
    pub _empty: u8,
}

impl Heap_GarbageCollectionEpilogueInSafepoint_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        LocalHeap::InvokeGCEpilogueCallbacksInSafepoint(local_heap, GCCallbacksInSafepoint::kShared);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_GarbageCollectionEpilogueInSafepoint_Lambda_1077 {
    pub gc_type: GCType,
}

impl Heap_GarbageCollectionEpilogueInSafepoint_Lambda_1077 {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        let range_1 = &raw mut (*Isolate::heap(client)).global_gc_roots_providers_;
        for provider in rt::values(
            SmallVector_GCRootsProvider_ptr_4::begin(range_1),
            SmallVector_GCRootsProvider_ptr_4::end(range_1),
        ) {
            ((**(provider as *const *const GCRootsProvider_vtable)).GCEpilogueInSafepoint)(provider, (*this).gc_type);
        }
    }
}

impl Heap {
    pub unsafe fn GarbageCollectionEpilogue(this: *mut Self, collector: GarbageCollector) {
        let _gc_tracer_scope3 =
            rt::scoped(GCTracer_Scope::new(Self::tracer(this), GCTracer_Scope::HEAP_EPILOGUE, thread_kind::kMain));
        StatsCounter::Set(
            Counters::alive_after_last_gc(Isolate::counters((*this).isolate_)),
            Self::SizeOfObjects(this) as i32,
        );
        if Self::CommittedMemory(this) > 0 {
            Histogram::AddSample(
                Counters::external_fragmentation_total(Isolate::counters((*this).isolate_)) as *mut Histogram,
                rt::f64_to_i32(1e02 - Self::SizeOfObjects(this) as f64 * 100.0 / Self::CommittedMemory(this) as f64),
            );
            Histogram::AddSample(
                Counters::heap_sample_total_committed(Isolate::counters((*this).isolate_)) as *mut Histogram,
                (Self::CommittedMemory(this) / KB as usize) as i32,
            );
            Histogram::AddSample(
                Counters::heap_sample_total_used(Isolate::counters((*this).isolate_)) as *mut Histogram,
                (Self::SizeOfObjects(this) / KB as usize) as i32,
            );
        }
        (*this).last_gc_time_ = Self::MonotonicallyIncreasingTimeInMs(this);
    }
}

impl GCCallbacksScope {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        (*this).heap_ = heap;
        (*(*this).heap_).gc_callbacks_depth_ = (*(*this).heap_).gc_callbacks_depth_.wrapping_add(1);
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*(*this).heap_).gc_callbacks_depth_ = (*(*this).heap_).gc_callbacks_depth_.wrapping_sub(1);
    }

    pub unsafe fn CheckReenter(this: *const Self) -> bool { (*(*this).heap_).gc_callbacks_depth_ == 1 }
}

impl Heap {
    /// Invoked when GC was requested via the stack guard.
    pub unsafe fn HandleGCRequest(this: *mut Self) {
        if Self::IsStressingScavenge(this) && StressScavengeObserver::HasRequestedGC((*this).stress_scavenge_observer_)
        {
            Self::CollectGarbage(
                this,
                NEW_SPACE,
                garbage_collection_reason::kTesting,
                kNoGCCallbackFlags,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
                StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(true),
            );
            StressScavengeObserver::RequestedGCDone((*this).stress_scavenge_observer_);
        } else if Self::HighMemoryPressure(this) {
            Self::CheckMemoryPressure(this);
        } else if Self::CollectionRequested(this) {
            Self::PerformRequestedGC(this, (*this).main_thread_local_heap_);
        } else if IncrementalMarking::MajorCollectionRequested(Self::incremental_marking(this)) {
            Self::CollectAllGarbage(
                this,
                (*this).current_gc_flags_,
                garbage_collection_reason::kFinalizeMarkingViaStackGuard,
                (*this).current_gc_callback_flags_,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
            );
        } else if MinorMarkSweepCollector::gc_finalization_requsted(Self::minor_mark_sweep_collector(this)) {
            Self::CollectGarbage(
                this,
                NEW_SPACE,
                garbage_collection_reason::kFinalizeConcurrentMinorMS,
                kNoGCCallbackFlags,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
                StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(true),
            );
        }
    }
}

pub unsafe fn MinorMSConcurrentMarkingTrigger(heap: *mut Heap) -> usize {
    let young_capacity: usize = if FlagValues::sticky_mark_bits.to_bool() {
        // TODO(333906585): Adjust parameters.
        PagedSpaceBase::Capacity(Heap::sticky_space(heap) as *const PagedSpaceBase)
            .wrapping_sub(StickySpace::old_objects_size(Heap::sticky_space(heap)))
    } else {
        let this_1 = Heap::new_space(heap) as *const NewSpace;
        ((**(this_1 as *const *const NewSpace_vtable)).TotalCapacity)(this_1)
    };
    young_capacity.wrapping_mul((*v8_flags.p()).minor_ms_concurrent_marking_trigger.to_u32() as usize) / 100
}

impl Heap {
    pub unsafe fn StartMinorMSConcurrentMarkingIfNeeded(this: *mut Self) {
        if IncrementalMarking::IsMarking(Self::incremental_marking(this)) {
            return;
        }
        if (*v8_flags.p()).concurrent_minor_ms_marking.to_bool()
            && !Self::IsTearingDown(this)
            && IncrementalMarking::CanAndShouldBeStarted(Self::incremental_marking(this))
            && !(*v8_flags.p()).gc_global.to_bool()
        {
            let usable_capacity: usize;
            let new_space_size: usize;
            if FlagValues::sticky_mark_bits.to_bool() {
                // TODO(333906585): Adjust parameters.
                usable_capacity = PagedSpaceBase::Capacity(Self::sticky_space(this) as *const PagedSpaceBase)
                    .wrapping_sub(StickySpace::old_objects_size(Self::sticky_space(this)));
                new_space_size = StickySpace::young_objects_size(Self::sticky_space(this));
            } else {
                usable_capacity =
                    PagedSpaceForNewSpace::UsableCapacity(PagedNewSpace::paged_space(Self::paged_new_space(this)));
                let this_1 = Self::new_space(this) as *const BaseSpace;
                new_space_size = ((**(this_1 as *const *const BaseSpace_vtable)).Size)(this_1);
            }
            if usable_capacity
                >= (*v8_flags.p())
                    .minor_ms_min_new_space_capacity_for_concurrent_marking_mb
                    .to_u32()
                    .wrapping_mul(MB as u32) as usize
                && new_space_size >= MinorMSConcurrentMarkingTrigger(this)
                && Self::ShouldUseBackgroundThreads(this)
            {
                Self::StartIncrementalMarking(
                    this,
                    Flags::<u8, u8>::base_new_T_a7beb(gc_flag::kNoFlags),
                    garbage_collection_reason::kTask,
                    kNoGCCallbackFlags,
                    garbage_collector::MINOR_MARK_SWEEPER,
                    c"missing reason".as_ptr(),
                );
                // Schedule a task for finalizing the GC if needed.
                MinorGCJob::TryScheduleTask(Self::minor_gc_job(this));
            }
        }
    }

    pub unsafe fn CollectAllGarbage(
        this: *mut Self,
        gc_flags: Flags<u8, u8>,
        gc_reason: GarbageCollectionReason,
        gc_callback_flags: GCCallbackFlags,
        check_heap_limit_reached: StrongAlias<PerformHeapLimitCheckTag, bool>,
    ) {
        (*this).current_gc_flags_ = gc_flags;
        Self::CollectGarbage(
            this,
            OLD_SPACE,
            gc_reason,
            gc_callback_flags,
            check_heap_limit_reached,
            StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(true),
        );
    }
}

/// Frees caches when under memory pressure. The method assumes that callsites
/// are close to crashing and will very aggressively free memory.
pub unsafe fn FreeCachesOnMemoryPressure(isolate: *mut Isolate, gc_reason: GarbageCollectionReason) {
    Isolate::AbortConcurrentOptimization(isolate, blocking_behavior::kDontBlock);
    Isolate::ClearSerializerData(isolate);
    CompilationCache::Clear(Isolate::compilation_cache(isolate));
    // TODO(ishell): consider trimming number to string caches to initial size.

    // These GC types signal almost crashing state and should result in purging
    // all caches somehow possible.
    let emergency_or_memory_pressure_gc =
        gc_reason == garbage_collection_reason::kLastResort || gc_reason == garbage_collection_reason::kMemoryPressure;
    let memory_pool = IsolateGroup::memory_pool(IsolateGroup::current());
    if !memory_pool.is_null() {
        if emergency_or_memory_pressure_gc {
            MemoryPool::ReleaseAllImmediately(memory_pool);
        } else {
            MemoryPool::ReleaseImmediately(memory_pool, isolate);
        }
    }
    if emergency_or_memory_pressure_gc && (*v8_flags.p()).flush_liftoff_code.to_bool() {
        WasmEngine::FlushLiftoffCode(GetWasmEngine());
    }
}

impl Heap {
    pub unsafe fn CollectAllAvailableGarbage(this: *mut Self, gc_reason: GarbageCollectionReason) {
        // Min and max number of attempts for GC. The method will continue with more
        // GCs until the root set is stable.
        // Stop background threads from running/allocating until all individual GCs
        // triggered by this function are done.
        rt::local!(safepoint_scope, SafepointScope);
        SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
            safepoint_scope,
            Self::isolate(this),
            kGlobalSafepointForSharedSpaceIsolate,
        );
        let _safepoint_scope = rt::guard(safepoint_scope);
        CollectionBarrier::StopTimeToCollectionTimer(
            (*this).collection_barrier_.op_arrow(),
            requested_gc_kind::kLastResort,
        );
        // Returns the number of roots. We assume stack layout is stable but global
        // roots could change between GCs due to finalizers and weak callbacks.
        let num_roots = Heap_CollectAllAvailableGarbage_Lambda { this_: this };
        if gc_reason == garbage_collection_reason::kLastResort {
            Self::InvokeNearHeapLimitCallback(this);
        }
        FreeCachesOnMemoryPressure(Self::isolate(this), gc_reason);
        let mut gc_flags = Flags::<u8, u8>::base_new_T_a7beb(gc_flag::kReduceMemoryFootprint);
        let mut gc_callback_flags = kGCCallbackFlagCollectAllAvailableGarbage;
        if gc_reason == garbage_collection_reason::kLastResort
            || gc_reason == garbage_collection_reason::kExternalMemoryPressure
        {
            Flags::<u8, u8>::base_op_or_assign_T_c7051(&raw mut gc_flags, gc_flag::kLastResort);
            gc_callback_flags = gc_callback_flags | kGCCallbackFlagLastResort;
        }
        if gc_reason == garbage_collection_reason::kLowMemoryNotification {
            Flags::<u8, u8>::base_op_or_assign_T_c7051(&raw mut gc_flags, gc_flag::kForced);
        }
        for attempt in 0..Heap_CollectAllAvailableGarbage_kMaxNumberOfAttempts {
            let roots_before = Heap_CollectAllAvailableGarbage_Lambda::call(&raw const num_roots);
            (*this).current_gc_flags_ = gc_flags;
            Self::CollectGarbage(
                this,
                OLD_SPACE,
                gc_reason,
                gc_callback_flags,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(false),
                StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(false),
            );
            // As long as we are at or above the heap limit, we need another GC to
            // survive CheckHeapLimitReached() after the loop.
            if Self::ReachedHeapLimit(this) {
                continue;
            }
            if roots_before == Heap_CollectAllAvailableGarbage_Lambda::call(&raw const num_roots)
                && attempt.wrapping_add(1) >= Heap_CollectAllAvailableGarbage_kMinNumberOfAttempts
            {
                break;
            }
        }
        Self::CheckHeapLimitReached(this);
        Self::CheckIneffectiveMarkCompact(
            this,
            Self::OldGenerationConsumedBytes(this),
            Self::GlobalConsumedBytes(this),
            GCTracer::AverageMarkCompactMutatorUtilization(Self::tracer(this)),
        );
        Self::CompleteArrayBufferSweeping(this);
        if gc_reason == garbage_collection_reason::kLastResort
            && (*v8_flags.p()).heap_snapshot_on_oom.to_bool()
            && !Isolate::has_active_deserializer(Self::isolate(this))
        {
            HeapProfiler::WriteSnapshotToDiskAfterGC(
                Self::heap_profiler(this),
                HeapProfiler::GetDefaultHeapSnapshotOptionsForTestingUsage(),
            );
        }
        CollectionBarrier::ResumeThreadsAwaitingCollection(
            (*this).collection_barrier_.op_arrow(),
            requested_gc_kind::kLastResort,
        );
    }
}

/// Min and max number of attempts for GC. The method will continue with more
/// GCs until the root set is stable.
pub const Heap_CollectAllAvailableGarbage_kMaxNumberOfAttempts: i32 = 7;

pub const Heap_CollectAllAvailableGarbage_kMinNumberOfAttempts: i32 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_CollectAllAvailableGarbage_Lambda {
    pub this_: *mut Heap,
}

impl Heap_CollectAllAvailableGarbage_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        let mut js_roots: usize = 0;
        js_roots =
            js_roots.wrapping_add(GlobalHandles::handles_count(Isolate::global_handles(Heap::isolate((*this).this_))));
        js_roots = js_roots
            .wrapping_add(EternalHandles::handles_count(Isolate::eternal_handles(Heap::isolate((*this).this_))));
        let mut cpp_roots: usize = 0;
        let cpp_heap = crate::src::heap::cppgc_js::cpp_heap::CppHeap::From((*(*this).this_).cpp_heap_);
        cpp_roots = cpp_roots.wrapping_add(PersistentRegionBase::NodesInUse(HeapBase::GetStrongPersistentRegion(
            cpp_heap as *mut HeapBase,
        ) as *const PersistentRegionBase));
        cpp_roots = cpp_roots.wrapping_add(CrossThreadPersistentRegion::NodesInUse(
            HeapBase::GetStrongCrossThreadPersistentRegion(cpp_heap as *mut HeapBase),
        ));
        js_roots.wrapping_add(cpp_roots)
    }
}

impl Heap {
    pub unsafe fn PreciseCollectAllGarbage(
        this: *mut Self,
        gc_flags: Flags<u8, u8>,
        gc_reason: GarbageCollectionReason,
        gc_callback_flags: GCCallbackFlags,
    ) {
        Self::FinalizeIncrementalMarkingAtomicallyIfRunning(this, gc_reason);
        Self::CollectAllGarbage(
            this,
            gc_flags,
            gc_reason,
            gc_callback_flags,
            StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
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
        HeapLimits::external_memory_low_since_last_gc(Self::limits(this)).wrapping_add(kExternalAllocationSoftLimit)
    }
}

impl Heap_DevToolsTraceEventScope {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, event_name: *const i8, event_type: *const i8) {
        (*this).heap_ = heap;
        (*this).event_name_ = event_name;
    }

    pub unsafe fn dtor(this: *mut Self) {}
}

pub unsafe fn local_InvokeExternalCallbacks_Lambda_Isolate_ptr_Lambda_1405_a0c42(
    isolate: *mut Isolate,
    callback: Heap_CollectGarbage_Lambda_1494,
) {
    // Temporary override any embedder stack state as callbacks may create
    // their own state on the stack and recursively trigger GC.
    rt::local!(embedder_scope, EmbedderStackStateScope);
    EmbedderStackStateScope::ctor(
        embedder_scope,
        Isolate::heap(isolate),
        embedder_stack_state_origin::kExplicitInvocation,
        embedder_stack_state::kMayContainHeapPointers,
    );
    let _embedder_scope = rt::guard(embedder_scope);
    let _callback_state = rt::scoped(VMState::<6>::new(isolate));
    Heap_CollectGarbage_Lambda_1494::call(&raw const callback);
}

pub unsafe fn local_InvokeExternalCallbacks_Lambda_Isolate_ptr_Lambda_1405_82eae(
    isolate: *mut Isolate,
    callback: Heap_CollectGarbage_Lambda_1604,
) {
    // Temporary override any embedder stack state as callbacks may create
    // their own state on the stack and recursively trigger GC.
    rt::local!(embedder_scope, EmbedderStackStateScope);
    EmbedderStackStateScope::ctor(
        embedder_scope,
        Isolate::heap(isolate),
        embedder_stack_state_origin::kExplicitInvocation,
        embedder_stack_state::kMayContainHeapPointers,
    );
    let _embedder_scope = rt::guard(embedder_scope);
    let _callback_state = rt::scoped(VMState::<6>::new(isolate));
    Heap_CollectGarbage_Lambda_1604::call(&raw const callback);
}

impl Heap {
    pub unsafe fn CollectGarbage(
        this: *mut Self,
        space: AllocationSpace,
        gc_reason: GarbageCollectionReason,
        gc_callback_flags: GCCallbackFlags,
        perform_heap_limit_check: StrongAlias<PerformHeapLimitCheckTag, bool>,
        check_ineffective_mark_compact: StrongAlias<PerformIneffectiveMarkCompactCheckTag, bool>,
    ) {
        rt::check!(Isolate::IsOnCentralStack((*this).isolate_), V8_Fatal, c"isolate_->IsOnCentralStack()");
        // Any handles that are created during GC (eg during API callbacks)
        // should be in a fresh handle scope that is torn down before the GC
        // terminates. We don't really want new handles to appear during GC,
        // but some APIs require it - they should at least be short lived.
        if !(*this).deserialization_complete_ {
            // During isolate initialization heap always grows. GC is only requested
            // if a new page allocation fails. In such a case we should crash with
            // an out-of-memory instead of performing GC because the prologue/epilogue
            // callbacks may see objects that are not yet deserialized.
            rt::check!(Self::always_allocate(this), V8_Fatal, c"always_allocate()");
            Self::FatalProcessOutOfMemory(this, c"GC during deserialization".as_ptr());
        }
        // CollectGarbage consists of three parts:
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
        // (GlobalHandles::InvokeFirstPassWeakCallbacks), second-pass phantom
        // callbacks (PostGarbageCollectionProcessing), GC prologue and epilogue
        // callbacks (v8::Isolate::GCCallback), and CppHeap pre-finalizers and object
        // finalizers (C++ destructors).
        rt::local!(no_js, DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(no_js, Self::isolate(this));
        let _no_js = rt::guard(no_js);
        rt::local!(no_js_object_modification, DisallowJSObjectModification);
        DisallowJSObjectModification::ctor_Isolate_ptr(no_js_object_modification, Self::isolate(this));
        let _no_js_object_modification = rt::guard(no_js_object_modification);
        // Some custom flushing (currently: FlushBytecodeFromSFI) can create
        // fresh TrustedPointerTableEntries during GC. These must not be affected
        // by an active TrustedPointerPublishingScope, so disable any such scope.
        rt::local!(no_trusted_pointer_tracking, DisableTrustedPointerPublishingScope);
        DisableTrustedPointerPublishingScope::ctor(no_trusted_pointer_tracking, Self::isolate(this));
        let _no_trusted_pointer_tracking = rt::guard(no_trusted_pointer_tracking);
        let mut collector_reason: *const i8 = std::ptr::null::<i8>();
        let collector = Self::SelectGarbageCollector(this, space, gc_reason, &raw mut collector_reason);
        (*this).current_or_last_garbage_collector_ = collector;
        if collector == garbage_collector::MARK_COMPACTOR
            && IncrementalMarking::IsMinorMarking(Self::incremental_marking(this))
        {
            let gc_flags = (*this).current_gc_flags_;
            // Minor GCs should not be memory reducing.
            Flags::<u8, u8>::base_op_and_assign_T_5406d(
                &raw mut (*this).current_gc_flags_,
                op_not(gc_flag::kReduceMemoryFootprint),
            );
            Self::CollectGarbage(
                this,
                NEW_SPACE,
                garbage_collection_reason::kFinalizeMinorMSForMajorGC,
                kNoGCCallbackFlags,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
                StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(true),
            );
            (*this).current_gc_flags_ = gc_flags;
        }
        let gc_type = GetGCTypeFromGarbageCollector(collector);
        // Prologue callbacks. These callbacks may trigger GC themselves and thus
        // cannot be related exactly to garbage collection cycles.
        //
        // GCTracer scopes are managed by callees.
        local_InvokeExternalCallbacks_Lambda_Isolate_ptr_Lambda_1405_a0c42(
            Self::isolate(this),
            Heap_CollectGarbage_Lambda_1494 { this_: this, gc_callback_flags, gc_type },
        );
        // The main garbage collection phase.
        //
        // We need a stack marker at the top of all entry points to allow
        // deterministic passes over the stack. E.g., a verifier that should only
        // find a subset of references of the marker.
        //
        // TODO(chromium:1056170): Consider adding a component that keeps track
        // of relevant GC stack regions where interesting pointers can be found.
        Stack::base_SetMarkerIfNeededAndCallback_Lambda_Lambda_78_62c8c(
            Self::stack(this),
            Heap_CollectGarbage_Lambda_1511 { this_: this, collector, gc_reason, collector_reason, gc_callback_flags },
        );
        if Self::IsLoadingInitialized(this) && !Self::IsLoading(this) {
            Self::NotifyLoadingEnded(this, leave_heap_state::kReachedTimeout);
        }
        if Self::IsInputHandlingInitialized(this) && !Self::IsInputHandling(this) {
            Self::NotifyInputHandlingEnded(this, leave_heap_state::kReachedTimeout);
        }
        // Epilogue callbacks. These callbacks may trigger GC themselves and thus
        // cannot be related exactly to garbage collection cycles.
        //
        // GCTracer scopes are managed by callees.
        local_InvokeExternalCallbacks_Lambda_Isolate_ptr_Lambda_1405_82eae(
            Self::isolate(this),
            Heap_CollectGarbage_Lambda_1604 { this_: this, gc_callback_flags, gc_type },
        );
        if collector == garbage_collector::MARK_COMPACTOR {
            if (gc_callback_flags & (kGCCallbackFlagForced | kGCCallbackFlagCollectAllAvailableGarbage)) as i32 != 0 {
                Isolate::CountUsage(Self::isolate(this), crate::include::v8_isolate::Isolate::kForcedGC);
            }
            if (*v8_flags.p()).heap_snapshot_on_gc.to_i32() >= 0 {
                let gc_counter_filter = (*v8_flags.p()).heap_snapshot_on_gc.to_i32() as usize;
                if !Isolate::has_active_deserializer(Self::isolate(this))
                    && (gc_counter_filter == 0 || gc_counter_filter == (*this).ms_count_ as usize)
                {
                    HeapProfiler::WriteSnapshotToDiskAfterGC(
                        Self::heap_profiler(this),
                        HeapProfiler::GetDefaultHeapSnapshotOptionsForTestingUsage(),
                    );
                }
            }
        } else {
            // Start incremental marking for the next cycle. We do this only for
            // minor GCs to avoid a loop where mark-compact causes another mark-compact.
            Self::StartIncrementalMarkingIfAllocationLimitIsReached(
                this,
                Self::main_thread_local_heap(this),
                Self::GCFlagsForIncrementalMarking(this),
                kGCCallbackScheduleIdleGarbageCollection,
            );
            if (*v8_flags.p()).minor_ms.to_bool() && gc_reason != garbage_collection_reason::kFinalizeMinorMSForMajorGC
            {
                Self::StartMinorMSConcurrentMarkingIfNeeded(this);
            }
        }
        if *StrongAlias::<PerformHeapLimitCheckTag, bool>::to_bool_ref(&raw const perform_heap_limit_check) {
            Self::CheckHeapLimitReached(this);
        }
        if collector == garbage_collector::MARK_COMPACTOR {
            if *StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::to_bool_ref(
                &raw const check_ineffective_mark_compact,
            ) {
                Self::CheckIneffectiveMarkCompact(
                    this,
                    Self::OldGenerationConsumedBytes(this),
                    Self::GlobalConsumedBytes(this),
                    GCTracer::AverageMarkCompactMutatorUtilization(Self::tracer(this)),
                );
            }
            (*this).current_gc_flags_ = Flags::<u8, u8>::base_new_T_a7beb(gc_flag::kNoFlags);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_CollectGarbage_Lambda_1494 {
    pub this_: *mut Heap,
    pub gc_callback_flags: GCCallbackFlags,
    pub gc_type: GCType,
}

impl Heap_CollectGarbage_Lambda_1494 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // Ensure that all pending phantom callbacks are invoked.
        GlobalHandles::InvokeSecondPassPhantomCallbacks(Isolate::global_handles(Heap::isolate((*this).this_)));
        // Prologue callbacks registered with Heap.
        Heap::CallGCPrologueCallbacks(
            (*this).this_,
            (*this).gc_type,
            (*this).gc_callback_flags,
            GCTracer_Scope::HEAP_EXTERNAL_PROLOGUE,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_CollectGarbage_Lambda_1511 {
    pub this_: *mut Heap,
    pub collector: GarbageCollector,
    pub gc_reason: GarbageCollectionReason,
    pub collector_reason: *const i8,
    pub gc_callback_flags: GCCallbackFlags,
}

impl Heap_CollectGarbage_Lambda_1511 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let committed_memory_before: usize = if (*this).collector == garbage_collector::MARK_COMPACTOR {
            Heap::CommittedOldGenerationMemory((*this).this_)
        } else {
            0
        };
        GCTracer::StartObservablePause(Heap::tracer((*this).this_), TimeTicks::Now());
        let _state = rt::scoped(VMState::<1>::new(Heap::isolate((*this).this_)));
        rt::local!(devtools_trace_event_scope, Heap_DevToolsTraceEventScope);
        Heap_DevToolsTraceEventScope::ctor(
            devtools_trace_event_scope,
            (*this).this_,
            if Heap::IsYoungGenerationCollector((*this).collector) {
                c"MinorGC".as_ptr() as *const [i8; 8]
            } else {
                c"MajorGC".as_ptr() as *const [i8; 8]
            } as *const i8,
            ToString_GarbageCollectionReason((*this).gc_reason),
        );
        let _devtools_trace_event_scope = rt::guard(devtools_trace_event_scope);
        Heap::GarbageCollectionPrologue((*this).this_, (*this).gc_reason, (*this).gc_callback_flags);
        {
            rt::local!(record_gc_phases_info, GCTracer_RecordGCPhasesInfo);
            GCTracer_RecordGCPhasesInfo::ctor(
                record_gc_phases_info,
                (*this).this_,
                (*this).collector,
                (*this).gc_reason,
            );
            let mut histogram_timer_scope =
                __Cr_optional_695cf::<TimedHistogramScope, __optional_move_base_TimedHistogramScope_0>::__Cr_new_5e35f(
                );
            let _histogram_timer_scope = rt::guard(&raw mut histogram_timer_scope);
            let mut histogram_timer_priority_scope = __Cr_optional_695cf::<
                OptionalTimedHistogramScope,
                __optional_move_base_OptionalTimedHistogramScope_0,
            >::__Cr_new_5e35f();
            let _histogram_timer_priority_scope = rt::guard(&raw mut histogram_timer_priority_scope);
            if !GCTracer_RecordGCPhasesInfo::type_timer(record_gc_phases_info).is_null() {
                __Cr_optional_695cf::<TimedHistogramScope, __optional_move_base_TimedHistogramScope_0>::emplace_605b(
                    &raw mut histogram_timer_scope,
                    &mut GCTracer_RecordGCPhasesInfo::type_timer(record_gc_phases_info),
                    &raw mut (*(*this).this_).isolate_,
                );
            }
            if !GCTracer_RecordGCPhasesInfo::type_priority_timer(record_gc_phases_info).is_null() {
                __Cr_optional_695cf::<OptionalTimedHistogramScope, __optional_move_base_OptionalTimedHistogramScope_0>::emplace_6c9e(&raw mut histogram_timer_priority_scope, &mut GCTracer_RecordGCPhasesInfo::type_priority_timer(record_gc_phases_info), &raw mut (*(*this).this_).isolate_, &mut optional_timed_histogram_scope_mode::TAKE_TIME);
            }
            Heap::PerformGarbageCollection(
                (*this).this_,
                (*this).collector,
                (*this).gc_reason,
                (*this).collector_reason,
            );
            // Clear flags describing the current GC now that the current GC is
            // complete. Do this before GarbageCollectionEpilogue() since that could
            // trigger another unforced GC.
            (*(*this).this_).is_current_gc_forced_ = false;
            (*(*this).this_).is_current_gc_for_heap_profiler_ = false;
            if (*this).collector == garbage_collector::MARK_COMPACTOR
                || (*this).collector == garbage_collector::SCAVENGER
            {
                GCTracer::RecordGCPhasesHistograms(
                    Heap::tracer((*this).this_),
                    GCTracer_RecordGCPhasesInfo::mode(record_gc_phases_info),
                );
            }
            if (*this).collector == garbage_collector::MARK_COMPACTOR
                || (*this).collector == garbage_collector::MINOR_MARK_SWEEPER
            {
                crate::src::heap::cppgc_js::cpp_heap::CppHeap::FinishAtomicSweepingIfRunning(
                    crate::src::heap::cppgc_js::cpp_heap::CppHeap::From(Heap::cpp_heap((*this).this_)),
                );
            }
        }
        Heap::GarbageCollectionEpilogue((*this).this_, (*this).collector);
        if (*this).collector == garbage_collector::MARK_COMPACTOR && (*v8_flags.p()).track_detached_contexts.to_bool() {
            Isolate::CheckDetachedContextsAfterGC(Heap::isolate((*this).this_));
        }
        if (*this).collector == garbage_collector::MARK_COMPACTOR {
            if !op_eq::<MemoryReducerBase, __Cr_default_delete_b7b17<MemoryReducerBase>>(
                (*(*this).this_).memory_reducer_,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                let this_1 = (*(*this).this_).memory_reducer_.op_arrow();
                ((**(this_1 as *const *const MemoryReducerBase_vtable)).NotifyMarkCompact)(
                    this_1,
                    committed_memory_before,
                );
            }
            if Heap::OldGenerationSizeOfObjects((*this).this_)
                < (*(*this).this_).initial_max_old_generation_size_threshold_
            {
                HeapLimits::MaybeResetMaximumSizes(Heap::limits((*this).this_), Heap::physical_memory((*this).this_));
            }
        }
        GCTracer::StopAtomicPause(Heap::tracer((*this).this_));
        GCTracer::StopObservablePause(Heap::tracer((*this).this_), (*this).collector, TimeTicks::Now());
        // Young generation cycles finish atomically. It is important that
        // StopObservablePause, and StopCycle are called in this
        // order; the latter may replace the current event with that of an
        // interrupted full cycle.
        if Heap::IsYoungGenerationCollector((*this).collector) {
            GCTracer::StopYoungCycleIfFinished(Heap::tracer((*this).this_));
        } else {
            GCTracer::StopFullCycleIfFinished(Heap::tracer((*this).this_));
        }
        Heap::RecomputeLimits((*this).this_, (*this).collector);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_CollectGarbage_Lambda_1604 {
    pub this_: *mut Heap,
    pub gc_callback_flags: GCCallbackFlags,
    pub gc_type: GCType,
}

impl Heap_CollectGarbage_Lambda_1604 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // Epilogue callbacks registered with Heap.
        Heap::CallGCEpilogueCallbacks(
            (*this).this_,
            (*this).gc_type,
            (*this).gc_callback_flags,
            GCTracer_Scope::HEAP_EXTERNAL_EPILOGUE,
        );
        GlobalHandles::PostGarbageCollectionProcessing(
            Isolate::global_handles(Heap::isolate((*this).this_)),
            (*this).gc_callback_flags,
        );
    }
}

impl Heap {
    pub unsafe fn ReachedHeapLimit(this: *mut Self) -> bool {
        !Self::CanExpandOldGeneration(this, 0)
            || ((*v8_flags.p()).enforce_global_heap_limit.to_bool()
                && Self::GlobalConsumedBytes(this) >= HeapLimits::max_global_memory_size(Self::limits(this)))
    }

    pub unsafe fn HasConsecutiveIneffectiveMarkCompact(this: *const Self) -> bool {
        __atomic_base_i32_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).consecutive_ineffective_mark_compacts_.base.base,
            memory_order_relaxed,
        ) > 0
    }

    pub unsafe fn CheckHeapLimitReached(this: *mut Self) {
        if Self::ReachedHeapLimit(this) {
            Self::InvokeNearHeapLimitCallback(this);
            if Self::ReachedHeapLimit(this) {
                if (*v8_flags.p()).heap_snapshot_on_oom.to_bool()
                    && !Isolate::has_active_deserializer(Self::isolate(this))
                {
                    HeapProfiler::WriteSnapshotToDiskAfterGC(
                        Self::heap_profiler(this),
                        HeapProfiler::GetDefaultHeapSnapshotOptionsForTestingUsage(),
                    );
                }
                Self::FatalProcessOutOfMemory(this, c"Reached heap limit".as_ptr());
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskOnContextDispose {
    pub base: CancelableTask,
    pub isolate_: *mut Isolate,
    pub stack_state_: EmbedderStackState,
    pub id_: usize,
    pub gc_count_: StrongAlias<GCEpochTag, u32>,
    pub creation_time_: TimeTicks,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskOnContextDispose_vtable {
    pub destroy: unsafe fn(*mut TaskOnContextDispose),
    pub delete: unsafe fn(*mut TaskOnContextDispose),
    pub Run: unsafe fn(*mut TaskOnContextDispose),
    pub RunInternal: unsafe fn(*mut TaskOnContextDispose),
}

pub static TaskOnContextDispose_VTABLE: rt::Const<(rt::VTable<TaskOnContextDispose_vtable>, rt::VTable<Task_vtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: TaskOnContextDispose_vtable {
                destroy: TaskOnContextDispose::dtor,
                delete: |p0| unsafe {
                    TaskOnContextDispose::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                Run: |p0| unsafe { CancelableTask::Run(p0 as *mut CancelableTask) },
                RunInternal: TaskOnContextDispose::RunInternal,
            },
        },
        rt::VTable {
            offset_to_top: -32,
            type_info: std::ptr::null(),
            slots: Task_vtable {
                destroy: |p0| unsafe {
                    TaskOnContextDispose::dtor((p0 as *mut u8).sub(32) as *mut TaskOnContextDispose)
                },
                delete: |p0| unsafe {
                    TaskOnContextDispose::dtor((p0 as *mut u8).sub(32) as *mut TaskOnContextDispose);
                    rt::operator_delete((p0 as *mut u8).sub(32) as *mut rt::c_void);
                },
                Run: |p0| unsafe { CancelableTask::Run((p0 as *mut u8).sub(32) as *mut CancelableTask) },
            },
        },
    ));

impl TaskOnContextDispose {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTask::dtor(this as *mut CancelableTask); }

    #[inline]
    pub unsafe fn TryPostJob(heap: *mut Heap, id: usize, gc_count: StrongAlias<GCEpochTag, u32>) {
        let mut task_runner = Heap::GetForegroundTaskRunner(heap, task_priority::kUserVisible);
        let _task_runner = rt::guard(&raw mut task_runner);
        let this_1 = task_runner.op_arrow() as *const TaskRunner;
        let non_nestable_tasks_enabled: bool =
            ((**(this_1 as *const *const TaskRunner_vtable)).NonNestableTasksEnabled)(this_1);
        let mut task = make_unique_TaskOnContextDispose_0(
            Heap::isolate(heap),
            if non_nestable_tasks_enabled {
                embedder_stack_state::kNoHeapPointers
            } else {
                embedder_stack_state::kMayContainHeapPointers
            },
            id,
            gc_count,
        );
        let _task = rt::guard(&raw mut task);
        if non_nestable_tasks_enabled {
            TaskRunner::PostNonNestableTask(
                task_runner.op_arrow(),
                __Cr_unique_ptr_Task_abff1::new_0152(&raw mut task),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_210a0.p() }),
            );
        } else {
            TaskRunner::PostTask(
                task_runner.op_arrow(),
                __Cr_unique_ptr_Task_abff1::new_0152(&raw mut task),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_30363.p() }),
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        stack_state: EmbedderStackState,
        id: usize,
        gc_count: StrongAlias<GCEpochTag, u32>,
    ) {
        CancelableTask::ctor(this as *mut CancelableTask, isolate);
        (*this).base.base_Cancelable.vptr = &raw const TaskOnContextDispose_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const TaskOnContextDispose_VTABLE.0.1.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).stack_state_ = stack_state;
        (*this).id_ = id;
        (*this).gc_count_ = gc_count;
        (*this).creation_time_ = TimeTicks::Now();
    }

    #[inline]
    pub unsafe fn RunInternal(this: *mut Self) {
        // If the GC epoch doesn't match anymore, a GC was already triggered since
        // NotifyContextDisposed(). In this case we just bail out.
        let is_same_epoch =
            base_op_eq_T_T_53011::<GCEpochTag>(Heap::gc_count(Isolate::heap((*this).isolate_)), (*this).gc_count_);
        if is_same_epoch {
            Self::TryRunMinorGC(this);
        } else if (*v8_flags.p()).trace_context_disposal.to_bool() {
            Isolate::PrintWithTimestamp(
                (*this).isolate_,
                c"[context-disposal task] epochs do not match, not starting any action.".as_ptr(),
                rt::va!(),
            );
        }
    }

    #[inline]
    pub unsafe fn TryRunMinorGC(this: *mut Self) {
        // We bail out for a young gen below 1MB to avoid executing GC
        // when the mutator is not actually active.
        // Use a small limit here to not postpone other work too much. We only
        // trigger the GC when the estimated GC time is below this limit.
        // Do not trigger Minor GC if marking is running. This would finalize it.
        if IncrementalMarking::IsMarking(Heap::incremental_marking(Isolate::heap((*this).isolate_))) {
            if (*v8_flags.p()).trace_context_disposal.to_bool() {
                Isolate::PrintWithTimestamp(
                    (*this).isolate_,
                    c"[context-disposal task] marking already running\n".as_ptr(),
                    rt::va!(),
                );
            }
            return;
        }
        let heap = Isolate::heap((*this).isolate_);
        let young_gen_gc_speed =
            GCTracer::YoungGenerationSpeedInBytesPerMillisecond(Heap::tracer(heap), kUpToAndIncludingAtomicPause);
        if !young_gen_gc_speed.__Cr_to_bool_const_b2e93() {
            return;
        }
        let young_gen_bytes = Heap::YoungGenerationSizeOfObjects(heap);
        let young_gen_estimate = TimeDelta::FromMillisecondsD(
            young_gen_bytes as f64
                / *__Cr_optional_15d95::<f64>::__Cr_op_deref_const_d5249(&raw const young_gen_gc_speed),
        );
        let run_young_gen_gc = __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            young_gen_estimate.op_cmp(TaskOnContextDispose_TryRunMinorGC_kIdleLimit),
            _CmpUnspecifiedParam { _empty: 0 },
        ) && young_gen_bytes > TaskOnContextDispose_TryRunMinorGC_kMinYounGenSize;
        if (*v8_flags.p()).trace_context_disposal.to_bool() {
            Isolate::PrintWithTimestamp((*this).isolate_, c"[context-disposal task] young generation size: %zuKB (min: %zuKB), GC speed: %fKB/ms, estimated time: %fms%s\n".as_ptr(), rt::va!(young_gen_bytes / KB as usize, (1 * MB) as usize / KB as usize, *__Cr_optional_15d95::<f64>::__Cr_op_deref_const_d5249(&raw const young_gen_gc_speed) / KB as f64, TimeDelta::InMillisecondsF(&raw const young_gen_estimate), if run_young_gen_gc { c", performing young gen GC".as_ptr() } else { c", not starting young gen GC".as_ptr() }));
        }
        if run_young_gen_gc {
            rt::local!(scope, EmbedderStackStateScope);
            EmbedderStackStateScope::ctor(
                scope,
                heap,
                embedder_stack_state_origin::kImplicitThroughTask,
                (*this).stack_state_,
            );
            let _scope = rt::guard(scope);
            Heap::CollectGarbage(
                heap,
                NEW_SPACE,
                garbage_collection_reason::kIdleContextDisposal,
                kNoGCCallbackFlags,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
                StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(true),
            );
        }
    }
}

/// We bail out for a young gen below 1MB to avoid executing GC
/// when the mutator is not actually active.
pub const TaskOnContextDispose_TryRunMinorGC_kMinYounGenSize: usize = (1 * MB) as usize;

/// Use a small limit here to not postpone other work too much. We only
/// trigger the GC when the estimated GC time is below this limit.
pub const TaskOnContextDispose_TryRunMinorGC_kIdleLimit: TimeDelta = TimeDelta { delta_: 5000 };

impl Heap {
    pub unsafe fn NotifyContextDisposed(this: *mut Self, has_dependent_context: bool) -> i32 {
        // The survival rate of the disposed context is not indicative of the
        // survival rate of the next one.
        (*this).high_young_generation_survival_rate_ = false;
        if !has_dependent_context {
            GCTracer::ResetSurvivalEvents(Self::tracer(this));
            if !(*this).initial_size_overwritten_ {
                HeapLimits::ResetAllocationLimit(Self::limits(this));
            }
            if (*this).memory_reducer_.to_bool() {
                let this_1 = (*this).memory_reducer_.op_arrow();
                ((**(this_1 as *const *const MemoryReducerBase_vtable)).NotifyPossibleGarbage)(this_1);
            }
        } else if (*v8_flags.p()).idle_gc_on_context_disposal.to_bool() && !FlagValues::single_generation.to_bool() {
            let id = (*this).notify_context_disposed_counter_;
            (*this).notify_context_disposed_counter_ = id.wrapping_add(1);
            TaskOnContextDispose::TryPostJob(this, id, Self::gc_count(this));
        }
        if !Isolate::context(Self::isolate(this)).base.is_null() {
            Self::RemoveDirtyFinalizationRegistriesOnContext(this, Isolate::raw_native_context(Self::isolate(this)));
            Context::set_retained_maps(
                Isolate::raw_native_context(Self::isolate(this)).op_arrow() as *mut Context,
                Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new(this).empty_weak_array_list().base.base.base),
            );
        }
        (*this).contexts_disposed_ = (*this).contexts_disposed_.wrapping_add(1);
        (*this).contexts_disposed_
    }

    pub unsafe fn StartIncrementalMarking(
        this: *mut Self,
        gc_flags: Flags<u8, u8>,
        gc_reason: GarbageCollectionReason,
        gc_callback_flags: GCCallbackFlags,
        collector: GarbageCollector,
        reason: *const i8,
    ) {
        if (*this).gc_callbacks_depth_ > 0 {
            // Do not start incremental marking while invoking GC callbacks.
            // Heap::CollectGarbage already decided which GC is going to be
            // invoked. In case it chose a young-gen GC, starting an incremental
            // full GC during callbacks would break the separate GC phases
            // guarantee.
            return;
        }
        // Completing sweeping below may trigger embedder CppHeap object finalizers
        // (C++ destructors, via FinishSweepingIfRunning / FinishSweepingIfOutOfWork),
        // and incremental_marking()->Start() triggers embedder GC prologue and
        // epilogue callbacks.
        rt::local!(no_js, DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(no_js, Self::isolate(this));
        let _no_js = rt::guard(no_js);
        rt::local!(no_js_object_modification, DisallowJSObjectModification);
        DisallowJSObjectModification::ctor_Isolate_ptr(no_js_object_modification, Self::isolate(this));
        let _no_js_object_modification = rt::guard(no_js_object_modification);
        if Self::IsYoungGenerationCollector(collector) {
            Self::CompleteSweepingYoung(this, complete_sweeping_reason::kStartMinorMarking);
        } else {
            // Sweeping needs to be completed such that markbits are all cleared before
            // starting marking again.
            Self::CompleteSweepingFull(this, complete_sweeping_reason::kStartMajorMarking);
        }
        let mut safepoint_scope =
            __Cr_optional_695cf::<SafepointScope, __optional_move_base_SafepointScope_0>::__Cr_new_5e35f();
        let _safepoint_scope = rt::guard(&raw mut safepoint_scope);
        __Cr_optional_695cf::<SafepointScope, __optional_move_base_SafepointScope_0>::emplace_Isolate_ptr_c898(
            &raw mut safepoint_scope,
            &mut Self::isolate(this),
            kGlobalSafepointForSharedSpaceIsolate_.p(),
        );
        rt::local!(paused_clients, __Cr_vector_Isolate_ptr_e5309);
        Self::PauseConcurrentThreadsInClients(paused_clients, this, collector);
        let _paused_clients = rt::guard(paused_clients);
        // Now that sweeping is completed, we can start the next full GC cycle.
        GCTracer::StartCycle(
            Self::tracer(this),
            collector,
            gc_reason,
            std::ptr::null::<i8>(),
            gc_tracer_marking_type::kIncremental,
        );
        (*this).current_gc_flags_ = gc_flags;
        (*this).current_gc_callback_flags_ = gc_callback_flags;
        IncrementalMarking::Start(Self::incremental_marking(this), collector, gc_reason, reason);
        if collector == garbage_collector::MARK_COMPACTOR {
            // During loading we might overshoot the limit by a large amount. Ensure
            // allocation limits are at least at or above current sizes to not finalize
            // incremental marking prematurely.
            Self::EnsureMinimumRemainingAllocationLimit(this, 0);
        }
        if Isolate::is_shared_space_isolate(Self::isolate(this)) {
            for client in rt::values(
                __Cr_vector_Isolate_ptr_e5309::begin(paused_clients).__i_,
                __Cr_vector_Isolate_ptr_e5309::end(paused_clients).__i_,
            ) {
                ConcurrentMarking::Resume(Self::concurrent_marking(Isolate::heap(client)));
            }
        }
    }

    pub unsafe fn CompleteArrayBufferSweeping(this: *mut Self) {
        if ArrayBufferSweeper::sweeping_in_progress(Self::array_buffer_sweeper(this)) {
            let mut scope_id: GCTracer_Scope_ScopeId = 0;
            match GCTracer::GetCurrentCollector(Self::tracer(this)) {
                garbage_collector::MINOR_MARK_SWEEPER => {
                    scope_id = GCTracer_Scope::MINOR_MS_COMPLETE_SWEEP_ARRAY_BUFFERS;
                }
                garbage_collector::SCAVENGER => {
                    scope_id = GCTracer_Scope::SCAVENGER_COMPLETE_SWEEP_ARRAY_BUFFERS;
                }
                garbage_collector::MARK_COMPACTOR => {
                    scope_id = GCTracer_Scope::MC_COMPLETE_SWEEP_ARRAY_BUFFERS;
                }
                _ => {}
            }
            let _gc_tracer_scope4 = rt::scoped(GCTracer_Scope::new(Self::tracer(this), scope_id, thread_kind::kMain));
            ArrayBufferSweeper::EnsureFinished(Self::array_buffer_sweeper(this));
        }
    }

    pub unsafe fn CompleteSweepingFull(this: *mut Self, reason: CompleteSweepingReason) {
        Self::EnsureSweepingCompleted(this, heap_sweeping_forced_finalization_mode::kUnifiedHeap, reason);
    }

    pub unsafe fn StartIncrementalMarkingOnInterrupt(this: *mut Self) {
        Self::StartIncrementalMarkingIfAllocationLimitIsReached(
            this,
            Self::main_thread_local_heap(this),
            Self::GCFlagsForIncrementalMarking(this),
            kGCCallbackScheduleIdleGarbageCollection,
        );
    }

    pub unsafe fn StartIncrementalMarkingIfAllocationLimitIsReached(
        this: *mut Self,
        local_heap: *mut LocalHeap,
        gc_flags: Flags<u8, u8>,
        gc_callback_flags: GCCallbackFlags,
    ) {
        if IncrementalMarking::IsStopped(Self::incremental_marking(this))
            && IncrementalMarking::CanAndShouldBeStarted(Self::incremental_marking(this))
        {
            let mut parts = Self::IncrementalMarkingLimitReached(this);
            let limit = __Cr_get_T_610_8d36b::<Heap_IncrementalMarkingLimit, *const i8>(&raw mut parts);
            let reason = __Cr_get_T_610_04e97::<Heap_IncrementalMarkingLimit, *const i8>(&raw mut parts);
            match *limit {
                heap_incremental_marking_limit::kHardLimit => {
                    if LocalHeap::is_main_thread_for(local_heap, this) {
                        Self::StartIncrementalMarking(
                            this,
                            gc_flags,
                            if Self::OldGenerationSpaceAvailable(this) <= Self::NewSpaceTargetCapacity(this) {
                                garbage_collection_reason::kAllocationLimit
                            } else {
                                garbage_collection_reason::kGlobalAllocationLimit
                            },
                            gc_callback_flags,
                            garbage_collector::MARK_COMPACTOR,
                            *reason,
                        );
                    } else {
                        let _access = rt::scoped(ExecutionAccess::new(Self::isolate(this)));
                        StackGuard::RequestStartIncrementalMarking(Isolate::stack_guard(Self::isolate(this)));
                        let job = IncrementalMarking::incremental_marking_job(Self::incremental_marking(this));
                        if !job.is_null() {
                            IncrementalMarkingJob::ScheduleTask(job);
                        }
                    }
                }
                heap_incremental_marking_limit::kSoftLimit => {
                    let job = IncrementalMarking::incremental_marking_job(Self::incremental_marking(this));
                    if !job.is_null() {
                        IncrementalMarkingJob::ScheduleTask(job);
                    }
                }
                heap_incremental_marking_limit::kFallbackForEmbedderLimit => {
                    // This is a fallback case where no appropriate limits have been
                    // configured yet.
                    if LocalHeap::is_main_thread_for(local_heap, this) && !Self::memory_reducer(this).is_null() {
                        let this_1 = Self::memory_reducer(this);
                        ((**(this_1 as *const *const MemoryReducerBase_vtable)).NotifyPossibleGarbage)(this_1);
                    }
                }
                heap_incremental_marking_limit::kNoLimit => {}
                _ => {}
            }
        }
    }
}

pub unsafe fn CopyOrMoveRangeImpl_b21f(
    heap: *mut Heap,
    dst_object: Tagged_HeapObject,
    dst_slot: CompressedMaybeObjectSlot,
    src_slot: CompressedMaybeObjectSlot,
    len: i32,
    mode: WriteBarrierMode,
    atomic_op: Heap_MoveRange_Lambda_2032<CompressedMaybeObjectSlot>,
    non_atomic_op: Heap_MoveRange_Lambda_2058<CompressedMaybeObjectSlot>,
) {
    let dst_chunk = MemoryChunk::FromHeapObject_HeapObject(dst_object);
    // Young generation object with marking being off, we can use plain memcopy
    // without write barriers.
    if !MemoryChunk::PointersFromHereAreInteresting(dst_chunk) {
        Heap_MoveRange_Lambda_2058::<CompressedMaybeObjectSlot>::call_CompressedMaybeObjectSlot(
            &raw const non_atomic_op,
            dst_slot,
            src_slot,
            len as u32,
        );
        return;
    }
    let dst_end = dst_slot.base.internal_op_add_u32_const_28566(len as u32);
    // Falling through here means either old generation object or marking being
    // on.
    // Ensure that checking IsMarking() flag on the page is enough.
    if (*v8_flags.p()).concurrent_marking.to_bool() && MemoryChunk::IsMarking(dst_chunk) {
        Heap_MoveRange_Lambda_2032::<CompressedMaybeObjectSlot>::call_CompressedMaybeObjectSlot(
            &raw const atomic_op,
            dst_slot,
            dst_end,
            src_slot,
            len as u32,
        );
    } else if (*v8_flags.p()).minor_ms.to_bool() && Sweeper::IsIteratingPromotedPages(Heap::sweeper(heap)) {
        Heap_MoveRange_Lambda_2032::<CompressedMaybeObjectSlot>::call_CompressedMaybeObjectSlot(
            &raw const atomic_op,
            dst_slot,
            dst_end,
            src_slot,
            len as u32,
        );
    } else {
        Heap_MoveRange_Lambda_2058::<CompressedMaybeObjectSlot>::call_CompressedMaybeObjectSlot(
            &raw const non_atomic_op,
            dst_slot,
            src_slot,
            len as u32,
        );
    }
    if mode == SKIP_WRITE_BARRIER {
        return;
    }
    WriteBarrier::ForRange_CompressedMaybeObjectSlot(heap, dst_object, dst_slot, dst_end);
}

pub unsafe fn CopyOrMoveRangeImpl_195f(
    heap: *mut Heap,
    dst_object: Tagged_HeapObject,
    dst_slot: CompressedMaybeObjectSlot,
    src_slot: CompressedMaybeObjectSlot,
    len: i32,
    mode: WriteBarrierMode,
    atomic_op: Heap_CopyRange_Lambda_2080<CompressedMaybeObjectSlot>,
    non_atomic_op: Heap_CopyRange_Lambda_2091<CompressedMaybeObjectSlot>,
) {
    let dst_chunk = MemoryChunk::FromHeapObject_HeapObject(dst_object);
    // Young generation object with marking being off, we can use plain memcopy
    // without write barriers.
    if !MemoryChunk::PointersFromHereAreInteresting(dst_chunk) {
        Heap_CopyRange_Lambda_2091::<CompressedMaybeObjectSlot>::call_CompressedMaybeObjectSlot(
            &raw const non_atomic_op,
            dst_slot,
            src_slot,
            len as u32,
        );
        return;
    }
    let dst_end = dst_slot.base.internal_op_add_u32_const_28566(len as u32);
    // Falling through here means either old generation object or marking being
    // on.
    // Ensure that checking IsMarking() flag on the page is enough.
    if (*v8_flags.p()).concurrent_marking.to_bool() && MemoryChunk::IsMarking(dst_chunk) {
        Heap_CopyRange_Lambda_2080::<CompressedMaybeObjectSlot>::call_CompressedMaybeObjectSlot(
            &raw const atomic_op,
            dst_slot,
            dst_end,
            src_slot,
            len,
        );
    } else if (*v8_flags.p()).minor_ms.to_bool() && Sweeper::IsIteratingPromotedPages(Heap::sweeper(heap)) {
        Heap_CopyRange_Lambda_2080::<CompressedMaybeObjectSlot>::call_CompressedMaybeObjectSlot(
            &raw const atomic_op,
            dst_slot,
            dst_end,
            src_slot,
            len,
        );
    } else {
        Heap_CopyRange_Lambda_2091::<CompressedMaybeObjectSlot>::call_CompressedMaybeObjectSlot(
            &raw const non_atomic_op,
            dst_slot,
            src_slot,
            len as u32,
        );
    }
    if mode == SKIP_WRITE_BARRIER {
        return;
    }
    WriteBarrier::ForRange_CompressedMaybeObjectSlot(heap, dst_object, dst_slot, dst_end);
}

pub unsafe fn CopyOrMoveRangeImpl_4ff4(
    heap: *mut Heap,
    dst_object: Tagged_HeapObject,
    dst_slot: CompressedObjectSlot,
    src_slot: CompressedObjectSlot,
    len: i32,
    mode: WriteBarrierMode,
    atomic_op: Heap_MoveRange_Lambda_2032<CompressedObjectSlot>,
    non_atomic_op: Heap_MoveRange_Lambda_2058<CompressedObjectSlot>,
) {
    let dst_chunk = MemoryChunk::FromHeapObject_HeapObject(dst_object);
    // Young generation object with marking being off, we can use plain memcopy
    // without write barriers.
    if !MemoryChunk::PointersFromHereAreInteresting(dst_chunk) {
        Heap_MoveRange_Lambda_2058::<CompressedObjectSlot>::call(
            &raw const non_atomic_op,
            dst_slot,
            src_slot,
            len as u32,
        );
        return;
    }
    let dst_end = dst_slot.base.internal_op_add_u32_const_c2153(len as u32);
    // Falling through here means either old generation object or marking being
    // on.
    // Ensure that checking IsMarking() flag on the page is enough.
    if (*v8_flags.p()).concurrent_marking.to_bool() && MemoryChunk::IsMarking(dst_chunk) {
        Heap_MoveRange_Lambda_2032::<CompressedObjectSlot>::call(
            &raw const atomic_op,
            dst_slot,
            dst_end,
            src_slot,
            len as u32,
        );
    } else if (*v8_flags.p()).minor_ms.to_bool() && Sweeper::IsIteratingPromotedPages(Heap::sweeper(heap)) {
        Heap_MoveRange_Lambda_2032::<CompressedObjectSlot>::call(
            &raw const atomic_op,
            dst_slot,
            dst_end,
            src_slot,
            len as u32,
        );
    } else {
        Heap_MoveRange_Lambda_2058::<CompressedObjectSlot>::call(
            &raw const non_atomic_op,
            dst_slot,
            src_slot,
            len as u32,
        );
    }
    if mode == SKIP_WRITE_BARRIER {
        return;
    }
    WriteBarrier::ForRange_CompressedObjectSlot(heap, dst_object, dst_slot, dst_end);
}

pub unsafe fn CopyOrMoveRangeImpl_45f0(
    heap: *mut Heap,
    dst_object: Tagged_HeapObject,
    dst_slot: CompressedObjectSlot,
    src_slot: CompressedObjectSlot,
    len: i32,
    mode: WriteBarrierMode,
    atomic_op: Heap_CopyRange_Lambda_2080<CompressedObjectSlot>,
    non_atomic_op: Heap_CopyRange_Lambda_2091<CompressedObjectSlot>,
) {
    let dst_chunk = MemoryChunk::FromHeapObject_HeapObject(dst_object);
    // Young generation object with marking being off, we can use plain memcopy
    // without write barriers.
    if !MemoryChunk::PointersFromHereAreInteresting(dst_chunk) {
        Heap_CopyRange_Lambda_2091::<CompressedObjectSlot>::call(
            &raw const non_atomic_op,
            dst_slot,
            src_slot,
            len as u32,
        );
        return;
    }
    let dst_end = dst_slot.base.internal_op_add_u32_const_c2153(len as u32);
    // Falling through here means either old generation object or marking being
    // on.
    // Ensure that checking IsMarking() flag on the page is enough.
    if (*v8_flags.p()).concurrent_marking.to_bool() && MemoryChunk::IsMarking(dst_chunk) {
        Heap_CopyRange_Lambda_2080::<CompressedObjectSlot>::call(
            &raw const atomic_op,
            dst_slot,
            dst_end,
            src_slot,
            len,
        );
    } else if (*v8_flags.p()).minor_ms.to_bool() && Sweeper::IsIteratingPromotedPages(Heap::sweeper(heap)) {
        Heap_CopyRange_Lambda_2080::<CompressedObjectSlot>::call(
            &raw const atomic_op,
            dst_slot,
            dst_end,
            src_slot,
            len,
        );
    } else {
        Heap_CopyRange_Lambda_2091::<CompressedObjectSlot>::call(
            &raw const non_atomic_op,
            dst_slot,
            src_slot,
            len as u32,
        );
    }
    if mode == SKIP_WRITE_BARRIER {
        return;
    }
    WriteBarrier::ForRange_CompressedObjectSlot(heap, dst_object, dst_slot, dst_end);
}

impl Heap {
    /// Move `len` tagged elements from `src_slot` to `dst_slot` of `dst_object`.
    /// The source and destination memory ranges can overlap.
    pub unsafe fn MoveRange_CompressedMaybeObjectSlot(
        this: *mut Self,
        dst_object: Tagged_HeapObject,
        dst_slot: CompressedMaybeObjectSlot,
        src_slot: CompressedMaybeObjectSlot,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        // Ensure no range overflow.
        let atomic_callback =
            Heap_MoveRange_Lambda_2032::<CompressedMaybeObjectSlot> { _empty: 0, _of: std::marker::PhantomData };
        let non_atomic_callback =
            Heap_MoveRange_Lambda_2058::<CompressedMaybeObjectSlot> { _empty: 0, _of: std::marker::PhantomData };
        CopyOrMoveRangeImpl_b21f(
            this,
            dst_object,
            dst_slot,
            src_slot,
            len as i32,
            mode,
            atomic_callback,
            non_atomic_callback,
        );
    }

    pub unsafe fn MoveRange_CompressedObjectSlot(
        this: *mut Self,
        dst_object: Tagged_HeapObject,
        dst_slot: CompressedObjectSlot,
        src_slot: CompressedObjectSlot,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        // Ensure no range overflow.
        let atomic_callback =
            Heap_MoveRange_Lambda_2032::<CompressedObjectSlot> { _empty: 0, _of: std::marker::PhantomData };
        let non_atomic_callback =
            Heap_MoveRange_Lambda_2058::<CompressedObjectSlot> { _empty: 0, _of: std::marker::PhantomData };
        CopyOrMoveRangeImpl_4ff4(
            this,
            dst_object,
            dst_slot,
            src_slot,
            len as i32,
            mode,
            atomic_callback,
            non_atomic_callback,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_MoveRange_Lambda_2032<TSlot> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TSlot>,
}

impl Heap_MoveRange_Lambda_2032<CompressedMaybeObjectSlot> {
    #[inline]
    pub unsafe fn call_CompressedMaybeObjectSlot(
        this: *const Self,
        dst_slot: CompressedMaybeObjectSlot,
        dst_end: CompressedMaybeObjectSlot,
        src_slot: CompressedMaybeObjectSlot,
        len: u32,
    ) {
        if dst_slot.base.op_lt(src_slot.base) {
            // Copy tagged values forward using relaxed load/stores that do not
            // involve value decompression.
            let atomic_dst_end = AtomicSlot::new_CompressedMaybeObjectSlot(dst_end);
            let mut dst = AtomicSlot::new_CompressedMaybeObjectSlot(dst_slot);
            let mut src = AtomicSlot::new_CompressedMaybeObjectSlot(src_slot);
            while dst.base.op_lt(atomic_dst_end.base) {
                AtomicSlot_Reference::op_assign_Reference_ref(&mut dst.op_deref(), src.op_deref());
                SlotBase_AtomicSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(&raw mut dst.base);
                SlotBase_AtomicSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(&raw mut src.base);
            }
        } else {
            // Copy tagged values backwards using relaxed load/stores that do not
            // involve value decompression.
            let atomic_dst_begin = AtomicSlot::new_CompressedMaybeObjectSlot(dst_slot);
            let mut dst = AtomicSlot::new_CompressedMaybeObjectSlot(
                SlotBase_CompressedMaybeObjectSlot_u32_4::internal_op_sub_u32_408ca(
                    &mut dst_slot.base.internal_op_add_u32_const_28566(len) as *mut CompressedMaybeObjectSlot
                        as *mut SlotBase_CompressedMaybeObjectSlot_u32_4,
                    1,
                ),
            );
            let mut src = AtomicSlot::new_CompressedMaybeObjectSlot(
                SlotBase_CompressedMaybeObjectSlot_u32_4::internal_op_sub_u32_408ca(
                    &mut src_slot.base.internal_op_add_u32_const_28566(len) as *mut CompressedMaybeObjectSlot
                        as *mut SlotBase_CompressedMaybeObjectSlot_u32_4,
                    1,
                ),
            );
            while dst.base.op_ge(atomic_dst_begin.base) {
                AtomicSlot_Reference::op_assign_Reference_ref(&mut dst.op_deref(), src.op_deref());
                SlotBase_AtomicSlot_u32_4::op_dec::<{ internal_kSlotDataSize_4d82c }>(&raw mut dst.base);
                SlotBase_AtomicSlot_u32_4::op_dec::<{ internal_kSlotDataSize_4d82c }>(&raw mut src.base);
            }
        }
    }
}

impl Heap_MoveRange_Lambda_2032<CompressedObjectSlot> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        dst_slot: CompressedObjectSlot,
        dst_end: CompressedObjectSlot,
        src_slot: CompressedObjectSlot,
        len: u32,
    ) {
        if dst_slot.base.op_lt(src_slot.base) {
            // Copy tagged values forward using relaxed load/stores that do not
            // involve value decompression.
            let atomic_dst_end = AtomicSlot::new_CompressedObjectSlot(dst_end);
            let mut dst = AtomicSlot::new_CompressedObjectSlot(dst_slot);
            let mut src = AtomicSlot::new_CompressedObjectSlot(src_slot);
            while dst.base.op_lt(atomic_dst_end.base) {
                AtomicSlot_Reference::op_assign_Reference_ref(&mut dst.op_deref(), src.op_deref());
                SlotBase_AtomicSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(&raw mut dst.base);
                SlotBase_AtomicSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(&raw mut src.base);
            }
        } else {
            // Copy tagged values backwards using relaxed load/stores that do not
            // involve value decompression.
            let atomic_dst_begin = AtomicSlot::new_CompressedObjectSlot(dst_slot);
            let mut dst =
                AtomicSlot::new_CompressedObjectSlot(SlotBase_CompressedObjectSlot_u32_4::internal_op_sub_u32_aabba(
                    &mut dst_slot.base.internal_op_add_u32_const_c2153(len) as *mut CompressedObjectSlot
                        as *mut SlotBase_CompressedObjectSlot_u32_4,
                    1,
                ));
            let mut src =
                AtomicSlot::new_CompressedObjectSlot(SlotBase_CompressedObjectSlot_u32_4::internal_op_sub_u32_aabba(
                    &mut src_slot.base.internal_op_add_u32_const_c2153(len) as *mut CompressedObjectSlot
                        as *mut SlotBase_CompressedObjectSlot_u32_4,
                    1,
                ));
            while dst.base.op_ge(atomic_dst_begin.base) {
                AtomicSlot_Reference::op_assign_Reference_ref(&mut dst.op_deref(), src.op_deref());
                SlotBase_AtomicSlot_u32_4::op_dec::<{ internal_kSlotDataSize_4d82c }>(&raw mut dst.base);
                SlotBase_AtomicSlot_u32_4::op_dec::<{ internal_kSlotDataSize_4d82c }>(&raw mut src.base);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_MoveRange_Lambda_2058<TSlot> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TSlot>,
}

impl Heap_MoveRange_Lambda_2058<CompressedMaybeObjectSlot> {
    #[inline]
    pub unsafe fn call_CompressedMaybeObjectSlot(
        this: *const Self,
        dst_slot: CompressedMaybeObjectSlot,
        src_slot: CompressedMaybeObjectSlot,
        len: u32,
    ) {
        MemMove(dst_slot.base.ToVoidPtr(), src_slot.base.ToVoidPtr(), len.wrapping_mul(kTaggedSize as u32) as usize);
    }
}

impl Heap_MoveRange_Lambda_2058<CompressedObjectSlot> {
    #[inline]
    pub unsafe fn call(this: *const Self, dst_slot: CompressedObjectSlot, src_slot: CompressedObjectSlot, len: u32) {
        MemMove(dst_slot.base.ToVoidPtr(), src_slot.base.ToVoidPtr(), len.wrapping_mul(kTaggedSize as u32) as usize);
    }
}

impl Heap {
    /// Copy `len` tagged elements from `src_slot` to `dst_slot` of `dst_object`.
    /// The source and destination memory ranges must not overlap.
    pub unsafe fn CopyRange_CompressedMaybeObjectSlot(
        this: *mut Self,
        dst_object: Tagged_HeapObject,
        dst_slot: CompressedMaybeObjectSlot,
        src_slot: CompressedMaybeObjectSlot,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        // Ensure ranges do not overlap.
        let atomic_callback =
            Heap_CopyRange_Lambda_2080::<CompressedMaybeObjectSlot> { _empty: 0, _of: std::marker::PhantomData };
        let non_atomic_callback =
            Heap_CopyRange_Lambda_2091::<CompressedMaybeObjectSlot> { _empty: 0, _of: std::marker::PhantomData };
        CopyOrMoveRangeImpl_195f(
            this,
            dst_object,
            dst_slot,
            src_slot,
            len as i32,
            mode,
            atomic_callback,
            non_atomic_callback,
        );
    }

    pub unsafe fn CopyRange_CompressedObjectSlot(
        this: *mut Self,
        dst_object: Tagged_HeapObject,
        dst_slot: CompressedObjectSlot,
        src_slot: CompressedObjectSlot,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        // Ensure ranges do not overlap.
        let atomic_callback =
            Heap_CopyRange_Lambda_2080::<CompressedObjectSlot> { _empty: 0, _of: std::marker::PhantomData };
        let non_atomic_callback =
            Heap_CopyRange_Lambda_2091::<CompressedObjectSlot> { _empty: 0, _of: std::marker::PhantomData };
        CopyOrMoveRangeImpl_45f0(
            this,
            dst_object,
            dst_slot,
            src_slot,
            len as i32,
            mode,
            atomic_callback,
            non_atomic_callback,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_CopyRange_Lambda_2080<TSlot> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TSlot>,
}

impl Heap_CopyRange_Lambda_2080<CompressedMaybeObjectSlot> {
    #[inline]
    pub unsafe fn call_CompressedMaybeObjectSlot(
        this: *const Self,
        dst_slot: CompressedMaybeObjectSlot,
        dst_end: CompressedMaybeObjectSlot,
        src_slot: CompressedMaybeObjectSlot,
        len: i32,
    ) {
        let atomic_dst_end = AtomicSlot::new_CompressedMaybeObjectSlot(dst_end);
        let mut dst = AtomicSlot::new_CompressedMaybeObjectSlot(dst_slot);
        let mut src = AtomicSlot::new_CompressedMaybeObjectSlot(src_slot);
        while dst.base.op_lt(atomic_dst_end.base) {
            AtomicSlot_Reference::op_assign_Reference_ref(&mut dst.op_deref(), src.op_deref());
            SlotBase_AtomicSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(&raw mut dst.base);
            SlotBase_AtomicSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(&raw mut src.base);
        }
    }
}

impl Heap_CopyRange_Lambda_2080<CompressedObjectSlot> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        dst_slot: CompressedObjectSlot,
        dst_end: CompressedObjectSlot,
        src_slot: CompressedObjectSlot,
        len: i32,
    ) {
        let atomic_dst_end = AtomicSlot::new_CompressedObjectSlot(dst_end);
        let mut dst = AtomicSlot::new_CompressedObjectSlot(dst_slot);
        let mut src = AtomicSlot::new_CompressedObjectSlot(src_slot);
        while dst.base.op_lt(atomic_dst_end.base) {
            AtomicSlot_Reference::op_assign_Reference_ref(&mut dst.op_deref(), src.op_deref());
            SlotBase_AtomicSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(&raw mut dst.base);
            SlotBase_AtomicSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(&raw mut src.base);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_CopyRange_Lambda_2091<TSlot> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TSlot>,
}

impl Heap_CopyRange_Lambda_2091<CompressedMaybeObjectSlot> {
    #[inline]
    pub unsafe fn call_CompressedMaybeObjectSlot(
        this: *const Self,
        dst_slot: CompressedMaybeObjectSlot,
        src_slot: CompressedMaybeObjectSlot,
        len: u32,
    ) {
        MemCopy(dst_slot.base.ToVoidPtr(), src_slot.base.ToVoidPtr(), len.wrapping_mul(kTaggedSize as u32) as usize);
    }
}

impl Heap_CopyRange_Lambda_2091<CompressedObjectSlot> {
    #[inline]
    pub unsafe fn call(this: *const Self, dst_slot: CompressedObjectSlot, src_slot: CompressedObjectSlot, len: u32) {
        MemCopy(dst_slot.base.ToVoidPtr(), src_slot.base.ToVoidPtr(), len.wrapping_mul(kTaggedSize as u32) as usize);
    }
}

impl Heap {
    pub unsafe fn CollectionRequested(this: *mut Self) -> bool {
        CollectionBarrier::RequestedGC((*this).collection_barrier_.op_arrow())
            .base
            .base
            .base
            .base
            .base
            .__Cr_has_value_const_bef97()
    }

    pub unsafe fn RestoreHeapLimit(this: *mut Self, heap_limit: usize) {
        // Do not set the limit lower than the live size + some slack.
        let min_limit = Self::SizeOfObjects(this).wrapping_add(Self::SizeOfObjects(this) / 4);
        HeapLimits::SetMaximumSizes(
            Self::limits(this),
            HeapLimits::max_old_generation_size(Self::limits(this)).min(heap_limit.max(min_limit)),
            Self::physical_memory(this),
        );
    }

    pub unsafe fn CollectGarbageWithRetry(
        this: *mut Self,
        local_heap: *mut LocalHeap,
        space: AllocationSpace,
        gc_reason: GarbageCollectionReason,
    ) {
        let allocation_type: AllocationType = match space {
            SHARED_SPACE => allocation_type::kSharedOld,
            NEW_SPACE => allocation_type::kYoung,
            _ => allocation_type::kOld,
        };
        __ignore_type::op_assign::<bool>(
            ignore_.p(),
            &HeapAllocator::RetryCustomAllocate(
                LocalHeap::allocator(local_heap),
                FunctionRef::<unsafe fn(usize) -> bool>::base_new_Lambda_Lambda_ref_102_596f2(
                    &Heap_CollectGarbageWithRetry_Lambda { _empty: 0 },
                ),
                allocation_type,
                gc_reason,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_CollectGarbageWithRetry_Lambda {
    pub _empty: u8,
}

impl Heap_CollectGarbageWithRetry_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        // RetryCustomAllocate() already checks heap limits before calling
        // the allocate function.
        true
    }
}

impl Heap {
    /// Performs GC after background allocation failure.
    pub unsafe fn PerformRequestedGC(this: *mut Self, local_heap: *mut LocalHeap) {
        rt::check!(LocalHeap::is_main_thread(local_heap), V8_Fatal, c"local_heap->is_main_thread()");
        let mut requested_gc = CollectionBarrier::RequestedGC((*this).collection_barrier_.op_arrow());
        if !requested_gc.__Cr_to_bool_const_b2e93() {
            return;
        }
        if *__Cr_optional_15d95::<u8>::__Cr_op_deref_67575(&raw mut requested_gc) == requested_gc_kind::kMajor {
            Self::CollectAllGarbage(
                this,
                (*this).current_gc_flags_,
                garbage_collection_reason::kBackgroundAllocationFailure,
                kNoGCCallbackFlags,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
            );
        } else {
            Self::CollectAllAvailableGarbage(this, garbage_collection_reason::kLastResort);
        }
    }

    pub unsafe fn UpdateSurvivalStatistics(this: *mut Self, start_new_space_size: i32) {
        if start_new_space_size == 0 {
            return;
        }
        (*this).promotion_ratio_ = (*this).promoted_objects_size_ as f64 / start_new_space_size as f64 * 1e02;
        if (*this).previous_new_space_surviving_object_size_ > 0 {
            (*this).promotion_rate_ =
                (*this).promoted_objects_size_ as f64 / (*this).previous_new_space_surviving_object_size_ as f64 * 1e02;
        } else {
            (*this).promotion_rate_ = 0.0;
        }
        (*this).new_space_surviving_rate_ =
            (*this).new_space_surviving_object_size_ as f64 / start_new_space_size as f64 * 1e02;
        let survival_rate = (*this).promotion_ratio_ + (*this).new_space_surviving_rate_;
        GCTracer::AddSurvivalRatio(Self::tracer(this), survival_rate);
    }

    /// Records whether the scavenge that just finished had a high survival rate
    /// based on the bytes that survived in regular (non-large) young pages. Needs
    /// to be invoked after the scavenge but before the young generation is
    /// resized.
    pub unsafe fn UpdateHighYoungGenerationSurvivalRate(this: *mut Self, survived_bytes: usize) {
        // Survivors are compared against the young generation capacity instead of
        // the young generation size at the start of the GC. Thus, a high survival
        // rate also implies that the young generation was mostly full.
        let threshold: usize = ((**((*this).new_space_ as *const *const NewSpace_vtable)).Capacity)((*this).new_space_)
            .wrapping_mul((*v8_flags.p()).scavenger_high_survival_threshold.to_u32() as usize)
            / 100;
        (*this).high_young_generation_survival_rate_ = survived_bytes > 0 && survived_bytes >= threshold;
    }

    /// Returns true if the young generation should grow earlier and faster than
    /// usual because of a high survival rate (see --scavenger-fast-growth).
    pub unsafe fn ShouldGrowYoungGenerationFast(this: *mut Self) -> bool {
        // Only applies to resizing right after a scavenge, as the survival rate is
        // only computed for scavenges.
        (*v8_flags.p()).scavenger_fast_growth.to_bool()
            && (*this).current_or_last_garbage_collector_ == garbage_collector::SCAVENGER
            && Self::HasHighYoungGenerationSurvivalRate(this)
            && !Self::ShouldOptimizeForMemoryUsage(this)
    }
}

pub unsafe fn CollectorScopeId(collector: GarbageCollector) -> GCTracer_Scope_ScopeId {
    match collector {
        garbage_collector::MARK_COMPACTOR => return GCTracer_Scope::MARK_COMPACTOR,
        garbage_collector::MINOR_MARK_SWEEPER => return GCTracer_Scope::MINOR_MARK_SWEEPER,
        garbage_collector::SCAVENGER => return GCTracer_Scope::SCAVENGER,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn ClearStubCaches(isolate: *mut Isolate) {
    StubCache::Clear(Isolate::load_stub_cache(isolate));
    StubCache::Clear(Isolate::store_stub_cache(isolate));
    StubCache::Clear(Isolate::define_own_stub_cache(isolate));
    StubCache::Clear(Isolate::has_stub_cache(isolate));
    if Isolate::is_shared_space_isolate(isolate) {
        GlobalSafepoint::internal_IterateClientIsolates_Lambda_Lambda_195_770a5(
            Isolate::global_safepoint(isolate),
            ClearStubCaches_Lambda { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearStubCaches_Lambda {
    pub _empty: u8,
}

impl ClearStubCaches_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        StubCache::Clear(Isolate::load_stub_cache(client));
        StubCache::Clear(Isolate::store_stub_cache(client));
        StubCache::Clear(Isolate::define_own_stub_cache(client));
        StubCache::Clear(Isolate::has_stub_cache(client));
    }
}

impl Heap {
    /// Performs garbage collection in a safepoint.
    pub unsafe fn PerformGarbageCollection(
        this: *mut Self,
        collector: GarbageCollector,
        gc_reason: GarbageCollectionReason,
        collector_reason: *const i8,
    ) {
        if Self::IsYoungGenerationCollector(collector) {
            if FlagValues::sticky_mark_bits.to_bool() {
                // TODO(333906585): It's not necessary to complete full sweeping here.
                // Make sure that only the OLD_SPACE is swept.
                Self::CompleteSweepingFull(this, complete_sweeping_reason::kMinorGC);
            } else {
                Self::CompleteSweepingYoung(this, complete_sweeping_reason::kMinorGC);
                if FlagValues::verify_heap.to_bool() {
                    // If heap verification is enabled, we want to ensure that sweeping is
                    // completed here, as it will be triggered from Heap::Verify anyway.
                    // In this way, sweeping finalization is accounted to the corresponding
                    // full GC cycle.
                    Self::CompleteSweepingFull(this, complete_sweeping_reason::kTesting);
                }
            }
        } else if !IncrementalMarking::IsMajorMarking(Self::incremental_marking(this)) {
            Self::CompleteSweepingFull(this, complete_sweeping_reason::kMajorGC);
        }
        let atomic_pause_start_time = TimeTicks::Now();
        let mut safepoint_scope =
            __Cr_optional_695cf::<SafepointScope, __optional_move_base_SafepointScope_0>::__Cr_new_5e35f();
        let _safepoint_scope = rt::guard(&raw mut safepoint_scope);
        __Cr_optional_695cf::<SafepointScope, __optional_move_base_SafepointScope_0>::emplace_Isolate_ptr_c898(
            &raw mut safepoint_scope,
            &mut Self::isolate(this),
            kGlobalSafepointForSharedSpaceIsolate_.p(),
        );
        if !IncrementalMarking::IsMarking((*this).incremental_marking_.op_arrow())
            || collector == garbage_collector::SCAVENGER
        {
            GCTracer::StartCycle(
                Self::tracer(this),
                collector,
                gc_reason,
                collector_reason,
                gc_tracer_marking_type::kAtomic,
            );
        }
        GCTracer::StartAtomicPause(Self::tracer(this));
        if (!Self::IsYoungGenerationCollector(collector) || (*v8_flags.p()).minor_ms.to_bool())
            && IncrementalMarking::IsMarking((*this).incremental_marking_.op_arrow())
        {
            GCTracer::UpdateCurrentEvent(Self::tracer(this), gc_reason, collector_reason);
        }
        let _gc_tracer_scope5 =
            rt::scoped(GCTracer_Scope::new(Self::tracer(this), CollectorScopeId(collector), thread_kind::kMain));
        CollectionBarrier::StopTimeToCollectionTimer((*this).collection_barrier_.op_arrow(), requested_gc_kind::kMajor);
        rt::local!(paused_clients, __Cr_vector_Isolate_ptr_e5309);
        Self::PauseConcurrentThreadsInClients(paused_clients, this, collector);
        let _paused_clients = rt::guard(paused_clients);
        if (*v8_flags.p()).empty_shared_heap.to_bool() {
            Self::VerifyEmptySharedHeap(this);
        }
        Self::FreeLinearAllocationAreas(this);
        if !IncrementalMarking::IsMarking((*this).incremental_marking_.op_arrow()) {
            YoungPendingAllocations::ResetVersion((*this).young_pending_allocations_.op_arrow());
        }
        GCTracer::StartInSafepoint(Self::tracer(this), atomic_pause_start_time);
        Self::GarbageCollectionPrologueInSafepoint(this, collector);
        Self::PerformHeapVerification(this);
        let start_young_generation_size =
            Self::NewSpaceSize(this).wrapping_add(if !Self::new_lo_space(this).is_null() {
                let this_1 = Self::new_lo_space(this) as *const LargeObjectSpace;
                LargeObjectSpace::SizeOfObjects(this_1)
            } else {
                0
            });
        // Make sure allocation observers are disabled until the new new space
        // capacity is set in the epilogue.
        rt::local!(pause_observers, PauseAllocationObserversScope);
        PauseAllocationObserversScope::ctor(pause_observers, this);
        let _pause_observers = rt::guard(pause_observers);
        if collector == garbage_collector::MARK_COMPACTOR {
            Self::MarkCompact(this);
        } else if collector == garbage_collector::MINOR_MARK_SWEEPER {
            Self::MinorMarkSweep(this);
        } else {
            Self::Scavenge(this);
        }
        Self::UpdateSurvivalStatistics(this, start_young_generation_size as i32);
        if !(*this).initial_size_overwritten_ && GCTracer::SurvivalEventsRecorded(Self::tracer(this)) {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(PagedSpaceBase::mutex(
                Self::old_space(this) as *mut PagedSpaceBase
            )));
            HeapLimits::ShrinkAllocationLimitIfNotConfigured(
                Self::limits(this),
                Self::OldGenerationConsumedBytes(this),
                Self::GlobalConsumedBytes(this),
            );
        }
        StatsCounter::Set(Counters::objs_since_last_young(Isolate::counters((*this).isolate_)), 0);
        EternalHandles::PostGarbageCollectionProcessing(Isolate::eternal_handles((*this).isolate_));
        // Update relocatables.
        Relocatable::PostGarbageCollectionProcessing((*this).isolate_);
        if Isolate::is_shared_space_isolate((*this).isolate_) {
            // Allows handle derefs for all threads/isolates from this thread.
            GlobalSafepoint::internal_IterateClientIsolates_Lambda_Lambda_195_9d83c(
                Isolate::global_safepoint(Self::isolate(this)),
                Heap_PerformGarbageCollection_Lambda { _empty: 0 },
            );
        }
        // First round weak callbacks are not supposed to allocate and trigger
        // nested GCs.
        GlobalHandles::InvokeFirstPassWeakCallbacks(Isolate::global_handles((*this).isolate_));
        if collector == garbage_collector::MARK_COMPACTOR || collector == garbage_collector::MINOR_MARK_SWEEPER {
            // TraceEpilogue may trigger operations that invalidate global handles. It
            // has to be called *after* all other operations that potentially touch
            // and reset global handles. It is also still part of the main garbage
            // collection pause and thus needs to be called *before* any operation
            // that can potentially trigger recursive garbage collections.
            let _gc_tracer_scope6 = rt::scoped(GCTracer_Scope::new(
                Self::tracer(this),
                GCTracer_Scope::HEAP_EMBEDDER_TRACING_EPILOGUE,
                thread_kind::kMain,
            ));
            crate::src::heap::cppgc_js::cpp_heap::CppHeap::CompactAndSweep(
                crate::src::heap::cppgc_js::cpp_heap::CppHeap::From(Self::cpp_heap(this)),
            );
        }
        if collector == garbage_collector::MARK_COMPACTOR {
            ClearStubCaches(Self::isolate(this));
        }
        Self::PerformHeapVerification(this);
        Self::GarbageCollectionEpilogueInSafepoint(this, collector);
        let atomic_pause_end_time = TimeTicks::Now();
        GCTracer::StopInSafepoint(Self::tracer(this), atomic_pause_end_time);
        Self::ResumeConcurrentThreadsInClients(
            this,
            &mut rt::scoped(__Cr_vector_Isolate_ptr_e5309::__Cr_new_T_8c437(paused_clients)).0,
        );
        // After every full GC the old generation allocation limit should be
        // configured.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_PerformGarbageCollection_Lambda {
    pub _empty: u8,
}

impl Heap_PerformGarbageCollection_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        Relocatable::PostGarbageCollectionProcessing(client);
    }
}

impl Heap {
    pub unsafe fn PerformHeapVerification(this: *mut Self) {
        if Isolate::is_shared_space_isolate(Self::isolate(this)) {
            // Allow handle creation for client isolates even if they are parked. This
            // is because some object verification methods create handles.
            GlobalSafepoint::internal_IterateClientIsolates_Lambda_Lambda_195_98bd4(
                Isolate::global_safepoint(Self::isolate(this)),
                Heap_PerformHeapVerification_Lambda { _empty: 0 },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_PerformHeapVerification_Lambda {
    pub _empty: u8,
}

impl Heap {
    pub unsafe fn VerifyEmptySharedHeap(this: *mut Self) {
        if Isolate::has_shared_space(Self::isolate(this)) {
            let this_1 = Self::shared_allocation_space(this) as *const Space;
            let _cmp = CmpEQImpl_usize_i32(Space::SizeOfObjects(this_1), 0);
            rt::check!(_cmp, V8_Fatal, c"shared_allocation_space()->SizeOfObjects() == 0");
            let this_2 = Self::shared_lo_allocation_space(this) as *const LargeObjectSpace;
            let _cmp = CmpEQImpl_usize_i32(LargeObjectSpace::SizeOfObjects(this_2), 0);
            rt::check!(_cmp, V8_Fatal, c"shared_lo_allocation_space()->SizeOfObjects() == 0");
            let _cmp = CmpEQImpl_usize_i32(
                Space::SizeOfObjects(Self::shared_trusted_allocation_space(this) as *const Space),
                0,
            );
            rt::check!(_cmp, V8_Fatal, c"shared_trusted_allocation_space()->SizeOfObjects() == 0");
            let this_3 = Self::shared_trusted_lo_allocation_space(this) as *const LargeObjectSpace;
            let _cmp = CmpEQImpl_usize_i32(LargeObjectSpace::SizeOfObjects(this_3), 0);
            rt::check!(_cmp, V8_Fatal, c"shared_trusted_lo_allocation_space()->SizeOfObjects() == 0");
        }
    }

    pub unsafe fn PauseConcurrentThreadsInClients(
        ret: *mut __Cr_vector_Isolate_ptr_e5309,
        this: *mut Self,
        collector: GarbageCollector,
    ) {
        *ret = __Cr_vector_Isolate_ptr_e5309::new();
        let _paused_clients = rt::guard(ret);
        if Isolate::is_shared_space_isolate(Self::isolate(this)) {
            GlobalSafepoint::internal_IterateClientIsolates_Lambda_Lambda_195_18cad(
                Isolate::global_safepoint(Self::isolate(this)),
                Heap_PauseConcurrentThreadsInClients_Lambda { collector, paused_clients: ret },
            );
        }
        core::mem::forget(_paused_clients);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_PauseConcurrentThreadsInClients_Lambda {
    pub collector: GarbageCollector,
    pub paused_clients: *mut __Cr_vector_Isolate_ptr_e5309,
}

impl Heap_PauseConcurrentThreadsInClients_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        rt::check!(
            Heap::deserialization_complete(Isolate::heap(client)),
            V8_Fatal,
            c"client->heap()->deserialization_complete()"
        );
        if (*v8_flags.p()).concurrent_marking.to_bool()
            && ConcurrentMarking::Pause(Heap::concurrent_marking(Isolate::heap(client)))
        {
            __Cr_vector_Isolate_ptr_e5309::__Cr_push_back_T_7444b((*this).paused_clients, client);
        }
        if (*this).collector == garbage_collector::MARK_COMPACTOR {
            let client_sweeper = Heap::sweeper(Isolate::heap(client));
            Sweeper::ContributeAndWaitForPromotedPagesIteration(client_sweeper);
        }
    }
}

impl Heap {
    pub unsafe fn ResumeConcurrentThreadsInClients(
        this: *mut Self,
        paused_clients: *mut __Cr_vector_Isolate_ptr_e5309,
    ) {
        if Isolate::is_shared_space_isolate(Self::isolate(this)) {
            for client in rt::values(
                __Cr_vector_Isolate_ptr_e5309::begin(paused_clients).__i_,
                __Cr_vector_Isolate_ptr_e5309::end(paused_clients).__i_,
            ) {
                ConcurrentMarking::Resume(Self::concurrent_marking(Isolate::heap(client)));
            }
        }
    }

    pub unsafe fn CollectGarbageShared(
        this: *mut Self,
        local_heap: *mut LocalHeap,
        gc_reason: GarbageCollectionReason,
    ) -> bool {
        if !(*this).deserialization_complete_ {
            rt::check!(Self::always_allocate(this), V8_Fatal, c"always_allocate()");
            Self::FatalProcessOutOfMemory(this, c"GC during deserialization".as_ptr());
        }
        let shared_space_isolate = Isolate::shared_space_isolate(Self::isolate(this));
        if shared_space_isolate == Self::isolate(this) && LocalHeap::is_main_thread(local_heap) {
            Self::CollectAllGarbage(
                Isolate::heap(shared_space_isolate),
                (*this).current_gc_flags_,
                gc_reason,
                (*this).current_gc_callback_flags_,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
            );
            true
        } else {
            Self::TriggerAndWaitForGCFromBackgroundThread(
                Isolate::heap(shared_space_isolate),
                local_heap,
                requested_gc_kind::kMajor,
            )
        }
    }

    pub unsafe fn TriggerAndWaitForGCFromBackgroundThread(
        this: *mut Self,
        local_heap: *mut LocalHeap,
        kind: RequestedGCKind,
    ) -> bool {
        if !(*this).deserialization_complete_ {
            rt::check!(Self::always_allocate(this), V8_Fatal, c"always_allocate()");
            Self::FatalProcessOutOfMemory(this, c"GC during deserialization".as_ptr());
        }
        if !CollectionBarrier::TryRequestGC((*this).collection_barrier_.op_arrow(), kind) {
            return false;
        }
        let old_state =
            LocalHeap_AtomicThreadState::SetCollectionRequested(&raw mut (*Self::main_thread_local_heap(this)).state_);
        if old_state.IsRunning() {
            let performed_gc =
                CollectionBarrier::AwaitCollectionBackground((*this).collection_barrier_.op_arrow(), local_heap, kind);
            performed_gc
        } else {
            false
        }
    }

    pub unsafe fn CompleteSweepingYoung(this: *mut Self, reason: CompleteSweepingReason) {
        // If sweeping is in progress and there are no sweeper tasks running, finish
        // the sweeping here, to avoid having to pause and resume during the young
        // generation GC.
        Self::FinishSweepingIfOutOfWork(this, reason);
        Self::EnsureYoungSweepingCompleted(this);
        // Always complete sweeping if young generation is enabled.
        let iheap = crate::src::heap::cppgc_js::cpp_heap::CppHeap::From(Self::cpp_heap(this));
        if HeapBase::generational_gc_supported(iheap as *const HeapBase) {
            crate::src::heap::cppgc_js::cpp_heap::CppHeap::FinishSweepingIfRunning(iheap);
        }
    }

    /// Ensures that sweeping is finished for that object's page.
    pub unsafe fn EnsureSweepingCompletedForObject(this: *mut Self, object: Tagged_HeapObject) {
        if !Self::sweeping_in_progress(this) {
            return;
        }
        let chunk = MemoryChunk::FromHeapObject_HeapObject(object);
        if MemoryChunk::InReadOnlySpace(chunk) {
            return;
        }
        let mutable_page = SbxCast_MutablePage_BasePage(MemoryChunk::Metadata(chunk), SourceLocation::CurrentIfDebug());
        if MutablePage::SweepingDone(mutable_page) {
            return;
        }
        // SweepingDone() is always true for large pages.
        let page = SbxCast_NormalPage_MutablePage(mutable_page, SourceLocation::CurrentIfDebug());
        Sweeper::EnsurePageIsSwept(Self::sweeper(this), page);
    }

    pub unsafe fn RecomputeLimits(this: *mut Self, collector: GarbageCollector) {
        if collector == garbage_collector::MARK_COMPACTOR {
            let new_limits = HeapLimits::UpdateAllocationLimits(
                Self::limits(this),
                Self::CurrentHeapGrowingMode(this),
                &HeapLimitBounds {
                    minimum_old_generation_allocation_limit: 0,
                    maximum_old_generation_allocation_limit: usize::MAX,
                    minimum_global_allocation_limit: 0,
                    maximum_global_allocation_limit: usize::MAX,
                },
                c"RecomputeLimitsAfterMajorGC".as_ptr(),
            );
            if (*v8_flags.p()).memory_balancer.to_bool() {
                // Now recompute the new allocation limit.
                MemoryBalancer::RecomputeLimits(
                    (*this).mb_.op_arrow(),
                    new_limits.global_allocation_limit.wrapping_sub(new_limits.old_generation_allocation_limit),
                    TimeTicks::Now(),
                );
            }
        } else if (*v8_flags.p()).scavenger_updates_allocation_limit.to_bool()
            && Self::IsYoungGenerationCollector(collector)
            && Self::HasLowYoungGenerationAllocationRate(this)
            && !HeapLimits::using_initial_limit(Self::limits(this))
        {
            HeapLimits::UpdateAllocationLimits(
                Self::limits(this),
                Self::CurrentHeapGrowingMode(this),
                &HeapLimits::AtMostCurrentLimits(Self::limits(this)),
                c"RecomputeLimitsAfterMinorGC".as_ptr(),
            );
        }
    }

    pub unsafe fn CallGCPrologueCallbacks(
        this: *mut Self,
        gc_type: GCType,
        flags: GCCallbackFlags,
        scope_id: GCTracer_Scope_ScopeId,
    ) {
        if GCCallbacks::IsEmpty(&raw const (*this).gc_prologue_callbacks_) {
            return;
        }
        rt::local!(scope, GCCallbacksScope);
        GCCallbacksScope::ctor(scope, this);
        let _scope = rt::guard(scope);
        if GCCallbacksScope::CheckReenter(scope) {
            let _gc_tracer_scope7 = rt::scoped(GCTracer_Scope::new(Self::tracer(this), scope_id, thread_kind::kMain));
            let _handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
            GCCallbacks::Invoke(&raw const (*this).gc_prologue_callbacks_, gc_type, flags);
        }
    }

    pub unsafe fn CallGCEpilogueCallbacks(
        this: *mut Self,
        gc_type: GCType,
        flags: GCCallbackFlags,
        scope_id: GCTracer_Scope_ScopeId,
    ) {
        if GCCallbacks::IsEmpty(&raw const (*this).gc_epilogue_callbacks_) {
            return;
        }
        rt::local!(scope, GCCallbacksScope);
        GCCallbacksScope::ctor(scope, this);
        let _scope = rt::guard(scope);
        if GCCallbacksScope::CheckReenter(scope) {
            let _gc_tracer_scope8 = rt::scoped(GCTracer_Scope::new(Self::tracer(this), scope_id, thread_kind::kMain));
            let _handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
            GCCallbacks::Invoke(&raw const (*this).gc_epilogue_callbacks_, gc_type, flags);
        }
    }

    /// Performs a major collection in the whole heap.
    pub unsafe fn MarkCompact(this: *mut Self) {
        Self::SetGCState(this, Self::MARK_COMPACT);
        Logger::CodeMovingGCEvent(Isolate::logger((*this).isolate_));
        Self::UpdateOldGenerationAllocationCounter(this);
        let external_memory_before_gc = Self::AllocatedExternalMemorySinceMarkCompact(this);
        MarkCompactCollector::Prepare(Self::mark_compact_collector(this));
        (*this).ms_count_ = (*this).ms_count_.wrapping_add(1);
        (*this).contexts_disposed_ = 0;
        // All surviving young objects are promoted on full GCs and the survival rate
        // of earlier scavenges is not indicative anymore.
        (*this).high_young_generation_survival_rate_ = false;
        Self::MarkCompactPrologue(this);
        MarkCompactCollector::CollectGarbage(Self::mark_compact_collector(this));
        Self::MarkCompactEpilogue(this);
        // This should be updated before PostGarbageCollectionProcessing, which
        // can cause another GC. Take into account the objects promoted during
        // GC.
        (*this).old_generation_allocation_counter_at_last_gc_ =
            (*this).old_generation_allocation_counter_at_last_gc_.wrapping_add((*this).promoted_objects_size_);
        (*this).external_allocation_counter_at_last_gc_ =
            (*this).external_allocation_counter_at_last_gc_.wrapping_add(external_memory_before_gc);
        HeapLimits::UpdateConsumedAfterGC(Self::limits(this));
    }

    /// Performs a minor collection of just the young generation.
    pub unsafe fn MinorMarkSweep(this: *mut Self) {
        let _cmp = base_CmpEQImpl_T_T_424_cba87(Self::NOT_IN_GC, Self::gc_state(this));
        rt::check!(_cmp, V8_Fatal, c"NOT_IN_GC == gc_state()");
        let _gc_tracer_scope9 =
            rt::scoped(GCTracer_Scope::new(Self::tracer(this), GCTracer_Scope::MINOR_MS, thread_kind::kMain));
        Self::SetGCState(this, Self::MINOR_MARK_SWEEP);
        MinorMarkSweepCollector::CollectGarbage((*this).minor_mark_sweep_collector_.op_arrow());
        Self::SetGCState(this, Self::NOT_IN_GC);
    }

    pub unsafe fn MarkCompactEpilogue(this: *mut Self) {
        let _gc_tracer_scope10 =
            rt::scoped(GCTracer_Scope::new(Self::tracer(this), GCTracer_Scope::MC_EPILOGUE, thread_kind::kMain));
        Self::SetGCState(this, Self::NOT_IN_GC);
        StatsCounter::Set(Counters::objs_since_last_full(Isolate::counters((*this).isolate_)), 0);
    }

    /// Code to be run before and after mark-compact.
    pub unsafe fn MarkCompactPrologue(this: *mut Self) {
        let _gc_tracer_scope11 =
            rt::scoped(GCTracer_Scope::new(Self::tracer(this), GCTracer_Scope::MC_PROLOGUE, thread_kind::kMain));
        DescriptorLookupCache::Clear(Isolate::descriptor_lookup_cache((*this).isolate_));
        ResultsCache::Clear(Self::string_split_cache(this));
        ResultsCache::Clear(Self::regexp_split_cache(this));
        ResultsCache::Clear(Self::regexp_multiple_cache(this));
        ResultsCache_MatchGlobalAtom::Clear(this);
        // Flush the number to string caches.
        SmiStringCache::Clear(Self::smi_string_cache(this).op_arrow());
        DoubleStringCache::Clear(Self::double_string_cache(this).op_arrow());
    }

    /// Performs a minor collection in new generation.
    pub unsafe fn Scavenge(this: *mut Self) {
        let _gc_tracer_scope12 =
            rt::scoped(GCTracer_Scope::new(Self::tracer(this), GCTracer_Scope::SCAVENGER_SCAVENGE, thread_kind::kMain));
        Self::SetGCState(this, Self::SCAVENGE);
        // Implements Cheney's copying algorithm
        ScavengerCollector::CollectGarbage((*this).scavenger_collector_.op_arrow());
        Self::SetGCState(this, Self::NOT_IN_GC);
    }
}

impl Heap_ExternalStringTable {
    pub unsafe fn Contains(this: *mut Self, string: internal_Tagged_c3d49<String_, Tagged_HeapObject>) -> bool {
        for i in 0..vector_TaggedImpl_1_usize::size(&raw const (*this).old_strings_) {
            if (*vector_TaggedImpl_1_usize::op_index(&raw mut (*this).old_strings_, i)).op_eq::<1>(string.base.base) {
                return true;
            }
        }
        false
    }

    pub unsafe fn Verify(this: *mut Self) {}

    pub unsafe fn Iterate(this: *mut Self, v: *mut RootVisitor) {
        if !vector_TaggedImpl_1_usize::empty(&raw const (*this).old_strings_) {
            ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
                v,
                root::kExternalStringsTable,
                std::ptr::null::<i8>(),
                rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(vector_TaggedImpl_1_usize::data(
                    &raw mut (*this).old_strings_,
                ))),
                rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(
                    vector_TaggedImpl_1_usize::data(&raw mut (*this).old_strings_)
                        .add(vector_TaggedImpl_1_usize::size(&raw const (*this).old_strings_)),
                )),
            );
        }
    }

    pub unsafe fn UpdateReferences(
        this: *mut Self,
        updater_func: Option<unsafe fn(*mut Heap, usize) -> internal_Tagged_c3d49<String_, Tagged_HeapObject>>,
    ) {
        if !vector_TaggedImpl_1_usize::empty(&raw const (*this).old_strings_) {
            let start = FullObjectSlot::new_TaggedImpl_1_usize_ptr(vector_TaggedImpl_1_usize::data(
                &raw mut (*this).old_strings_,
            ));
            let end = FullObjectSlot::new_TaggedImpl_1_usize_ptr(
                vector_TaggedImpl_1_usize::data(&raw mut (*this).old_strings_)
                    .add(vector_TaggedImpl_1_usize::size(&raw const (*this).old_strings_)),
            );
            let mut p = start;
            while p.base.op_lt(end.base) {
                let a_1 = Tagged_Object::new_TaggedImpl_1_usize(
                    rt::known(updater_func)((*this).heap_, rt::same_bytes(p)).base.base,
                );
                p.store(a_1);
                SlotBase_FullObjectSlot_usize_8::op_inc::<{ internal_kSlotDataSize_e5c4a }>(&raw mut p.base);
            }
        }
    }
}

impl Heap {
    pub unsafe fn ProcessAllWeakReferences(this: *mut Self, retainer: *mut WeakObjectRetainer) {
        Self::ProcessNativeContexts(this, retainer);
        Self::ProcessDirtyJSFinalizationRegistries(this, retainer);
    }

    pub unsafe fn ProcessNativeContexts(this: *mut Self, retainer: *mut WeakObjectRetainer) {
        let head = VisitWeakList_Context(this, Self::native_contexts_list(this), retainer);
        // Update the head of the list of contexts.
        Self::set_native_contexts_list(this, head);
    }

    pub unsafe fn ProcessDirtyJSFinalizationRegistries(this: *mut Self, retainer: *mut WeakObjectRetainer) {
        let head =
            VisitWeakList_JSFinalizationRegistry(this, Self::dirty_js_finalization_registries_list(this), retainer);
        Self::set_dirty_js_finalization_registries_list(this, head);
        // If the list is empty, set the tail to undefined. Otherwise the tail is set
        // by WeakListVisitor<JSFinalizationRegistry>::VisitLiveObject.
        if IsUndefined(head) {
            Self::set_dirty_js_finalization_registries_list_tail(this, head);
        }
    }

    pub unsafe fn ProcessWeakListRoots(this: *mut Self, retainer: *mut WeakObjectRetainer) {
        Self::set_native_contexts_list(
            this,
            ((**(retainer as *const *const WeakObjectRetainer_vtable)).RetainAs)(
                retainer,
                rt::same_bytes(Self::native_contexts_list(this)),
            ),
        );
        Self::set_dirty_js_finalization_registries_list(
            this,
            ((**(retainer as *const *const WeakObjectRetainer_vtable)).RetainAs)(
                retainer,
                rt::same_bytes(Self::dirty_js_finalization_registries_list(this)),
            ),
        );
        Self::set_dirty_js_finalization_registries_list_tail(
            this,
            ((**(retainer as *const *const WeakObjectRetainer_vtable)).RetainAs)(
                retainer,
                rt::same_bytes(Self::dirty_js_finalization_registries_list_tail(this)),
            ),
        );
    }

    pub unsafe fn AddToWeakNativeContextList(
        this: *mut Self,
        context: internal_Tagged_c3d49<Context, Tagged_HeapObject>,
    ) {
        Context::SetNoCell(
            context.op_arrow(),
            Context::NEXT_CONTEXT_LINK as i32,
            Self::native_contexts_list(this),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_native_contexts_list(this, Tagged_Object::new_TaggedImpl_1_usize(context.base.base));
    }

    /// Returns the size of the initial area of a code-range, which is marked
    /// writable and reserved to contain unwind information.
    pub unsafe fn GetCodeRangeReservedAreaSize() -> usize { CodeRange::GetWritableReservedAreaSize() }

    pub unsafe fn PrecedeWithFiller(this: *mut Self, object: Tagged_HeapObject, filler_size: i32) -> Tagged_HeapObject {
        Self::CreateFillerObjectAt(
            this,
            object.address(),
            filler_size,
            StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
            __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
        );
        HeapObject::FromAddress(object.address().wrapping_add(filler_size as usize))
    }

    pub unsafe fn PrecedeWithFillerBackground(
        this: *mut Self,
        object: Tagged_HeapObject,
        filler_size: i32,
    ) -> Tagged_HeapObject {
        {
            let mut t_1 = rt::room!(WritableFreeSpace);
            WritableFreeSpace::ForNonExecutableMemory(&raw mut t_1, object.address(), filler_size as usize);
            Self::CreateFillerObjectAtBackground(this, &raw mut t_1);
        }
        HeapObject::FromAddress(object.address().wrapping_add(filler_size as usize))
    }

    /// Creates a filler object if needed for alignment and returns a heap object
    /// immediately after it. If any space is left after the returned object,
    /// another filler object is created so the over allocated memory is iterable.
    pub unsafe fn AlignWithFillerBackground(
        this: *mut Self,
        mut object: Tagged_HeapObject,
        object_size: i32,
        allocation_size: i32,
        alignment: AllocationAlignment,
    ) -> Tagged_HeapObject {
        let filler_size = allocation_size.wrapping_sub(object_size);
        let pre_filler = MainAllocator::GetFillToAlign(object.address(), alignment);
        if pre_filler != 0 {
            object = Self::PrecedeWithFillerBackground(this, object, pre_filler);
        }
        let post_filler = filler_size.wrapping_sub(pre_filler);
        if post_filler != 0 {
            {
                let mut t_1 = rt::room!(WritableFreeSpace);
                WritableFreeSpace::ForNonExecutableMemory(
                    &raw mut t_1,
                    object.address().wrapping_add(object_size as usize),
                    post_filler as usize,
                );
                Self::CreateFillerObjectAtBackground(this, &raw mut t_1);
            }
        }
        object
    }

    pub unsafe fn AllocateExternalBackingStore(
        this: *mut Self,
        allocate: *const __Cr_function_8eaa9<usize, *mut rt::c_void>,
        mut byte_length: usize,
    ) -> *mut rt::c_void {
        let this_1 = Isolate::array_buffer_allocator(Self::isolate(this)) as *const ArrayBuffer_Allocator;
        let max: usize = ((**(this_1 as *const *const ArrayBuffer_Allocator_vtable)).MaxAllocationSize)(this_1);
        if byte_length > max {
            return std::ptr::null_mut::<rt::c_void>();
        }
        if !Self::always_allocate(this) && !Self::new_space(this).is_null() {
            let new_space_backing_store_bytes = Self::YoungExternalMemoryBytes(this);
            if !IncrementalMarking::IsMajorMarking(Self::incremental_marking(this))
                && new_space_backing_store_bytes
                    >= 2usize.wrapping_mul(Self::DefaultMaxSemiSpaceSize(Self::physical_memory(this)))
                && new_space_backing_store_bytes >= byte_length
            {
                // Performing a young generation GC amortizes over the allocated backing
                // store bytes and may free enough external bytes for this allocation.
                Self::CollectGarbage(
                    this,
                    NEW_SPACE,
                    garbage_collection_reason::kExternalMemoryPressure,
                    kNoGCCallbackFlags,
                    StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
                    StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(true),
                );
            }
        }
        let mut result = __Cr_function_8eaa9::<usize, *mut rt::c_void>::__Cr_call_T_const_a7ced(allocate, byte_length);
        if !result.is_null() || Self::always_allocate(this) {
            return result;
        }
        __ignore_type::op_assign::<bool>(
            ignore_.p(),
            &HeapAllocator::RetryCustomAllocate(
                Self::allocator(this),
                FunctionRef::<unsafe fn(usize) -> bool>::base_new_Lambda_Lambda_ref_102_b754e(
                    &Heap_AllocateExternalBackingStore_Lambda {
                        result: &raw mut result,
                        allocate,
                        byte_length: &raw mut byte_length,
                    },
                ),
                allocation_type::kOld,
                garbage_collection_reason::kAllocationFailure,
            ),
        );
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_AllocateExternalBackingStore_Lambda {
    pub result: *mut *mut rt::c_void,
    pub allocate: *const __Cr_function_8eaa9<usize, *mut rt::c_void>,
    pub byte_length: *mut usize,
}

impl Heap_AllocateExternalBackingStore_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut rt::c_void {
        let p_1 = (*this).result;
        *p_1 = __Cr_function_8eaa9::<usize, *mut rt::c_void>::__Cr_call_T_const_a7ced(
            (*this).allocate,
            *(*this).byte_length,
        );
        *p_1
    }
}

impl Heap {
    pub unsafe fn YoungExternalMemoryBytes(this: *const Self) -> usize {
        ArrayBufferSweeper::YoungBytes(Self::array_buffer_sweeper(this))
    }

    /// Extends the allocation limits (only if necessary) such that they are at
    /// least at or above the current consumed bytes.
    pub unsafe fn EnsureMinimumRemainingAllocationLimit(this: *mut Self, at_least_remaining: usize) {
        let _guard =
            rt::scoped(LockGuard::<Mutex>::new(PagedSpaceBase::mutex(Self::old_space(this) as *mut PagedSpaceBase)));
        if Self::OldGenerationSpaceAvailable(this) > at_least_remaining
            && Self::GlobalSpaceAvailable(this) > HeapLimits::GlobalMemorySizeFromV8Size(at_least_remaining)
        {
            return;
        }
        // At least with ArrayBufferExtensions, external memory could overflow size_t
        // on 32-bit. Use a saturated cast here to defend against this.
        let mut new_old_generation_allocation_limit =
            saturated_cast_usize_eab3(Self::OldGenerationConsumedBytes(this).wrapping_add(at_least_remaining))
                .max(HeapLimits::old_generation_allocation_limit(Self::limits(this)));
        // We need to clamp the new limit between the allowed minimum and maximum
        // value. We do not currently cap allocated external memory, so the global
        // bytes counter could legitimately be larger than the maximum allowed limit.
        new_old_generation_allocation_limit = *clamp_usize(
            &raw const new_old_generation_allocation_limit,
            &HeapLimits::min_old_generation_size(Self::limits(this)),
            &HeapLimits::max_old_generation_size(Self::limits(this)),
        );
        let mut new_global_allocation_limit = Self::GlobalConsumedBytes(this)
            .wrapping_add(HeapLimits::GlobalMemorySizeFromV8Size(at_least_remaining))
            .max(HeapLimits::global_allocation_limit(Self::limits(this)));
        new_global_allocation_limit = *clamp_usize(
            &raw const new_global_allocation_limit,
            &HeapLimits::min_global_memory_size(Self::limits(this)),
            &HeapLimits::max_global_memory_size(Self::limits(this)),
        );
        HeapLimits::SetAllocationLimit(
            Self::limits(this),
            new_old_generation_allocation_limit,
            new_global_allocation_limit,
            c"EnsureMinimumRemainingAllocationLimit".as_ptr(),
        );
    }
}

pub unsafe fn CreateFillerObjectAtImpl(
    free_space: *const WritableFreeSpace,
    heap: *mut Heap,
    clear_memory_mode: StrongAlias<ClearFreedMemoryModeTag, bool>,
) {
    let size = WritableFreeSpace::Size(free_space);
    if size == 0 {
        return;
    }
    // TODO(v8:13070): Filler sizes are irrelevant for 8GB+ heaps. Adding them
    // should be avoided in this mode.
    let roots = ReadOnlyRoots::new(heap);
    if size == kTaggedSize {
        HeapObject::SetFillerMap(
            free_space,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                roots.unchecked_one_pointer_filler_map(),
            ),
        );
        // Ensure the filler map is properly initialized.
    } else if size == 2 * kTaggedSize {
        HeapObject::SetFillerMap(
            free_space,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                roots.unchecked_two_pointer_filler_map(),
            ),
        );
        if *StrongAlias::<ClearFreedMemoryModeTag, bool>::to_bool_ref(&raw const clear_memory_mode) {
            WritableFreeSpace::ClearTagged::<4>(free_space, (size / kTaggedSize).wrapping_sub(1) as usize);
        }
        // Ensure the filler map is properly initialized.
    } else {
        HeapObject::SetFillerMap(
            free_space,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                roots.unchecked_free_space_map(),
            ),
        );
        FreeSpace::SetSize(free_space, size, kRelaxedStore);
        if *StrongAlias::<ClearFreedMemoryModeTag, bool>::to_bool_ref(&raw const clear_memory_mode) {
            WritableFreeSpace::ClearTagged::<8>(free_space, (size / kTaggedSize).wrapping_sub(2) as usize);
        }
        // During bootstrapping we need to create a free space object before its
        // map is initialized. In this case we cannot access the map yet, as it
        // might be null, or not set up properly yet.
    }
}

impl Heap {
    /// Initialize a filler object at a specific address. Unlike
    /// `CreateFillerObjectAt` this method will not perform slot verification since
    /// this would race on background threads.
    pub unsafe fn CreateFillerObjectAtBackground(this: *mut Self, free_space: *const WritableFreeSpace) {
        // TODO(leszeks): Verify that no slots need to be recorded.
        // Do not verify whether slots are cleared here: the concurrent thread is not
        // allowed to access the main thread's remembered set.
        Self::CreateFillerObjectAtRaw(
            this,
            free_space,
            StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
            StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(false),
            StrongAlias::<VerifyNoSlotsRecordedTag, bool>::base_new_T_68e01(false),
        );
    }

    pub unsafe fn CreateFillerObjectAt(
        this: *mut Self,
        addr: usize,
        size: i32,
        clear_memory_mode: StrongAlias<ClearFreedMemoryModeTag, bool>,
        mut allocation_type: __Cr_optional_15d95<u8>,
    ) {
        if size == 0 {
            return;
        }
        let non_code_space = (allocation_type.base.base.base.base.base.__Cr_has_value_const_bef97()
            && *__Cr_optional_15d95::<u8>::__Cr_value_f7c19(&raw mut allocation_type) != allocation_type::kCode)
            || !BasePage::is_executable(MemoryChunk::Metadata_Isolate_ptr(
                MemoryChunk::FromAddress(addr),
                Self::isolate(this),
            ));
        if non_code_space {
            let mut free_space = rt::room!(WritableFreeSpace);
            WritableFreeSpace::ForNonExecutableMemory(&raw mut free_space, addr, size as usize);
            Self::CreateFillerObjectAtRaw(
                this,
                &raw const free_space,
                clear_memory_mode,
                StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(false),
                StrongAlias::<VerifyNoSlotsRecordedTag, bool>::base_new_T_68e01(true),
            );
            return;
        }
        rt::local!(jit_page, WritableJitPage);
        WritableJitPage::ctor(jit_page, addr, size as usize);
        let _jit_page = rt::guard(jit_page);
        let mut free_space = rt::room!(WritableFreeSpace);
        WritableJitPage::FreeRange(&raw mut free_space, jit_page, addr, size as usize);
        Self::CreateFillerObjectAtRaw(
            this,
            &raw const free_space,
            clear_memory_mode,
            StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(false),
            StrongAlias::<VerifyNoSlotsRecordedTag, bool>::base_new_T_68e01(true),
        );
    }

    /// Creates a filler object in the specified memory area. This method is the
    /// internal method used by all CreateFillerObjectAtXXX-methods.
    pub unsafe fn CreateFillerObjectAtRaw(
        this: *mut Self,
        free_space: *const WritableFreeSpace,
        clear_memory_mode: StrongAlias<ClearFreedMemoryModeTag, bool>,
        clear_slots_mode: StrongAlias<ClearRecordedSlotsTag, bool>,
        verify_no_slots_recorded: StrongAlias<VerifyNoSlotsRecordedTag, bool>,
    ) {
        // TODO(mlippautz): It would be nice to DCHECK that we never call this
        // with {addr} pointing into large object space; however we currently do,
        // see, e.g., Factory::NewFillerObject and in many tests.
        let size = WritableFreeSpace::Size(free_space) as usize;
        if size == 0 {
            return;
        }
        CreateFillerObjectAtImpl(free_space, this, clear_memory_mode);
        let addr = WritableFreeSpace::Address(free_space);
        if *StrongAlias::<ClearRecordedSlotsTag, bool>::to_bool_ref(&raw const clear_slots_mode) {
            Self::ClearRecordedSlotRange(this, addr, addr.wrapping_add(size), slot_clearing_mode::kCheckSweeping);
        } else if *StrongAlias::<VerifyNoSlotsRecordedTag, bool>::to_bool_ref(&raw const verify_no_slots_recorded) {
        }
    }

    pub unsafe fn CanMoveObjectStart(this: *mut Self, object: Tagged_HeapObject) -> bool {
        if !(*v8_flags.p()).move_object_start.to_bool() {
            return false;
        }
        // Sampling heap profiler may have a reference to the object.
        if HeapProfiler::is_sampling_allocations(Self::heap_profiler(this)) {
            return false;
        }
        if HeapLayout::InAnyLargeSpace(object) {
            return false;
        }
        // Compilation jobs may have references to the object.
        if Isolate::concurrent_recompilation_enabled(Self::isolate(this))
            && OptimizingCompileDispatcher::HasJobs(Isolate::optimizing_compile_dispatcher(Self::isolate(this)))
        {
            return false;
        }
        // Concurrent marking does not support moving object starts without snapshot
        // protocol.
        //
        // TODO(v8:13726): This can be improved via concurrently reading the contents
        // in the marker at the cost of some complexity.
        if IncrementalMarking::IsMarking(Self::incremental_marking(this)) {
            return false;
        }
        // Concurrent sweeper does not support moving object starts. It assumes that
        // markbits (black regions) and object starts are matching up.
        if !MutablePage::SweepingDone(MutablePage::FromHeapObject(Self::isolate(this), object)) {
            return false;
        }
        true
    }

    pub unsafe fn IsImmovable(this: *mut Self, object: Tagged_HeapObject) -> bool {
        let metadata =
            MemoryChunk::Metadata_Isolate_ptr(MemoryChunk::FromHeapObject_HeapObject(object), Self::isolate(this))
                as *const BasePage;
        BasePage::never_evacuate(metadata) || BasePage::is_large(metadata)
    }
}

pub unsafe fn MayContainRecordedSlots(object: Tagged_HeapObject) -> bool {
    // New space object do not have recorded slots.
    if HeapLayout::InYoungGeneration_Tagged_HeapObject(object) {
        return false;
    }
    // Allowlist objects that definitely do not have pointers.
    if IsByteArray_Tagged_HeapObject(object) || IsFixedDoubleArray_Tagged_HeapObject(object) {
        return false;
    }
    // Conservatively return true for other objects.
    true
}

impl Heap {
    /// This event is triggered after object is moved to a new place.
    pub unsafe fn OnMoveEvent(
        this: *mut Self,
        source: Tagged_HeapObject,
        target: Tagged_HeapObject,
        size_in_bytes: i32,
    ) {
        if HeapProfiler::is_tracking_object_moves(Self::heap_profiler(this)) {
            HeapProfiler::ObjectMoveEvent(
                Self::heap_profiler(this),
                source.address(),
                target.address(),
                size_in_bytes,
                /* is_embedder_object= */ false,
            );
        }
        for tracker in rt::each(
            vector_HeapObjectAllocationTracker_ptr::begin(&raw mut (*this).allocation_trackers_).__i_,
            vector_HeapObjectAllocationTracker_ptr::end(&raw mut (*this).allocation_trackers_).__i_,
        ) {
            ((**(*tracker as *const *const HeapObjectAllocationTracker_vtable)).MoveEvent)(
                *tracker,
                source.address(),
                target.address(),
                size_in_bytes,
            );
        }
        if IsSharedFunctionInfo_Tagged_HeapObject(target) {
            let logger = Isolate::v8_file_logger((*this).isolate_);
            if V8FileLogger::is_listening_to_code_events(logger) {
                V8FileLogger::SharedFunctionInfoMoveEvent(logger, source.address(), target.address());
            }
        } else if IsNativeContext_Tagged_HeapObject(target) {
            if !Isolate::current_embedder_state((*this).isolate_).is_null() {
                EmbedderState::OnMoveEvent(
                    Isolate::current_embedder_state((*this).isolate_),
                    source.address(),
                    target.address(),
                );
            }
            Logger::NativeContextMoveEvent(Isolate::logger((*this).isolate_), source.address(), target.address());
        } else if IsMap_Tagged_HeapObject(target) {
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::MapMoveEvent(
                    Isolate::v8_file_logger((*this).isolate_),
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                        source,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                        target,
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
            }
        }
    }

    pub unsafe fn LeftTrimFixedArray(
        this: *mut Self,
        object: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        elements_to_trim: u32,
    ) -> internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject> {
        if elements_to_trim == 0 {
            // This simplifies reasoning in the rest of the function.
            return object;
        }
        rt::check!(!object.base.is_null(), V8_Fatal, c"!object.is_null()");
        // Add custom visitor to concurrent marker if new left-trimmable type
        // is added.
        let element_size: i32 = if IsFixedArray_Tagged_HeapObject(object.base) { kTaggedSize } else { kDoubleSize };
        let bytes_to_trim = elements_to_trim.wrapping_mul(element_size as u32);
        let map = HeapObject::map(object.op_arrow() as *const HeapObject);
        // For now this trick is only applied to fixed arrays which may be in new
        // space or old space. In a large object space the object's start must
        // coincide with chunk and thus the trick is just not applicable.
        let len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(object.op_arrow()));
        // Calculate location of new array start.
        let old_start = object.base.address();
        let new_start = old_start.wrapping_add(bytes_to_trim as usize);
        let clear_recorded_slots: StrongAlias<ClearRecordedSlotsTag, bool> = if MayContainRecordedSlots(object.base) {
            StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(true)
        } else {
            StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(false)
        };
        // Technically in new space this write might be omitted (except for
        // debug mode which iterates through the heap), but to play safer
        // we still do it.
        {
            let mut t_1 = rt::room!(WritableFreeSpace);
            WritableFreeSpace::ForNonExecutableMemory(&raw mut t_1, old_start, bytes_to_trim as usize);
            Self::CreateFillerObjectAtRaw(
                this,
                &raw mut t_1,
                StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(true),
                clear_recorded_slots,
                StrongAlias::<VerifyNoSlotsRecordedTag, bool>::base_new_T_68e01(true),
            );
        }
        // The length field of FixedArray is a uint32, therefore we need to ensure
        // that its new location is not in any of the remembered sets.
        let new_header_end = new_start.wrapping_add((2 * kTaggedSize) as usize);
        if *StrongAlias::<ClearRecordedSlotsTag, bool>::to_bool_ref(&raw const clear_recorded_slots) {
            Self::ClearRecordedSlotRange(this, new_start, new_header_end, slot_clearing_mode::kUnconditional);
        }
        // Initialize header of the trimmed array. Since left trimming is only
        // performed on pages which are not concurrently swept creating a filler
        // object does not require synchronization.
        TaggedField_Object::Relaxed_Store_Tagged_HeapObject_i32_Tagged_Object(
            object.base,
            bytes_to_trim as i32,
            Tagged_Object::new_usize(MapWord::FromMap(map).ptr()),
        );
        Relaxed_Store_i32(
            HeapObject::ptr(object.op_arrow() as *const HeapObject)
                .wrapping_add(bytes_to_trim as usize)
                .wrapping_add(kTaggedSize as usize)
                .wrapping_sub(kHeapObjectTag as usize) as *mut i32,
            len.wrapping_sub(elements_to_trim) as i32,
        );
        let new_object = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FixedArrayBase>(
            HeapObject::FromAddress(new_start),
            SourceLocation::CurrentIfDebug(),
        );
        if Isolate::log_object_relocation(Self::isolate(this)) {
            // Notify the heap profiler of change in object layout.
            Self::OnMoveEvent(
                this,
                object.base,
                new_object.base,
                HeapObject::Size(new_object.op_arrow() as *const HeapObject),
            );
        }
        new_object
    }

    /// Trim the given array from the right.
    pub unsafe fn RightTrimArray_ArrayList(
        this: *mut Self,
        object: internal_Tagged_c3d49<ArrayList, Tagged_HeapObject>,
        new_capacity_raw: u32,
        old_capacity_raw: u32,
    ) {
        let new_capacity = new_capacity_raw as i32;
        let old_capacity = old_capacity_raw as i32;
        let bytes_to_trim = old_capacity.wrapping_sub(new_capacity).wrapping_mul(kElementSize);
        // Calculate location of new array end.
        let old_size = TaggedArrayBase_ArrayList_Object_HeapObject::internal_SizeFor_i32_49a29(old_capacity);
        let old_end = object.base.address().wrapping_add(old_size as usize);
        let new_end = old_end.wrapping_sub(bytes_to_trim as usize);
        let clear_slots = MayContainRecordedSlots(object.base);
        // Technically in new space this write might be omitted (except for debug
        // mode which iterates through the heap), but to play safer we still do it.
        // We do not create a filler for objects in a large object space.
        if !HeapLayout::InAnyLargeSpace(object.base) {
            Self::NotifyObjectSizeChange(
                this,
                object.base,
                old_size,
                old_size.wrapping_sub(bytes_to_trim),
                if clear_slots {
                    StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(true)
                } else {
                    StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(false)
                },
            );
            if !FlagValues::black_allocated_pages.to_bool() {
                let filler = HeapObject::FromAddress(new_end);
                // Clear the mark bits of the black area that belongs now to the filler.
                // This is an optimization. The sweeper will release black fillers anyway.
                if IncrementalMarking::black_allocation(Self::incremental_marking(this))
                    && (*Self::marking_state(this)).base.internal_IsMarked_Tagged_HeapObject_const_70ed4(filler)
                {
                    let page = NormalPage::FromAddress(new_end);
                    MarkingBitmap::ClearRange_0(
                        MutablePage::marking_bitmap(page as *mut MutablePage),
                        MarkingBitmap::AddressToIndex(new_end),
                        MarkingBitmap::LimitAddressToIndex(new_end.wrapping_add(bytes_to_trim as usize)),
                    );
                }
            }
        } else if clear_slots {
            // Large objects are not swept, so it is not necessary to clear the
            // recorded slot.
            Relaxed_MemsetTagged_CompressedObjectSlot(
                CompressedObjectSlot::new(new_end).base,
                Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(Tagged_Object::new_usize(
                    kClearedFreeMemoryValue,
                )),
                old_end.wrapping_sub(new_end) / kTaggedSize as usize,
            );
        }
        // Initialize header of the trimmed array. We are storing the new capacity
        // using release store after creating a filler for the left-over space to
        // avoid races with the sweeper thread.
        TaggedArrayBase_ArrayList_Object_HeapObject::internal_set_capacity_u32_ReleaseStoreTag_b62e3(
            object.op_arrow() as *mut TaggedArrayBase_ArrayList_Object_HeapObject,
            new_capacity as u32,
            kReleaseStore,
        );
        // Notify the heap object allocation tracker of change in object layout. The
        // array may not be moved during GC, and size has to be adjusted nevertheless.
        for tracker in rt::each(
            vector_HeapObjectAllocationTracker_ptr::begin(&raw mut (*this).allocation_trackers_).__i_,
            vector_HeapObjectAllocationTracker_ptr::end(&raw mut (*this).allocation_trackers_).__i_,
        ) {
            ((**(*tracker as *const *const HeapObjectAllocationTracker_vtable)).UpdateObjectSizeEvent)(
                *tracker,
                object.base.address(),
                TaggedArrayBase_ArrayList_Object_HeapObject::internal_SizeFor_i32_49a29(new_capacity),
            );
        }
    }

    pub unsafe fn RightTrimArray_ByteArray(
        this: *mut Self,
        object: internal_Tagged_c3d49<ByteArray, Tagged_HeapObject>,
        new_capacity_raw: u32,
        old_capacity_raw: u32,
    ) {
        let new_capacity = new_capacity_raw as i32;
        let old_capacity = old_capacity_raw as i32;
        let bytes_to_trim = old_capacity
            .wrapping_sub(new_capacity)
            .wrapping_mul(crate::src::objects::fixed_primitive_array::kElementSize);
        // Calculate location of new array end.
        let old_size = PrimitiveArrayBase_ByteArray_u8::internal_SizeFor_i32_899b3(old_capacity);
        let old_end = object.base.address().wrapping_add(old_size as usize);
        let new_end = old_end.wrapping_sub(bytes_to_trim as usize);
        let clear_slots = MayContainRecordedSlots(object.base);
        // Technically in new space this write might be omitted (except for debug
        // mode which iterates through the heap), but to play safer we still do it.
        // We do not create a filler for objects in a large object space.
        if !HeapLayout::InAnyLargeSpace(object.base) {
            Self::NotifyObjectSizeChange(
                this,
                object.base,
                old_size,
                old_size.wrapping_sub(bytes_to_trim),
                if clear_slots {
                    StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(true)
                } else {
                    StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(false)
                },
            );
            if !FlagValues::black_allocated_pages.to_bool() {
                let filler = HeapObject::FromAddress(new_end);
                // Clear the mark bits of the black area that belongs now to the filler.
                // This is an optimization. The sweeper will release black fillers anyway.
                if IncrementalMarking::black_allocation(Self::incremental_marking(this))
                    && (*Self::marking_state(this)).base.internal_IsMarked_Tagged_HeapObject_const_70ed4(filler)
                {
                    let page = NormalPage::FromAddress(new_end);
                    MarkingBitmap::ClearRange_0(
                        MutablePage::marking_bitmap(page as *mut MutablePage),
                        MarkingBitmap::AddressToIndex(new_end),
                        MarkingBitmap::LimitAddressToIndex(new_end.wrapping_add(bytes_to_trim as usize)),
                    );
                }
            }
        } else if clear_slots {
            // Large objects are not swept, so it is not necessary to clear the
            // recorded slot.
            Relaxed_MemsetTagged_CompressedObjectSlot(
                CompressedObjectSlot::new(new_end).base,
                Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(Tagged_Object::new_usize(
                    kClearedFreeMemoryValue,
                )),
                old_end.wrapping_sub(new_end) / kTaggedSize as usize,
            );
        }
        // Initialize header of the trimmed array. We are storing the new capacity
        // using release store after creating a filler for the left-over space to
        // avoid races with the sweeper thread.
        PrimitiveArrayBase_ByteArray_u8::set_capacity(
            object.op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8,
            new_capacity as u32,
            kReleaseStore,
        );
        // Notify the heap object allocation tracker of change in object layout. The
        // array may not be moved during GC, and size has to be adjusted nevertheless.
        for tracker in rt::each(
            vector_HeapObjectAllocationTracker_ptr::begin(&raw mut (*this).allocation_trackers_).__i_,
            vector_HeapObjectAllocationTracker_ptr::end(&raw mut (*this).allocation_trackers_).__i_,
        ) {
            ((**(*tracker as *const *const HeapObjectAllocationTracker_vtable)).UpdateObjectSizeEvent)(
                *tracker,
                object.base.address(),
                PrimitiveArrayBase_ByteArray_u8::internal_SizeFor_i32_899b3(new_capacity),
            );
        }
    }

    pub unsafe fn RightTrimArray_FixedArray(
        this: *mut Self,
        object: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        new_capacity_raw: u32,
        old_capacity_raw: u32,
    ) {
        let new_capacity = new_capacity_raw as i32;
        let old_capacity = old_capacity_raw as i32;
        let bytes_to_trim = old_capacity.wrapping_sub(new_capacity).wrapping_mul(kElementSize);
        // Calculate location of new array end.
        let old_size = TaggedArrayBase_FixedArray_Object::internal_SizeFor_i32_c090c(old_capacity);
        let old_end = object.base.address().wrapping_add(old_size as usize);
        let new_end = old_end.wrapping_sub(bytes_to_trim as usize);
        let clear_slots = MayContainRecordedSlots(object.base);
        // Technically in new space this write might be omitted (except for debug
        // mode which iterates through the heap), but to play safer we still do it.
        // We do not create a filler for objects in a large object space.
        if !HeapLayout::InAnyLargeSpace(object.base) {
            Self::NotifyObjectSizeChange(
                this,
                object.base,
                old_size,
                old_size.wrapping_sub(bytes_to_trim),
                if clear_slots {
                    StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(true)
                } else {
                    StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(false)
                },
            );
            if !FlagValues::black_allocated_pages.to_bool() {
                let filler = HeapObject::FromAddress(new_end);
                // Clear the mark bits of the black area that belongs now to the filler.
                // This is an optimization. The sweeper will release black fillers anyway.
                if IncrementalMarking::black_allocation(Self::incremental_marking(this))
                    && (*Self::marking_state(this)).base.internal_IsMarked_Tagged_HeapObject_const_70ed4(filler)
                {
                    let page = NormalPage::FromAddress(new_end);
                    MarkingBitmap::ClearRange_0(
                        MutablePage::marking_bitmap(page as *mut MutablePage),
                        MarkingBitmap::AddressToIndex(new_end),
                        MarkingBitmap::LimitAddressToIndex(new_end.wrapping_add(bytes_to_trim as usize)),
                    );
                }
            }
        } else if clear_slots {
            // Large objects are not swept, so it is not necessary to clear the
            // recorded slot.
            Relaxed_MemsetTagged_CompressedObjectSlot(
                CompressedObjectSlot::new(new_end).base,
                Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(Tagged_Object::new_usize(
                    kClearedFreeMemoryValue,
                )),
                old_end.wrapping_sub(new_end) / kTaggedSize as usize,
            );
        }
        // Initialize header of the trimmed array. We are storing the new capacity
        // using release store after creating a filler for the left-over space to
        // avoid races with the sweeper thread.
        TaggedArrayBase_FixedArray_Object::internal_set_capacity_u32_ReleaseStoreTag_1a95f(
            object.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            new_capacity as u32,
            kReleaseStore,
        );
        // Notify the heap object allocation tracker of change in object layout. The
        // array may not be moved during GC, and size has to be adjusted nevertheless.
        for tracker in rt::each(
            vector_HeapObjectAllocationTracker_ptr::begin(&raw mut (*this).allocation_trackers_).__i_,
            vector_HeapObjectAllocationTracker_ptr::end(&raw mut (*this).allocation_trackers_).__i_,
        ) {
            ((**(*tracker as *const *const HeapObjectAllocationTracker_vtable)).UpdateObjectSizeEvent)(
                *tracker,
                object.base.address(),
                TaggedArrayBase_FixedArray_Object::internal_SizeFor_i32_c090c(new_capacity),
            );
        }
    }

    pub unsafe fn RightTrimArray_FixedDoubleArray(
        this: *mut Self,
        object: internal_Tagged_c3d49<FixedDoubleArray, Tagged_HeapObject>,
        new_capacity_raw: u32,
        old_capacity_raw: u32,
    ) {
        let new_capacity = new_capacity_raw as i32;
        let old_capacity = old_capacity_raw as i32;
        let bytes_to_trim =
            old_capacity.wrapping_sub(new_capacity).wrapping_mul(PrimitiveArrayBase_FixedDoubleArray_f64::kElementSize);
        // Calculate location of new array end.
        let old_size = PrimitiveArrayBase_FixedDoubleArray_f64::internal_SizeFor_i32_1c1a1(old_capacity);
        let old_end = object.base.address().wrapping_add(old_size as usize);
        let new_end = old_end.wrapping_sub(bytes_to_trim as usize);
        let clear_slots = MayContainRecordedSlots(object.base);
        // Technically in new space this write might be omitted (except for debug
        // mode which iterates through the heap), but to play safer we still do it.
        // We do not create a filler for objects in a large object space.
        if !HeapLayout::InAnyLargeSpace(object.base) {
            Self::NotifyObjectSizeChange(
                this,
                object.base,
                old_size,
                old_size.wrapping_sub(bytes_to_trim),
                if clear_slots {
                    StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(true)
                } else {
                    StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(false)
                },
            );
            if !FlagValues::black_allocated_pages.to_bool() {
                let filler = HeapObject::FromAddress(new_end);
                // Clear the mark bits of the black area that belongs now to the filler.
                // This is an optimization. The sweeper will release black fillers anyway.
                if IncrementalMarking::black_allocation(Self::incremental_marking(this))
                    && (*Self::marking_state(this)).base.internal_IsMarked_Tagged_HeapObject_const_70ed4(filler)
                {
                    let page = NormalPage::FromAddress(new_end);
                    MarkingBitmap::ClearRange_0(
                        MutablePage::marking_bitmap(page as *mut MutablePage),
                        MarkingBitmap::AddressToIndex(new_end),
                        MarkingBitmap::LimitAddressToIndex(new_end.wrapping_add(bytes_to_trim as usize)),
                    );
                }
            }
        } else if clear_slots {
            // Large objects are not swept, so it is not necessary to clear the
            // recorded slot.
            Relaxed_MemsetTagged_CompressedObjectSlot(
                CompressedObjectSlot::new(new_end).base,
                Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(Tagged_Object::new_usize(
                    kClearedFreeMemoryValue,
                )),
                old_end.wrapping_sub(new_end) / kTaggedSize as usize,
            );
        }
        // Initialize header of the trimmed array. We are storing the new capacity
        // using release store after creating a filler for the left-over space to
        // avoid races with the sweeper thread.
        PrimitiveArrayBase_FixedDoubleArray_f64::set_capacity(
            object.op_arrow() as *mut PrimitiveArrayBase_FixedDoubleArray_f64,
            new_capacity as u32,
            kReleaseStore,
        );
        // Notify the heap object allocation tracker of change in object layout. The
        // array may not be moved during GC, and size has to be adjusted nevertheless.
        for tracker in rt::each(
            vector_HeapObjectAllocationTracker_ptr::begin(&raw mut (*this).allocation_trackers_).__i_,
            vector_HeapObjectAllocationTracker_ptr::end(&raw mut (*this).allocation_trackers_).__i_,
        ) {
            ((**(*tracker as *const *const HeapObjectAllocationTracker_vtable)).UpdateObjectSizeEvent)(
                *tracker,
                object.base.address(),
                PrimitiveArrayBase_FixedDoubleArray_f64::internal_SizeFor_i32_1c1a1(new_capacity),
            );
        }
    }

    pub unsafe fn RightTrimArray<Array: Copy>(
        this: *mut Self,
        object: internal_Tagged_c3d49<Array, Tagged_HeapObject>,
        new_capacity_raw: u32,
        old_capacity_raw: u32,
    ) {
        let new_capacity = new_capacity_raw as i32;
        let old_capacity = old_capacity_raw as i32;
        // For MaybeObject elements, this function is safe to use only at the end
        // of the mark compact collection: When marking, we record the weak slots,
        // and shrinking invalidates them.
        let bytes_to_trim = old_capacity.wrapping_sub(new_capacity).wrapping_mul(kElementSize);
        // Calculate location of new array end.
        let old_size = TaggedArrayBase_WeakFixedArray_MaybeObject::internal_SizeFor_i32_c74b6(old_capacity);
        let old_end = object.base.address().wrapping_add(old_size as usize);
        let new_end = old_end.wrapping_sub(bytes_to_trim as usize);
        let clear_slots = MayContainRecordedSlots(object.base);
        // Technically in new space this write might be omitted (except for debug
        // mode which iterates through the heap), but to play safer we still do it.
        // We do not create a filler for objects in a large object space.
        if !HeapLayout::InAnyLargeSpace(object.base) {
            Self::NotifyObjectSizeChange(
                this,
                object.base,
                old_size,
                old_size.wrapping_sub(bytes_to_trim),
                if clear_slots {
                    StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(true)
                } else {
                    StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(false)
                },
            );
            if !FlagValues::black_allocated_pages.to_bool() {
                let filler = HeapObject::FromAddress(new_end);
                // Clear the mark bits of the black area that belongs now to the filler.
                // This is an optimization. The sweeper will release black fillers anyway.
                if IncrementalMarking::black_allocation(Self::incremental_marking(this))
                    && (*Self::marking_state(this)).base.internal_IsMarked_Tagged_HeapObject_const_70ed4(filler)
                {
                    let page = NormalPage::FromAddress(new_end);
                    MarkingBitmap::ClearRange_0(
                        MutablePage::marking_bitmap(page as *mut MutablePage),
                        MarkingBitmap::AddressToIndex(new_end),
                        MarkingBitmap::LimitAddressToIndex(new_end.wrapping_add(bytes_to_trim as usize)),
                    );
                }
            }
        } else if clear_slots {
            // Large objects are not swept, so it is not necessary to clear the
            // recorded slot.
            Relaxed_MemsetTagged_CompressedObjectSlot(
                CompressedObjectSlot::new(new_end).base,
                Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(Tagged_Object::new_usize(
                    kClearedFreeMemoryValue,
                )),
                old_end.wrapping_sub(new_end) / kTaggedSize as usize,
            );
        }
        // Initialize header of the trimmed array. We are storing the new capacity
        // using release store after creating a filler for the left-over space to
        // avoid races with the sweeper thread.
        TaggedArrayBase_WeakFixedArray_MaybeObject::internal_set_capacity_u32_ReleaseStoreTag_b9704(
            object.op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            new_capacity as u32,
            kReleaseStore,
        );
        // Notify the heap object allocation tracker of change in object layout. The
        // array may not be moved during GC, and size has to be adjusted nevertheless.
        for tracker in rt::each(
            vector_HeapObjectAllocationTracker_ptr::begin(&raw mut (*this).allocation_trackers_).__i_,
            vector_HeapObjectAllocationTracker_ptr::end(&raw mut (*this).allocation_trackers_).__i_,
        ) {
            ((**(*tracker as *const *const HeapObjectAllocationTracker_vtable)).UpdateObjectSizeEvent)(
                *tracker,
                object.base.address(),
                TaggedArrayBase_WeakFixedArray_MaybeObject::internal_SizeFor_i32_c74b6(new_capacity),
            );
        }
    }

    pub unsafe fn MakeHeapIterable(this: *mut Self, reason: CompleteSweepingReason) {
        Self::EnsureSweepingCompleted(this, heap_sweeping_forced_finalization_mode::kV8Only, reason);
        Self::MakeLinearAllocationAreasIterable(this);
    }

    /// Make all LABs of all threads iterable.
    pub unsafe fn MakeLinearAllocationAreasIterable(this: *mut Self) {
        HeapAllocator::MakeLinearAllocationAreasIterable(Self::allocator(this));
        IsolateSafepoint::internal_IterateLocalHeaps_Lambda_Lambda_40_9a70c(
            Self::safepoint(this),
            Heap_MakeLinearAllocationAreasIterable_Lambda_3298 { _empty: 0 },
        );
        if Isolate::is_shared_space_isolate(Self::isolate(this)) {
            GlobalSafepoint::internal_IterateClientIsolates_Lambda_Lambda_195_f4e10(
                Isolate::global_safepoint(Self::isolate(this)),
                Heap_MakeLinearAllocationAreasIterable_Lambda_3303 { _empty: 0 },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_MakeLinearAllocationAreasIterable_Lambda_3298 {
    pub _empty: u8,
}

impl Heap_MakeLinearAllocationAreasIterable_Lambda_3298 {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        LocalHeap::MakeLinearAllocationAreasIterable(local_heap);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_MakeLinearAllocationAreasIterable_Lambda_3303 {
    pub _empty: u8,
}

impl Heap_MakeLinearAllocationAreasIterable_Lambda_3303 {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        Heap::MakeLinearAllocationAreasIterable(Isolate::heap(client));
    }
}

impl Heap {
    pub unsafe fn FreeLinearAllocationAreas(this: *mut Self) {
        Self::FreeMainThreadLinearAllocationAreas(this);
        IsolateSafepoint::internal_IterateLocalHeaps_Lambda_Lambda_40_c6263(
            Self::safepoint(this),
            Heap_FreeLinearAllocationAreas_Lambda_3313 { _empty: 0 },
        );
        if Isolate::is_shared_space_isolate(Self::isolate(this)) {
            GlobalSafepoint::internal_IterateClientIsolates_Lambda_Lambda_195_38b7e(
                Isolate::global_safepoint(Self::isolate(this)),
                Heap_FreeLinearAllocationAreas_Lambda_3317 { _empty: 0 },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_FreeLinearAllocationAreas_Lambda_3313 {
    pub _empty: u8,
}

impl Heap_FreeLinearAllocationAreas_Lambda_3313 {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        LocalHeap::FreeLinearAllocationAreas(local_heap);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_FreeLinearAllocationAreas_Lambda_3317 {
    pub _empty: u8,
}

impl Heap_FreeLinearAllocationAreas_Lambda_3317 {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        Heap::FreeLinearAllocationAreas(Isolate::heap(client));
    }
}

impl Heap {
    pub unsafe fn FreeMainThreadLinearAllocationAreas(this: *mut Self) {
        HeapAllocator::FreeLinearAllocationAreas(Self::allocator(this));
    }

    /// Enables/Disables black allocation in shared LABs when not using black
    /// allocated pages.
    pub unsafe fn MarkSharedLinearAllocationAreasBlack(this: *mut Self) {
        HeapAllocator::MarkSharedLinearAllocationAreasBlack(Self::allocator(this));
        LocalHeap::MarkSharedLinearAllocationAreasBlack(Self::main_thread_local_heap(this));
        IsolateSafepoint::internal_IterateLocalHeaps_Lambda_Lambda_40_24471(
            Self::safepoint(this),
            Heap_MarkSharedLinearAllocationAreasBlack_Lambda { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_MarkSharedLinearAllocationAreasBlack_Lambda {
    pub _empty: u8,
}

impl Heap_MarkSharedLinearAllocationAreasBlack_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        LocalHeap::MarkSharedLinearAllocationAreasBlack(local_heap);
    }
}

impl Heap {
    /// Free shared LABs and reset freelists.
    pub unsafe fn FreeSharedLinearAllocationAreasAndResetFreeLists(this: *mut Self) {
        HeapAllocator::FreeSharedLinearAllocationAreasAndResetFreeLists(Self::allocator(this));
        LocalHeap::FreeSharedLinearAllocationAreasAndResetFreeLists(Self::main_thread_local_heap(this));
        IsolateSafepoint::internal_IterateLocalHeaps_Lambda_Lambda_40_7c90b(
            Self::safepoint(this),
            Heap_FreeSharedLinearAllocationAreasAndResetFreeLists_Lambda { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_FreeSharedLinearAllocationAreasAndResetFreeLists_Lambda {
    pub _empty: u8,
}

impl Heap_FreeSharedLinearAllocationAreasAndResetFreeLists_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        LocalHeap::FreeSharedLinearAllocationAreasAndResetFreeLists(local_heap);
    }
}

impl Heap {
    pub unsafe fn Unmark(this: *mut Self) {
        let unmark_space = Heap_Unmark_Lambda { _empty: 0 };
        Heap_Unmark_Lambda::internal_call_T_const_3350_e6c7d::<OldSpace>(
            &raw const unmark_space,
            Self::old_space(this),
        );
        Heap_Unmark_Lambda::internal_call_T_const_3350_bd701::<OldLargeObjectSpace>(
            &raw const unmark_space,
            Self::lo_space(this),
        );
        if Isolate::is_shared_space_isolate(Self::isolate(this)) {
            Heap_Unmark_Lambda::internal_call_T_const_3350_e6c7d::<SharedSpace>(
                &raw const unmark_space,
                Self::shared_space(this),
            );
            Heap_Unmark_Lambda::internal_call_T_const_3350_bd701::<SharedLargeObjectSpace>(
                &raw const unmark_space,
                Self::shared_lo_space(this),
            );
        }
        {
            let _scope = rt::scoped(RwxMemoryWriteScope::new(c"For writing flags.".as_ptr()));
            Heap_Unmark_Lambda::internal_call_T_const_3350_e6c7d::<CodeSpace>(
                &raw const unmark_space,
                Self::code_space(this),
            );
            Heap_Unmark_Lambda::internal_call_T_const_3350_bd701::<CodeLargeObjectSpace>(
                &raw const unmark_space,
                Self::code_lo_space(this),
            );
        }
        Heap_Unmark_Lambda::internal_call_T_const_3350_e6c7d::<TrustedSpace>(
            &raw const unmark_space,
            Self::trusted_space(this),
        );
        Heap_Unmark_Lambda::internal_call_T_const_3350_bd701::<TrustedLargeObjectSpace>(
            &raw const unmark_space,
            Self::trusted_lo_space(this),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_Unmark_Lambda {
    pub _empty: u8,
}

impl Heap_Unmark_Lambda {
    #[inline]
    pub unsafe fn internal_call_T_const_3350_bd701<space_auto: Copy>(this: *const Self, space: *mut space_auto) {
        let mut begin_1 = LargeObjectSpace::begin(space as *mut LargeObjectSpace);
        let end_1 = LargeObjectSpace::end(space as *mut LargeObjectSpace);
        while begin_1.internal_op_ne_T_const_55b61(end_1) {
            let page = PageIteratorImpl::<LargePage, *mut LargePage>::op_deref(&raw mut begin_1);
            MarkingBitmap::Clear_1(MutablePage::marking_bitmap(page as *mut MutablePage));
            MutablePage::SetMajorGCInProgress(page as *mut MutablePage);
            MutablePage::SetLiveBytes(page as *mut MutablePage, 0);
            PageIteratorImpl::<LargePage, *mut LargePage>::internal_op_inc_79d15(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn internal_call_T_const_3350_e6c7d<space_auto: Copy>(this: *const Self, space: *mut space_auto) {
        let mut begin_1 = PagedSpaceBase::begin(space as *mut PagedSpaceBase);
        let end_1 = PagedSpaceBase::end(space as *mut PagedSpaceBase);
        while begin_1.internal_op_ne_T_const_55b61(end_1) {
            let page = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_1);
            MarkingBitmap::Clear_1(MutablePage::marking_bitmap(page as *mut MutablePage));
            MutablePage::SetMajorGCInProgress(page as *mut MutablePage);
            MutablePage::SetLiveBytes(page as *mut MutablePage, 0);
            PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_1);
        }
    }
}

impl Heap {
    pub unsafe fn DeactivateMajorGCInProgressFlag(this: *mut Self) {
        let deactivate_space = Heap_DeactivateMajorGCInProgressFlag_Lambda { _empty: 0 };
        Heap_DeactivateMajorGCInProgressFlag_Lambda::internal_call_T_const_3380_6ce0b::<OldSpace>(
            &raw const deactivate_space,
            Self::old_space(this),
        );
        Heap_DeactivateMajorGCInProgressFlag_Lambda::internal_call_T_const_3380_a9079::<OldLargeObjectSpace>(
            &raw const deactivate_space,
            Self::lo_space(this),
        );
        {
            let _scope = rt::scoped(RwxMemoryWriteScope::new(c"For writing flags.".as_ptr()));
            Heap_DeactivateMajorGCInProgressFlag_Lambda::internal_call_T_const_3380_6ce0b::<CodeSpace>(
                &raw const deactivate_space,
                Self::code_space(this),
            );
            Heap_DeactivateMajorGCInProgressFlag_Lambda::internal_call_T_const_3380_a9079::<CodeLargeObjectSpace>(
                &raw const deactivate_space,
                Self::code_lo_space(this),
            );
        }
        if Isolate::is_shared_space_isolate(Self::isolate(this)) {
            Heap_DeactivateMajorGCInProgressFlag_Lambda::internal_call_T_const_3380_6ce0b::<SharedSpace>(
                &raw const deactivate_space,
                Self::shared_space(this),
            );
            Heap_DeactivateMajorGCInProgressFlag_Lambda::internal_call_T_const_3380_a9079::<SharedLargeObjectSpace>(
                &raw const deactivate_space,
                Self::shared_lo_space(this),
            );
        }
        Heap_DeactivateMajorGCInProgressFlag_Lambda::internal_call_T_const_3380_6ce0b::<TrustedSpace>(
            &raw const deactivate_space,
            Self::trusted_space(this),
        );
        Heap_DeactivateMajorGCInProgressFlag_Lambda::internal_call_T_const_3380_a9079::<TrustedLargeObjectSpace>(
            &raw const deactivate_space,
            Self::trusted_lo_space(this),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_DeactivateMajorGCInProgressFlag_Lambda {
    pub _empty: u8,
}

impl Heap_DeactivateMajorGCInProgressFlag_Lambda {
    #[inline]
    pub unsafe fn internal_call_T_const_3380_a9079<space_auto: Copy>(this: *const Self, space: *mut space_auto) {
        let mut begin_1 = LargeObjectSpace::begin(space as *mut LargeObjectSpace);
        let end_1 = LargeObjectSpace::end(space as *mut LargeObjectSpace);
        while begin_1.internal_op_ne_T_const_55b61(end_1) {
            let metadata = PageIteratorImpl::<LargePage, *mut LargePage>::op_deref(&raw mut begin_1);
            MutablePage::ResetMajorGCInProgress(metadata as *mut MutablePage);
            PageIteratorImpl::<LargePage, *mut LargePage>::internal_op_inc_79d15(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn internal_call_T_const_3380_6ce0b<space_auto: Copy>(this: *const Self, space: *mut space_auto) {
        let mut begin_1 = PagedSpaceBase::begin(space as *mut PagedSpaceBase);
        let end_1 = PagedSpaceBase::end(space as *mut PagedSpaceBase);
        while begin_1.internal_op_ne_T_const_55b61(end_1) {
            let metadata = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_1);
            MutablePage::ResetMajorGCInProgress(metadata as *mut MutablePage);
            PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_1);
        }
    }
}

pub unsafe fn ComputeMutatorUtilizationImpl(mutator_speed: f64, mut gc_speed: __Cr_optional_15d95<f64>) -> f64 {
    let kConservativeGcSpeedInBytesPerMillisecond: f64 = 2e05;
    if !gc_speed.__Cr_to_bool_const_b2e93() {
        gc_speed = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(kConservativeGcSpeedInBytesPerMillisecond);
    }
    // Derivation:
    // mutator_utilization = mutator_time / (mutator_time + gc_time)
    // mutator_time = 1 / mutator_speed
    // gc_time = 1 / gc_speed
    // mutator_utilization = (1 / mutator_speed) /
    //                       (1 / mutator_speed + 1 / gc_speed)
    // mutator_utilization = gc_speed / (mutator_speed + gc_speed)
    *__Cr_optional_15d95::<f64>::__Cr_op_deref_67575(&raw mut gc_speed)
        / (mutator_speed + *__Cr_optional_15d95::<f64>::__Cr_op_deref_67575(&raw mut gc_speed))
}

impl Heap {
    pub unsafe fn ComputeMutatorUtilization(
        this: *mut Self,
        tag: *const i8,
        mutator_speed: f64,
        gc_speed: __Cr_optional_15d95<f64>,
    ) -> f64 {
        let result = ComputeMutatorUtilizationImpl(mutator_speed, gc_speed);
        if (*v8_flags.p()).trace_mutator_utilization.to_bool() {
            Isolate::PrintWithTimestamp(
                Self::isolate(this),
                c"%s mutator utilization = %.3f (mutator_speed=%.f, gc_speed=%.f)\n".as_ptr(),
                rt::va!(
                    tag,
                    result,
                    mutator_speed,
                    __Cr_optional_15d95::<f64>::value_or_i32_ref_const_557(&raw const gc_speed, &mut 0)
                ),
            );
        }
        result
    }

    pub unsafe fn HasLowYoungGenerationAllocationRate(this: *mut Self) -> bool {
        let mu = Self::ComputeMutatorUtilization(
            this,
            c"Young generation".as_ptr(),
            GCTracer::NewSpaceAllocationThroughputInBytesPerMillisecond(Self::tracer(this)),
            GCTracer::YoungGenerationSpeedInBytesPerMillisecond(Self::tracer(this), kOnlyAtomicPause),
        );
        let kHighMutatorUtilization: f64 = 0.993;
        mu > kHighMutatorUtilization
    }

    pub unsafe fn HasLowOldGenerationAllocationRate(this: *mut Self) -> bool {
        let mu = Self::ComputeMutatorUtilization(
            this,
            c"Old generation".as_ptr(),
            GCTracer::OldGenerationAllocationThroughputInBytesPerMillisecond(Self::tracer(this)),
            GCTracer::OldGenerationSpeedInBytesPerMillisecond(Self::tracer(this)),
        );
        let kHighMutatorUtilization: f64 = 0.993;
        mu > kHighMutatorUtilization
    }

    pub unsafe fn HasLowEmbedderAllocationRate(this: *mut Self) -> bool {
        let mu = Self::ComputeMutatorUtilization(
            this,
            c"Embedder".as_ptr(),
            GCTracer::EmbedderAllocationThroughputInBytesPerMillisecond(Self::tracer(this)),
            GCTracer::EmbedderSpeedInBytesPerMillisecond(Self::tracer(this)),
        );
        let kHighMutatorUtilization: f64 = 0.993;
        mu > kHighMutatorUtilization
    }

    pub unsafe fn HasLowAllocationRate(this: *mut Self) -> bool {
        Self::HasLowYoungGenerationAllocationRate(this)
            && Self::HasLowOldGenerationAllocationRate(this)
            && Self::HasLowEmbedderAllocationRate(this)
    }

    pub unsafe fn OldGenerationSpaceAvailable(this: *mut Self) -> usize {
        let bytes = Self::OldGenerationConsumedBytes(this);
        if HeapLimits::old_generation_allocation_limit(Self::limits(this)) <= bytes {
            return 0;
        }
        HeapLimits::old_generation_allocation_limit(Self::limits(this)).wrapping_sub(bytes)
    }

    pub unsafe fn GlobalSpaceAvailable(this: *mut Self) -> usize {
        let global_size = Self::GlobalConsumedBytes(this);
        let global_limit = HeapLimits::global_allocation_limit(Self::limits(this));
        if global_size < global_limit { global_limit.wrapping_sub(global_size) } else { 0 }
    }

    pub unsafe fn IsIneffectiveMarkCompact(
        this: *mut Self,
        old_generation_size: usize,
        global_size: usize,
        mutator_utilization: f64,
    ) -> bool {
        let mut high_heap_ratio = old_generation_size as f64
            >= (*v8_flags.p()).ineffective_gc_size_threshold.to_f64()
                * HeapLimits::max_old_generation_size(Self::limits(this)) as f64;
        if (*v8_flags.p()).enforce_global_heap_limit.to_bool() {
            high_heap_ratio |= global_size as f64
                >= (*v8_flags.p()).ineffective_gc_size_threshold.to_f64()
                    * HeapLimits::max_global_memory_size(Self::limits(this)) as f64;
        }
        high_heap_ratio && mutator_utilization < (*v8_flags.p()).ineffective_gc_mutator_utilization_threshold.to_f64()
    }
}

pub const kMaxConsecutiveIneffectiveMarkCompacts: i32 = 4;

impl Heap {
    pub unsafe fn CheckIneffectiveMarkCompact(
        this: *mut Self,
        old_generation_size: usize,
        global_size: usize,
        mutator_utilization: f64,
    ) {
        if !(*v8_flags.p()).detect_ineffective_gcs_near_heap_limit.to_bool() {
            return;
        }
        if !Self::IsIneffectiveMarkCompact(this, old_generation_size, global_size, mutator_utilization) {
            atomic_i32::op_assign(&raw mut (*this).consecutive_ineffective_mark_compacts_, 0);
            return;
        }
        if __Cr___atomic_base_b8bb1::<i32>::__Cr_op_inc_99247(
            &raw mut (*this).consecutive_ineffective_mark_compacts_.base,
        ) == kMaxConsecutiveIneffectiveMarkCompacts
        {
            if Self::InvokeNearHeapLimitCallback(this) {
                // The callback increased the heap limit.
                atomic_i32::op_assign(&raw mut (*this).consecutive_ineffective_mark_compacts_, 0);
                return;
            }
            if (*v8_flags.p()).heap_snapshot_on_oom.to_bool() && !Isolate::has_active_deserializer(Self::isolate(this))
            {
                HeapProfiler::WriteSnapshotToDiskAfterGC(
                    Self::heap_profiler(this),
                    HeapProfiler::GetDefaultHeapSnapshotOptionsForTestingUsage(),
                );
            }
            Self::FatalProcessOutOfMemory(this, c"Ineffective mark-compacts near heap limit".as_ptr());
        }
    }

    pub unsafe fn HasHighFragmentation(this: *mut Self) -> bool {
        let used = Self::OldGenerationSizeOfObjects(this);
        let committed = Self::CommittedOldGenerationMemory(this);
        // Background thread allocation could result in committed memory being less
        // than used memory in some situations.
        if committed < used {
            return false;
        }
        let kSlack = (16 * MB) as usize;
        // Fragmentation is high if committed > 2 * used + kSlack.
        // Rewrite the expression to avoid overflow.
        committed.wrapping_sub(used) > used.wrapping_add(kSlack)
    }

    pub unsafe fn ShouldOptimizeForMemoryUsage(this: *mut Self) -> bool {
        let kOldGenerationSlack = HeapLimits::max_old_generation_size(Self::limits(this)) / 8;
        Isolate::priority(Self::isolate(this)) == isolate_priority::kBestEffort
            || Isolate::MemorySaverModeEnabled(Self::isolate(this))
            || Self::HighMemoryPressure(this)
            || !Self::CanExpandOldGeneration(this, kOldGenerationSlack)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActivateMemoryReducerTask {
    pub base: CancelableTask,
    pub heap_: *mut Heap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActivateMemoryReducerTask_vtable {
    pub destroy: unsafe fn(*mut ActivateMemoryReducerTask),
    pub delete: unsafe fn(*mut ActivateMemoryReducerTask),
    pub Run: unsafe fn(*mut ActivateMemoryReducerTask),
    pub RunInternal: unsafe fn(*mut ActivateMemoryReducerTask),
}

pub static ActivateMemoryReducerTask_VTABLE: rt::Const<(
    rt::VTable<ActivateMemoryReducerTask_vtable>,
    rt::VTable<Task_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ActivateMemoryReducerTask_vtable {
            destroy: ActivateMemoryReducerTask::dtor,
            delete: |p0| unsafe {
                ActivateMemoryReducerTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run(p0 as *mut CancelableTask) },
            RunInternal: ActivateMemoryReducerTask::RunInternal,
        },
    },
    rt::VTable {
        offset_to_top: -32,
        type_info: std::ptr::null(),
        slots: Task_vtable {
            destroy: |p0| unsafe {
                ActivateMemoryReducerTask::dtor((p0 as *mut u8).sub(32) as *mut ActivateMemoryReducerTask)
            },
            delete: |p0| unsafe {
                ActivateMemoryReducerTask::dtor((p0 as *mut u8).sub(32) as *mut ActivateMemoryReducerTask);
                rt::operator_delete((p0 as *mut u8).sub(32) as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run((p0 as *mut u8).sub(32) as *mut CancelableTask) },
        },
    },
));

impl ActivateMemoryReducerTask {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        CancelableTask::ctor(this as *mut CancelableTask, Heap::isolate(heap));
        (*this).base.base_Cancelable.vptr = &raw const ActivateMemoryReducerTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const ActivateMemoryReducerTask_VTABLE.0.1.slots as *const rt::Table;
        (*this).heap_ = heap;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTask::dtor(this as *mut CancelableTask); }

    /// v8::internal::CancelableTask overrides.
    #[inline]
    pub unsafe fn RunInternal(this: *mut Self) { Heap::ActivateMemoryReducerIfNeededOnMainThread((*this).heap_); }
}

impl Heap {
    pub unsafe fn ActivateMemoryReducerIfNeeded(this: *mut Self) {
        if op_eq::<MemoryReducerBase, __Cr_default_delete_b7b17<MemoryReducerBase>>(
            (*this).memory_reducer_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            return;
        }
        // This method may be called from any thread. Post a task to run it on the
        // isolate's main thread to avoid synchronization.
        TaskRunner::PostTask(
            (*this).task_runner_.op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_5577(&mut rt::scoped(make_unique_ActivateMemoryReducerTask_0(this)).0),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6ae14.p() }),
        );
    }

    pub unsafe fn ActivateMemoryReducerIfNeededOnMainThread(this: *mut Self) {
        // Only trigger this if we are still backgrounded.
        if !Isolate::is_backgrounded(Self::isolate(this)) {
            return;
        }
        // Activate memory reducer when switching to background if
        // - there was no mark compact since the start.
        // - the committed memory can be potentially reduced.
        // 2 pages for the old, code, and map space + 1 page for new space.
        let kMinCommittedMemory: i32 = 7 * NormalPage::kPageSize;
        if (*v8_flags.p()).memory_reducer_limit_based.to_bool()
            || ((*this).ms_count_ == 0 && Self::CommittedMemory(this) > kMinCommittedMemory as usize)
        {
            let this_1 = (*this).memory_reducer_.op_arrow();
            ((**(this_1 as *const *const MemoryReducerBase_vtable)).NotifyPossibleGarbage)(this_1);
        }
    }

    pub unsafe fn ShouldResizeNewSpace(this: *mut Self) -> Heap_ResizeNewSpaceMode {
        if Self::ShouldReduceMemory(this) {
            return if (*v8_flags.p()).predictable.to_bool() {
                heap_resize_new_space_mode::kNone
            } else {
                heap_resize_new_space_mode::kShrink
            };
        }
        let allocation_throughput = GCTracer::AllocationThroughputInBytesPerMillisecond((*this).tracer_.op_arrow());
        let should_shrink = !(*v8_flags.p()).predictable.to_bool()
            && allocation_throughput != 0.0
            && allocation_throughput < Heap_ShouldResizeNewSpace_kLowAllocationThroughput as f64;
        // With a high survival rate, a single scavenge cannot reach the default
        // growing threshold as the young generation capacity excludes page headers.
        // Grow right away in this case to avoid scavenging repeatedly a young
        // generation that is too small for the live objects.
        let should_grow = ((**((*this).new_space_ as *const *const NewSpace_vtable)).TotalCapacity)((*this).new_space_)
            < ((**((*this).new_space_ as *const *const NewSpace_vtable)).MaximumCapacity)((*this).new_space_)
            && (Self::ShouldGrowYoungGenerationFast(this)
                || (*this).survived_since_last_expansion_
                    > ((**((*this).new_space_ as *const *const NewSpace_vtable)).TotalCapacity)((*this).new_space_));
        if should_grow {
            (*this).survived_since_last_expansion_ = 0;
        }
        if should_grow == should_shrink {
            return heap_resize_new_space_mode::kNone;
        }
        if should_grow { heap_resize_new_space_mode::kGrow } else { heap_resize_new_space_mode::kShrink }
    }
}

pub const Heap_ShouldResizeNewSpace_kLowAllocationThroughput: usize = 1000;

pub unsafe fn ComputeReducedNewSpaceSize(new_space: *mut NewSpace) -> usize {
    let new_capacity: usize = ((**(new_space as *const *const NewSpace_vtable)).MinimumCapacity)(new_space).max(
        2usize.wrapping_mul(((**(new_space as *const *const BaseSpace_vtable)).Size)(new_space as *const BaseSpace)),
    );
    let rounded_new_capacity = RoundUp_usize(new_capacity, NormalPage::kPageSize as isize);
    ((**(new_space as *const *const NewSpace_vtable)).TotalCapacity)(new_space).min(rounded_new_capacity)
}

impl Heap {
    pub unsafe fn StartResizeNewSpace(this: *mut Self) {
        (*this).resize_new_space_mode_ = Self::ShouldResizeNewSpace(this);
        if (*this).resize_new_space_mode_ == heap_resize_new_space_mode::kShrink {
            let reduced_capacity = ComputeReducedNewSpaceSize(Self::new_space(this));
            PagedNewSpace::StartShrinking(Self::paged_new_space(this), reduced_capacity);
        }
    }

    pub unsafe fn ResizeNewSpace(this: *mut Self) {
        let mode: Heap_ResizeNewSpaceMode = if (*v8_flags.p()).minor_ms.to_bool() {
            (*this).resize_new_space_mode_
        } else {
            Self::ShouldResizeNewSpace(this)
        };
        (*this).resize_new_space_mode_ = heap_resize_new_space_mode::kNone;
        match mode {
            heap_resize_new_space_mode::kShrink => {
                Self::ReduceNewSpaceSize(this);
            }
            heap_resize_new_space_mode::kGrow => {
                Self::ExpandNewSpaceSize(this);
            }
            heap_resize_new_space_mode::kNone => {}
            _ => {}
        }
    }

    pub unsafe fn ReduceNewSpaceSizeForTesting(this: *mut Self) { Self::ReduceNewSpaceSize(this); }

    pub unsafe fn ExpandNewSpaceSizeForTesting(this: *mut Self) { Self::ExpandNewSpaceSize(this); }

    pub unsafe fn ExpandNewSpaceSize(this: *mut Self) {
        // Grow the size of new space if there is room to grow, and enough data
        // has survived scavenge since the last expansion.
        let mut growth_factor = (*v8_flags.p()).semi_space_growth_factor.to_i32() as usize;
        if Self::ShouldGrowYoungGenerationFast(this) {
            growth_factor = growth_factor.wrapping_mul(2);
        }
        let suggested_capacity = growth_factor.wrapping_mul(((**((*this).new_space_
            as *const *const NewSpace_vtable))
            .TotalCapacity)((*this).new_space_));
        let chosen_capacity = suggested_capacity
            .min(((**((*this).new_space_ as *const *const NewSpace_vtable)).MaximumCapacity)((*this).new_space_));
        if chosen_capacity
            > ((**((*this).new_space_ as *const *const NewSpace_vtable)).TotalCapacity)((*this).new_space_)
        {
            ((**((*this).new_space_ as *const *const NewSpace_vtable)).Grow)((*this).new_space_, chosen_capacity);
            NewLargeObjectSpace::SetCapacity(Self::new_lo_space(this), {
                let this_1 = Self::new_space(this) as *const NewSpace;
                ((**(this_1 as *const *const NewSpace_vtable)).TotalCapacity)(this_1)
            });
        }
    }

    pub unsafe fn ReduceNewSpaceSize(this: *mut Self) {
        // Shrinking indicates a low allocation rate or memory reduction. The
        // survival rate of earlier scavenges is not indicative anymore.
        (*this).high_young_generation_survival_rate_ = false;
        if !(*v8_flags.p()).minor_ms.to_bool() {
            let reduced_capacity = ComputeReducedNewSpaceSize(Self::new_space(this));
            SemiSpaceNewSpace::Shrink(Self::semi_space_new_space(this), reduced_capacity);
        } else {
            // MinorMS starts shrinking new space as part of sweeping.
            PagedNewSpace::FinishShrinking(Self::paged_new_space(this));
        }
        NewLargeObjectSpace::SetCapacity((*this).new_lo_space_, {
            let this_1 = Self::new_space(this) as *const NewSpace;
            ((**(this_1 as *const *const NewSpace_vtable)).TotalCapacity)(this_1)
        });
    }

    pub unsafe fn NewSpaceSize(this: *mut Self) -> usize {
        if FlagValues::sticky_mark_bits.to_bool() {
            return StickySpace::young_objects_size(Self::sticky_space(this));
        }
        if !Self::new_space(this).is_null() {
            let this_1 = Self::new_space(this) as *const BaseSpace;
            ((**(this_1 as *const *const BaseSpace_vtable)).Size)(this_1)
        } else {
            0
        }
    }

    pub unsafe fn NewSpaceCapacity(this: *const Self) -> usize {
        if FlagValues::sticky_mark_bits.to_bool() {
            return PagedSpaceBase::Capacity(Self::sticky_space(this) as *const PagedSpaceBase)
                .wrapping_sub(StickySpace::young_objects_size(Self::sticky_space(this)));
        }
        if !Self::new_space(this).is_null() {
            let this_1 = Self::new_space(this) as *const NewSpace;
            ((**(this_1 as *const *const NewSpace_vtable)).Capacity)(this_1)
        } else {
            0
        }
    }

    pub unsafe fn NewSpaceTargetCapacity(this: *const Self) -> usize {
        if FlagValues::sticky_mark_bits.to_bool() {
            // TODO(333906585): Adjust target capacity for new sticky-space.
            return PagedSpaceBase::Capacity(Self::sticky_space(this) as *const PagedSpaceBase)
                .wrapping_sub(StickySpace::young_objects_size(Self::sticky_space(this)));
        }
        if !Self::new_space(this).is_null() {
            let this_1 = Self::new_space(this) as *const NewSpace;
            ((**(this_1 as *const *const NewSpace_vtable)).TotalCapacity)(this_1)
        } else {
            0
        }
    }

    pub unsafe fn FinalizeIncrementalMarkingAtomically(this: *mut Self, gc_reason: GarbageCollectionReason) {
        Self::CollectAllGarbage(
            this,
            (*this).current_gc_flags_,
            gc_reason,
            (*this).current_gc_callback_flags_,
            StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
        );
    }

    pub unsafe fn FinalizeIncrementalMarkingAtomicallyIfRunning(this: *mut Self, gc_reason: GarbageCollectionReason) {
        if !IncrementalMarking::IsStopped(Self::incremental_marking(this)) {
            Self::FinalizeIncrementalMarkingAtomically(this, gc_reason);
        }
    }

    pub unsafe fn InvokeIncrementalMarkingPrologueCallbacks(this: *mut Self) {
        let _state = rt::scoped(VMState::<6>::new((*this).isolate_));
        Self::CallGCPrologueCallbacks(
            this,
            kGCTypeIncrementalMarking,
            kNoGCCallbackFlags,
            GCTracer_Scope::MC_INCREMENTAL_EXTERNAL_PROLOGUE,
        );
    }

    pub unsafe fn InvokeIncrementalMarkingEpilogueCallbacks(this: *mut Self) {
        let _state = rt::scoped(VMState::<6>::new((*this).isolate_));
        Self::CallGCEpilogueCallbacks(
            this,
            kGCTypeIncrementalMarking,
            kNoGCCallbackFlags,
            GCTracer_Scope::MC_INCREMENTAL_EXTERNAL_EPILOGUE,
        );
    }
}

rt::thread_local! { pub static pending_layout_change_object_address: usize; }

/// Invalidates slots for external and CppHeap pointers. These are pointers in
/// tables that can get compacted/evacuated and thus have to maintain information
/// about whether a slot is valid. Note that it's fine to overwrite slots with
/// new valid handles. Invalidaton is only necessary when the object
/// representation changes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerSlotInvalidator {
    pub base: HeapVisitor<ExternalPointerSlotInvalidator>,
    pub isolate_: *mut Isolate,
    pub target_: Tagged_HeapObject,
    pub num_invalidated_slots: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerSlotInvalidator_vtable {
    pub destroy: unsafe fn(*mut ExternalPointerSlotInvalidator),
    pub delete: unsafe fn(*mut ExternalPointerSlotInvalidator),
    pub VisitPointers: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, usize),
    pub VisitTrustedPointer:
        unsafe fn(*mut ExternalPointerSlotInvalidator, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, usize),
    pub VisitTrustedPointerTableEntry: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut ExternalPointerSlotInvalidator, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut ExternalPointerSlotInvalidator, usize),
}

pub static ExternalPointerSlotInvalidator_VTABLE: rt::Const<(rt::VTable<ExternalPointerSlotInvalidator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExternalPointerSlotInvalidator_vtable {
            destroy: ExternalPointerSlotInvalidator::dtor,
            delete: |p0| unsafe {
                ExternalPointerSlotInvalidator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointers: |p0, p1, p2, p3| unsafe {
                ExternalPointerSlotInvalidator::VisitPointers(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointers_2: |p0, p1, p2, p3| unsafe {
                ExternalPointerSlotInvalidator::VisitPointers_CompressedMaybeObjectSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
                ExternalPointerSlotInvalidator::VisitInstructionStreamPointer(
                    p0,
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
                ObjectVisitor::VisitPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitPointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitPointer_CompressedMaybeObjectSlot(
                    p0 as *mut ObjectVisitor,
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
                ObjectVisitor::VisitCodeTarget(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitEmbeddedPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitEmbeddedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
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
                ExternalPointerSlotInvalidator::VisitExternalPointer(p0, rt::same_bytes(p1), p2)
            },
            VisitCppHeapPointer: |p0, p1, p2| unsafe {
                ExternalPointerSlotInvalidator::VisitCppHeapPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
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
                ExternalPointerSlotInvalidator::VisitMapPointer(p0, rt::same_bytes(p1))
            },
        },
    },));

impl ExternalPointerSlotInvalidator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapVisitor::<Self>::internal_dtor_b2aed(this as *mut HeapVisitor<Self>); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self {
            base: HeapVisitor::<Self>::internal_new_Isolate_ptr_e27a6(isolate),
            isolate_: isolate,
            target_: Tagged_HeapObject::new(),
            num_invalidated_slots: 0,
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const ExternalPointerSlotInvalidator_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
    }

    #[inline]
    pub unsafe fn VisitPointers_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
    }

    #[inline]
    pub unsafe fn VisitInstructionStreamPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
    ) {
    }

    #[inline]
    pub unsafe fn VisitMapPointer(this: *mut Self, host: Tagged_HeapObject) {}

    #[inline]
    pub unsafe fn VisitExternalPointer(this: *mut Self, host: Tagged_HeapObject, slot: ExternalPointerSlot) {
        let space = IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &mut IsolateForSandbox::new_Isolate((*this).isolate_),
            slot.tag_range(),
            host.address(),
        );
        ExternalPointerTable_Space::NotifyExternalPointerFieldInvalidated(space, slot.base.address(), slot.tag_range());
        (*this).num_invalidated_slots = (*this).num_invalidated_slots.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn VisitCppHeapPointer(this: *mut Self, host: Tagged_HeapObject, slot: CppHeapPointerSlot) {
        let space = Heap::cpp_heap_pointer_space(Isolate::heap((*this).isolate_));
        CppHeapPointerTable_Space::NotifyCppHeapPointerFieldInvalidated(space, slot.base.address());
        (*this).num_invalidated_slots = (*this).num_invalidated_slots.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn Visit(this: *mut Self, target: Tagged_HeapObject) -> i32 {
        (*this).target_ = target;
        (*this).num_invalidated_slots = 0;
        HeapVisitor::<Self>::internal_Visit_Tagged_HeapObject_94ede(this as *mut HeapVisitor<Self>, target);
        (*this).num_invalidated_slots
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
    /// do this, pass HasExternalPointerSlots::kYes.
    pub unsafe fn NotifyObjectLayoutChange(
        this: *mut Self,
        object: Tagged_HeapObject,
        p2: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
        invalidate_recorded_slots: StrongAlias<InvalidateRecordedSlotsTag, bool>,
        invalidate_external_pointer_slots: StrongAlias<InvalidateExternalPointerSlotsTag, bool>,
        new_size: i32,
    ) {
        if *StrongAlias::<InvalidateRecordedSlotsTag, bool>::to_bool_ref(&raw const invalidate_recorded_slots) {
            let may_contain_recorded_slots = MayContainRecordedSlots(object);
            let page = MutablePage::FromHeapObject(Self::isolate(this), object);
            // Do not remove the recorded slot in the map word as this one can never be
            // invalidated.
            let clear_range_start = object.address().wrapping_add(kTaggedSize as usize);
            // Only slots in the range of the new object size (which is potentially
            // smaller than the original one) can be invalidated. Clearing of recorded
            // slots up to the original object size even conflicts with concurrent
            // sweeping.
            let clear_range_end = object.address().wrapping_add(new_size as usize);
            if IncrementalMarking::IsMarking(Self::incremental_marking(this)) {
                ObjectLock::Lock(Self::isolate(this), object);
                *pending_layout_change_object_address.p() = object.address();
                if may_contain_recorded_slots && IncrementalMarking::IsCompacting(Self::incremental_marking(this)) {
                    RememberedSet::<2>::RemoveRange::<2>(page, clear_range_start, clear_range_end, KEEP_EMPTY_BUCKETS);
                }
            }
            if may_contain_recorded_slots {
                RememberedSet::<0>::RemoveRange::<0>(page, clear_range_start, clear_range_end, KEEP_EMPTY_BUCKETS);
                RememberedSet::<1>::RemoveRange::<1>(page, clear_range_start, clear_range_end, KEEP_EMPTY_BUCKETS);
                RememberedSet::<3>::RemoveRange::<3>(page, clear_range_start, clear_range_end, KEEP_EMPTY_BUCKETS);
            }
        }
        // During pointer table compaction, the external and cpp heap pointer tables
        // record addresses of fields that index into the pointer tables. As
        // such, they need to be informed when such a field is invalidated.
        if base_op_eq_T_T_b5b25::<InvalidateExternalPointerSlotsTag>(
            invalidate_external_pointer_slots,
            StrongAlias::<InvalidateExternalPointerSlotsTag, bool>::base_new_T_68e01(true),
        ) {
            // Currently, the only time this function receives
            // InvalidateExternalPointerSlots{true} is when an external string
            // transitions to a thin string.
            let mut slot_invalidator = ExternalPointerSlotInvalidator::new(Self::isolate(this));
            ExternalPointerSlotInvalidator::Visit(&raw mut slot_invalidator, object);
            // During concurrent marking for a minor GC, the heap also builds up a
            // RememberedSet of external pointer field locations, and uses that set to
            // evacuate external pointer table entries when promoting objects.  Here we
            // would need to invalidate that set too; until we do, assert that
            // NotifyObjectLayoutChange is never called on young objects.
            rt::check!(
                !HeapLayout::InYoungGeneration_Tagged_HeapObject(object),
                V8_Fatal,
                c"!HeapLayout::InYoungGeneration(object)"
            );
        }
    }

    pub unsafe fn NotifyObjectLayoutChangeDone(object: Tagged_HeapObject) {
        if *pending_layout_change_object_address.p() != kNullAddress {
            ObjectLock::Unlock(Isolate::Current(), object);
            *pending_layout_change_object_address.p() = kNullAddress;
        }
    }

    /// The runtime uses this function to inform the GC of object size changes. The
    /// GC will fill this area with a filler object and might clear recorded slots
    /// in that area.
    pub unsafe fn NotifyObjectSizeChange(
        this: *mut Self,
        object: Tagged_HeapObject,
        mut old_size: i32,
        mut new_size: i32,
        clear_recorded_slots: StrongAlias<ClearRecordedSlotsTag, bool>,
    ) {
        old_size = old_size;
        new_size = new_size;
        if new_size == old_size {
            return;
        }
        let current = LocalHeap::TryGetCurrent() as *const LocalHeap;
        let is_non_main_thread = !current.is_null() && !LocalHeap::is_main_thread(current);
        let verify_no_slots_recorded: StrongAlias<VerifyNoSlotsRecordedTag, bool> = if !is_non_main_thread {
            StrongAlias::<VerifyNoSlotsRecordedTag, bool>::base_new_T_68e01(true)
        } else {
            StrongAlias::<VerifyNoSlotsRecordedTag, bool>::base_new_T_68e01(false)
        };
        let clear_memory_mode = StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false);
        let filler = object.address().wrapping_add(new_size as usize);
        let filler_size = old_size.wrapping_sub(new_size);
        {
            let mut t_1 = rt::room!(WritableFreeSpace);
            WritableFreeSpace::ForNonExecutableMemory(&raw mut t_1, filler, filler_size as usize);
            Self::CreateFillerObjectAtRaw(
                this,
                &raw mut t_1,
                clear_memory_mode,
                clear_recorded_slots,
                verify_no_slots_recorded,
            );
        }
    }

    pub unsafe fn MonotonicallyIncreasingTimeInMs(this: *const Self) -> f64 {
        let this_1 = V8::GetCurrentPlatform();
        ((**(this_1 as *const *const Platform_vtable)).MonotonicallyIncreasingTime)(this_1)
            * TimeConstants::kMillisecondsPerSecond as f64
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPressureInterruptTask {
    pub base: CancelableTask,
    pub heap_: *mut Heap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPressureInterruptTask_vtable {
    pub destroy: unsafe fn(*mut MemoryPressureInterruptTask),
    pub delete: unsafe fn(*mut MemoryPressureInterruptTask),
    pub Run: unsafe fn(*mut MemoryPressureInterruptTask),
    pub RunInternal: unsafe fn(*mut MemoryPressureInterruptTask),
}

pub static MemoryPressureInterruptTask_VTABLE: rt::Const<(
    rt::VTable<MemoryPressureInterruptTask_vtable>,
    rt::VTable<Task_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemoryPressureInterruptTask_vtable {
            destroy: MemoryPressureInterruptTask::dtor,
            delete: |p0| unsafe {
                MemoryPressureInterruptTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run(p0 as *mut CancelableTask) },
            RunInternal: MemoryPressureInterruptTask::RunInternal,
        },
    },
    rt::VTable {
        offset_to_top: -32,
        type_info: std::ptr::null(),
        slots: Task_vtable {
            destroy: |p0| unsafe {
                MemoryPressureInterruptTask::dtor((p0 as *mut u8).sub(32) as *mut MemoryPressureInterruptTask)
            },
            delete: |p0| unsafe {
                MemoryPressureInterruptTask::dtor((p0 as *mut u8).sub(32) as *mut MemoryPressureInterruptTask);
                rt::operator_delete((p0 as *mut u8).sub(32) as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run((p0 as *mut u8).sub(32) as *mut CancelableTask) },
        },
    },
));

impl MemoryPressureInterruptTask {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        CancelableTask::ctor(this as *mut CancelableTask, Heap::isolate(heap));
        (*this).base.base_Cancelable.vptr = &raw const MemoryPressureInterruptTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const MemoryPressureInterruptTask_VTABLE.0.1.slots as *const rt::Table;
        (*this).heap_ = heap;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTask::dtor(this as *mut CancelableTask); }

    /// v8::internal::CancelableTask overrides.
    #[inline]
    pub unsafe fn RunInternal(this: *mut Self) { Heap::CheckMemoryPressure((*this).heap_); }
}

impl Heap {
    pub unsafe fn CheckMemoryPressure(this: *mut Self) {
        if Self::HighMemoryPressure(this) {
            FreeCachesOnMemoryPressure(Self::isolate(this), garbage_collection_reason::kMemoryPressure);
        }
        // Reset the memory pressure level to avoid recursive GCs triggered by
        // CheckMemoryPressure from AdjustAmountOfExternalMemory called by
        // the finalizers.
        let memory_pressure_level = __atomic_base_i32_0::exchange(
            &raw mut (*this).memory_pressure_level_.base,
            memory_pressure_level::kNone,
            memory_order_relaxed,
        );
        if memory_pressure_level == memory_pressure_level::kCritical {
            Self::CollectGarbageOnMemoryPressure(this);
        } else if memory_pressure_level == memory_pressure_level::kModerate {
            if (*v8_flags.p()).incremental_marking.to_bool()
                && IncrementalMarking::IsStopped(Self::incremental_marking(this))
            {
                Self::StartIncrementalMarking(
                    this,
                    Flags::<u8, u8>::base_new_T_a7beb(gc_flag::kReduceMemoryFootprint),
                    garbage_collection_reason::kMemoryPressure,
                    kNoGCCallbackFlags,
                    garbage_collector::MARK_COMPACTOR,
                    c"missing reason".as_ptr(),
                );
            }
        }
    }

    pub unsafe fn CollectGarbageOnMemoryPressure(this: *mut Self) {
        let kGarbageThresholdInBytes: i32 = 8 * MB;
        let kGarbageThresholdAsFractionOfTotalMemory: f64 = 0.1;
        // This constant is the maximum response time in RAIL performance model.
        let kMaxMemoryPressurePauseMs: f64 = 1e02;
        let gc_reason = garbage_collection_reason::kMemoryPressure;
        let start = Self::MonotonicallyIncreasingTimeInMs(this);
        Self::CollectAllGarbage(
            this,
            Flags::<u8, u8>::base_new_T_a7beb(gc_flag::kReduceMemoryFootprint),
            gc_reason,
            kGCCallbackFlagCollectAllAvailableGarbage,
            StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
        );
        Self::CompleteArrayBufferSweeping(this);
        let end = Self::MonotonicallyIncreasingTimeInMs(this);
        // Estimate how much memory we can free.
        let potential_garbage = Self::CommittedMemory(this)
            .wrapping_sub(Self::SizeOfObjects(this))
            .wrapping_add(Self::external_memory(this)) as isize;
        // If we can potentially free large amount of memory, then start GC right
        // away instead of waiting for memory reducer.
        if potential_garbage >= kGarbageThresholdInBytes as isize
            && potential_garbage as f64 >= Self::CommittedMemory(this) as f64 * kGarbageThresholdAsFractionOfTotalMemory
        {
            // If we spent less than half of the time budget, then perform full GC
            // Otherwise, start incremental marking.
            if end - start < kMaxMemoryPressurePauseMs / 2.0 {
                Self::CollectAllGarbage(
                    this,
                    Flags::<u8, u8>::base_new_T_a7beb(gc_flag::kReduceMemoryFootprint),
                    gc_reason,
                    kGCCallbackFlagCollectAllAvailableGarbage,
                    StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
                );
            } else if (*v8_flags.p()).incremental_marking.to_bool()
                && IncrementalMarking::IsStopped(Self::incremental_marking(this))
            {
                Self::StartIncrementalMarking(
                    this,
                    Flags::<u8, u8>::base_new_T_a7beb(gc_flag::kReduceMemoryFootprint),
                    gc_reason,
                    kNoGCCallbackFlags,
                    garbage_collector::MARK_COMPACTOR,
                    c"missing reason".as_ptr(),
                );
            }
        }
    }

    pub unsafe fn MemoryPressureNotification(this: *mut Self, level_: MemoryPressureLevel, is_isolate_locked: bool) {
        let previous =
            __atomic_base_i32_0::exchange(&raw mut (*this).memory_pressure_level_.base, level_, memory_order_relaxed);
        if (previous != memory_pressure_level::kCritical && level_ == memory_pressure_level::kCritical)
            || (previous == memory_pressure_level::kNone && level_ == memory_pressure_level::kModerate)
        {
            if is_isolate_locked {
                Self::CheckMemoryPressure(this);
            } else {
                let _access = rt::scoped(ExecutionAccess::new(Self::isolate(this)));
                StackGuard::RequestGC(Isolate::stack_guard(Self::isolate(this)));
                TaskRunner::PostTask(
                    (*this).task_runner_.op_arrow(),
                    __Cr_unique_ptr_Task_abff1::new_8540(
                        &mut rt::scoped(make_unique_MemoryPressureInterruptTask_0(this)).0,
                    ),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1e7c4.p() }),
                );
            }
        }
    }

    pub unsafe fn AddNearHeapLimitCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>,
        data: *mut rt::c_void,
    ) {
        let kMaxCallbacks: usize = 100;
        let _cmp = CmpLTImpl_usize_usize(
            __Cr_vector_pair_fn_void_ptr_f3cfc::size(&raw const (*this).near_heap_limit_callbacks_),
            kMaxCallbacks,
        );
        rt::check!(_cmp, V8_Fatal, c"near_heap_limit_callbacks_.size() < kMaxCallbacks");
        for callback_data in rt::values(
            __Cr_vector_pair_fn_void_ptr_f3cfc::begin(&raw mut (*this).near_heap_limit_callbacks_).__i_,
            __Cr_vector_pair_fn_void_ptr_f3cfc::end(&raw mut (*this).near_heap_limit_callbacks_).__i_,
        ) {
            let _cmp = CmpNEImpl_fn_fn(callback_data.first, callback);
            rt::check!(_cmp, V8_Fatal, c"callback_data.first != callback");
        }
        __Cr_vector_pair_fn_void_ptr_f3cfc::__Cr_push_back_T_780bf(
            &raw mut (*this).near_heap_limit_callbacks_,
            __Cr_make_pair_T_T_525_9be21::<Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>, *mut rt::c_void>(
                callback, data,
            ),
        );
    }

    pub unsafe fn RemoveNearHeapLimitCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>,
        heap_limit: usize,
    ) {
        let mut i: usize = 0;
        while i < __Cr_vector_pair_fn_void_ptr_f3cfc::size(&raw const (*this).near_heap_limit_callbacks_) {
            if rt::fn_address(
                (*__Cr_vector_pair_fn_void_ptr_f3cfc::op_index(&raw mut (*this).near_heap_limit_callbacks_, i)).first,
            ) == rt::fn_address(callback)
            {
                __Cr_vector_pair_fn_void_ptr_f3cfc::__Cr_erase_T_56839(
                    &raw mut (*this).near_heap_limit_callbacks_,
                    __wrap_iter::<*const __Cr_pair_fn_void_ptr_0232b>::new_T_56(
                        __Cr_vector_pair_fn_void_ptr_f3cfc::begin(&raw mut (*this).near_heap_limit_callbacks_)
                            .__Cr_op_add_isize_const_972f5(i as isize),
                    ),
                );
                if heap_limit != 0 {
                    Self::RestoreHeapLimit(this, heap_limit);
                }
                return;
            }
            i = i.wrapping_add(1);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn AppendArrayBufferExtension(this: *mut Self, extension: *mut ArrayBufferExtension) {
        // ArrayBufferSweeper is managing all counters and updating Heap counters.
        ArrayBufferSweeper::Append((*this).array_buffer_sweeper_.op_arrow(), extension);
    }

    pub unsafe fn ResizeArrayBufferExtension(this: *mut Self, extension: *mut ArrayBufferExtension, delta: isize) {
        // ArrayBufferSweeper is managing all counters and updating Heap counters.
        ArrayBufferSweeper::Resize((*this).array_buffer_sweeper_.op_arrow(), extension, delta);
    }

    pub unsafe fn DetachArrayBufferExtension(this: *mut Self, extension: *mut ArrayBufferExtension) {
        // ArrayBufferSweeper is managing all counters and updating Heap counters.
        ArrayBufferSweeper::Detach((*this).array_buffer_sweeper_.op_arrow(), extension);
    }

    pub unsafe fn AccountMarkedArrayBufferExtension(this: *mut Self, bytes: usize) {
        ArrayBufferSweeper::AccountMarkedExtension((*this).array_buffer_sweeper_.op_arrow(), bytes);
    }

    pub unsafe fn AutomaticallyRestoreInitialHeapLimit(this: *mut Self, threshold_percent: f64) {
        (*this).initial_max_old_generation_size_threshold_ = rt::f64_to_usize(
            HeapLimits::initial_max_old_generation_size(Self::limits(this)) as f64 * threshold_percent,
        );
    }

    pub unsafe fn InvokeNearHeapLimitCallback(this: *mut Self) -> bool {
        rt::check!(Self::IsMainThread(this), V8_Fatal, c"IsMainThread()");
        if !__Cr_vector_pair_fn_void_ptr_f3cfc::empty(&raw const (*this).near_heap_limit_callbacks_) {
            let _gc_tracer_scope13 = rt::scoped(GCTracer_Scope::new(
                Self::tracer(this),
                GCTracer_Scope::HEAP_EXTERNAL_NEAR_HEAP_LIMIT,
                thread_kind::kMain,
            ));
            let _callback_state = rt::scoped(VMState::<6>::new(Self::isolate(this)));
            let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
            let callback =
                (*__Cr_vector_pair_fn_void_ptr_f3cfc::back(&raw mut (*this).near_heap_limit_callbacks_)).first;
            let data = (*__Cr_vector_pair_fn_void_ptr_f3cfc::back(&raw mut (*this).near_heap_limit_callbacks_)).second;
            let heap_limit: usize = rt::known(callback)(
                data,
                HeapLimits::max_old_generation_size(Self::limits(this)),
                HeapLimits::initial_max_old_generation_size(Self::limits(this)),
            );
            if heap_limit > HeapLimits::max_old_generation_size(Self::limits(this)) {
                HeapLimits::SetMaximumSizes(
                    Self::limits(this),
                    heap_limit.min(Self::kAllocatorLimitOnMaxOldGenerationSize),
                    Self::physical_memory(this),
                );
                return true;
            }
        }
        false
    }

    pub unsafe fn MeasureMemory(
        this: *mut Self,
        mut delegate: __Cr_unique_ptr_MeasureMemoryDelegate_1f441,
        execution: MeasureMemoryExecution,
    ) -> bool {
        let _delegate = rt::guard(&raw mut delegate);
        let _handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        rt::local!(contexts, vector_Handle_NativeContext);
        Self::FindAllNativeContexts(contexts, this);
        let _contexts = rt::guard(contexts);
        let mut to_measure = vector_Handle_NativeContext::new();
        let _to_measure = rt::guard(&raw mut to_measure);
        for current in
            rt::each(vector_Handle_NativeContext::begin(contexts).__i_, vector_Handle_NativeContext::end(contexts).__i_)
        {
            let this_1 = delegate.op_arrow();
            if ((**(this_1 as *const *const MeasureMemoryDelegate_vtable)).ShouldMeasure)(
                this_1,
                rt::same_bytes(Utils::ToLocal_Handle_NativeContext(*current)),
            ) {
                vector_Handle_NativeContext::__Cr_push_back_T_7444b(&raw mut to_measure, *current);
            }
        }
        MemoryMeasurement::EnqueueRequest(
            (*this).memory_measurement_.op_arrow(),
            __Cr_unique_ptr_MeasureMemoryDelegate_1f441::new(&raw mut delegate),
            execution,
            &raw const to_measure,
        )
    }

    pub unsafe fn CreateDefaultMeasureMemoryDelegate(
        this: *mut Self,
        context: Local<crate::include::v8_context::Context>,
        promise: Local<Promise_Resolver>,
        mode: MeasureMemoryMode,
    ) -> __Cr_unique_ptr_MeasureMemoryDelegate_1f441 {
        MemoryMeasurement::DefaultDelegate(
            (*this).isolate_ as *mut crate::include::v8_isolate::Isolate,
            context,
            promise,
            mode,
        )
    }

    // ===========================================================================
    // Code statistics.
    // ==========================================================
    // ===========================================================================

    /// Collect code (Code and BytecodeArray objects) statistics.
    pub unsafe fn CollectCodeStatistics(this: *mut Self) {
        rt::local!(safepoint_scope, SafepointScope);
        SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
            safepoint_scope,
            Self::isolate(this),
            kGlobalSafepointForSharedSpaceIsolate,
        );
        let _safepoint_scope = rt::guard(safepoint_scope);
        Self::MakeHeapIterable(this, complete_sweeping_reason::kCollectCodeStatistics);
        CodeStatistics::ResetCodeAndMetadataStatistics(Self::isolate(this));
        // We do not look for code in new space, or map space.  If code
        // somehow ends up in those spaces, we would miss it here.
        CodeStatistics::CollectCodeStatistics((*this).code_space_ as *mut PagedSpace, Self::isolate(this));
        CodeStatistics::CollectCodeStatistics((*this).old_space_ as *mut PagedSpace, Self::isolate(this));
        CodeStatistics::CollectCodeStatistics_OldLargeObjectSpace_ptr(
            (*this).code_lo_space_ as *mut OldLargeObjectSpace,
            Self::isolate(this),
        );
        CodeStatistics::CollectCodeStatistics((*this).trusted_space_ as *mut PagedSpace, Self::isolate(this));
        CodeStatistics::CollectCodeStatistics_OldLargeObjectSpace_ptr(
            (*this).trusted_lo_space_ as *mut OldLargeObjectSpace,
            Self::isolate(this),
        );
    }

    pub unsafe fn Contains(this: *const Self, value: Tagged_HeapObject) -> bool {
        if HeapLayout::InReadOnlySpace(value) {
            return false;
        }
        if HeapLayout::InWritableSharedSpace(value) && !Isolate::is_shared_space_isolate(Self::isolate(this)) {
            return false;
        }
        rt::check!(Self::HasBeenSetUp(this), V8_Fatal, c"HasBeenSetUp()");
        // Must be somewhere on the heap.
        rt::check!(
            !MemoryAllocator::IsOutsideAllocatedSpace(Self::memory_allocator_const(this), value.address()),
            V8_Fatal,
            c"!memory_allocator()->IsOutsideAllocatedSpace(value.address())"
        );
        let space = BasePage::owner_identity(MemoryChunk::Metadata_Isolate_ptr(
            MemoryChunk::FromHeapObject_HeapObject(value),
            Self::isolate(this),
        ));
        match space {
            NEW_SPACE => {
                return ((**((*this).new_space_ as *const *const NewSpace_vtable)).Contains)(
                    (*this).new_space_,
                    rt::same_bytes(value),
                );
            }
            OLD_SPACE => {
                return PagedSpaceBase::Contains(
                    (*this).old_space_ as *const PagedSpaceBase,
                    Tagged_Object::new_TaggedImpl_1_usize(value.base),
                );
            }
            CODE_SPACE => {
                return PagedSpaceBase::Contains(
                    (*this).code_space_ as *const PagedSpaceBase,
                    Tagged_Object::new_TaggedImpl_1_usize(value.base),
                );
            }
            SHARED_SPACE => {
                return PagedSpaceBase::Contains(
                    (*this).shared_space_ as *const PagedSpaceBase,
                    Tagged_Object::new_TaggedImpl_1_usize(value.base),
                );
            }
            TRUSTED_SPACE => {
                return PagedSpaceBase::Contains(
                    (*this).trusted_space_ as *const PagedSpaceBase,
                    Tagged_Object::new_TaggedImpl_1_usize(value.base),
                );
            }
            SHARED_TRUSTED_SPACE => {
                return PagedSpaceBase::Contains(
                    (*this).shared_trusted_space_ as *const PagedSpaceBase,
                    Tagged_Object::new_TaggedImpl_1_usize(value.base),
                );
            }
            LO_SPACE => return LargeObjectSpace::Contains((*this).lo_space_ as *const LargeObjectSpace, value),
            CODE_LO_SPACE => {
                return LargeObjectSpace::Contains((*this).code_lo_space_ as *const LargeObjectSpace, value);
            }
            NEW_LO_SPACE => return LargeObjectSpace::Contains((*this).new_lo_space_ as *const LargeObjectSpace, value),
            SHARED_LO_SPACE => {
                return LargeObjectSpace::Contains((*this).shared_lo_space_ as *const LargeObjectSpace, value);
            }
            SHARED_TRUSTED_LO_SPACE => {
                return LargeObjectSpace::Contains((*this).shared_trusted_lo_space_ as *const LargeObjectSpace, value);
            }
            TRUSTED_LO_SPACE => {
                return LargeObjectSpace::Contains((*this).trusted_lo_space_ as *const LargeObjectSpace, value);
            }
            RO_SPACE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ContainsCode(this: *const Self, value: Tagged_HeapObject) -> bool {
        // TODO(v8:11880): support external code space.
        if MemoryAllocator::IsOutsideAllocatedSpace_Executability(
            Self::memory_allocator_const(this),
            value.address(),
            EXECUTABLE,
        ) {
            return false;
        }
        Self::HasBeenSetUp(this)
            && (PagedSpaceBase::Contains(
                (*this).code_space_ as *const PagedSpaceBase,
                Tagged_Object::new_TaggedImpl_1_usize(value.base),
            ) || LargeObjectSpace::Contains((*this).code_lo_space_ as *const LargeObjectSpace, value))
    }

    pub unsafe fn SharedHeapContains(this: *const Self, value: Tagged_HeapObject) -> bool {
        if !(*this).shared_allocation_space_.is_null() {
            if PagedSpaceBase::Contains(
                (*this).shared_allocation_space_ as *const PagedSpaceBase,
                Tagged_Object::new_TaggedImpl_1_usize(value.base),
            ) {
                return true;
            }
            if LargeObjectSpace::Contains((*this).shared_lo_allocation_space_ as *const LargeObjectSpace, value) {
                return true;
            }
            if PagedSpaceBase::Contains(
                (*this).shared_trusted_allocation_space_ as *const PagedSpaceBase,
                Tagged_Object::new_TaggedImpl_1_usize(value.base),
            ) {
                return true;
            }
            if LargeObjectSpace::Contains((*this).shared_trusted_lo_allocation_space_ as *const LargeObjectSpace, value)
            {
                return true;
            }
        }
        false
    }

    pub unsafe fn MustBeInSharedOldSpace(this: *mut Self, value: Tagged_HeapObject) -> bool {
        if Isolate::OwnsStringTables(Self::isolate(this)) {
            return false;
        }
        if ReadOnlyHeap::Contains_Tagged_HeapObject(value) {
            return false;
        }
        if HeapLayout::InYoungGeneration_Tagged_HeapObject(value) {
            return false;
        }
        if IsExternalString_Tagged_HeapObject(value) {
            return false;
        }
        if IsInternalizedString_Tagged_HeapObject(value) {
            return true;
        }
        false
    }

    pub unsafe fn InSpace(this: *const Self, value: Tagged_HeapObject, space: AllocationSpace) -> bool {
        if MemoryAllocator::IsOutsideAllocatedSpace_Executability(
            Self::memory_allocator_const(this),
            value.address(),
            if IsAnyCodeSpace(space) { EXECUTABLE } else { NOT_EXECUTABLE },
        ) {
            return false;
        }
        if !Self::HasBeenSetUp(this) {
            return false;
        }
        match space {
            NEW_SPACE => {
                return ((**((*this).new_space_ as *const *const NewSpace_vtable)).Contains)(
                    (*this).new_space_,
                    rt::same_bytes(value),
                );
            }
            OLD_SPACE => {
                return PagedSpaceBase::Contains(
                    (*this).old_space_ as *const PagedSpaceBase,
                    Tagged_Object::new_TaggedImpl_1_usize(value.base),
                );
            }
            CODE_SPACE => {
                return PagedSpaceBase::Contains(
                    (*this).code_space_ as *const PagedSpaceBase,
                    Tagged_Object::new_TaggedImpl_1_usize(value.base),
                );
            }
            SHARED_SPACE => {
                return PagedSpaceBase::Contains(
                    (*this).shared_space_ as *const PagedSpaceBase,
                    Tagged_Object::new_TaggedImpl_1_usize(value.base),
                );
            }
            TRUSTED_SPACE => {
                return PagedSpaceBase::Contains(
                    (*this).trusted_space_ as *const PagedSpaceBase,
                    Tagged_Object::new_TaggedImpl_1_usize(value.base),
                );
            }
            SHARED_TRUSTED_SPACE => {
                return PagedSpaceBase::Contains(
                    (*this).shared_trusted_space_ as *const PagedSpaceBase,
                    Tagged_Object::new_TaggedImpl_1_usize(value.base),
                );
            }
            LO_SPACE => return LargeObjectSpace::Contains((*this).lo_space_ as *const LargeObjectSpace, value),
            CODE_LO_SPACE => {
                return LargeObjectSpace::Contains((*this).code_lo_space_ as *const LargeObjectSpace, value);
            }
            NEW_LO_SPACE => return LargeObjectSpace::Contains((*this).new_lo_space_ as *const LargeObjectSpace, value),
            SHARED_LO_SPACE => {
                return LargeObjectSpace::Contains((*this).shared_lo_space_ as *const LargeObjectSpace, value);
            }
            SHARED_TRUSTED_LO_SPACE => {
                return LargeObjectSpace::Contains((*this).shared_trusted_lo_space_ as *const LargeObjectSpace, value);
            }
            TRUSTED_LO_SPACE => {
                return LargeObjectSpace::Contains((*this).trusted_lo_space_ as *const LargeObjectSpace, value);
            }
            RO_SPACE => return ReadOnlyHeap::Contains_Tagged_HeapObject(value),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn InSpaceSlow(this: *const Self, addr: usize, space: AllocationSpace) -> bool {
        if MemoryAllocator::IsOutsideAllocatedSpace_Executability(
            Self::memory_allocator_const(this),
            addr,
            if IsAnyCodeSpace(space) { EXECUTABLE } else { NOT_EXECUTABLE },
        ) {
            return false;
        }
        if !Self::HasBeenSetUp(this) {
            return false;
        }
        match space {
            NEW_SPACE => {
                return ((**((*this).new_space_ as *const *const NewSpace_vtable)).ContainsSlow)(
                    (*this).new_space_,
                    addr,
                );
            }
            OLD_SPACE => return PagedSpaceBase::ContainsSlow((*this).old_space_ as *const PagedSpaceBase, addr),
            CODE_SPACE => return PagedSpaceBase::ContainsSlow((*this).code_space_ as *const PagedSpaceBase, addr),
            SHARED_SPACE => return PagedSpaceBase::ContainsSlow((*this).shared_space_ as *const PagedSpaceBase, addr),
            TRUSTED_SPACE => {
                return PagedSpaceBase::ContainsSlow((*this).trusted_space_ as *const PagedSpaceBase, addr);
            }
            SHARED_TRUSTED_SPACE => {
                return PagedSpaceBase::ContainsSlow((*this).shared_trusted_space_ as *const PagedSpaceBase, addr);
            }
            LO_SPACE => return LargeObjectSpace::ContainsSlow((*this).lo_space_ as *const LargeObjectSpace, addr),
            CODE_LO_SPACE => {
                return LargeObjectSpace::ContainsSlow((*this).code_lo_space_ as *const LargeObjectSpace, addr);
            }
            NEW_LO_SPACE => {
                return LargeObjectSpace::ContainsSlow((*this).new_lo_space_ as *const LargeObjectSpace, addr);
            }
            SHARED_LO_SPACE => {
                return LargeObjectSpace::ContainsSlow((*this).shared_lo_space_ as *const LargeObjectSpace, addr);
            }
            SHARED_TRUSTED_LO_SPACE => {
                return LargeObjectSpace::ContainsSlow(
                    (*this).shared_trusted_lo_space_ as *const LargeObjectSpace,
                    addr,
                );
            }
            TRUSTED_LO_SPACE => {
                return LargeObjectSpace::ContainsSlow((*this).trusted_lo_space_ as *const LargeObjectSpace, addr);
            }
            RO_SPACE => return ReadOnlySpace::ContainsSlow((*this).read_only_space_, addr),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn CanReferenceHeapObject(this: *mut Self, obj: Tagged_HeapObject) -> bool {
        let chunk = MemoryChunk::FromHeapObject_HeapObject(obj);
        // Objects in read-only space are allowed to be used in any isolate.
        if MemoryChunk::InReadOnlySpace(chunk) {
            return true;
        }
        // `heap()` below is not necessarily `this` as the object may be on a shared
        // page.
        let metadata = MemoryChunk::Metadata_Isolate_ptr(chunk, Self::isolate(this));
        let obj_heap = BasePage::heap(metadata);
        let expected_heap: *mut Self = if BasePage::is_writable_shared(metadata) {
            Isolate::heap(Isolate::shared_space_isolate(Self::isolate(this)))
        } else {
            this
        };
        obj_heap == expected_heap
    }

    /// Iterates over weak string tables.
    pub unsafe fn IterateWeakRoots(this: *mut Self, v: *mut RootVisitor, options: EnumSet<i32, i32>) {
        if !options.base_contains_T_const_d2321(skip_root::kUnserializable) {
            // Isolate::topmost_script_having_context_address is treated weakly.
            ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
                v,
                root::kWeakRoots,
                std::ptr::null::<i8>(),
                rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(
                    &raw mut (*Isolate::topmost_script_having_context_address(Self::isolate(this))).base.base,
                )),
            );
            // EnqueueMicrotask cache: weak so the GC can clear it if the
            // NativeContext becomes unreachable.
            ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
                v,
                root::kWeakRoots,
                std::ptr::null::<i8>(),
                rt::same_bytes(FullObjectSlot::new_usize(Isolate::current_microtask_native_context_address(
                    Self::isolate(this),
                ))),
            );
        }
        if !options.base_contains_T_const_d2321(skip_root::kOldGeneration)
            && !options.base_contains_T_const_d2321(skip_root::kUnserializable)
            && Isolate::OwnsStringTables(Self::isolate(this))
        {
            // Do not visit for the following reasons.
            // - Serialization, since the string table is custom serialized.
            // - If we are skipping old generation, since all internalized strings
            //   are in old space.
            // - If the string table is shared and this is not the shared heap,
            //   since all internalized strings are in the shared heap.
            StringTable::IterateElements(Isolate::string_table(Self::isolate(this)), v);
        }
        ((**(v as *const *const RootVisitor_vtable)).Synchronize)(v, VisitorSynchronization::kStringTable);
        if !options.base_contains_T_const_d2321(skip_root::kExternalStringTable)
            && !options.base_contains_T_const_d2321(skip_root::kUnserializable)
        {
            // Scavenge collections have special processing for this.
            // Do not visit for serialization, since the external string table will
            // be populated from scratch upon deserialization.
            Heap_ExternalStringTable::Iterate(&raw mut (*this).external_string_table_, v);
        }
        ((**(v as *const *const RootVisitor_vtable)).Synchronize)(v, VisitorSynchronization::kExternalStringsTable);
    }

    /// Iterates over entries in the smi roots list.  Only interesting to the
    /// serializer/deserializer, since GC does not care about smis.
    pub unsafe fn IterateSmiRoots(this: *mut Self, v: *mut RootVisitor) {
        // Acquire execution access since we are going to read stack limit values.
        let _access = rt::scoped(ExecutionAccess::new(Self::isolate(this)));
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
            v,
            root::kSmiRootList,
            std::ptr::null::<i8>(),
            rt::same_bytes(RootsTable::smi_roots_begin(Self::roots_table(this))),
            rt::same_bytes(RootsTable::smi_roots_end(Self::roots_table(this))),
        );
        ((**(v as *const *const RootVisitor_vtable)).Synchronize)(v, VisitorSynchronization::kSmiRootList);
    }
}

impl ClearStaleLeftTrimmedPointerVisitor {
    #[inline]
    pub unsafe fn ClearLeftTrimmedOrForward(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        if !IsHeapObject(p.op_deref()) {
            return;
        }
        if Self::IsLeftTrimmed(this, p) {
            // Overwrite stale slots with decompressed Smi 0 (the upper 32-bit point
            // into the cage). This ensures we remain in the sandbox for stores like
            // `base + index * 8`. If base would be 0 here, we could write to an address
            // outside the sandbox (address 0 to 32GB). If base is the
            // cage base instead, the store can't escape the 1 TB sandbox.
            p.store(Tagged_Object::new_usize(
                V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(
                    Smi::zero().base.ptr() as u32
                ),
            ));
        } else {
            ((**((*this).visitor_ as *const *const RootVisitor_vtable)).VisitRootPointer)(
                (*this).visitor_,
                root,
                description,
                rt::same_bytes(p),
            );
        }
    }
}

pub unsafe fn IsInterestingObjectStart(map_word: MapWord) -> bool {
    // Scavenge tasks may run concurrently to this function and therefore
    // could introduce forwarding pointers at any moment. This is the reason
    // why we pass the Map from the MapWord to
    // InstanceTypeChecker::IsFreeSpaceOrFiller.
    map_word.IsForwardingAddress() || !IsFreeSpaceOrFiller(map_word.ToMap())
}

impl ClearStaleLeftTrimmedPointerVisitor {
    #[inline]
    pub unsafe fn IsLeftTrimmed(this: *mut Self, p: FullObjectSlot) -> bool {
        let mut current = Tagged_HeapObject::new();
        if !TryCast_HeapObject_Object_Tagged(p.op_deref(), &raw mut current) {
            return false;
        }
        if IsInaccessible(current) {
            return false;
        }
        // Using MapWord instead of `current` directly defends against concurrent
        // Scavenge tasks installing forward pointers on `current`.
        let map_word = HeapObject::map_word_RelaxedLoadTag(current.op_arrow(), kRelaxedLoad);
        if !IsInterestingObjectStart(map_word) { true } else { false }
    }

    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, visitor: *mut RootVisitor) {
        *(this as *mut RootVisitor) = RootVisitor::new();
        (*this).base.vptr = &raw const ClearStaleLeftTrimmedPointerVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).visitor_ = visitor;
        (*this).cage_base_ = PtrComprCageBase::new_Isolate_ptr(Heap::isolate(heap));
    }

    pub unsafe fn VisitRootPointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        Self::ClearLeftTrimmedOrForward(this, root, description, p);
    }

    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.base.op_lt(end.base) {
            Self::ClearLeftTrimmedOrForward(this, root, description, p);
            SlotBase_FullObjectSlot_usize_8::op_inc::<{ internal_kSlotDataSize_e5c4a }>(&raw mut p.base);
        }
    }

    pub unsafe fn VisitRunningCode(
        this: *mut Self,
        code_slot: FullObjectSlot,
        istream_or_smi_zero_slot: FullObjectSlot,
    ) {
        // Directly forward to actual visitor here. Code objects and instruction
        // stream will not be left-trimmed.
        ((**((*this).visitor_ as *const *const RootVisitor_vtable)).VisitRunningCode)(
            (*this).visitor_,
            rt::same_bytes(code_slot),
            rt::same_bytes(istream_or_smi_zero_slot),
        );
    }
}

impl Heap {
    // None of these methods iterate over the read-only roots. To do this use
    // ReadOnlyRoots::Iterate. Read-only root iteration is not necessary for
    // garbage collection and is usually only performed as part of
    // (de)serialization or heap verification.

    /// Iterates over the strong roots and the weak roots.
    pub unsafe fn IterateRoots(
        this: *mut Self,
        v: *mut RootVisitor,
        options: EnumSet<i32, i32>,
        roots_mode: Heap_IterateRootsMode,
    ) {
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
            v,
            root::kStrongRootList,
            std::ptr::null::<i8>(),
            rt::same_bytes(RootsTable::strong_roots_begin(Self::roots_table(this))),
            rt::same_bytes(RootsTable::strong_roots_end(Self::roots_table(this))),
        );
        ((**(v as *const *const RootVisitor_vtable)).Synchronize)(v, VisitorSynchronization::kStrongRootList);
        Bootstrapper::Iterate(Isolate::bootstrapper((*this).isolate_), v);
        ((**(v as *const *const RootVisitor_vtable)).Synchronize)(v, VisitorSynchronization::kBootstrapper);
        Relocatable::Iterate_Isolate_ptr((*this).isolate_, v);
        ((**(v as *const *const RootVisitor_vtable)).Synchronize)(v, VisitorSynchronization::kRelocatable);
        Debug::Iterate(Isolate::debug((*this).isolate_), v);
        ((**(v as *const *const RootVisitor_vtable)).Synchronize)(v, VisitorSynchronization::kDebug);
        CompilationCache::Iterate(Isolate::compilation_cache((*this).isolate_), v);
        ((**(v as *const *const RootVisitor_vtable)).Synchronize)(v, VisitorSynchronization::kCompilationCache);
        let first_builtin = Tagged_Object::new_usize(*Isolate::builtin_table((*this).isolate_).add(0));
        // Prior to ReadOnlyPromotion, builtins may be on the mutable heap.
        let skip_iterate_builtins = options.base_contains_T_const_d2321(skip_root::kOldGeneration)
            || (Builtins::kCodeObjectsAreInROSpace
                && options.base_contains_T_const_d2321(skip_root::kReadOnlyBuiltins)
                && IsHeapObject(first_builtin)
                && HeapLayout::InReadOnlySpace(Cast_HeapObject_Object_Tagged(
                    first_builtin,
                    SourceLocation::CurrentIfDebug(),
                )));
        if !skip_iterate_builtins {
            Self::IterateBuiltins(this, v);
            ((**(v as *const *const RootVisitor_vtable)).Synchronize)(v, VisitorSynchronization::kBuiltins);
        }
        // Iterate over pointers being held by inactive threads.
        ThreadManager::Iterate(Isolate::thread_manager((*this).isolate_), v);
        ((**(v as *const *const RootVisitor_vtable)).Synchronize)(v, VisitorSynchronization::kThreadManager);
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
        if !options.base_contains_T_const_d2321(skip_root::kUnserializable) {
            if !options.base_contains_T_const_d2321(skip_root::kTracedHandles) {
                // Young GCs always skip traced handles and visit them manually.
                TracedHandles::Iterate(Isolate::traced_handles((*this).isolate_), v);
            }
            if !options.base_contains_T_const_d2321(skip_root::kGlobalHandles) {
                // Young GCs always skip global handles and visit them manually.
                if options.base_contains_T_const_d2321(skip_root::kWeak) {
                    GlobalHandles::IterateStrongRoots(Isolate::global_handles((*this).isolate_), v);
                } else {
                    GlobalHandles::IterateAllRoots(Isolate::global_handles((*this).isolate_), v);
                }
            }
            ((**(v as *const *const RootVisitor_vtable)).Synchronize)(v, VisitorSynchronization::kGlobalHandles);
            if !options.base_contains_T_const_d2321(skip_root::kStack) {
                rt::local!(left_trim_visitor, ClearStaleLeftTrimmedPointerVisitor);
                ClearStaleLeftTrimmedPointerVisitor::ctor(left_trim_visitor, this, v);
                Self::IterateStackRoots(this, left_trim_visitor as *mut RootVisitor);
                if !options.base_contains_T_const_d2321(skip_root::kConservativeStack) {
                    Self::IterateConservativeStackRoots_RootVisitor_ptr(this, v, roots_mode);
                }
                ((**(v as *const *const RootVisitor_vtable)).Synchronize)(v, VisitorSynchronization::kStackRoots);
            }
            // Iterate over main thread handles in handle scopes.
            if !options.base_contains_T_const_d2321(skip_root::kMainThreadHandles) {
                // Clear main thread handles with stale references to left-trimmed
                // objects. The GC would crash on such stale references.
                rt::local!(left_trim_visitor, ClearStaleLeftTrimmedPointerVisitor);
                ClearStaleLeftTrimmedPointerVisitor::ctor(left_trim_visitor, this, v);
                HandleScopeImplementer::Iterate(
                    Isolate::handle_scope_implementer((*this).isolate_),
                    left_trim_visitor as *mut RootVisitor,
                );
            }
            // Iterate local handles for all local heaps.
            IsolateSafepoint::Iterate((*this).safepoint_.op_arrow(), v);
            // Iterates all persistent handles.
            PersistentHandlesList::Iterate(Isolate::persistent_handles_list((*this).isolate_), v, (*this).isolate_);
            ((**(v as *const *const RootVisitor_vtable)).Synchronize)(v, VisitorSynchronization::kHandleScope);
            if options.base_contains_T_const_d2321(skip_root::kOldGeneration) {
                EternalHandles::IterateYoungRoots(Isolate::eternal_handles((*this).isolate_), v);
            } else {
                EternalHandles::IterateAllRoots(Isolate::eternal_handles((*this).isolate_), v);
            }
            ((**(v as *const *const RootVisitor_vtable)).Synchronize)(v, VisitorSynchronization::kEternalHandles);
            // Iterate over pending Microtasks stored in MicrotaskQueues.
            let range_1 = Isolate::microtask_queues((*this).isolate_);
            for weak_ptr in rt::each(vector_fc75::begin_const(range_1).__i_, vector_fc75::end_const(range_1).__i_) {
                if BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::internal_to_bool_const_1d4f7(weak_ptr) {
                    MicrotaskQueue::IterateMicrotasks(
                        BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::op_arrow(weak_ptr),
                        v,
                    );
                }
            }
            ((**(v as *const *const RootVisitor_vtable)).Synchronize)(v, VisitorSynchronization::kMicroTasks);
            // Iterate over other strong roots (currently only identity maps and
            // deoptimization entries).
            let mut current = (*this).strong_roots_head_;
            while !current.is_null() {
                ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
                    v,
                    root::kStrongRoots,
                    (*current).label,
                    rt::same_bytes((*current).start),
                    rt::same_bytes((*current).end),
                );
                current = (*current).next;
            }
            ((**(v as *const *const RootVisitor_vtable)).Synchronize)(v, VisitorSynchronization::kStrongRoots);
            for provider in rt::values(
                SmallVector_GCRootsProvider_ptr_4::begin(&raw mut (*this).global_gc_roots_providers_),
                SmallVector_GCRootsProvider_ptr_4::end(&raw mut (*this).global_gc_roots_providers_),
            ) {
                ((**(provider as *const *const GCRootsProvider_vtable)).Iterate)(provider, v);
            }
            ((**(v as *const *const RootVisitor_vtable)).Synchronize)(v, VisitorSynchronization::kStrongRoots);
            // Iterate over the startup and shared heap object caches unless
            // serializing or deserializing.
            SerializerDeserializer::IterateStartupObjectCache((*this).isolate_, v);
            ((**(v as *const *const RootVisitor_vtable)).Synchronize)(v, VisitorSynchronization::kStartupObjectCache);
            // Iterate over shared heap object cache when the isolate owns this data
            // structure. Isolates which own the shared heap object cache are:
            //   * All isolates when not using --shared-string-table.
            //   * Shared space/main isolate with --shared-string-table.
            //
            // Isolates which do not own the shared heap object cache should not iterate
            // it.
            if Isolate::OwnsStringTables((*this).isolate_) {
                SerializerDeserializer::IterateSharedHeapObjectCache((*this).isolate_, v);
                ((**(v as *const *const RootVisitor_vtable)).Synchronize)(
                    v,
                    VisitorSynchronization::kSharedHeapObjectCache,
                );
            }
        }
        if !options.base_contains_T_const_d2321(skip_root::kWeak) {
            Self::IterateWeakRoots(this, v, options);
        }
    }

    pub unsafe fn IterateRootsIncludingClients(this: *mut Self, v: *mut RootVisitor, options: EnumSet<i32, i32>) {
        Self::IterateRoots(this, v, options, heap_iterate_roots_mode::kMainIsolate);
        if Isolate::is_shared_space_isolate(Self::isolate(this)) {
            let mut client_root_visitor = ClientRootVisitor::new(v);
            GlobalSafepoint::internal_IterateClientIsolates_Lambda_Lambda_195_09544(
                Isolate::global_safepoint(Self::isolate(this)),
                Heap_IterateRootsIncludingClients_Lambda { v: &raw mut client_root_visitor, options },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_IterateRootsIncludingClients_Lambda {
    pub v: *mut ClientRootVisitor,
    pub options: EnumSet<i32, i32>,
}

impl Heap_IterateRootsIncludingClients_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        Heap::IterateRoots(
            Isolate::heap(client),
            (*this).v as *mut RootVisitor,
            (*this).options,
            heap_iterate_roots_mode::kClientIsolate,
        );
    }
}

impl Heap {
    pub unsafe fn IterateBuiltins(this: *mut Self, v: *mut RootVisitor) {
        let builtins = Isolate::builtins(Self::isolate(this));
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            let name = Builtins::name(builtin);
            ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
                v,
                root::kBuiltins,
                name,
                rt::same_bytes(Builtins::builtin_slot(builtins, builtin)),
            );
            op_inc(&raw mut builtin);
        }
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLastTier0 {
            ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
                v,
                root::kBuiltins,
                Builtins::name(builtin),
                rt::same_bytes(Builtins::builtin_tier0_slot(builtins, builtin)),
            );
            op_inc(&raw mut builtin);
        }
        // The entry table doesn't need to be updated since all builtins are embedded.
    }

    pub unsafe fn IterateStackRoots(this: *mut Self, v: *mut RootVisitor) { Isolate::Iterate((*this).isolate_, v); }

    pub unsafe fn IterateConservativeStackRoots_RootVisitor_ptr(
        this: *mut Self,
        root_visitor: *mut RootVisitor,
        roots_mode: Heap_IterateRootsMode,
    ) {
        let stack_scan_mode = Self::ConservativeStackScanningModeForMajorGC(this);
        if stack_scan_mode == heap_stack_scan_mode::kNone || !Self::IsGCWithStack(this) {
            return;
        }
        // In case of a shared GC, we're interested in the main isolate for CSS.
        let main_isolate: *mut Isolate = if roots_mode == heap_iterate_roots_mode::kClientIsolate {
            Isolate::shared_space_isolate(Self::isolate(this))
        } else {
            Self::isolate(this)
        };
        let mut stack_visitor = ConservativeStackVisitor::new(main_isolate, root_visitor);
        Self::IterateConservativeStackRoots(this, &raw mut stack_visitor.base.base, stack_scan_mode);
    }

    pub unsafe fn IterateConservativeStackRoots(
        this: *mut Self,
        stack_visitor: *mut StackVisitor,
        stack_scan_mode: Heap_StackScanMode,
    ) {
        if stack_scan_mode == heap_stack_scan_mode::kSelective {
            Stack::IteratePointersFromAddressUntilMarker(
                Self::stack(this),
                stack_visitor,
                *__Cr_optional_15d95::<*const rt::c_void>::__Cr_value_f7c19(
                    &raw mut (*this).selective_stack_scan_start_address_,
                ),
            );
            return;
        }
        if Self::IsGCWithMainThreadStack(this) {
            Stack::IteratePointersUntilMarker(Self::stack(this), stack_visitor);
        }
        Stack::IterateBackgroundStacks(Self::stack(this), stack_visitor);
    }

    pub unsafe fn IterateRootsForPrecisePinning(this: *mut Self, visitor: *mut RootVisitor) {
        Self::IterateStackRoots(this, visitor);
        HandleScopeImplementer::Iterate(Isolate::handle_scope_implementer(Self::isolate(this)), visitor);
    }

    pub unsafe fn HeapLimitMultiplier(physical_memory: usize) -> usize {
        // The heap limit needs to be computed based on the system pointer size
        // because we want a pointer-compressed heap to have larger limit than
        // an ordinary 32-bit which that is constrained by 2GB virtual address space.
        (kSystemPointerSize / 4) as usize
    }

    pub unsafe fn DefaultInitialOldGenerationSize(physical_memory: usize) -> usize {
        ((256 * MB) as usize).wrapping_mul(Self::HeapLimitMultiplier(physical_memory))
    }

    pub unsafe fn DefaultMinSemiSpaceSize() -> usize { RoundUp_i32(512 * KB, NormalPage::kPageSize as isize) as usize }

    pub unsafe fn DefaultMaxSemiSpaceSize(physical_memory: usize) -> usize {
        if (*v8_flags.p()).minor_ms.to_bool() {
            return RoundUp_usize(Heap_DefaultMaxSemiSpaceSize_kMinorMsMaxCapacity, NormalPage::kPageSize as isize);
        }
        // Compute default max semi space size for Scavenger.
        let max_semi_space_size = Heap_DefaultMaxSemiSpaceSize_kScavengerDefaultMaxCapacity;
        RoundUp_usize(max_semi_space_size, NormalPage::kPageSize as isize)
    }
}

pub const Heap_DefaultMaxSemiSpaceSize_kMinorMsMaxCapacity: usize = (72 * MB) as usize;

/// Compute default max semi space size for Scavenger.
pub const Heap_DefaultMaxSemiSpaceSize_kScavengerDefaultMaxCapacity: usize = (32 * MB) as usize;

impl Heap {
    pub unsafe fn HeapSizeToSemiSpaceRatio(physical_memory: usize) -> usize {
        // The ratio is determined so that we hit DefaultMaxSemiSpaceSize()
        // at about `heap_size = 256MB`, which corresponds to
        // `physical_memory = 1GB`.
        if (*v8_flags.p()).minor_ms.to_bool() {
            // DefaultMaxSemiSpaceSize() = 72MB would give a ratio of 3.55
            return 4;
        }
        // DefaultMaxSemiSpaceSize() = 32MB
        32
    }

    // ===========================================================================
    // Initialization. ===========================================================
    // ===========================================================================

    pub unsafe fn ConfigureHeap(this: *mut Self, constraints: *const ResourceConstraints, cpp_heap: *mut CppHeap) {
        rt::check!(!(*this).configured_, V8_Fatal, c"!configured_");
        (*this).physical_memory_ = ResourceConstraints::physical_memory_size_in_bytes(constraints);
        // Initialize max_semi_space_size_.
        (*this).max_semi_space_size_ =
            Self::DefaultMaxSemiSpaceSize(ResourceConstraints::physical_memory_size_in_bytes(constraints));
        if ResourceConstraints::max_young_generation_size_in_bytes(constraints) > 0 {
            (*this).max_semi_space_size_ = Self::SemiSpaceSizeFromYoungGenerationSize(
                ResourceConstraints::max_young_generation_size_in_bytes(constraints),
            );
        }
        if (*v8_flags.p()).max_semi_space_size.to_usize() > 0 {
            (*this).max_semi_space_size_ = (*v8_flags.p()).max_semi_space_size.to_usize().wrapping_mul(MB as usize);
        } else if (*v8_flags.p()).max_heap_size.to_usize() > 0 {
            let max_heap_size = (*v8_flags.p()).max_heap_size.to_usize().wrapping_mul(MB as usize);
            let mut young_generation_size: usize = 0;
            let mut old_generation_size: usize = 0;
            if (*v8_flags.p()).max_old_space_size.to_usize() > 0 {
                old_generation_size = (*v8_flags.p()).max_old_space_size.to_usize().wrapping_mul(MB as usize);
                young_generation_size = if max_heap_size > old_generation_size {
                    max_heap_size.wrapping_sub(old_generation_size)
                } else {
                    0
                };
            } else {
                Self::GenerationSizesFromHeapSize(
                    ResourceConstraints::physical_memory_size_in_bytes(constraints),
                    max_heap_size,
                    &raw mut young_generation_size,
                    &raw mut old_generation_size,
                );
            }
            (*this).max_semi_space_size_ = Self::SemiSpaceSizeFromYoungGenerationSize(young_generation_size);
        }
        if (*v8_flags.p()).stress_compaction.to_bool() {
            // This will cause more frequent GCs when stressing.
            (*this).max_semi_space_size_ = MB as usize;
        }
        if !(*v8_flags.p()).minor_ms.to_bool() {
            // TODO(dinfuehr): Rounding to a power of 2 is technically no longer
            // needed but yields best performance on Pixel2.
            (*this).max_semi_space_size_ = bit_ceil_usize((*this).max_semi_space_size_);
        }
        (*this).max_semi_space_size_ =
            *max_usize(&raw const (*this).max_semi_space_size_, &Self::DefaultMinSemiSpaceSize());
        (*this).max_semi_space_size_ = RoundDown_262144_usize((*this).max_semi_space_size_);
        // Check that the semi space size doesn't exceed the max possible size of
        // the heap. In Scavenger, 2 semi space are needed so semi space should not
        // exceed half the max heap size.
        let max_possible_semi_space_size: usize = rt::div(
            Heap_ConfigureHeap_max_possible_heap_size,
            if (*v8_flags.p()).minor_ms.to_bool() { 1i32 } else { 2i32 } as usize,
        );
        (*this).max_semi_space_size_ = (*this).max_semi_space_size_.min(max_possible_semi_space_size);
        if !((*v8_flags.p()).max_heap_size.to_usize() == 0
            || (*v8_flags.p()).max_semi_space_size.to_usize() == 0
            || (*v8_flags.p()).max_old_space_size.to_usize() == 0)
        {
            FatalNoSecurityImpact(
                c"v8_flags.max_heap_size == 0 || v8_flags.max_semi_space_size == 0 || v8_flags.max_old_space_size == 0"
                    .as_ptr(),
                rt::va!(),
            );
        }
        // Initialize min_semispace_size_.
        (*this).min_semi_space_size_ = Self::DefaultMinSemiSpaceSize();
        if !(*v8_flags.p()).optimize_for_size.to_bool() {
            // Start with at least 1*MB semi-space on machines with a lot of memory.
            (*this).min_semi_space_size_ = (*this).min_semi_space_size_.max((1 * MB) as usize);
        }
        if (*v8_flags.p()).min_semi_space_size.to_usize() > 0 {
            (*this).min_semi_space_size_ = (*v8_flags.p()).min_semi_space_size.to_usize().wrapping_mul(MB as usize);
        }
        (*this).min_semi_space_size_ = (*this).min_semi_space_size_.min((*this).max_semi_space_size_);
        (*this).min_semi_space_size_ = RoundDown_262144_usize((*this).min_semi_space_size_);
        // Initialize initial_semispace_size_.
        (*this).initial_semispace_size_ = (*this).min_semi_space_size_;
        if ResourceConstraints::initial_young_generation_size_in_bytes(constraints) > 0 {
            (*this).initial_semispace_size_ = Self::SemiSpaceSizeFromYoungGenerationSize(
                ResourceConstraints::initial_young_generation_size_in_bytes(constraints),
            );
        }
        if (*v8_flags.p()).initial_heap_size.to_usize() > 0 {
            let mut young_generation: usize = 0;
            let mut old_generation: usize = 0;
            Self::GenerationSizesFromHeapSize(
                ResourceConstraints::physical_memory_size_in_bytes(constraints),
                (*v8_flags.p()).initial_heap_size.to_usize().wrapping_mul(MB as usize),
                &raw mut young_generation,
                &raw mut old_generation,
            );
            (*this).initial_semispace_size_ = Self::SemiSpaceSizeFromYoungGenerationSize(young_generation);
        }
        (*this).initial_semispace_size_ = (*this).initial_semispace_size_.min((*this).max_semi_space_size_);
        (*this).initial_semispace_size_ = (*this).initial_semispace_size_.max((*this).min_semi_space_size_);
        (*this).initial_semispace_size_ = RoundDown_262144_usize((*this).initial_semispace_size_);
        if (*v8_flags.p()).lazy_new_space_shrinking.to_bool() {
            (*this).initial_semispace_size_ = (*this).max_semi_space_size_;
        }
        // Initialize max_old_generation_size_ and max_global_memory_.
        let mut max_old_generation_size: usize = 700 * (kSystemPointerSize / 4) as usize * MB as usize;
        if ResourceConstraints::max_old_generation_size_in_bytes(constraints) > 0 {
            max_old_generation_size = ResourceConstraints::max_old_generation_size_in_bytes(constraints);
        }
        if (*v8_flags.p()).max_old_space_size.to_usize() > 0 {
            max_old_generation_size = (*v8_flags.p()).max_old_space_size.to_usize().wrapping_mul(MB as usize);
        } else if (*v8_flags.p()).max_heap_size.to_usize() > 0 {
            let max_heap_size = (*v8_flags.p()).max_heap_size.to_usize().wrapping_mul(MB as usize);
            let mut young_generation_size = Self::YoungGenerationSizeFromSemiSpaceSize((*this).max_semi_space_size_);
            max_old_generation_size = if max_heap_size > young_generation_size {
                max_heap_size.wrapping_sub(young_generation_size)
            } else {
                0
            };
        }
        max_old_generation_size = *clamp_usize(
            &raw const max_old_generation_size,
            &Self::MinOldGenerationSize(),
            Heap_kAllocatorLimitOnMaxOldGenerationSize_.p(),
        );
        max_old_generation_size = RoundDown_262144_usize(max_old_generation_size);
        // Initialize initial_old_space_size_.
        let mut initial_old_generation_size =
            Heap_ConfigureHeap_Lambda::call(&Heap_ConfigureHeap_Lambda { this_: this });
        if initial_old_generation_size.base.base.base.base.base.__Cr_has_value_const_bef97() {
            (*this).initial_size_overwritten_ = true;
        } else if (*v8_flags.p()).preconfigured_old_space_size.to_usize() > 0 {
            (*this).initial_size_overwritten_ = true;
            initial_old_generation_size = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(
                (*v8_flags.p()).preconfigured_old_space_size.to_usize().wrapping_mul(MB as usize),
            );
            (*this).preconfigured_old_generation_size_ = true;
        } else {
            initial_old_generation_size = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(
                Self::DefaultInitialOldGenerationSize(ResourceConstraints::physical_memory_size_in_bytes(constraints)),
            );
            if ResourceConstraints::initial_old_generation_size_in_bytes(constraints) > 0 {
                initial_old_generation_size = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(
                    ResourceConstraints::initial_old_generation_size_in_bytes(constraints),
                );
            }
        }
        initial_old_generation_size = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(
            (*__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut initial_old_generation_size))
                .min(max_old_generation_size / 2),
        );
        initial_old_generation_size = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(RoundDown_262144_usize(
            *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut initial_old_generation_size),
        ));
        let p_1 = rt::operator_new(size_of::<HeapLimits>()) as *mut HeapLimits;
        HeapLimits::ctor(
            p_1,
            this,
            constraints,
            max_old_generation_size,
            *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut initial_old_generation_size),
        );
        unique_ptr_HeapLimits::__Cr_reset_T_3fbf5(&raw mut (*this).limits_, p_1);
        if (*this).initial_size_overwritten_ && !(*this).preconfigured_old_generation_size_ {
            // If the embedder pre-configures the initial old generation size,
            // then allow V8 to skip full GCs below that threshold.
            HeapLimits::SetMinimumSizes(
                Self::limits(this),
                *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut initial_old_generation_size),
                ResourceConstraints::physical_memory_size_in_bytes(constraints),
            );
        }
        // We rely on being able to allocate new arrays in paged spaces.
        (*this).code_range_size_ = ResourceConstraints::code_range_size_in_bytes(constraints);
        unique_ptr_HeapProfiler::op_assign_unique_ptr_HeapProfiler_ref(
            &raw mut (*this).heap_profiler_,
            &mut rt::scoped(make_unique_HeapProfiler_0(this)).0,
        );
        Self::AttachCppHeap(this, cpp_heap);
        __Cr_unique_ptr_CppHeap_84e1f::__Cr_reset_CppHeap_ptr_4337b(
            &raw mut (*this).owning_cpp_heap_,
            crate::src::heap::cppgc_js::cpp_heap::CppHeap::From(cpp_heap),
        );
        let mut stack_start_marker = HeapBase::stack_start_marker(crate::src::heap::cppgc_js::cpp_heap::CppHeap::From(
            cpp_heap,
        ) as *mut HeapBase);
        if stack_start_marker.__Cr_to_bool_const_b2e93() {
            (*this).stack_start_marker_ =
                (*__Cr_optional_15d95::<StackStartMarker>::__Cr_op_arrow_020a9(&raw mut stack_start_marker))
                    .stack_start();
        }
        Self::SetStackStart(this);
        (*this).configured_ = true;
    }
}

pub const Heap_ConfigureHeap_max_possible_heap_size: usize = kPtrComprCageReservationSize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_ConfigureHeap_Lambda {
    pub this_: *mut Heap,
}

impl Heap_ConfigureHeap_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> __Cr_optional_15d95<usize> {
        if (*v8_flags.p()).initial_old_space_size.to_usize() > 0 {
            return __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(
                (*v8_flags.p()).initial_old_space_size.to_usize().wrapping_mul(MB as usize),
            );
        }
        if (*v8_flags.p()).initial_heap_size.to_usize() > 0 {
            let initial_heap_size = (*v8_flags.p()).initial_heap_size.to_usize().wrapping_mul(MB as usize);
            let young_generation_size =
                Heap::YoungGenerationSizeFromSemiSpaceSize((*(*this).this_).initial_semispace_size_);
            return __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(if initial_heap_size > young_generation_size {
                initial_heap_size.wrapping_sub(young_generation_size)
            } else {
                0
            });
        }
        __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt)
    }
}

impl Heap {
    pub unsafe fn AddToRingBuffer(this: *mut Self, string: *const i8) {
        let first_part: usize =
            rt::strlen(string).min((Self::kTraceRingBufferSize as usize).wrapping_sub((*this).ring_buffer_end_));
        rt::memcpy(
            (&raw mut (*this).trace_ring_buffer_ as *mut i8).add((*this).ring_buffer_end_) as *mut rt::c_void,
            string as *const rt::c_void,
            first_part,
        );
        (*this).ring_buffer_end_ = (*this).ring_buffer_end_.wrapping_add(first_part);
        if first_part < rt::strlen(string) {
            (*this).ring_buffer_full_ = true;
            let second_part: usize = rt::strlen(string).wrapping_sub(first_part);
            rt::memcpy(
                &raw mut (*this).trace_ring_buffer_ as *mut rt::c_void,
                string.add(first_part) as *const rt::c_void,
                second_part,
            );
            (*this).ring_buffer_end_ = second_part;
        }
    }

    pub unsafe fn GetFromRingBuffer(this: *mut Self, buffer: *mut i8) {
        let mut copied: usize = 0;
        if (*this).ring_buffer_full_ {
            copied = (Self::kTraceRingBufferSize as usize).wrapping_sub((*this).ring_buffer_end_);
            rt::memcpy(
                buffer as *mut rt::c_void,
                (&raw mut (*this).trace_ring_buffer_ as *mut i8).add((*this).ring_buffer_end_) as *const rt::c_void,
                copied,
            );
        }
        rt::memcpy(
            buffer.add(copied) as *mut rt::c_void,
            &raw mut (*this).trace_ring_buffer_ as *const rt::c_void,
            (*this).ring_buffer_end_,
        );
    }

    pub unsafe fn ConfigureHeapDefault(this: *mut Self) {
        let constraints = ResourceConstraints::new();
        let cpp_heap = __Cr_unique_ptr_CppHeap_ec652::release(
            &mut rt::scoped(CppHeap::Create(
                V8::GetCurrentPlatform(),
                &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(vector_unique_ptr_CustomSpaceBase::new()).0)).0,
            ))
            .0,
        );
        Self::ConfigureHeap(this, &raw const constraints, cpp_heap);
    }
}

pub unsafe fn RecordStatsForCage(cage: *mut VirtualMemoryCage, stats: *mut CageStats) {
    (*stats).start = StrongAlias::<HexAddressTag, usize>::base_new_T_68e01(VirtualMemoryCage::base(cage));
    (*stats).size = StrongAlias::<ByteSizeTag, usize>::base_new_T_68e01(VirtualMemoryCage::size(cage));
    let allocator_stats = BoundedPageAllocator::RecordStats(VirtualMemoryCage::page_allocator(cage));
    (*stats).free_size = StrongAlias::<ByteSizeTag, usize>::base_new_T_feac3(allocator_stats.free_size);
    (*stats).largest_free_region =
        StrongAlias::<ByteSizeTag, usize>::base_new_T_feac3(allocator_stats.largest_free_region);
    (*stats).last_allocation_status = allocator_stats.allocation_status;
}

impl Heap {
    pub unsafe fn RecordStats(this: *mut Self, stats: *mut HeapStats) {
        (*stats).start_marker = HeapStats::kStartMarker as isize;
        (*stats).end_marker = HeapStats::kEndMarker as isize;
        (*stats).ro_space_size =
            StrongAlias::<ByteSizeTag, usize>::base_new_T_68e01(ReadOnlySpace::Size((*this).read_only_space_));
        (*stats).ro_space_capacity =
            StrongAlias::<ByteSizeTag, usize>::base_new_T_68e01(ReadOnlySpace::Capacity((*this).read_only_space_));
        (*stats).new_space_size = StrongAlias::<ByteSizeTag, usize>::base_new_T_68e01(Self::NewSpaceSize(this));
        (*stats).new_space_capacity = StrongAlias::<ByteSizeTag, usize>::base_new_T_68e01(Self::NewSpaceCapacity(this));
        (*stats).old_space_size = StrongAlias::<ByteSizeTag, usize>::base_new_T_68e01(Space::SizeOfObjects(
            (*this).old_space_ as *const Space,
        ));
        (*stats).old_space_capacity = StrongAlias::<ByteSizeTag, usize>::base_new_T_68e01(PagedSpaceBase::Capacity(
            (*this).old_space_ as *const PagedSpaceBase,
        ));
        (*stats).code_space_size = StrongAlias::<ByteSizeTag, usize>::base_new_T_68e01(Space::SizeOfObjects(
            (*this).code_space_ as *const Space,
        ));
        (*stats).code_space_capacity = StrongAlias::<ByteSizeTag, usize>::base_new_T_68e01(PagedSpaceBase::Capacity(
            (*this).code_space_ as *const PagedSpaceBase,
        ));
        (*stats).map_space_size = StrongAlias::<ByteSizeTag, usize>::base_new_T_68e01(0);
        (*stats).map_space_capacity = StrongAlias::<ByteSizeTag, usize>::base_new_T_68e01(0);
        (*stats).lo_space_size = StrongAlias::<ByteSizeTag, usize>::base_new_T_68e01(LargeObjectSpace::Size(
            (*this).lo_space_ as *const LargeObjectSpace,
        ));
        (*stats).code_lo_space_size = StrongAlias::<ByteSizeTag, usize>::base_new_T_68e01(LargeObjectSpace::Size(
            (*this).code_lo_space_ as *const LargeObjectSpace,
        ));
        GlobalHandles::RecordStats(Isolate::global_handles((*this).isolate_), stats);
        let memory_allocator_size = MemoryAllocator::Size(Self::memory_allocator(this));
        (*stats).memory_allocator_size = StrongAlias::<ByteSizeTag, usize>::base_new_T_feac3(memory_allocator_size);
        (*stats).memory_allocator_capacity = StrongAlias::<ByteSizeTag, usize>::base_new_T_68e01(
            memory_allocator_size.wrapping_add(MemoryAllocator::Available(Self::memory_allocator(this))),
        );
        (*stats).isolate_count = IsolateGroup::GetIsolateCount(Isolate::isolate_group((*this).isolate_));
        (*stats).native_context_count = Self::NumberOfNativeContexts(this);
        (*stats).last_os_error = OS::GetLastError() as usize;
        let allocator_memory = AccountingAllocator::GetCurrentMemoryUsage(Isolate::allocator((*this).isolate_))
            .wrapping_add(StringTable::GetCurrentMemoryUsage(Isolate::string_table((*this).isolate_)));
        (*stats).malloced_memory = StrongAlias::<ByteSizeTag, usize>::base_new_T_feac3(allocator_memory);
        (*stats).is_main_isolate =
            IsolateGroup::main_isolate(Isolate::isolate_group((*this).isolate_)) == (*this).isolate_;
        RecordStatsForCage(
            IsolateGroup::GetPtrComprCage(Isolate::isolate_group((*this).isolate_)),
            &raw mut (*stats).main_cage,
        );
        RecordStatsForCage(
            IsolateGroup::GetTrustedPtrComprCage(Isolate::isolate_group((*this).isolate_)),
            &raw mut (*stats).trusted_cage,
        );
        let code_cage = IsolateGroup::GetCodeRange(Isolate::isolate_group((*this).isolate_));
        if !code_cage.is_null() {
            RecordStatsForCage(code_cage as *mut VirtualMemoryCage, &raw mut (*stats).code_cage);
        }
        (*stats).malloced_memory = StrongAlias::<ByteSizeTag, usize>::base_new_T_68e01(
            (*StrongAlias::<ByteSizeTag, usize>::base_value_bcff7(&raw mut (*stats).malloced_memory))
                .wrapping_add(AccountingAllocator::GetCurrentMemoryUsage(WasmEngine::allocator(GetWasmEngine()))),
        );
        (*stats).malloced_peak_memory = StrongAlias::<ByteSizeTag, usize>::base_new_T_68e01(
            AccountingAllocator::GetMaxMemoryUsage(Isolate::allocator((*this).isolate_)),
        );
        Self::GetFromRingBuffer(this, &raw mut (*stats).last_few_messages as *mut i8);
    }

    pub unsafe fn OldGenerationSizeOfObjects(this: *const Self) -> usize {
        let mut total: usize = 0;
        if FlagValues::sticky_mark_bits.to_bool() {
            total = total.wrapping_add(StickySpace::old_objects_size(Self::sticky_space(this)));
        } else {
            total = total.wrapping_add({
                let this_1 = Self::old_space(this) as *const Space;
                Space::SizeOfObjects(this_1)
            });
        }
        total = total.wrapping_add({
            let this_2 = Self::lo_space(this) as *const LargeObjectSpace;
            LargeObjectSpace::SizeOfObjects(this_2)
        });
        total = total.wrapping_add(Space::SizeOfObjects(Self::code_space(this) as *const Space));
        total = total.wrapping_add({
            let this_3 = Self::code_lo_space(this) as *const LargeObjectSpace;
            LargeObjectSpace::SizeOfObjects(this_3)
        });
        if !Self::shared_space(this).is_null() {
            total = total.wrapping_add(Space::SizeOfObjects(Self::shared_space(this) as *const Space));
        }
        if !Self::shared_lo_space(this).is_null() {
            total = total.wrapping_add({
                let this_4 = Self::shared_lo_space(this) as *const LargeObjectSpace;
                LargeObjectSpace::SizeOfObjects(this_4)
            });
        }
        total = total.wrapping_add(Space::SizeOfObjects(Self::trusted_space(this) as *const Space));
        total = total.wrapping_add({
            let this_5 = Self::trusted_lo_space(this) as *const LargeObjectSpace;
            LargeObjectSpace::SizeOfObjects(this_5)
        });
        total
    }

    pub unsafe fn ReportStatsAsCrashKeys(this: *mut Self, heap_stats: *const HeapStats) {
        if !Isolate::HasCrashKeyStringCallbacks(Self::isolate(this)) {
            return;
        }
        let isolate = Self::isolate(this);
        let mut add_crash_key = Overload_Lambda_Lambda_13e6::new(
            Heap_ReportStatsAsCrashKeys_Lambda_5147 { isolate },
            Heap_ReportStatsAsCrashKeys_Lambda_5164 { isolate },
            Heap_ReportStatsAsCrashKeys_Lambda_5171 { isolate },
            Heap_ReportStatsAsCrashKeys_Lambda_5178 { isolate },
            Heap_ReportStatsAsCrashKeys_Lambda_5182 { isolate },
            Heap_ReportStatsAsCrashKeys_Lambda_5186 { isolate },
            Heap_ReportStatsAsCrashKeys_Lambda_5190 { _empty: 0 },
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_7c852,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8304d,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_7c852 { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8304d { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8304d::call_ByteSize(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).ro_space_size,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9f781,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_a181f,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9f781 { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_a181f { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_a181f::call_ByteSize(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).ro_space_capacity,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ce324,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_fa8c9,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ce324 { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_fa8c9 { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_fa8c9::call_ByteSize(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).new_space_size,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_d1d7f,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_3f062,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_d1d7f { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_3f062 { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_3f062::call_ByteSize(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).new_space_capacity,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8a714,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_a00a5,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8a714 { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_a00a5 { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_a00a5::call_ByteSize(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).old_space_size,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_78852,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_3462e,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_78852 { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_3462e { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_3462e::call_ByteSize(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).old_space_capacity,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_5c681,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_24932,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_5c681 { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_24932 { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_24932::call_ByteSize(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).code_space_size,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ab4fb,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_97d04,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ab4fb { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_97d04 { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_97d04::call_ByteSize(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).code_space_capacity,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_92250,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_57e95,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_92250 { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_57e95 { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_57e95::call_ByteSize(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).map_space_size,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_01a33,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c50a1,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_01a33 { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c50a1 { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c50a1::call_ByteSize(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).map_space_capacity,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_de03c,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9f95a,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_de03c { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9f95a { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9f95a::call_ByteSize(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).lo_space_size,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_2366b,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_234dd,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_2366b { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_234dd { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_234dd::call_ByteSize(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).code_lo_space_size,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c2e88,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_49a5a,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c2e88 { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_49a5a { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_49a5a::call_usize(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).global_handle_count,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_620e6,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_629d8,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_620e6 { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_629d8 { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_629d8::call_usize(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).weak_global_handle_count,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9632d,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ecb24,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9632d { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ecb24 { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ecb24::call_usize(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).pending_global_handle_count,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_48102,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_72ab7,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_48102 { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_72ab7 { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_72ab7::call_usize(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).near_death_global_handle_count,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_dc15b,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_3386d,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_dc15b { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_3386d { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_3386d::call_usize(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).free_global_handle_count,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_59493,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_abfd0,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_59493 { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_abfd0 { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_abfd0::call_ByteSize(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).memory_allocator_size,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_99fd7,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_7ee4f,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_99fd7 { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_7ee4f { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_7ee4f::call_ByteSize(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).memory_allocator_capacity,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_0b7cd,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c42bb,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_0b7cd { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c42bb { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c42bb::call_ByteSize(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).malloced_memory,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_f4a0d,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9e52a,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_f4a0d { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9e52a { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9e52a::call_ByteSize(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).malloced_peak_memory,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_109d1,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_687a7,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_109d1 { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_687a7 { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_687a7::call_usize(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).isolate_count,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ba57f,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9b5e4,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ba57f { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9b5e4 { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9b5e4::call_usize(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).native_context_count,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_96624,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8c57f,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_96624 { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8c57f { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8c57f::call_usize(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).last_os_error,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_083c3,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_94f67,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_083c3 { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_94f67 { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_94f67::call_bool(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).is_main_isolate,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_17645,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_e2e67,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_17645 { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_e2e67 { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_17645::call(
            &raw const visitor.base_Lambda,
            &raw const (*heap_stats).main_cage,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ee4f5,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_7b3c8,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ee4f5 { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_7b3c8 { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ee4f5::call(
            &raw const visitor.base_Lambda,
            &raw const (*heap_stats).trusted_cage,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_1d163,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_32e7e,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_1d163 { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_32e7e { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_1d163::call(
            &raw const visitor.base_Lambda,
            &raw const (*heap_stats).code_cage,
        );
        let visitor = absl_Overload_7a49b::<
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c5627,
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8dbd6,
        >::new(
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c5627 { add_crash_key: &raw mut add_crash_key },
            internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8dbd6 { add_crash_key: &raw mut add_crash_key },
        );
        internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8dbd6::call_i8_array(
            &raw const visitor.base_Lambda_,
            &raw const (*heap_stats).last_few_messages,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_ReportStatsAsCrashKeys_Lambda_5147 {
    pub isolate: *mut Isolate,
}

impl Heap_ReportStatsAsCrashKeys_Lambda_5147 {
    #[inline]
    pub unsafe fn call(this: *const Self, name: *const i8, value: *const StrongAlias<ByteSizeTag, usize>) {
        let kBufferSize: usize = 32;
        rt::local!(buffer, [i8; 32]);
        let bytes = *StrongAlias::<ByteSizeTag, usize>::value_const(value);
        let len: usize = if bytes >= MB as usize {
            rt::snprintf(buffer as *mut i8, kBufferSize, c"%.2fMB".as_ptr(), rt::va!(bytes as f64 / MB as f64)) as usize
        } else if bytes >= KB as usize {
            rt::snprintf(buffer as *mut i8, kBufferSize, c"%.2fKB".as_ptr(), rt::va!(bytes as f64 / KB as f64)) as usize
        } else {
            rt::snprintf(buffer as *mut i8, kBufferSize, c"%zuB".as_ptr(), rt::va!(bytes)) as usize
        };
        Isolate::AddCrashKeyString(
            (*this).isolate,
            name,
            crash_key_size::Size32,
            basic_string_view::<i8, char_traits_i8>::new_T(buffer as *const i8, len),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_ReportStatsAsCrashKeys_Lambda_5164 {
    pub isolate: *mut Isolate,
}

impl Heap_ReportStatsAsCrashKeys_Lambda_5164 {
    #[inline]
    pub unsafe fn call(this: *const Self, name: *const i8, value: usize) {
        let kBufferSize: usize = 32;
        rt::local!(buffer, [i8; 32]);
        let len = rt::snprintf(buffer as *mut i8, kBufferSize, c"%zu".as_ptr(), rt::va!(value)) as usize;
        Isolate::AddCrashKeyString(
            (*this).isolate,
            name,
            crash_key_size::Size32,
            basic_string_view::<i8, char_traits_i8>::new_T(buffer as *const i8, len),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_ReportStatsAsCrashKeys_Lambda_5171 {
    pub isolate: *mut Isolate,
}

impl Heap_ReportStatsAsCrashKeys_Lambda_5171 {
    #[inline]
    pub unsafe fn call(this: *const Self, name: *const i8, value: *const StrongAlias<HexAddressTag, usize>) {
        let kBufferSize: usize = 32;
        rt::local!(buffer, [i8; 32]);
        let len = rt::snprintf(
            buffer as *mut i8,
            kBufferSize,
            c"0x%zx".as_ptr(),
            rt::va!(*StrongAlias::<HexAddressTag, usize>::op_deref_const(value)),
        ) as usize;
        Isolate::AddCrashKeyString(
            (*this).isolate,
            name,
            crash_key_size::Size32,
            basic_string_view::<i8, char_traits_i8>::new_T(buffer as *const i8, len),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_ReportStatsAsCrashKeys_Lambda_5178 {
    pub isolate: *mut Isolate,
}

impl Heap_ReportStatsAsCrashKeys_Lambda_5178 {
    #[inline]
    pub unsafe fn call(this: *const Self, name: *const i8, value: *const [i8; 513]) {
        let value_view =
            basic_string_view::<i8, char_traits_i8>::new_T(value as *const i8, rt::strlen(value as *const i8));
        Isolate::AddCrashKeyString((*this).isolate, name, crash_key_size::Size1024, value_view);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_ReportStatsAsCrashKeys_Lambda_5182 {
    pub isolate: *mut Isolate,
}

impl Heap_ReportStatsAsCrashKeys_Lambda_5182 {
    #[inline]
    pub unsafe fn call(this: *const Self, name: *const i8, value: bool) {
        Isolate::AddCrashKeyString(
            (*this).isolate,
            name,
            crash_key_size::Size32,
            if value {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"true".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"false".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                }
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_ReportStatsAsCrashKeys_Lambda_5186 {
    pub isolate: *mut Isolate,
}

impl Heap_ReportStatsAsCrashKeys_Lambda_5186 {
    #[inline]
    pub unsafe fn call(this: *const Self, name: *const i8, value: BoundedPageAllocator_AllocationStatus) {
        Isolate::AddCrashKeyString(
            (*this).isolate,
            name,
            crash_key_size::Size64,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(ToString(value)),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_ReportStatsAsCrashKeys_Lambda_5190 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_629d8 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_32e7e {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ab4fb {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_96624 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_92250 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_f4a0d {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_3f062 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8304d {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_de03c {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8c57f {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_94f67 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9b5e4 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_620e6 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_78852 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_01a33 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_e2e67 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c42bb {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_5c681 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_7ee4f {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_72ab7 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_49a5a {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_a00a5 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_17645 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_234dd {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_7b3c8 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_7c852 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_24932 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8a714 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ce324 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9632d {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c5627 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_3386d {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_d1d7f {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_48102 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c2e88 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_1d163 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9f95a {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_2366b {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9e52a {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_687a7 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_0b7cd {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ecb24 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_dc15b {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_59493 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_99fd7 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_3462e {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9f781 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_97d04 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_109d1 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8dbd6 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_fa8c9 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_abfd0 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_57e95 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_a181f {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_083c3 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c50a1 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ba57f {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ee4f5 {
    pub add_crash_key: *mut Overload_Lambda_Lambda_13e6,
}

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_code_cage_free_size: rt::Const<__Cr_array_b7f31<i8, 27>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 27> { __elems_: rt::chars(b"v8-oom-code-cage-free-size") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_code_cage_largest_free_region: rt::Const<
    __Cr_array_b7f31<i8, 37>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 37> { __elems_: rt::chars(b"v8-oom-code-cage-largest-free-region") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_code_cage_last_alloc_status: rt::Const<
    __Cr_array_b7f31<i8, 35>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 35> { __elems_: rt::chars(b"v8-oom-code-cage-last-alloc-status") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_code_cage_size: rt::Const<__Cr_array_b7f31<i8, 22>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 22> { __elems_: rt::chars(b"v8-oom-code-cage-size") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_code_cage_start: rt::Const<__Cr_array_b7f31<i8, 23>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 23> { __elems_: rt::chars(b"v8-oom-code-cage-start") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_code_lo_space_size: rt::Const<
    __Cr_array_b7f31<i8, 26>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 26> { __elems_: rt::chars(b"v8-oom-code-lo-space-size") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_code_space_capacity: rt::Const<
    __Cr_array_b7f31<i8, 27>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 27> { __elems_: rt::chars(b"v8-oom-code-space-capacity") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_code_space_size: rt::Const<
    __Cr_array_b7f31<i8, 23>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 23> { __elems_: rt::chars(b"v8-oom-code-space-size") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_usize_crash_key_free_global_handle_count: rt::Const<
    __Cr_array_b7f31<i8, 32>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 32> { __elems_: rt::chars(b"v8-oom-free-global-handle-count") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_usize_crash_key_global_handle_count: rt::Const<
    __Cr_array_b7f31<i8, 27>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 27> { __elems_: rt::chars(b"v8-oom-global-handle-count") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_bool_crash_key_is_main_isolate: rt::Const<__Cr_array_b7f31<i8, 23>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 23> { __elems_: rt::chars(b"v8-oom-is-main-isolate") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_usize_crash_key_isolate_count: rt::Const<__Cr_array_b7f31<i8, 21>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 21> { __elems_: rt::chars(b"v8-oom-isolate-count") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_i8_array_crash_key_last_few_messages: rt::Const<
    __Cr_array_b7f31<i8, 25>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 25> { __elems_: rt::chars(b"v8-oom-last-few-messages") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_usize_crash_key_last_os_error: rt::Const<__Cr_array_b7f31<i8, 21>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 21> { __elems_: rt::chars(b"v8-oom-last-os-error") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_lo_space_size: rt::Const<
    __Cr_array_b7f31<i8, 21>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 21> { __elems_: rt::chars(b"v8-oom-lo-space-size") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_main_cage_free_size: rt::Const<__Cr_array_b7f31<i8, 27>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 27> { __elems_: rt::chars(b"v8-oom-main-cage-free-size") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_main_cage_largest_free_region: rt::Const<
    __Cr_array_b7f31<i8, 37>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 37> { __elems_: rt::chars(b"v8-oom-main-cage-largest-free-region") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_main_cage_last_alloc_status: rt::Const<
    __Cr_array_b7f31<i8, 35>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 35> { __elems_: rt::chars(b"v8-oom-main-cage-last-alloc-status") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_main_cage_size: rt::Const<__Cr_array_b7f31<i8, 22>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 22> { __elems_: rt::chars(b"v8-oom-main-cage-size") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_main_cage_start: rt::Const<__Cr_array_b7f31<i8, 23>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 23> { __elems_: rt::chars(b"v8-oom-main-cage-start") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_malloced_memory: rt::Const<
    __Cr_array_b7f31<i8, 23>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 23> { __elems_: rt::chars(b"v8-oom-malloced-memory") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_malloced_peak_memory: rt::Const<
    __Cr_array_b7f31<i8, 28>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 28> { __elems_: rt::chars(b"v8-oom-malloced-peak-memory") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_map_space_capacity: rt::Const<
    __Cr_array_b7f31<i8, 26>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 26> { __elems_: rt::chars(b"v8-oom-map-space-capacity") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_map_space_size: rt::Const<
    __Cr_array_b7f31<i8, 22>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 22> { __elems_: rt::chars(b"v8-oom-map-space-size") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_memory_allocator_capacity: rt::Const<
    __Cr_array_b7f31<i8, 33>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 33> { __elems_: rt::chars(b"v8-oom-memory-allocator-capacity") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_memory_allocator_size: rt::Const<
    __Cr_array_b7f31<i8, 29>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 29> { __elems_: rt::chars(b"v8-oom-memory-allocator-size") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_usize_crash_key_native_context_count: rt::Const<
    __Cr_array_b7f31<i8, 28>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 28> { __elems_: rt::chars(b"v8-oom-native-context-count") });

pub static ReportStatsAsCrashKeys_Lambda_call_usize_crash_key_near_death_global_handle_count: rt::Const<
    __Cr_array_b7f31<i8, 38>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 38> { __elems_: rt::chars(b"v8-oom-near-death-global-handle-count") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_new_space_capacity: rt::Const<
    __Cr_array_b7f31<i8, 26>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 26> { __elems_: rt::chars(b"v8-oom-new-space-capacity") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_new_space_size: rt::Const<
    __Cr_array_b7f31<i8, 22>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 22> { __elems_: rt::chars(b"v8-oom-new-space-size") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_old_space_capacity: rt::Const<
    __Cr_array_b7f31<i8, 26>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 26> { __elems_: rt::chars(b"v8-oom-old-space-capacity") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_old_space_size: rt::Const<
    __Cr_array_b7f31<i8, 22>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 22> { __elems_: rt::chars(b"v8-oom-old-space-size") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_usize_crash_key_pending_global_handle_count: rt::Const<
    __Cr_array_b7f31<i8, 35>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 35> { __elems_: rt::chars(b"v8-oom-pending-global-handle-count") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_ro_space_capacity: rt::Const<
    __Cr_array_b7f31<i8, 25>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 25> { __elems_: rt::chars(b"v8-oom-ro-space-capacity") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_ro_space_size: rt::Const<
    __Cr_array_b7f31<i8, 21>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 21> { __elems_: rt::chars(b"v8-oom-ro-space-size") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_trusted_cage_free_size: rt::Const<
    __Cr_array_b7f31<i8, 30>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 30> { __elems_: rt::chars(b"v8-oom-trusted-cage-free-size") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_trusted_cage_largest_free_region: rt::Const<
    __Cr_array_b7f31<i8, 40>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 40> { __elems_: rt::chars(b"v8-oom-trusted-cage-largest-free-region") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_trusted_cage_last_alloc_status: rt::Const<
    __Cr_array_b7f31<i8, 38>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 38> { __elems_: rt::chars(b"v8-oom-trusted-cage-last-alloc-status") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_trusted_cage_size: rt::Const<__Cr_array_b7f31<i8, 25>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 25> { __elems_: rt::chars(b"v8-oom-trusted-cage-size") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_trusted_cage_start: rt::Const<__Cr_array_b7f31<i8, 26>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 26> { __elems_: rt::chars(b"v8-oom-trusted-cage-start") });

pub static Heap_ReportStatsAsCrashKeys_Lambda_call_usize_crash_key_weak_global_handle_count: rt::Const<
    __Cr_array_b7f31<i8, 32>,
> = rt::Const::new(__Cr_array_b7f31::<i8, 32> { __elems_: rt::chars(b"v8-oom-weak-global-handle-count") });

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_17645 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const CageStats) {
        Heap_ReportStatsAsCrashKeys_Lambda_5171::call(
            &raw const (*(*this).add_crash_key).base_Lambda__,
            __Cr_array_b7f31::<i8, 23>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_main_cage_start.p(),
            ),
            &raw const (*value).start,
        );
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 22>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_main_cage_size.p(),
            ),
            &raw const (*value).size,
        );
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 27>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_main_cage_free_size.p(),
            ),
            &raw const (*value).free_size,
        );
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 37>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_main_cage_largest_free_region.p(),
            ),
            &raw const (*value).largest_free_region,
        );
        Heap_ReportStatsAsCrashKeys_Lambda_5186::call(
            &raw const (*(*this).add_crash_key).base_Lambda_____,
            __Cr_array_b7f31::<i8, 35>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_main_cage_last_alloc_status.p(),
            ),
            (*value).last_allocation_status,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_1d163 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const CageStats) {
        Heap_ReportStatsAsCrashKeys_Lambda_5171::call(
            &raw const (*(*this).add_crash_key).base_Lambda__,
            __Cr_array_b7f31::<i8, 23>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_code_cage_start.p(),
            ),
            &raw const (*value).start,
        );
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 22>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_code_cage_size.p(),
            ),
            &raw const (*value).size,
        );
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 27>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_code_cage_free_size.p(),
            ),
            &raw const (*value).free_size,
        );
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 37>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_code_cage_largest_free_region.p(),
            ),
            &raw const (*value).largest_free_region,
        );
        Heap_ReportStatsAsCrashKeys_Lambda_5186::call(
            &raw const (*(*this).add_crash_key).base_Lambda_____,
            __Cr_array_b7f31::<i8, 35>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_code_cage_last_alloc_status.p(),
            ),
            (*value).last_allocation_status,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ee4f5 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const CageStats) {
        Heap_ReportStatsAsCrashKeys_Lambda_5171::call(
            &raw const (*(*this).add_crash_key).base_Lambda__,
            __Cr_array_b7f31::<i8, 26>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_trusted_cage_start.p(),
            ),
            &raw const (*value).start,
        );
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 25>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_trusted_cage_size.p(),
            ),
            &raw const (*value).size,
        );
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 30>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_trusted_cage_free_size.p(),
            ),
            &raw const (*value).free_size,
        );
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 40>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_trusted_cage_largest_free_region.p(),
            ),
            &raw const (*value).largest_free_region,
        );
        Heap_ReportStatsAsCrashKeys_Lambda_5186::call(
            &raw const (*(*this).add_crash_key).base_Lambda_____,
            __Cr_array_b7f31::<i8, 38>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_crash_key_trusted_cage_last_alloc_status.p(),
            ),
            (*value).last_allocation_status,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_94f67 {
    #[inline]
    pub unsafe fn call_bool(this: *const Self, value: *const bool) {
        Heap_ReportStatsAsCrashKeys_Lambda_5182::call(
            &raw const (*(*this).add_crash_key).base_Lambda____,
            __Cr_array_b7f31::<i8, 23>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_bool_crash_key_is_main_isolate.p(),
            ),
            *value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8dbd6 {
    #[inline]
    pub unsafe fn call_i8_array(this: *const Self, value: *const [i8; 513]) {
        Heap_ReportStatsAsCrashKeys_Lambda_5178::call(
            &raw const (*(*this).add_crash_key).base_Lambda___,
            __Cr_array_b7f31::<i8, 25>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_i8_array_crash_key_last_few_messages.p(),
            ),
            value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_629d8 {
    #[inline]
    pub unsafe fn call_usize(this: *const Self, value: *const usize) {
        Heap_ReportStatsAsCrashKeys_Lambda_5164::call(
            &raw const (*(*this).add_crash_key).base_Lambda_,
            __Cr_array_b7f31::<i8, 32>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_usize_crash_key_weak_global_handle_count.p(),
            ),
            *value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8c57f {
    #[inline]
    pub unsafe fn call_usize(this: *const Self, value: *const usize) {
        Heap_ReportStatsAsCrashKeys_Lambda_5164::call(
            &raw const (*(*this).add_crash_key).base_Lambda_,
            __Cr_array_b7f31::<i8, 21>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_usize_crash_key_last_os_error.p(),
            ),
            *value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9b5e4 {
    #[inline]
    pub unsafe fn call_usize(this: *const Self, value: *const usize) {
        Heap_ReportStatsAsCrashKeys_Lambda_5164::call(
            &raw const (*(*this).add_crash_key).base_Lambda_,
            __Cr_array_b7f31::<i8, 28>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_usize_crash_key_native_context_count.p(),
            ),
            *value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_72ab7 {
    #[inline]
    pub unsafe fn call_usize(this: *const Self, value: *const usize) {
        Heap_ReportStatsAsCrashKeys_Lambda_5164::call(
            &raw const (*(*this).add_crash_key).base_Lambda_,
            __Cr_array_b7f31::<i8, 38>::data_const(
                ReportStatsAsCrashKeys_Lambda_call_usize_crash_key_near_death_global_handle_count.p(),
            ),
            *value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_49a5a {
    #[inline]
    pub unsafe fn call_usize(this: *const Self, value: *const usize) {
        Heap_ReportStatsAsCrashKeys_Lambda_5164::call(
            &raw const (*(*this).add_crash_key).base_Lambda_,
            __Cr_array_b7f31::<i8, 27>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_usize_crash_key_global_handle_count.p(),
            ),
            *value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_3386d {
    #[inline]
    pub unsafe fn call_usize(this: *const Self, value: *const usize) {
        Heap_ReportStatsAsCrashKeys_Lambda_5164::call(
            &raw const (*(*this).add_crash_key).base_Lambda_,
            __Cr_array_b7f31::<i8, 32>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_usize_crash_key_free_global_handle_count.p(),
            ),
            *value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_687a7 {
    #[inline]
    pub unsafe fn call_usize(this: *const Self, value: *const usize) {
        Heap_ReportStatsAsCrashKeys_Lambda_5164::call(
            &raw const (*(*this).add_crash_key).base_Lambda_,
            __Cr_array_b7f31::<i8, 21>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_usize_crash_key_isolate_count.p(),
            ),
            *value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_ecb24 {
    #[inline]
    pub unsafe fn call_usize(this: *const Self, value: *const usize) {
        Heap_ReportStatsAsCrashKeys_Lambda_5164::call(
            &raw const (*(*this).add_crash_key).base_Lambda_,
            __Cr_array_b7f31::<i8, 35>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_usize_crash_key_pending_global_handle_count.p(),
            ),
            *value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_3f062 {
    #[inline]
    pub unsafe fn call_ByteSize(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 26>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_new_space_capacity.p(),
            ),
            value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_8304d {
    #[inline]
    pub unsafe fn call_ByteSize(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 21>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_ro_space_size.p(),
            ),
            value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c42bb {
    #[inline]
    pub unsafe fn call_ByteSize(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 23>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_malloced_memory.p(),
            ),
            value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_7ee4f {
    #[inline]
    pub unsafe fn call_ByteSize(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 33>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_memory_allocator_capacity.p(),
            ),
            value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_a00a5 {
    #[inline]
    pub unsafe fn call_ByteSize(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 22>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_old_space_size.p(),
            ),
            value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_234dd {
    #[inline]
    pub unsafe fn call_ByteSize(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 26>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_code_lo_space_size.p(),
            ),
            value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_24932 {
    #[inline]
    pub unsafe fn call_ByteSize(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 23>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_code_space_size.p(),
            ),
            value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9f95a {
    #[inline]
    pub unsafe fn call_ByteSize(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 21>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_lo_space_size.p(),
            ),
            value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_9e52a {
    #[inline]
    pub unsafe fn call_ByteSize(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 28>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_malloced_peak_memory.p(),
            ),
            value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_3462e {
    #[inline]
    pub unsafe fn call_ByteSize(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 26>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_old_space_capacity.p(),
            ),
            value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_97d04 {
    #[inline]
    pub unsafe fn call_ByteSize(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 27>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_code_space_capacity.p(),
            ),
            value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_fa8c9 {
    #[inline]
    pub unsafe fn call_ByteSize(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 22>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_new_space_size.p(),
            ),
            value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_abfd0 {
    #[inline]
    pub unsafe fn call_ByteSize(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 29>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_memory_allocator_size.p(),
            ),
            value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_57e95 {
    #[inline]
    pub unsafe fn call_ByteSize(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 22>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_map_space_size.p(),
            ),
            value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_a181f {
    #[inline]
    pub unsafe fn call_ByteSize(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 25>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_ro_space_capacity.p(),
            ),
            value,
        );
    }
}

impl internal_Heap_ReportStatsAsCrashKeys_Lambda_5218_c50a1 {
    #[inline]
    pub unsafe fn call_ByteSize(this: *const Self, value: *const StrongAlias<ByteSizeTag, usize>) {
        Heap_ReportStatsAsCrashKeys_Lambda_5147::call(
            (*this).add_crash_key as *const Heap_ReportStatsAsCrashKeys_Lambda_5147,
            __Cr_array_b7f31::<i8, 26>::data_const(
                Heap_ReportStatsAsCrashKeys_Lambda_call_ByteSize_crash_key_map_space_capacity.p(),
            ),
            value,
        );
    }
}

impl Heap {
    pub unsafe fn OldGenerationWastedBytes(this: *const Self) -> usize {
        let mut spaces = PagedSpaceIterator::new(this);
        let mut total: usize = 0;
        let mut space = PagedSpaceIterator::Next(&raw mut spaces);
        while !space.is_null() {
            total = total.wrapping_add(PagedSpaceBase::Waste(space as *const PagedSpaceBase));
            space = PagedSpaceIterator::Next(&raw mut spaces);
        }
        total
    }

    pub unsafe fn OldGenerationConsumedBytes(this: *const Self) -> usize {
        Self::OldGenerationSizeOfObjects(this).wrapping_add(Self::OldGenerationWastedBytes(this))
    }

    pub unsafe fn YoungGenerationSizeOfObjects(this: *const Self) -> usize {
        if FlagValues::sticky_mark_bits.to_bool() {
            return StickySpace::young_objects_size(Self::sticky_space(this)).wrapping_add({
                let this_1 = Self::new_lo_space(this) as *const LargeObjectSpace;
                LargeObjectSpace::SizeOfObjects(this_1)
            });
        }
        let this_2 = Self::new_space(this) as *const Space;
        ((**(this_2 as *const *const Space_vtable)).SizeOfObjects)(this_2).wrapping_add({
            let this_3 = Self::new_lo_space(this) as *const LargeObjectSpace;
            LargeObjectSpace::SizeOfObjects(this_3)
        })
    }

    pub unsafe fn YoungGenerationWastedBytes(this: *const Self) -> usize {
        PagedSpaceBase::Waste(PagedNewSpace::paged_space(Self::paged_new_space(this)) as *const PagedSpaceBase)
    }

    pub unsafe fn YoungGenerationConsumedBytes(this: *const Self) -> usize {
        if Self::new_space(this).is_null() {
            return 0;
        }
        if (*v8_flags.p()).minor_ms.to_bool() {
            return Self::YoungGenerationSizeOfObjects(this).wrapping_add(Self::YoungGenerationWastedBytes(this));
        }
        // When using Scavenger, memory is compacted. Thus wasted space is always 0.
        // The diff between `new_space()->SizeOfObjects()` and
        // `new_space()->CurrentCapacitySafe()` is less than one page. Using capacity
        // here is also easier for concurrency since this method is reachable from
        // background old allocations.
        SemiSpaceNewSpace::CurrentCapacitySafe(Self::semi_space_new_space(this)).wrapping_add({
            let this_1 = Self::new_lo_space(this) as *const LargeObjectSpace;
            LargeObjectSpace::SizeOfObjects(this_1)
        })
    }

    pub unsafe fn EmbedderSizeOfObjects(this: *const Self) -> usize {
        crate::src::heap::cppgc_js::cpp_heap::CppHeap::used_size(crate::src::heap::cppgc_js::cpp_heap::CppHeap::From(
            (*this).cpp_heap_,
        ))
    }

    pub unsafe fn GlobalSizeOfObjects(this: *const Self) -> usize {
        Self::OldGenerationSizeOfObjects(this)
            .wrapping_add(Self::EmbedderSizeOfObjects(this))
            .wrapping_add(Self::external_memory(this))
    }

    pub unsafe fn GlobalWastedBytes(this: *const Self) -> usize { Self::OldGenerationWastedBytes(this) }

    pub unsafe fn GlobalConsumedBytes(this: *const Self) -> usize {
        saturated_cast_usize_eab3(Self::GlobalSizeOfObjects(this).wrapping_add(Self::GlobalWastedBytes(this)))
    }

    pub unsafe fn OldGenerationAllocationLimitForTesting(this: *const Self) -> usize {
        HeapLimits::old_generation_allocation_limit(Self::limits(this))
    }

    pub unsafe fn GlobalAllocationLimitForTesting(this: *const Self) -> usize {
        HeapLimits::global_allocation_limit(Self::limits(this))
    }

    pub unsafe fn AllocatedExternalMemorySinceMarkCompact(this: *const Self) -> usize {
        let total_bytes = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).external_memory_total_.base.base,
            memory_order_relaxed,
        );
        let low_since_mark_compact_bytes = HeapLimits::external_memory_low_since_last_gc(Self::limits(this));
        if total_bytes <= low_since_mark_compact_bytes {
            return 0;
        }
        total_bytes.wrapping_sub(low_since_mark_compact_bytes)
    }

    /// We allow incremental marking to overshoot the V8 and global allocation
    /// limit for performance reasons. If the overshoot is too large then we are
    /// more eager to finalize incremental marking.
    pub unsafe fn AllocationLimitOvershotByLargeMargin(this: *const Self) -> bool {
        let mut old_generation_consumed = Self::OldGenerationConsumedBytes(this);
        if IncrementalMarking::IsMajorMarking(Self::incremental_marking(this)) {
            // No interleaved GCs, so we count young gen as part of old gen.
            old_generation_consumed = old_generation_consumed.wrapping_add(Self::YoungGenerationConsumedBytes(this));
        }
        let global_consumed = Self::GlobalConsumedBytes(this);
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

pub unsafe fn GetFixedMarginForInputHandlingBytes() -> usize {
    let fixed_margin: i32 = rt::clamp((*v8_flags.p()).fixed_margin_for_input_handling.to_i32(), 0i32, 64i32);
    fixed_margin.wrapping_mul(MB) as usize
}

impl Heap {
    /// While handling input, we allow allocations to overshoot the limits by a
    /// fixed margin, to decrease the chances of running a GC during that window.
    pub unsafe fn AllocationLimitOvershotByFixedMargin(this: *const Self, overshoot_margin: usize) -> bool {
        let mut old_generation_size = Self::OldGenerationConsumedBytes(this);
        if IncrementalMarking::IsMajorMarking(Self::incremental_marking(this)) {
            // No interleaved GCs, so we count young gen as part of old gen.
            old_generation_size = old_generation_size.wrapping_add(Self::YoungGenerationConsumedBytes(this));
        }
        let old_gen_limit = HeapLimits::old_generation_allocation_limit(Self::limits(this));
        if old_generation_size > old_gen_limit.wrapping_add(overshoot_margin) {
            return true;
        }
        if Self::GlobalConsumedBytes(this)
            > HeapLimits::global_allocation_limit(Self::limits(this)).wrapping_add(overshoot_margin)
        {
            return true;
        }
        false
    }

    pub unsafe fn ShouldOptimizeForLoadTime(this: *const Self) -> bool {
        Self::IsLoading(this) && !Self::AllocationLimitOvershotByLargeMargin(this)
    }

    pub unsafe fn ShouldOptimizeForInputHandlingResponsiveness(this: *const Self) -> bool {
        if !(*v8_flags.p()).optimize_for_input_handling.to_bool() {
            return false;
        }
        // TODO(crbug.com/444705203): The current implementation of input mode tracks
        // our state, regardless of if the flag is enabled or not. This is to allow us
        // to add metrics. If we end up not needing this for metrics, consider
        // simplifying the state here.
        Self::IsInputHandling(this)
            && !(Self::AllocationLimitOvershotByFixedMargin(this, GetFixedMarginForInputHandlingBytes())
                || Self::AllocationLimitOvershotByLargeMargin(this))
    }
}

impl Heap_GCHintState {
    pub unsafe fn IsInitialized(this: *const Self) -> bool {
        let start_time = __atomic_base_f64_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).start_time_ms_.base,
            memory_order_relaxed,
        );
        start_time != Self::kInactive
    }

    pub unsafe fn IsActive(this: *const Self, heap: *const Heap) -> bool {
        let start_time = __atomic_base_f64_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).start_time_ms_.base,
            memory_order_relaxed,
        );
        start_time != Self::kInactive && Heap::MonotonicallyIncreasingTimeInMs(heap) < start_time + Self::max_time(this)
    }
}

impl Heap {
    pub unsafe fn IsLoading(this: *const Self) -> bool {
        Heap_GCHintState::IsActive(&raw const (*this).loading_state_, this)
    }

    pub unsafe fn IsInputHandling(this: *const Self) -> bool {
        Heap_GCHintState::IsActive(&raw const (*this).input_handling_state_, this)
    }

    pub unsafe fn IsLoadingInitialized(this: *const Self) -> bool {
        Heap_GCHintState::IsInitialized(&raw const (*this).loading_state_)
    }

    pub unsafe fn IsInputHandlingInitialized(this: *const Self) -> bool {
        Heap_GCHintState::IsInitialized(&raw const (*this).input_handling_state_)
    }

    /// This predicate is called when an old generation space cannot allocated from
    /// the free list and is about to add a new page. Returning false will cause a
    /// major GC. It happens when the old generation allocation limit is reached and
    /// - either we need to optimize for memory usage,
    /// - or the incremental marking is not in progress and we cannot start it.
    pub unsafe fn ShouldExpandOldGenerationOnSlowAllocation(
        this: *mut Self,
        local_heap: *mut LocalHeap,
        origin: AllocationOrigin,
    ) -> bool {
        if Self::always_allocate(this) {
            return true;
        }
        if Self::OldGenerationSpaceAvailable(this) > 0 && Self::GlobalSpaceAvailable(this) > 0 {
            return true;
        }
        // We reached the old generation or global allocation limit.

        // Allocations in the GC should always succeed if possible.
        if origin == allocation_origin::kGC {
            return true;
        }
        // Background threads need to be allowed to allocate without GC after teardown
        // was initiated.
        if Self::gc_state(this) == Self::TEAR_DOWN {
            return true;
        }
        // Allocations need to succeed during isolate deserialization. With shared
        // heap allocations, a client isolate may perform shared heap allocations
        // during isolate deserialization as well.
        if !Self::deserialization_complete(this) || !Self::deserialization_complete(LocalHeap::heap(local_heap)) {
            return true;
        }
        // Make it more likely that retry of allocations succeeds.
        if LocalHeap::IsRetryOfFailedAllocation(local_heap) {
            return true;
        }
        // Background thread requested GC, allocation should fail
        if Self::CollectionRequested(this) {
            return false;
        }
        if Self::ShouldOptimizeForLoadTime(this) {
            return true;
        }
        if Self::ShouldOptimizeForInputHandlingResponsiveness(this) {
            return true;
        }
        if IncrementalMarking::IsMajorMarking(Self::incremental_marking(this))
            && Self::AllocationLimitOvershotByLargeMargin(this)
        {
            return false;
        }
        if IncrementalMarking::IsStopped(Self::incremental_marking(this)) {
            let mut parts = Self::IncrementalMarkingLimitReached(this);
            let limit = __Cr_get_T_610_8d36b::<Heap_IncrementalMarkingLimit, *const i8>(&raw mut parts);
            if *limit == heap_incremental_marking_limit::kNoLimit {
                // We cannot start incremental marking.
                return false;
            }
        }
        true
    }

    /// This predicate is called when an young generation space cannot allocated
    /// from the free list and is about to add a new page. Returning false will
    /// cause a GC.
    pub unsafe fn ShouldExpandYoungGenerationOnSlowAllocation(this: *mut Self, allocation_size: usize) -> bool {
        if Self::always_allocate(this) {
            return true;
        }
        if Self::gc_state(this) == Self::TEAR_DOWN {
            return true;
        }
        if !Self::CanPromoteYoungAndExpandOldGeneration(this, allocation_size) {
            // Assuming all of new space is alive, doing a full GC and promoting all
            // objects should still succeed. Don't let new space grow if it means it
            // will exceed the available size of old space.
            return false;
        }
        if IncrementalMarking::IsMajorMarking(Self::incremental_marking(this))
            && !Self::AllocationLimitOvershotByLargeMargin(this)
        {
            // Allocate a new page during full GC incremental marking to avoid
            // prematurely finalizing the incremental GC. Once the full GC is over, new
            // space will be empty and capacity will be reset.
            return true;
        }
        false
    }

    pub unsafe fn IsNewSpaceAllowedToGrowAboveTargetCapacity(this: *const Self) -> bool {
        Self::always_allocate(this)
            || Self::gc_state(this) == Self::TEAR_DOWN
            || IncrementalMarking::IsMarking(Self::incremental_marking(this))
    }

    pub unsafe fn CurrentHeapGrowingMode(this: *mut Self) -> HeapGrowingMode {
        if Self::ShouldReduceMemory(this) || (*v8_flags.p()).stress_compaction.to_bool() {
            return heap_growing_mode::kMinimal;
        }
        if Self::ShouldOptimizeForMemoryUsage(this) {
            return heap_growing_mode::kConservative;
        }
        if !Self::memory_reducer(this).is_null() && {
            let this_1 = Self::memory_reducer(this);
            ((**(this_1 as *const *const MemoryReducerBase_vtable)).ShouldGrowHeapSlowly)(this_1)
        } {
            return heap_growing_mode::kSlow;
        }
        heap_growing_mode::kDefault
    }
}

pub unsafe fn PercentToLimit(size_at_gc: usize, size_now: usize, limit: usize) -> f64 {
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
    pub unsafe fn PercentToOldGenerationLimit(this: *const Self) -> f64 {
        PercentToLimit(
            HeapLimits::OldGenerationConsumedBytesAtLastGC(Self::limits(this)),
            Self::OldGenerationConsumedBytes(this),
            HeapLimits::old_generation_allocation_limit(Self::limits(this)),
        )
    }

    pub unsafe fn PercentToGlobalMemoryLimit(this: *const Self) -> f64 {
        PercentToLimit(
            HeapLimits::GlobalConsumedBytesAtLastGC(Self::limits(this)),
            Self::GlobalConsumedBytes(this),
            HeapLimits::global_allocation_limit(Self::limits(this)),
        )
    }

    /// - kNoLimit means that either incremental marking is disabled or it is too
    /// early to start incremental marking.
    /// - kSoftLimit means that incremental marking should be started soon.
    /// - kHardLimit means that incremental marking should be started immediately.
    /// - kFallbackForEmbedderLimit means that incremental marking should be
    /// started as soon as the embedder does not allocate with high throughput
    /// anymore.
    pub unsafe fn IncrementalMarkingLimitReached(this: *mut Self) -> pair<Heap_IncrementalMarkingLimit, *const i8> {
        // InstructionStream using an AlwaysAllocateScope assumes that the GC state
        // does not change; that implies that no marking steps must be performed.
        if !IncrementalMarking::CanAndShouldBeStarted(Self::incremental_marking(this)) || Self::always_allocate(this) {
            // Incremental marking is disabled or it is too early to start.
            return make_pair_T_i8_array_ref_525::<Heap_IncrementalMarkingLimit, 16>(
                heap_incremental_marking_limit::kNoLimit,
                c"always allocate".as_ptr() as *const [i8; 16],
            );
        }
        if (*v8_flags.p()).stress_incremental_marking.to_bool() {
            return make_pair_T_i8_array_ref_525::<Heap_IncrementalMarkingLimit, 27>(
                heap_incremental_marking_limit::kHardLimit,
                c"stress incremental marking".as_ptr() as *const [i8; 27],
            );
        }
        if IncrementalMarking::IsBelowActivationThresholds(Self::incremental_marking(this)) {
            // Incremental marking is disabled or it is too early to start.
            return make_pair_T_i8_array_ref_525::<Heap_IncrementalMarkingLimit, 27>(
                heap_incremental_marking_limit::kNoLimit,
                c"below activation threshold".as_ptr() as *const [i8; 27],
            );
        }
        if Self::ShouldStressCompaction(this) || Self::HighMemoryPressure(this) {
            // If there is high memory pressure or stress testing is enabled, then
            // start marking immediately.
            return make_pair_T_i8_array_ref_525::<Heap_IncrementalMarkingLimit, 21>(
                heap_incremental_marking_limit::kHardLimit,
                c"high memory pressure".as_ptr() as *const [i8; 21],
            );
        }
        if (*v8_flags.p()).stress_marking.to_u32() > 0 {
            let current_percent: i32 = rt::f64_to_i32(rt::max(
                Self::PercentToOldGenerationLimit(this),
                Self::PercentToGlobalMemoryLimit(this),
            ));
            if current_percent > 0 {
                if (*v8_flags.p()).trace_stress_marking.to_bool() {
                    Isolate::PrintWithTimestamp(
                        Self::isolate(this),
                        c"[IncrementalMarking] %d%% of the memory limit reached\n".as_ptr(),
                        rt::va!(current_percent),
                    );
                }
                if (*v8_flags.p()).fuzzer_gc_analysis.to_bool() {
                    // Skips values >=100% since they already trigger marking.
                    if current_percent < 100 {
                        let mut max_marking_limit_reached = __atomic_base_f64_0::__Cr_load_memory_order_const_a0a8f(
                            &raw const (*this).max_marking_limit_reached_.base,
                            memory_order_relaxed,
                        );
                        while current_percent as f64 > max_marking_limit_reached {
                            __atomic_base_f64_0::compare_exchange_weak(
                                &raw mut (*this).max_marking_limit_reached_.base,
                                &raw mut max_marking_limit_reached,
                                current_percent as f64,
                                memory_order_relaxed,
                            );
                        }
                    }
                } else if current_percent >= (*this).stress_marking_percentage_ {
                    return make_pair_T_i8_array_ref_525::<Heap_IncrementalMarkingLimit, 26>(
                        heap_incremental_marking_limit::kHardLimit,
                        c"stress marking percentage".as_ptr() as *const [i8; 26],
                    );
                }
            }
        }
        if (*v8_flags.p()).incremental_marking_soft_trigger.to_i32() > 0
            || (*v8_flags.p()).incremental_marking_hard_trigger.to_i32() > 0
        {
            let current_percent: i32 = rt::f64_to_i32(rt::max(
                Self::PercentToOldGenerationLimit(this),
                Self::PercentToGlobalMemoryLimit(this),
            ));
            if current_percent > (*v8_flags.p()).incremental_marking_hard_trigger.to_i32()
                && (*v8_flags.p()).incremental_marking_hard_trigger.to_i32() > 0
            {
                return make_pair_T_i8_array_ref_525::<Heap_IncrementalMarkingLimit, 13>(
                    heap_incremental_marking_limit::kHardLimit,
                    c"hard trigger".as_ptr() as *const [i8; 13],
                );
            }
            if current_percent > (*v8_flags.p()).incremental_marking_soft_trigger.to_i32()
                && (*v8_flags.p()).incremental_marking_soft_trigger.to_i32() > 0
            {
                return make_pair_T_i8_array_ref_525::<Heap_IncrementalMarkingLimit, 13>(
                    heap_incremental_marking_limit::kSoftLimit,
                    c"soft trigger".as_ptr() as *const [i8; 13],
                );
            }
            return make_pair_T_i8_array_ref_525::<Heap_IncrementalMarkingLimit, 14>(
                heap_incremental_marking_limit::kNoLimit,
                c"not triggered".as_ptr() as *const [i8; 14],
            );
        }
        GCTracer::RecordGCSizeCounters(Self::tracer(this));
        let old_generation_space_available = Self::OldGenerationSpaceAvailable(this);
        let global_memory_available = Self::GlobalSpaceAvailable(this);
        let new_space_target_capacity = Self::NewSpaceTargetCapacity(this);
        if old_generation_space_available > new_space_target_capacity
            && global_memory_available > new_space_target_capacity
        {
            if base_op_eq_T_T_53011::<GCEpochTag>((*this).gc_count_, kInitialGCEpoch)
                && HeapLimits::using_initial_limit(Self::limits(this))
                && !(*v8_flags.p()).memory_reducer_limit_based.to_bool()
            {
                // At this point the embedder memory is above the activation
                // threshold. No GC happened so far and it's thus unlikely to get a
                // configured heap any time soon. Start a memory reducer in this case
                // which will wait until the allocation rate is low to trigger garbage
                // collection.
                return make_pair_T_i8_array_ref_525::<Heap_IncrementalMarkingLimit, 28>(
                    heap_incremental_marking_limit::kFallbackForEmbedderLimit,
                    c"fallback for embedder limit".as_ptr() as *const [i8; 28],
                );
            }
            return make_pair_T_i8_array_ref_525::<Heap_IncrementalMarkingLimit, 23>(
                heap_incremental_marking_limit::kNoLimit,
                c"enough space available".as_ptr() as *const [i8; 23],
            );
        }
        if Self::ShouldOptimizeForMemoryUsage(this) {
            return make_pair_T_i8_array_ref_525::<Heap_IncrementalMarkingLimit, 20>(
                heap_incremental_marking_limit::kHardLimit,
                c"optimize for memory".as_ptr() as *const [i8; 20],
            );
        }
        if Self::ShouldOptimizeForLoadTime(this) {
            return make_pair_T_i8_array_ref_525::<Heap_IncrementalMarkingLimit, 23>(
                heap_incremental_marking_limit::kNoLimit,
                c"optimize for load time".as_ptr() as *const [i8; 23],
            );
        }
        if Self::ShouldOptimizeForInputHandlingResponsiveness(this) {
            return make_pair_T_i8_array_ref_525::<Heap_IncrementalMarkingLimit, 43>(
                heap_incremental_marking_limit::kNoLimit,
                c"optimize for input handling responsiveness".as_ptr() as *const [i8; 43],
            );
        }
        if old_generation_space_available == 0 {
            return make_pair_T_i8_array_ref_525::<Heap_IncrementalMarkingLimit, 40>(
                heap_incremental_marking_limit::kHardLimit,
                c"old generation allocation limit reached".as_ptr() as *const [i8; 40],
            );
        }
        if global_memory_available == 0 {
            return make_pair_T_i8_array_ref_525::<Heap_IncrementalMarkingLimit, 32>(
                heap_incremental_marking_limit::kHardLimit,
                c"global allocation limit reached".as_ptr() as *const [i8; 32],
            );
        }
        if global_memory_available > new_space_target_capacity {
            make_pair_T_i8_array_ref_525::<Heap_IncrementalMarkingLimit, 44>(
                heap_incremental_marking_limit::kSoftLimit,
                c"approaching old generation allocation limit".as_ptr() as *const [i8; 44],
            )
        } else {
            make_pair_T_i8_array_ref_525::<Heap_IncrementalMarkingLimit, 36>(
                heap_incremental_marking_limit::kSoftLimit,
                c"approaching global allocation limit".as_ptr() as *const [i8; 36],
            )
        }
    }

    pub unsafe fn ShouldStressCompaction(this: *const Self) -> bool {
        (*v8_flags.p()).stress_compaction.to_bool()
            && (*StrongAlias::<GCEpochTag, u32>::value_const(&raw const (*this).gc_count_) & 1) != 0
    }

    pub unsafe fn EnableInlineAllocation(this: *mut Self) { (*this).inline_allocation_enabled_ = true; }

    pub unsafe fn DisableInlineAllocation(this: *mut Self) {
        (*this).inline_allocation_enabled_ = false;
        Self::FreeMainThreadLinearAllocationAreas(this);
    }

    /// Prepares the heap, setting up for deserialization.
    pub unsafe fn SetUp(this: *mut Self, main_thread_local_heap: *mut LocalHeap) {
        (*this).main_thread_local_heap_ = main_thread_local_heap;
        (*this).heap_allocator_ = &raw mut (*main_thread_local_heap).heap_allocator_;
        unique_ptr_YoungPendingAllocations::op_assign_unique_ptr_YoungPendingAllocations_ref(
            &raw mut (*this).young_pending_allocations_,
            &mut rt::scoped(make_unique_YoungPendingAllocations_0(this)).0,
        );
        // Set the stack start for the main thread that sets up the heap.
        Self::SetStackStart(this);
        HeapAllocator::UpdateAllocationTimeout((*this).heap_allocator_);
        // Initialize heap spaces and initial maps and objects.
        //
        // If the heap is not yet configured (e.g. through the API), configure it.
        // Configuration is based on the flags new-space-size (really the semispace
        // size) and old-space-size if set or the initial values of semispace_size_
        // and old_generation_size_ otherwise.
        if !(*this).configured_ {
            Self::ConfigureHeapDefault(this);
        }
        (*this).mmap_region_base_ = GetRandomMmapAddr() as usize & !Self::kMmapRegionMask;
        let code_page_allocator: *mut PageAllocator = if Isolate::RequiresCodeRange((*this).isolate_)
            || (*this).code_range_size_ != 0
        {
            let requested_size: usize =
                if (*this).code_range_size_ == 0 { kMaximalCodeRangeSize } else { (*this).code_range_size_ };
            // When a target requires the code range feature, we put all code objects in
            // a contiguous range of virtual address space, so that they can call each
            // other with near calls.

            // When pointer compression is enabled, isolates in the same group share the
            // same CodeRange, owned by the IsolateGroup.
            (*this).code_range_ =
                IsolateGroup::EnsureCodeRange(Isolate::isolate_group((*this).isolate_), requested_size);
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::NewEvent(
                    Isolate::v8_file_logger((*this).isolate_),
                    c"CodeRange".as_ptr(),
                    VirtualMemory::address(VirtualMemoryCage::reservation(
                        (*this).code_range_ as *mut VirtualMemoryCage,
                    )) as *mut rt::c_void,
                    (*this).code_range_size_,
                );
            }
            Isolate::AddCodeRange(
                (*this).isolate_,
                (*VirtualMemory::region(VirtualMemoryCage::reservation((*this).code_range_ as *mut VirtualMemoryCage)))
                    .begin(),
                (*VirtualMemory::region(VirtualMemoryCage::reservation((*this).code_range_ as *mut VirtualMemoryCage)))
                    .size(),
            );
            VirtualMemoryCage::page_allocator((*this).code_range_ as *const VirtualMemoryCage) as *mut PageAllocator
        } else {
            Isolate::page_allocator((*this).isolate_)
        };
        let trusted_page_allocator = VirtualMemoryCage::page_allocator(IsolateGroup::GetTrustedPtrComprCage(
            Isolate::isolate_group((*this).isolate_),
        )) as *mut PageAllocator;
        shared_ptr::<TaskRunner, *mut TaskRunner>::__Cr_op_assign_T_9eac1(
            &raw mut (*this).task_runner_,
            &mut rt::scoped(Platform::GetForegroundTaskRunner(
                V8::GetCurrentPlatform(),
                Self::isolate(this) as *mut crate::include::v8_isolate::Isolate,
            ))
            .0,
        );
        let p_1 = rt::operator_new(size_of::<CollectionBarrier>()) as *mut CollectionBarrier;
        CollectionBarrier::ctor(
            p_1,
            this,
            shared_ptr::<TaskRunner, *mut TaskRunner>::__Cr_new_T_d58d3((*this).task_runner_),
        );
        unique_ptr_CollectionBarrier::reset_CollectionBarrier_ptr(&raw mut (*this).collection_barrier_, p_1);
        // Set up memory allocator.
        let p_2 = rt::operator_new(size_of::<MemoryAllocator>()) as *mut MemoryAllocator;
        MemoryAllocator::ctor(
            p_2,
            (*this).isolate_,
            code_page_allocator,
            trusted_page_allocator,
            IsolateGroup::memory_pool(Isolate::isolate_group((*this).isolate_)),
            Self::MaxReserved(this),
        );
        unique_ptr_MemoryAllocator::reset_MemoryAllocator_ptr(&raw mut (*this).memory_allocator_, p_2);
        let p_3 = rt::operator_new(size_of::<Sweeper>()) as *mut Sweeper;
        Sweeper::ctor(p_3, this);
        unique_ptr_Sweeper::reset_Sweeper_ptr(&raw mut (*this).sweeper_, p_3);
        let p_4 = rt::operator_new(size_of::<MarkCompactCollector>()) as *mut MarkCompactCollector;
        MarkCompactCollector::ctor(p_4, this);
        unique_ptr_MarkCompactCollector::reset_MarkCompactCollector_ptr(&raw mut (*this).mark_compact_collector_, p_4);
        let p_5 = rt::operator_new(size_of::<ScavengerCollector>()) as *mut ScavengerCollector;
        ScavengerCollector::ctor(p_5, this);
        unique_ptr_ScavengerCollector::reset_ScavengerCollector_ptr(&raw mut (*this).scavenger_collector_, p_5);
        let p_6 = rt::operator_new(size_of::<MinorMarkSweepCollector>()) as *mut MinorMarkSweepCollector;
        MinorMarkSweepCollector::ctor(p_6, this);
        unique_ptr_MinorMarkSweepCollector::reset_MinorMarkSweepCollector_ptr(
            &raw mut (*this).minor_mark_sweep_collector_,
            p_6,
        );
        let p_7 = rt::operator_new(size_of::<EphemeronRememberedSet>()) as *mut EphemeronRememberedSet;
        *p_7 = rt::zeroed!(EphemeronRememberedSet);
        EphemeronRememberedSet::ctor(p_7);
        unique_ptr_EphemeronRememberedSet::reset_EphemeronRememberedSet_ptr(
            &raw mut (*this).ephemeron_remembered_set_,
            p_7,
        );
        let p_8 = rt::operator_new(size_of::<IncrementalMarking>()) as *mut IncrementalMarking;
        IncrementalMarking::ctor(
            p_8,
            this,
            MarkCompactCollector::weak_objects((*this).mark_compact_collector_.op_arrow()),
        );
        unique_ptr_IncrementalMarking::reset_IncrementalMarking_ptr(&raw mut (*this).incremental_marking_, p_8);
        if (*v8_flags.p()).concurrent_marking.to_bool() || (*v8_flags.p()).parallel_marking.to_bool() {
            let p_9 = rt::operator_new(size_of::<ConcurrentMarking>()) as *mut ConcurrentMarking;
            ConcurrentMarking::ctor(
                p_9,
                this,
                MarkCompactCollector::weak_objects((*this).mark_compact_collector_.op_arrow()),
            );
            unique_ptr_ConcurrentMarking::reset_ConcurrentMarking_ptr(&raw mut (*this).concurrent_marking_, p_9);
        } else {
            let p_10 = rt::operator_new(size_of::<ConcurrentMarking>()) as *mut ConcurrentMarking;
            ConcurrentMarking::ctor(p_10, this, std::ptr::null_mut::<WeakObjects>());
            unique_ptr_ConcurrentMarking::reset_ConcurrentMarking_ptr(&raw mut (*this).concurrent_marking_, p_10);
        }
        // Set up layout tracing callback.
        if (*v8_flags.p()).trace_gc_heap_layout.to_bool() {
            let mut gc_type = kGCTypeMarkSweepCompact;
            if !(*v8_flags.p()).trace_gc_heap_layout_ignore_minor_gc.to_bool() {
                gc_type = gc_type | kGCTypeScavenge | kGCTypeMinorMarkSweep;
            }
            Self::AddGCPrologueCallback(
                this,
                Some(HeapLayoutTracer::GCProloguePrintHeapLayout),
                gc_type,
                std::ptr::null_mut::<rt::c_void>(),
            );
            Self::AddGCEpilogueCallback(
                this,
                Some(HeapLayoutTracer::GCEpiloguePrintHeapLayout),
                gc_type,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
    }

    /// Sets read-only heap and space.
    pub unsafe fn SetUpFromReadOnlyHeap(this: *mut Self, ro_heap: *mut ReadOnlyHeap) {
        (*this).read_only_space_ = ReadOnlyHeap::read_only_space(ro_heap);
        HeapAllocator::SetReadOnlySpace((*this).heap_allocator_, (*this).read_only_space_);
    }

    pub unsafe fn ReplaceReadOnlySpace(this: *mut Self, space: *mut SharedReadOnlySpace) {
        if !(*this).read_only_space_.is_null() {
            ((**((*this).read_only_space_ as *const *const ReadOnlySpace_vtable)).TearDown)(
                (*this).read_only_space_,
                Self::memory_allocator(this),
            );
            if !(*this).read_only_space_.is_null() {
                ((**((*this).read_only_space_ as *const *const ReadOnlySpace_vtable)).delete)((*this).read_only_space_);
            }
        }
        (*this).read_only_space_ = space as *mut ReadOnlySpace;
        HeapAllocator::SetReadOnlySpace((*this).heap_allocator_, (*this).read_only_space_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressConcurrentAllocationTask {
    pub base: CancelableTask,
    pub isolate_: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressConcurrentAllocationTask_vtable {
    pub destroy: unsafe fn(*mut StressConcurrentAllocationTask),
    pub delete: unsafe fn(*mut StressConcurrentAllocationTask),
    pub Run: unsafe fn(*mut StressConcurrentAllocationTask),
    pub RunInternal: unsafe fn(*mut StressConcurrentAllocationTask),
}

pub static StressConcurrentAllocationTask_VTABLE: rt::Const<(
    rt::VTable<StressConcurrentAllocationTask_vtable>,
    rt::VTable<Task_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StressConcurrentAllocationTask_vtable {
            destroy: StressConcurrentAllocationTask::dtor,
            delete: |p0| unsafe {
                StressConcurrentAllocationTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run(p0 as *mut CancelableTask) },
            RunInternal: StressConcurrentAllocationTask::RunInternal,
        },
    },
    rt::VTable {
        offset_to_top: -32,
        type_info: std::ptr::null(),
        slots: Task_vtable {
            destroy: |p0| unsafe {
                StressConcurrentAllocationTask::dtor((p0 as *mut u8).sub(32) as *mut StressConcurrentAllocationTask)
            },
            delete: |p0| unsafe {
                StressConcurrentAllocationTask::dtor((p0 as *mut u8).sub(32) as *mut StressConcurrentAllocationTask);
                rt::operator_delete((p0 as *mut u8).sub(32) as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run((p0 as *mut u8).sub(32) as *mut CancelableTask) },
        },
    },
));

impl StressConcurrentAllocationTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTask::dtor(this as *mut CancelableTask); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        CancelableTask::ctor(this as *mut CancelableTask, isolate);
        (*this).base.base_Cancelable.vptr =
            &raw const StressConcurrentAllocationTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const StressConcurrentAllocationTask_VTABLE.0.1.slots as *const rt::Table;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn RunInternal(this: *mut Self) {
        let heap = Isolate::heap((*this).isolate_);
        rt::local!(local_heap, LocalHeap);
        LocalHeap::ctor(
            local_heap,
            heap,
            thread_kind::kBackground,
            unique_ptr_PersistentHandles::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            crate::src::base::platform::platform::Stack::GetCurrentFrameAddress(
                rt::zeroed!(Stack_PreventNonDefaultParameters),
                rt::frame_address(),
            ),
        );
        let _local_heap = rt::guard(local_heap);
        let _unparked_scope = rt::scoped(UnparkedScope::new(local_heap));
        let kNumIterations: i32 = 2000;
        let kSmallObjectSize: i32 = 10 * kTaggedSize;
        let kMediumObjectSize: i32 = 8 * KB;
        let kLargeObjectSize: i32 = 262128;
        for _ in 0..kNumIterations {
            // Isolate tear down started, stop allocation...
            if Heap::gc_state(heap) == Heap::TEAR_DOWN {
                return;
            }
            let mut result = LocalHeap::AllocateRaw(
                local_heap,
                kSmallObjectSize,
                allocation_type::kOld,
                allocation_origin::kRuntime,
                kTaggedAligned,
                AllocationHint::new(),
            );
            if !result.IsFailure() {
                {
                    let mut t_1 = rt::room!(WritableFreeSpace);
                    WritableFreeSpace::ForNonExecutableMemory(
                        &raw mut t_1,
                        result.ToAddress(),
                        kSmallObjectSize as usize,
                    );
                    Heap::CreateFillerObjectAtBackground(heap, &raw mut t_1);
                }
            } else {
                Heap::TriggerAndWaitForGCFromBackgroundThread(heap, local_heap, requested_gc_kind::kMajor);
            }
            result = LocalHeap::AllocateRaw(
                local_heap,
                kMediumObjectSize,
                allocation_type::kOld,
                allocation_origin::kRuntime,
                kTaggedAligned,
                AllocationHint::new(),
            );
            if !result.IsFailure() {
                {
                    let mut t_2 = rt::room!(WritableFreeSpace);
                    WritableFreeSpace::ForNonExecutableMemory(
                        &raw mut t_2,
                        result.ToAddress(),
                        kMediumObjectSize as usize,
                    );
                    Heap::CreateFillerObjectAtBackground(heap, &raw mut t_2);
                }
            } else {
                Heap::TriggerAndWaitForGCFromBackgroundThread(heap, local_heap, requested_gc_kind::kMajor);
            }
            result = LocalHeap::AllocateRaw(
                local_heap,
                kLargeObjectSize,
                allocation_type::kOld,
                allocation_origin::kRuntime,
                kTaggedAligned,
                AllocationHint::new(),
            );
            if !result.IsFailure() {
                {
                    let mut t_3 = rt::room!(WritableFreeSpace);
                    WritableFreeSpace::ForNonExecutableMemory(
                        &raw mut t_3,
                        result.ToAddress(),
                        kLargeObjectSize as usize,
                    );
                    Heap::CreateFillerObjectAtBackground(heap, &raw mut t_3);
                }
            } else {
                Heap::TriggerAndWaitForGCFromBackgroundThread(heap, local_heap, requested_gc_kind::kMajor);
            }
            LocalHeap::Safepoint(local_heap);
        }
        Self::Schedule((*this).isolate_);
    }

    /// Schedules task on background thread
    #[inline]
    pub unsafe fn Schedule(isolate: *mut Isolate) {
        let mut task = make_unique_StressConcurrentAllocationTask_0(isolate);
        let _task = rt::guard(&raw mut task);
        let kDelayInSeconds: f64 = 0.1;
        Platform::PostDelayedTaskOnWorkerThread(
            V8::GetCurrentPlatform(),
            task_priority::kUserVisible,
            __Cr_unique_ptr_Task_abff1::new_4061(&raw mut task),
            kDelayInSeconds,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9cd80.p() }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressConcurrentAllocationObserver {
    pub base: AllocationObserver,
    pub heap_: *mut Heap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressConcurrentAllocationObserver_vtable {
    pub destroy: unsafe fn(*mut StressConcurrentAllocationObserver),
    pub delete: unsafe fn(*mut StressConcurrentAllocationObserver),
    pub Step: unsafe fn(*mut StressConcurrentAllocationObserver, i32, usize, usize),
    pub GetNextStepSize: unsafe fn(*mut StressConcurrentAllocationObserver) -> isize,
}

pub static StressConcurrentAllocationObserver_VTABLE: rt::Const<(
    rt::VTable<StressConcurrentAllocationObserver_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StressConcurrentAllocationObserver_vtable {
        destroy: StressConcurrentAllocationObserver::dtor,
        delete: |p0| unsafe {
            StressConcurrentAllocationObserver::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Step: StressConcurrentAllocationObserver::Step,
        GetNextStepSize: |p0| unsafe { AllocationObserver::GetNextStepSize(p0 as *mut AllocationObserver) },
    },
},));

impl StressConcurrentAllocationObserver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AllocationObserver::dtor(this as *mut AllocationObserver); }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        let mut this = Self { base: AllocationObserver::new(1024), heap_: heap };
        this.base.vptr = &raw const StressConcurrentAllocationObserver_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Step(this: *mut Self, bytes_allocated: i32, p2: usize, p3: usize) {
        if (*v8_flags.p()).stress_concurrent_allocation.to_bool() {
            // Only schedule task if --stress-concurrent-allocation is enabled. This
            // allows tests to disable flag even when Isolate was already initialized.
            StressConcurrentAllocationTask::Schedule(Heap::isolate((*this).heap_));
        }
        Heap::RemoveAllocationObserversFromAllSpaces(
            (*this).heap_,
            this as *mut AllocationObserver,
            this as *mut AllocationObserver,
        );
        (*(*this).heap_).need_to_remove_stress_concurrent_allocation_observer_ = false;
    }
}

pub unsafe fn ReturnNull() -> usize { 0 }

impl Heap {
    /// Sets up the heap memory without creating any objects.
    pub unsafe fn SetUpSpaces(this: *mut Self) {
        // Ensure SetUpFromReadOnlySpace has been ran.
        if FlagValues::sticky_mark_bits.to_bool() {
            unique_ptr_Space::__Cr_op_assign_T_213_4acf5::<StickySpace>(
                &raw mut (*this).space_[2],
                &mut rt::scoped(make_unique_StickySpace_0(this)).0,
            );
            (*this).old_space_ = (*this).space_[2].get() as *mut OldSpace;
        } else {
            unique_ptr_Space::__Cr_op_assign_T_213_4acf5::<OldSpace>(
                &raw mut (*this).space_[2],
                &mut rt::scoped(make_unique_OldSpace_0(this)).0,
            );
            (*this).old_space_ = (*this).space_[2].get() as *mut OldSpace;
        }
        if !FlagValues::single_generation.to_bool() {
            if !FlagValues::sticky_mark_bits.to_bool() {
                if (*v8_flags.p()).minor_ms.to_bool() {
                    unique_ptr_Space::__Cr_op_assign_T_213_4acf5::<PagedNewSpace>(
                        &raw mut (*this).space_[1],
                        &mut rt::scoped(make_unique_PagedNewSpace_0(
                            this,
                            (*this).initial_semispace_size_,
                            (*this).min_semi_space_size_,
                            (*this).max_semi_space_size_,
                        ))
                        .0,
                    );
                } else {
                    unique_ptr_Space::__Cr_op_assign_T_213_4acf5::<SemiSpaceNewSpace>(
                        &raw mut (*this).space_[1],
                        &mut rt::scoped(make_unique_SemiSpaceNewSpace_0(
                            this,
                            (*this).initial_semispace_size_,
                            (*this).min_semi_space_size_,
                            (*this).max_semi_space_size_,
                        ))
                        .0,
                    );
                }
                (*this).new_space_ = (*this).space_[1].get() as *mut NewSpace;
            }
            unique_ptr_Space::__Cr_op_assign_T_213_4acf5::<NewLargeObjectSpace>(
                &raw mut (*this).space_[7],
                &mut rt::scoped(make_unique_NewLargeObjectSpace_0(this, Self::NewSpaceCapacity(this))).0,
            );
            (*this).new_lo_space_ = (*this).space_[7].get() as *mut NewLargeObjectSpace;
        }
        unique_ptr_Space::__Cr_op_assign_T_213_4acf5::<CodeSpace>(
            &raw mut (*this).space_[3],
            &mut rt::scoped(make_unique_CodeSpace_0(this)).0,
        );
        (*this).code_space_ = (*this).space_[3].get() as *mut CodeSpace;
        unique_ptr_Space::__Cr_op_assign_T_213_4acf5::<OldLargeObjectSpace>(
            &raw mut (*this).space_[8],
            &mut rt::scoped(make_unique_OldLargeObjectSpace_0(this)).0,
        );
        (*this).lo_space_ = (*this).space_[8].get() as *mut OldLargeObjectSpace;
        unique_ptr_Space::__Cr_op_assign_T_213_4acf5::<CodeLargeObjectSpace>(
            &raw mut (*this).space_[9],
            &mut rt::scoped(make_unique_CodeLargeObjectSpace_0(this)).0,
        );
        (*this).code_lo_space_ = (*this).space_[9].get() as *mut CodeLargeObjectSpace;
        unique_ptr_Space::__Cr_op_assign_T_213_4acf5::<TrustedSpace>(
            &raw mut (*this).space_[5],
            &mut rt::scoped(make_unique_TrustedSpace_0(this)).0,
        );
        (*this).trusted_space_ = (*this).space_[5].get() as *mut TrustedSpace;
        unique_ptr_Space::__Cr_op_assign_T_213_4acf5::<TrustedLargeObjectSpace>(
            &raw mut (*this).space_[12],
            &mut rt::scoped(make_unique_TrustedLargeObjectSpace_0(this)).0,
        );
        (*this).trusted_lo_space_ = (*this).space_[12].get() as *mut TrustedLargeObjectSpace;
        if Isolate::is_shared_space_isolate(Self::isolate(this)) {
            unique_ptr_Space::__Cr_op_assign_T_213_4acf5::<SharedSpace>(
                &raw mut (*this).space_[4],
                &mut rt::scoped(make_unique_SharedSpace_0(this)).0,
            );
            (*this).shared_space_ = (*this).space_[4].get() as *mut SharedSpace;
            unique_ptr_Space::__Cr_op_assign_T_213_4acf5::<SharedLargeObjectSpace>(
                &raw mut (*this).space_[10],
                &mut rt::scoped(make_unique_SharedLargeObjectSpace_0(this)).0,
            );
            (*this).shared_lo_space_ = (*this).space_[10].get() as *mut SharedLargeObjectSpace;
            unique_ptr_Space::__Cr_op_assign_T_213_4acf5::<SharedTrustedSpace>(
                &raw mut (*this).space_[6],
                &mut rt::scoped(make_unique_SharedTrustedSpace_0(this)).0,
            );
            (*this).shared_trusted_space_ = (*this).space_[6].get() as *mut SharedTrustedSpace;
            unique_ptr_Space::__Cr_op_assign_T_213_4acf5::<SharedTrustedLargeObjectSpace>(
                &raw mut (*this).space_[11],
                &mut rt::scoped(make_unique_SharedTrustedLargeObjectSpace_0(this)).0,
            );
            (*this).shared_trusted_lo_space_ = (*this).space_[11].get() as *mut SharedTrustedLargeObjectSpace;
        }
        if Isolate::has_shared_space(Self::isolate(this)) {
            let heap = Isolate::heap(Isolate::shared_space_isolate(Self::isolate(this)));
            (*this).shared_allocation_space_ = (*heap).shared_space_ as *mut PagedSpace;
            (*this).shared_lo_allocation_space_ = (*heap).shared_lo_space_ as *mut OldLargeObjectSpace;
            (*this).shared_trusted_allocation_space_ = (*heap).shared_trusted_space_;
            (*this).shared_trusted_lo_allocation_space_ = (*heap).shared_trusted_lo_space_;
        }
        LocalHeap::SetUpMainThread(Self::main_thread_local_heap(this));
        let startup_time = TimeTicks::Now();
        let p_1 = rt::operator_new(size_of::<GCTracer>()) as *mut GCTracer;
        GCTracer::ctor(p_1, this, startup_time, garbage_collection_reason::kUnknown);
        unique_ptr_GCTracer::reset_GCTracer_ptr(&raw mut (*this).tracer_, p_1);
        let p_2 = rt::operator_new(size_of::<ArrayBufferSweeper>()) as *mut ArrayBufferSweeper;
        ArrayBufferSweeper::ctor(p_2, this);
        unique_ptr_ArrayBufferSweeper::reset_ArrayBufferSweeper_ptr(&raw mut (*this).array_buffer_sweeper_, p_2);
        let p_3 = rt::operator_new(size_of::<MemoryMeasurement>()) as *mut MemoryMeasurement;
        MemoryMeasurement::ctor(p_3, Self::isolate(this));
        unique_ptr_MemoryMeasurement::reset_MemoryMeasurement_ptr(&raw mut (*this).memory_measurement_, p_3);
        if (*v8_flags.p()).memory_reducer.to_bool() {
            unique_ptr_MemoryReducerBase::op_assign_unique_ptr_MemoryReducerBase_ref(
                &raw mut (*this).memory_reducer_,
                &mut rt::scoped(MemoryReducerBase::Create(this)).0,
            );
        }
        if TracingFlags::is_gc_stats_enabled() {
            let p_4 = rt::operator_new(size_of::<ObjectStats>()) as *mut ObjectStats;
            ObjectStats::ctor(p_4, this);
            unique_ptr_ObjectStats::reset_ObjectStats_ptr(&raw mut (*this).live_object_stats_, p_4);
            let p_5 = rt::operator_new(size_of::<ObjectStats>()) as *mut ObjectStats;
            ObjectStats::ctor(p_5, this);
            unique_ptr_ObjectStats::reset_ObjectStats_ptr(&raw mut (*this).dead_object_stats_, p_5);
        }
        if Heap_AllocationTrackerForDebugging::IsNeeded() {
            unique_ptr_AllocationTrackerForDebugging::op_assign_unique_ptr_AllocationTrackerForDebugging_ref(
                &raw mut (*this).allocation_tracker_for_debugging_,
                &mut rt::scoped(make_unique_AllocationTrackerForDebugging_0(this)).0,
            );
        }
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::IntPtrTEvent(
                Isolate::v8_file_logger((*this).isolate_),
                c"heap-capacity".as_ptr(),
                Self::Capacity(this) as isize,
            );
        }
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::IntPtrTEvent(
                Isolate::v8_file_logger((*this).isolate_),
                c"heap-available".as_ptr(),
                Self::Available(this) as isize,
            );
        }
        Self::SetGetExternallyAllocatedMemoryInBytesCallback(this, Some(ReturnNull));
        if !Self::new_space(this).is_null() || FlagValues::sticky_mark_bits.to_bool() {
            let p_6 = rt::operator_new(size_of::<MinorGCJob>()) as *mut MinorGCJob;
            MinorGCJob::ctor(p_6, this);
            unique_ptr_MinorGCJob::reset_MinorGCJob_ptr(&raw mut (*this).minor_gc_job_, p_6);
        }
        if (*v8_flags.p()).stress_marking.to_u32() > 0 {
            (*this).stress_marking_percentage_ = Self::NextStressMarkingLimit(this);
        }
        if Self::IsStressingScavenge(this) {
            let p_7 = rt::operator_new(size_of::<StressScavengeObserver>()) as *mut StressScavengeObserver;
            StressScavengeObserver::ctor(p_7, this);
            (*this).stress_scavenge_observer_ = p_7;
            MainAllocator::AddAllocationObserver(
                HeapAllocator::new_space_allocator(Self::allocator(this)),
                (*this).stress_scavenge_observer_ as *mut AllocationObserver,
            );
        }
        if (*v8_flags.p()).memory_balancer.to_bool() {
            let p_8 = rt::operator_new(size_of::<MemoryBalancer>()) as *mut MemoryBalancer;
            MemoryBalancer::ctor(p_8, this, startup_time);
            unique_ptr_MemoryBalancer::__Cr_reset_T_3fbf5(&raw mut (*this).mb_, p_8);
        }
    }

    pub unsafe fn GetForegroundTaskRunner(
        this: *const Self,
        priority: TaskPriority,
    ) -> shared_ptr<TaskRunner, *mut TaskRunner> {
        let this_1 = V8::GetCurrentPlatform();
        ((**(this_1 as *const *const Platform_vtable)).GetForegroundTaskRunner)(
            this_1,
            Self::isolate(this) as *mut crate::include::v8_isolate::Isolate,
            priority,
        )
    }

    /// Invoked once for the process from V8::Initialize.
    pub unsafe fn InitializeOncePerProcess() {
        HeapAllocator::InitializeOncePerProcess();
        MemoryAllocator::InitializeOncePerProcess();
        if (*v8_flags.p()).predictable.to_bool() {
            WorklistBase::EnforcePredictableOrder();
        }
    }

    pub unsafe fn PrintMaxMarkingLimitReached(this: *mut Self) {
        PrintF(
            c"\n### Maximum marking limit reached = %.02lf\n".as_ptr(),
            rt::va!(__atomic_base_f64_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).max_marking_limit_reached_.base,
                memory_order_relaxed
            )),
        );
    }

    pub unsafe fn PrintMaxNewSpaceSizeReached(this: *mut Self) {
        PrintF(
            c"\n### Maximum new space size reached = %.02lf\n".as_ptr(),
            rt::va!(StressScavengeObserver::MaxNewSpaceSizeReached((*this).stress_scavenge_observer_)),
        );
    }

    pub unsafe fn NextStressMarkingLimit(this: *mut Self) -> i32 {
        RandomNumberGenerator::NextInt_i32(
            Isolate::fuzzer_rng(Self::isolate(this)),
            (*v8_flags.p()).stress_marking.to_u32().wrapping_add(1) as i32,
        )
    }

    /// Notifies the heap that is ok to start marking or other activities that
    /// should not happen during deserialization.
    pub unsafe fn NotifyDeserializationComplete(this: *mut Self) {
        // There are no concurrent/background threads yet.
        IsolateSafepoint::AssertMainThreadIsOnlyThread(Self::safepoint(this));
        Self::FreeMainThreadLinearAllocationAreas(this);
        if (*v8_flags.p()).stress_concurrent_allocation.to_bool() {
            unique_ptr_AllocationObserver::reset_AllocationObserver_ptr(
                &raw mut (*this).stress_concurrent_allocation_observer_,
                rt::new_at(
                    rt::operator_new(size_of::<StressConcurrentAllocationObserver>())
                        as *mut StressConcurrentAllocationObserver,
                    StressConcurrentAllocationObserver::new(this),
                ) as *mut AllocationObserver,
            );
            Self::AddAllocationObserversToAllSpaces(
                this,
                (*this).stress_concurrent_allocation_observer_.get(),
                (*this).stress_concurrent_allocation_observer_.get(),
            );
            (*this).need_to_remove_stress_concurrent_allocation_observer_ = true;
        }
        // Deserialization will never create objects in new space.
        (*this).deserialization_complete_ = true;
    }

    pub unsafe fn NotifyBootstrapComplete(this: *mut Self) {
        // This function is invoked for each native context creation. We are
        // interested only in the first native context.
        if (*this).old_generation_capacity_after_bootstrap_ == 0 {
            (*this).old_generation_capacity_after_bootstrap_ = Self::OldGenerationCapacity(this);
        }
    }

    pub unsafe fn NotifyOldGenerationExpansion(
        this: *mut Self,
        local_heap: *mut LocalHeap,
        space: AllocationSpace,
        chunk_metadata: *mut MutablePage,
        notification_origin: Heap_OldGenerationExpansionNotificationOrigin,
    ) {
        // Pages created during bootstrapping may contain immortal immovable objects.
        if !Self::deserialization_complete(this) {
            MutablePage::MarkNeverEvacuate(chunk_metadata);
        }
        if IsAnyCodeSpace(space) {
            Isolate::AddCodeMemoryChunk(Self::isolate(this), chunk_metadata);
        }
        // Don't notify MemoryReducer when calling from client heap as otherwise not
        // thread safe.
        let kMemoryReducerActivationThreshold = (1 * MB) as usize;
        if LocalHeap::is_main_thread_for(local_heap, this)
            && !Self::memory_reducer(this).is_null()
            && (*this).old_generation_capacity_after_bootstrap_ != 0
            && (*this).ms_count_ == 0
            && Self::OldGenerationCapacity(this)
                >= (*this).old_generation_capacity_after_bootstrap_.wrapping_add(kMemoryReducerActivationThreshold)
            && notification_origin == heap_old_generation_expansion_notification_origin::kFromSameHeap
            && (*v8_flags.p()).memory_reducer_for_small_heaps.to_bool()
        {
            let this_1 = Self::memory_reducer(this);
            ((**(this_1 as *const *const MemoryReducerBase_vtable)).NotifyPossibleGarbage)(this_1);
        }
    }

    pub unsafe fn SetEmbedderRootsHandler(this: *mut Self, handler: *mut EmbedderRootsHandler) {
        (*this).embedder_roots_handler_ = handler;
    }

    pub unsafe fn GetEmbedderRootsHandler(this: *const Self) -> *mut EmbedderRootsHandler {
        (*this).embedder_roots_handler_
    }

    pub unsafe fn AttachCppHeap(this: *mut Self, cpp_heap: *mut CppHeap) {
        // Only a single CppHeap can be attached at a time.
        rt::check!(!(*this).owning_cpp_heap_.to_bool(), V8_Fatal, c"!owning_cpp_heap_");
        rt::check!(
            Self::incremental_marking(this).is_null()
                || !IncrementalMarking::IsMarking(Self::incremental_marking(this)),
            V8_Fatal,
            c"incremental_marking() implies !incremental_marking()->IsMarking()"
        );
        crate::src::heap::cppgc_js::cpp_heap::CppHeap::AttachIsolate(
            crate::src::heap::cppgc_js::cpp_heap::CppHeap::From(cpp_heap),
            Self::isolate(this),
        );
        (*this).cpp_heap_ = cpp_heap;
    }

    /// Returns the isolate that the CppHeap which allocated the cppgc object
    /// `object` is attached to, or null once it's detached (e.g. in its final GC
    /// during the isolate's teardown).
    pub unsafe fn IsolateForCppHeapFinalizers(object: *const rt::c_void) -> *mut Isolate {
        let cpp_heap = (BasePageHandle::heap_handle_const(BasePageHandle::internal_FromPayload_void_ptr_a359b(object))
            as *const u8)
            .sub(8) as *const crate::src::heap::cppgc_js::cpp_heap::CppHeap;
        crate::src::heap::cppgc_js::cpp_heap::CppHeap::isolate(cpp_heap)
    }

    pub unsafe fn overridden_stack_state(this: *const Self) -> __Cr_optional_15d95<i32> {
        if !(*this).embedder_stack_state_origin_.__Cr_to_bool_const_b2e93() {
            return __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        }
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd((*this).embedder_stack_state_)
    }

    pub unsafe fn SetStackStart(this: *mut Self) {
        // If no main thread local heap has been set up (we're still in the
        // deserialization process), we don't need to set the stack start.
        if (*this).main_thread_local_heap_.is_null() {
            return;
        }
        let actual_stack_start = crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr();
        let check_for_tls = Self::ShouldCheckForTLSOnStack(this);
        // Because of v8::Locker an isolate might be migrated between threads. In such
        // situations the provided stack start marker should only be used on the right
        // thread.
        if !(*this).stack_start_marker_.is_null()
            && actual_stack_start as *const rt::c_void >= (*this).stack_start_marker_
            && (*this).stack_start_marker_ as usize >= GetCurrentStackPosition()
        {
            Stack::SetStackStart(Self::stack(this), (*this).stack_start_marker_, check_for_tls);
        } else {
            Stack::SetStackStart(Self::stack(this), actual_stack_start, check_for_tls);
        }
    }

    pub unsafe fn stack(this: *mut Self) -> *mut Stack {
        rt::check!(!(*this).main_thread_local_heap_.is_null(), V8_Fatal, c"(main_thread_local_heap_) != nullptr");
        &raw mut (*(*this).main_thread_local_heap_).stack_
    }

    pub unsafe fn stack_const(this: *const Self) -> *const Stack {
        rt::check!(!(*this).main_thread_local_heap_.is_null(), V8_Fatal, c"(main_thread_local_heap_) != nullptr");
        &raw const (*(*this).main_thread_local_heap_).stack_
    }

    pub unsafe fn ShouldCheckForTLSOnStack(this: *const Self) -> bool {
        let cpp_heap = crate::src::heap::cppgc_js::cpp_heap::CppHeap::From((*this).cpp_heap_)
            as *const crate::src::heap::cppgc_js::cpp_heap::CppHeap;
        if !cpp_heap.is_null() {
            return HeapBase::ShouldCheckForTLSOnStack(cpp_heap as *const HeapBase);
        }
        true
    }

    /// Sets the TearDown state, so no new GC tasks get posted.
    pub unsafe fn StartTearDown(this: *mut Self) {
        // This may invoke a GC in case marking is running to get us into a
        // well-defined state for tear down.
        crate::src::heap::cppgc_js::cpp_heap::CppHeap::StartDetachingIsolate(
            crate::src::heap::cppgc_js::cpp_heap::CppHeap::From((*this).cpp_heap_),
        );
        // Stressing incremental marking should make it likely to force a GC here with
        // a CppHeap present. Stress compaction serves as a more deterministic way to
        // trigger such a GC.
        if (*v8_flags.p()).stress_compaction.to_bool() {
            Self::CollectGarbage(
                this,
                OLD_SPACE,
                garbage_collection_reason::kTesting,
                kNoGCCallbackFlags,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
                StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(true),
            );
        }
        // the heap during teardown.
        Self::CompleteSweepingFull(this, complete_sweeping_reason::kTearDown);
        if (*v8_flags.p()).concurrent_marking.to_bool() {
            ConcurrentMarking::Pause(Self::concurrent_marking(this));
        }
        Self::SetGCState(this, Self::TEAR_DOWN);
        // Background threads may allocate and block until GC is performed. However
        // this might never happen when the main thread tries to quit and doesn't
        // process the event queue anymore. Avoid this deadlock by allowing all
        // allocations after tear down was requested to make sure all background
        // threads finish.
        CollectionBarrier::NotifyShutdownRequested((*this).collection_barrier_.op_arrow());
        // Main thread isn't going to allocate anymore.
        LocalHeap::FreeLinearAllocationAreas(Self::main_thread_local_heap(this));
        Self::FreeMainThreadLinearAllocationAreas(this);
    }

    /// Destroys all data that might require the shared heap.
    pub unsafe fn TearDownWithSharedHeap(this: *mut Self) {
        // Assert that there are no background threads left and no executable memory
        // chunks are unprotected.
        IsolateSafepoint::AssertMainThreadIsOnlyThread(Self::safepoint(this));
        // Now that all threads are stopped, verify the heap before tearing down the
        // heap/isolate.
        // Might use the external pointer which might be in the shared heap.
        Heap_ExternalStringTable::TearDown(&raw mut (*this).external_string_table_);
        // Publish shared object worklist for the main thread if incremental marking
        // is enabled for the shared heap.
        MarkingBarrier::PublishSharedIfNeeded(LocalHeap::marking_barrier(Self::main_thread_local_heap(this)));
    }

    /// Destroys all memory allocated by the heap.
    pub unsafe fn TearDown(this: *mut Self) {
        // Assert that there are no background threads left and no executable memory
        // chunks are unprotected.
        IsolateSafepoint::AssertMainThreadIsOnlyThread(Self::safepoint(this));
        // It's too late for Heap::Verify() here, as parts of the Isolate are
        // already gone by the time this is called.

        if (*v8_flags.p()).fuzzer_gc_analysis.to_bool() {
            if (*v8_flags.p()).stress_marking.to_u32() > 0 {
                Self::PrintMaxMarkingLimitReached(this);
            }
            if Self::IsStressingScavenge(this) {
                Self::PrintMaxNewSpaceSizeReached(this);
            }
        }
        crate::src::heap::cppgc_js::cpp_heap::CppHeap::DetachIsolate(
            crate::src::heap::cppgc_js::cpp_heap::CppHeap::From((*this).cpp_heap_),
        );
        (*this).cpp_heap_ = std::ptr::null_mut::<CppHeap>();
        Isolate::RunReleaseCppHeapCallback(
            (*this).isolate_,
            __Cr_unique_ptr_CppHeap_ec652::new_CppHeap_abe2(&raw mut (*this).owning_cpp_heap_),
        );
        unique_ptr_MinorGCJob::reset_MinorGCJob_ptr(&raw mut (*this).minor_gc_job_, std::ptr::null_mut::<MinorGCJob>());
        if (*this).need_to_remove_stress_concurrent_allocation_observer_ {
            Self::RemoveAllocationObserversFromAllSpaces(
                this,
                (*this).stress_concurrent_allocation_observer_.get(),
                (*this).stress_concurrent_allocation_observer_.get(),
            );
        }
        unique_ptr_AllocationObserver::reset_AllocationObserver_ptr(
            &raw mut (*this).stress_concurrent_allocation_observer_,
            std::ptr::null_mut::<AllocationObserver>(),
        );
        if Self::IsStressingScavenge(this) {
            MainAllocator::RemoveAllocationObserver(
                HeapAllocator::new_space_allocator(Self::allocator(this)),
                (*this).stress_scavenge_observer_ as *mut AllocationObserver,
            );
            if !(*this).stress_scavenge_observer_.is_null() {
                ((**((*this).stress_scavenge_observer_ as *const *const StressScavengeObserver_vtable)).delete)(
                    (*this).stress_scavenge_observer_,
                );
            }
            (*this).stress_scavenge_observer_ = std::ptr::null_mut::<StressScavengeObserver>();
        }
        if (*this).mark_compact_collector_.to_bool() {
            MarkCompactCollector::TearDown((*this).mark_compact_collector_.op_arrow());
            unique_ptr_MarkCompactCollector::reset_MarkCompactCollector_ptr(
                &raw mut (*this).mark_compact_collector_,
                std::ptr::null_mut::<MarkCompactCollector>(),
            );
        }
        if (*this).minor_mark_sweep_collector_.to_bool() {
            MinorMarkSweepCollector::TearDown((*this).minor_mark_sweep_collector_.op_arrow());
            unique_ptr_MinorMarkSweepCollector::reset_MinorMarkSweepCollector_ptr(
                &raw mut (*this).minor_mark_sweep_collector_,
                std::ptr::null_mut::<MinorMarkSweepCollector>(),
            );
        }
        Sweeper::TearDown((*this).sweeper_.op_arrow());
        unique_ptr_Sweeper::reset_Sweeper_ptr(&raw mut (*this).sweeper_, std::ptr::null_mut::<Sweeper>());
        unique_ptr_ScavengerCollector::reset_ScavengerCollector_ptr(
            &raw mut (*this).scavenger_collector_,
            std::ptr::null_mut::<ScavengerCollector>(),
        );
        unique_ptr_ArrayBufferSweeper::reset_ArrayBufferSweeper_ptr(
            &raw mut (*this).array_buffer_sweeper_,
            std::ptr::null_mut::<ArrayBufferSweeper>(),
        );
        unique_ptr_IncrementalMarking::reset_IncrementalMarking_ptr(
            &raw mut (*this).incremental_marking_,
            std::ptr::null_mut::<IncrementalMarking>(),
        );
        unique_ptr_ConcurrentMarking::reset_ConcurrentMarking_ptr(
            &raw mut (*this).concurrent_marking_,
            std::ptr::null_mut::<ConcurrentMarking>(),
        );
        unique_ptr_MemoryMeasurement::reset_MemoryMeasurement_ptr(
            &raw mut (*this).memory_measurement_,
            std::ptr::null_mut::<MemoryMeasurement>(),
        );
        unique_ptr_AllocationTrackerForDebugging::reset_AllocationTrackerForDebugging_ptr(
            &raw mut (*this).allocation_tracker_for_debugging_,
            std::ptr::null_mut::<Heap_AllocationTrackerForDebugging>(),
        );
        unique_ptr_EphemeronRememberedSet::reset_EphemeronRememberedSet_ptr(
            &raw mut (*this).ephemeron_remembered_set_,
            std::ptr::null_mut::<EphemeronRememberedSet>(),
        );
        if !op_eq::<MemoryReducerBase, __Cr_default_delete_b7b17<MemoryReducerBase>>(
            (*this).memory_reducer_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            unique_ptr_MemoryReducerBase::reset_MemoryReducerBase_ptr(
                &raw mut (*this).memory_reducer_,
                std::ptr::null_mut::<MemoryReducerBase>(),
            );
        }
        unique_ptr_ObjectStats::reset_ObjectStats_ptr(
            &raw mut (*this).live_object_stats_,
            std::ptr::null_mut::<ObjectStats>(),
        );
        unique_ptr_ObjectStats::reset_ObjectStats_ptr(
            &raw mut (*this).dead_object_stats_,
            std::ptr::null_mut::<ObjectStats>(),
        );
        (*this).embedder_roots_handler_ = std::ptr::null_mut::<EmbedderRootsHandler>();
        unique_ptr_GCTracer::reset_GCTracer_ptr(&raw mut (*this).tracer_, std::ptr::null_mut::<GCTracer>());
        let mut i = FIRST_MUTABLE_SPACE as i32;
        while i <= LAST_MUTABLE_SPACE as i32 {
            unique_ptr_Space::reset_Space_ptr(
                (&raw mut (*this).space_ as *mut unique_ptr_Space).offset(i as isize),
                std::ptr::null_mut::<Space>(),
            );
            i = i.wrapping_add(1);
        }
        (*this).read_only_space_ = std::ptr::null_mut::<ReadOnlySpace>();
        MemoryAllocator::TearDown(Self::memory_allocator(this));
        let mut next: *mut StrongRootsEntry = std::ptr::null_mut::<StrongRootsEntry>();
        let mut current = (*this).strong_roots_head_;
        while !current.is_null() {
            next = (*current).next;
            if !current.is_null() {
                rt::operator_delete(current as *mut rt::c_void);
            }
            current = next;
        }
        (*this).strong_roots_head_ = std::ptr::null_mut::<StrongRootsEntry>();
        unique_ptr_MemoryAllocator::reset_MemoryAllocator_ptr(
            &raw mut (*this).memory_allocator_,
            std::ptr::null_mut::<MemoryAllocator>(),
        );
        unique_ptr_HeapLimits::__Cr_reset_T_3fbf5(&raw mut (*this).limits_, std::ptr::null_mut::<HeapLimits>());
        unique_ptr_HeapProfiler::reset_HeapProfiler_ptr(
            &raw mut (*this).heap_profiler_,
            std::ptr::null_mut::<HeapProfiler>(),
        );
    }

    pub unsafe fn IsFreeSpaceValid(this: *const Self, object: *const FreeSpace) -> bool {
        let free_space_map = Isolate::root(Self::isolate(this), root_index::kFreeSpaceMap);
        {
            rt::check!(
                !Self::deserialization_complete(this)
                    || HeapObject::map_slot(object as *const HeapObject).contains_map_value(free_space_map.base.ptr()),
                V8_Fatal,
                c"!deserialization_complete() || object->map_slot().contains_map_value(free_space_map.ptr())"
            );
        }
        let _cmp = CmpLEImpl_usize_i32(
            offset_of!(FreeSpace, next_) + kTaggedSize as usize,
            FreeSpace::size(object, kRelaxedLoad),
        );
        rt::check!(_cmp, V8_Fatal, c"__builtin_offsetof(FreeSpace, next_) + kTaggedSize <= object->size(kRelaxedLoad)");
        true
    }

    // ===========================================================================
    // Prologue/epilogue callback methods.========================================
    // ===========================================================================

    pub unsafe fn AddGCPrologueCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        gc_type: GCType,
        data: *mut rt::c_void,
    ) {
        GCCallbacks::Add(
            &raw mut (*this).gc_prologue_callbacks_,
            callback,
            Self::isolate(this) as *mut crate::include::v8_isolate::Isolate,
            gc_type,
            data,
        );
    }

    pub unsafe fn RemoveGCPrologueCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        GCCallbacks::Remove(&raw mut (*this).gc_prologue_callbacks_, callback, data);
    }

    pub unsafe fn AddGCEpilogueCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        gc_type: GCType,
        data: *mut rt::c_void,
    ) {
        GCCallbacks::Add(
            &raw mut (*this).gc_epilogue_callbacks_,
            callback,
            Self::isolate(this) as *mut crate::include::v8_isolate::Isolate,
            gc_type,
            data,
        );
    }

    pub unsafe fn RemoveGCEpilogueCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        GCCallbacks::Remove(&raw mut (*this).gc_epilogue_callbacks_, callback, data);
    }

    pub unsafe fn AddGlobalGCRootsProvider(this: *mut Self, provider: *mut GCRootsProvider) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).global_gc_roots_providers_mutex_));
        SmallVector_GCRootsProvider_ptr_4::push_back(&raw mut (*this).global_gc_roots_providers_, provider);
    }

    pub unsafe fn RemoveGlobalGCRootsProvider(this: *mut Self, provider: *mut GCRootsProvider) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).global_gc_roots_providers_mutex_));
        let it = __Cr_find_T_T_T_232_68ed5::<GCRootsProvider>(
            SmallVector_GCRootsProvider_ptr_4::begin(&raw mut (*this).global_gc_roots_providers_),
            SmallVector_GCRootsProvider_ptr_4::end(&raw mut (*this).global_gc_roots_providers_),
            &raw const provider,
        );
        *it = *SmallVector_GCRootsProvider_ptr_4::back(&raw mut (*this).global_gc_roots_providers_);
        SmallVector_GCRootsProvider_ptr_4::base_pop_back_usize_7af63(&raw mut (*this).global_gc_roots_providers_, 1);
    }
}

pub unsafe fn CompactWeakArrayList(
    heap: *mut Heap,
    array: Handle<WeakArrayList>,
    allocation: AllocationType,
) -> Handle<WeakArrayList> {
    let array_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(
        array.internal_op_arrow_const_e867b().op_arrow(),
    ));
    if array_len == 0 {
        return array;
    }
    let new_length = WeakArrayList::CountLiveWeakReferences(array.internal_op_arrow_const_e867b().op_arrow());
    if new_length == array_len {
        return array;
    }
    let new_array = WeakArrayList::EnsureSpace(
        Heap::isolate(heap),
        Handle::<WeakArrayList>::new_T_172::<ReadOnly<WeakArrayList>>(internal_handle_T_Isolate_ptr_72_9e799::<
            WeakArrayList,
        >(
            ReadOnlyRoots::new(heap).empty_weak_array_list(),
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
        let element = WeakArrayList::Get(array.internal_op_arrow_const_e867b().op_arrow(), i);
        if element.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            continue;
        }
        WeakArrayList::Set_Tagged_MaybeObject(
            new_array.internal_op_arrow_const_e867b().op_arrow(),
            copy_to,
            element,
            UPDATE_WRITE_BARRIER,
        );
        copy_to = copy_to.wrapping_add(1);
    }
    WeakArrayList::set_length(new_array.internal_op_arrow_const_e867b().op_arrow(), copy_to);
    new_array
}

impl Heap {
    pub unsafe fn CompactWeakArrayLists(this: *mut Self) {
        // Find known PrototypeUsers and compact them.
        let mut prototype_infos = vector_Handle_PrototypeInfo::new();
        let _prototype_infos = rt::guard(&raw mut prototype_infos);
        {
            rt::local!(iterator, HeapObjectIterator);
            HeapObjectIterator::ctor(iterator, this, HeapObjectIterator::kNoFiltering);
            let _iterator = rt::guard(iterator);
            let mut o = HeapObjectIterator::Next(iterator);
            while !o.is_null() {
                if IsPrototypeInfo_Tagged_HeapObject(o) {
                    let prototype_info = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<PrototypeInfo>(
                        o,
                        SourceLocation::CurrentIfDebug(),
                    );
                    if IsWeakArrayList(PrototypeInfo::prototype_users(prototype_info.op_arrow()).base) {
                        vector_Handle_PrototypeInfo::__Cr_emplace_back_T_1091_2584d(
                            &raw mut prototype_infos,
                            internal_handle_T_Isolate_ptr_72_3c72b::<PrototypeInfo>(
                                prototype_info,
                                Self::isolate(this),
                            ),
                        );
                    }
                }
                o = HeapObjectIterator::Next(iterator);
            }
        }
        for prototype_info in rt::each(
            vector_Handle_PrototypeInfo::begin(&raw mut prototype_infos).__i_,
            vector_Handle_PrototypeInfo::end(&raw mut prototype_infos).__i_,
        ) {
            let array = DirectHandle::<WeakArrayList>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_T_SourceLocation_520_7b03b::<internal_Union_e13b5<Smi, WeakArrayList>, WeakArrayList>(
                    PrototypeInfo::prototype_users((*prototype_info).internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                Self::isolate(this),
            );
            let new_array = PrototypeUsers::Compact(
                array,
                this,
                Some(JSObject::PrototypeRegistryCompactionCallback_plain),
                allocation_type::kOld,
            );
            PrototypeInfo::set_prototype_users(
                (*prototype_info).internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_Smi_WeakArrayList::internal_new_T_674_97d97::<WeakArrayList>(new_array),
                UPDATE_WRITE_BARRIER,
            );
        }
        // Find known WeakArrayLists and compact them.
        let mut scripts =
            Handle::<WeakArrayList>::internal_new_T_Isolate_ptr_8d6f3(Self::script_list(this), Self::isolate(this));
        scripts = CompactWeakArrayList(this, scripts, allocation_type::kOld);
        Self::set_script_list(this, scripts.internal_op_deref_const_a21ff());
    }

    pub unsafe fn AddRetainedMaps(
        this: *mut Self,
        context: DirectHandle<NativeContext>,
        maps: base_Vector_d161b<Handle<Map>>,
    ) {
        let mut number_of_new_maps: u32 = 0;
        for at_1 in rt::each(maps.begin(), maps.end()) {
            let map = DirectHandle::<Map>::internal_new_T_674_f08ef(*at_1);
            if !Map::is_in_retained_map_list(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                number_of_new_maps = number_of_new_maps.wrapping_add(1);
            }
        }
        if number_of_new_maps == 0 {
            return;
        }
        let mut array = Handle::<WeakArrayList>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<WeakArrayList>(
                Context::retained_maps(context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        let array_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(
            array.internal_op_arrow_const_e867b().op_arrow(),
        ));
        let array_cap = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::capacity(
            array.internal_op_arrow_const_e867b().op_arrow(),
        ));
        let new_maps_size = number_of_new_maps.wrapping_mul(Self::kRetainMapEntrySize as u32);
        if array_len.wrapping_add(new_maps_size) > array_cap {
            Self::CompactRetainedMaps(this, array.internal_op_deref_const_a21ff());
        }
        let mut cur_length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(
            array.internal_op_arrow_const_e867b().op_arrow(),
        ));
        array = WeakArrayList::EnsureSpace(
            Self::isolate(this),
            array,
            cur_length.wrapping_add(new_maps_size),
            allocation_type::kYoung,
        );
        if array.internal_op_deref_const_a21ff().base.base.op_ne::<1>(
            Context::retained_maps(context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context)
                .base,
        ) {
            Context::set_retained_maps(
                context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
                Tagged_Object::new_TaggedImpl_1_usize(array.internal_op_deref_const_a21ff().base.base),
            );
        }
        let raw_array = array.internal_op_deref_const_a21ff();
        for at_2 in rt::each(maps.begin(), maps.end()) {
            let map = DirectHandle::<Map>::internal_new_T_674_f08ef(*at_2);
            if Map::is_in_retained_map_list(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                continue;
            }
            WeakArrayList::Set_Tagged_MaybeObject(
                raw_array.op_arrow(),
                cur_length,
                Tagged_MaybeObject::internal_new_T_674_249b7::<Map>(MakeWeak::<Map>(
                    map.internal_op_deref_const_6bcd5(),
                )),
                UPDATE_WRITE_BARRIER,
            );
            WeakArrayList::Set(
                raw_array.op_arrow(),
                cur_length.wrapping_add(1),
                Smi::FromInt((*v8_flags.p()).retain_maps_for_n_gc.to_i32()),
            );
            cur_length = cur_length.wrapping_add(Self::kRetainMapEntrySize as u32);
            WeakArrayList::set_length(raw_array.op_arrow(), cur_length);
            Map::set_is_in_retained_map_list(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        }
    }

    pub unsafe fn CompactRetainedMaps(
        this: *mut Self,
        retained_maps: internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject>,
    ) {
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(
            retained_maps.op_arrow(),
        ));
        let mut new_length: u32 = 0;
        // This loop compacts the array by removing cleared weak cells.
        let mut i: u32 = 0;
        while i < length {
            'next: {
                let maybe_object = WeakArrayList::Get(retained_maps.op_arrow(), i);
                if maybe_object.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
                    break 'next;
                }
                let age = WeakArrayList::Get(retained_maps.op_arrow(), i.wrapping_add(1));
                if i != new_length {
                    WeakArrayList::Set_Tagged_MaybeObject(
                        retained_maps.op_arrow(),
                        new_length,
                        maybe_object,
                        UPDATE_WRITE_BARRIER,
                    );
                    WeakArrayList::Set_Tagged_MaybeObject(
                        retained_maps.op_arrow(),
                        new_length.wrapping_add(1),
                        age,
                        UPDATE_WRITE_BARRIER,
                    );
                }
                new_length = new_length.wrapping_add(Self::kRetainMapEntrySize as u32);
            }
            i = i.wrapping_add(Self::kRetainMapEntrySize as u32);
        }
        let undefined = ReadOnlyRoots::new(this).undefined_value().base.base;
        for i in new_length..length {
            WeakArrayList::Set_Tagged_MaybeObject(
                retained_maps.op_arrow(),
                i,
                Tagged_MaybeObject::new_HeapObject(undefined),
                UPDATE_WRITE_BARRIER,
            );
        }
        if new_length != length {
            WeakArrayList::set_length(retained_maps.op_arrow(), new_length);
        }
    }

    pub unsafe fn FatalProcessOutOfMemory(this: *mut Self, location: *const i8) -> ! {
        V8::FatalProcessOutOfMemory(Self::isolate(this), location, V8_kHeapOOM.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckHandleCountVisitor {
    pub base: RootVisitor,
    pub handle_count_: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckHandleCountVisitor_vtable {
    pub destroy: unsafe fn(*mut CheckHandleCountVisitor),
    pub delete: unsafe fn(*mut CheckHandleCountVisitor),
    pub VisitRootPointers: unsafe fn(*mut CheckHandleCountVisitor, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut CheckHandleCountVisitor, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut CheckHandleCountVisitor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut CheckHandleCountVisitor, usize, usize),
    pub Synchronize: unsafe fn(*mut CheckHandleCountVisitor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const CheckHandleCountVisitor) -> GarbageCollector,
}

impl rt::Destroy for CheckHandleCountVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut CheckHandleCountVisitor) { CheckHandleCountVisitor::dtor(this) }
}

pub static CheckHandleCountVisitor_VTABLE: rt::Const<(rt::VTable<CheckHandleCountVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CheckHandleCountVisitor_vtable {
            destroy: CheckHandleCountVisitor::dtor,
            delete: |p0| unsafe {
                CheckHandleCountVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                CheckHandleCountVisitor::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::VisitRootPointer(p0 as *mut RootVisitor, p1, p2, rt::same_bytes(p3))
            },
            VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::VisitCompressedRootPointers(
                    p0 as *mut RootVisitor,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRunningCode: |p0, p1, p2| unsafe {
                RootVisitor::VisitRunningCode(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0 as *mut RootVisitor, p1) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

impl CheckHandleCountVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: RootVisitor::new(), handle_count_: 0 };
        this.base.vptr = &raw const CheckHandleCountVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const CheckHandleCountVisitor_VTABLE.0.0.slots as *const rt::Table;
        let _cmp = CmpGTImpl_i32_isize(HandleScope::kCheckHandleThreshold, (*this).handle_count_);
        rt::check!(_cmp, V8_Fatal, c"HandleScope::kCheckHandleThreshold > handle_count_");
        RootVisitor::dtor(this as *mut RootVisitor);
    }

    #[inline]
    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        (*this).handle_count_ = (*this)
            .handle_count_
            .wrapping_add(end.base.op_sub_T::<{ internal_kSlotDataSize_e5c4a }>(start.base) as isize);
    }
}

impl Heap {
    pub unsafe fn CheckHandleCount(this: *mut Self) {
        let mut v = CheckHandleCountVisitor::new();
        let _v = rt::guard(&raw mut v);
        HandleScopeImplementer::Iterate(
            Isolate::handle_scope_implementer((*this).isolate_),
            &raw mut v as *mut RootVisitor,
        );
    }

    pub unsafe fn InsertIntoRememberedSetFromCode(chunk: *mut MutablePage, slot_offset: usize) -> i32 {
        // This is called during runtime by a builtin, therefore it is run in the main
        // thread.
        RememberedSet::<0>::internal_Insert_MutablePage_ptr_usize_95_beedb::<0>(chunk, slot_offset);
        0
    }

    pub unsafe fn VerifySkippedWriteBarrier(object: usize, value: usize) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VerifySkippedTrustedWriteBarrier(object: usize) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn ClearRecordedSlotRange(this: *mut Self, start: usize, end: usize, mode: SlotClearingMode) {
        let chunk = MemoryChunk::FromAddress(start);
        if !(*chunk).InYoungGeneration() {
            let page = SbxCast_NormalPage_BasePage(MemoryChunk::Metadata(chunk), SourceLocation::CurrentIfDebug());
            // This method will be invoked on objects in shared space for
            // internalization and string forwarding during GC.
            if mode == slot_clearing_mode::kUnconditional || !MutablePage::SweepingDone(page as *const MutablePage) {
                RememberedSet::<0>::RemoveRange::<0>(page as *mut MutablePage, start, end, KEEP_EMPTY_BUCKETS);
                RememberedSet::<1>::RemoveRange::<1>(page as *mut MutablePage, start, end, KEEP_EMPTY_BUCKETS);
                RememberedSet::<3>::RemoveRange::<3>(page as *mut MutablePage, start, end, KEEP_EMPTY_BUCKETS);
            }
        }
    }
}

impl PagedSpaceIterator {
    pub unsafe fn Next(this: *mut Self) -> *mut PagedSpace {
        while (*this).counter_ <= LAST_GROWABLE_PAGED_SPACE as i32 {
            let space = Heap::paged_space((*this).heap_, {
                let v_1 = (*this).counter_;
                (*this).counter_ = v_1.wrapping_add(1);
                v_1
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
pub struct HeapObjectsFilter_vtable {
    pub destroy: unsafe fn(*mut HeapObjectsFilter),
    pub delete: unsafe fn(*mut HeapObjectsFilter),
    pub SkipObject: unsafe fn(*mut HeapObjectsFilter, usize) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectsFilter {
    pub vptr: *const rt::Table,
}

pub static HeapObjectsFilter_VTABLE: rt::Const<(rt::VTable<HeapObjectsFilter_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapObjectsFilter_vtable {
            destroy: HeapObjectsFilter::dtor,
            delete: |p0| unsafe {
                HeapObjectsFilter::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SkipObject: |p0, p1| rt::pure_virtual(),
        },
    },));

impl HeapObjectsFilter {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const HeapObjectsFilter_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnreachableObjectsFilter {
    pub base: HeapObjectsFilter,
    pub heap_: *mut Heap,
    pub reachable_: unordered_map_BasePage_ptr_3855,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnreachableObjectsFilter_vtable {
    pub destroy: unsafe fn(*mut UnreachableObjectsFilter),
    pub delete: unsafe fn(*mut UnreachableObjectsFilter),
    pub SkipObject: unsafe fn(*mut UnreachableObjectsFilter, usize) -> bool,
}

pub static UnreachableObjectsFilter_VTABLE: rt::Const<(rt::VTable<UnreachableObjectsFilter_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnreachableObjectsFilter_vtable {
            destroy: UnreachableObjectsFilter::dtor,
            delete: |p0| unsafe {
                UnreachableObjectsFilter::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SkipObject: |p0, p1| unsafe { UnreachableObjectsFilter::SkipObject(p0, rt::same_bytes(p1)) },
        },
    },));

impl UnreachableObjectsFilter {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        *(this as *mut HeapObjectsFilter) = HeapObjectsFilter::new();
        (*this).base.vptr = &raw const UnreachableObjectsFilter_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).reachable_ = unordered_map_BasePage_ptr_3855::new();
        Self::MarkReachableObjects(this);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const UnreachableObjectsFilter_VTABLE.0.0.slots as *const rt::Table;
        unordered_map_BasePage_ptr_3855::__Cr_dtor_2bb8b(&raw mut (*this).reachable_);
        HeapObjectsFilter::dtor(this as *mut HeapObjectsFilter);
    }

    #[inline]
    pub unsafe fn SkipObject(this: *mut Self, object: Tagged_HeapObject) -> bool {
        // Space object iterators should skip free space or filler objects.
        // If the bucket corresponding to the object's chunk does not exist, or the
        // object is not found in the bucket, return true.
        let chunk = BasePage::FromHeapObject_Isolate_ptr(Heap::isolate((*this).heap_), object);
        let it = unordered_map_BasePage_ptr_3855::find_BasePage_ptr_ref(&raw mut (*this).reachable_, &raw const chunk);
        if __Cr_op_eq_T_T_95895::<*mut BasePage, unique_ptr_4834>(
            it,
            unordered_map_BasePage_ptr_3855::end(&raw mut (*this).reachable_),
        ) {
            return true;
        }
        !unordered_set_Tagged_HeapObject_Hasher::contains_Tagged_HeapObject_ref(
            (*it.op_arrow()).second.op_arrow(),
            &raw const object,
        )
    }

    #[inline]
    pub unsafe fn MarkAsReachable(this: *mut Self, object: Tagged_HeapObject) -> bool {
        // If the bucket corresponding to the object's chunk does not exist, then
        // create an empty bucket.
        let mut chunk = BasePage::FromHeapObject_Isolate_ptr(Heap::isolate((*this).heap_), object);
        let mut it =
            unordered_map_BasePage_ptr_3855::find_BasePage_ptr_ref(&raw mut (*this).reachable_, &raw const chunk);
        if __Cr_op_eq_T_T_95895::<*mut BasePage, unique_ptr_4834>(
            it,
            unordered_map_BasePage_ptr_3855::end(&raw mut (*this).reachable_),
        ) {
            it = unordered_map_BasePage_ptr_3855::emplace_BasePage_ptr_ref_52cd(
                &raw mut (*this).reachable_,
                &raw mut chunk,
                &mut rt::scoped(make_unique_T_712::<unordered_set_Tagged_HeapObject_Hasher>(
                    unordered_set_Tagged_HeapObject_Hasher::new(),
                ))
                .0,
            )
            .first;
        }
        // Insert the object if not present; return whether it was indeed inserted.
        unordered_set_Tagged_HeapObject_Hasher::__Cr_insert_Tagged_HeapObject_ref_08253(
            (*it.op_arrow()).second.op_arrow(),
            &raw const object,
        )
        .second
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnreachableObjectsFilter_MarkingVisitor {
    pub base_ObjectVisitorWithCageBases: ObjectVisitorWithCageBases,
    pub base_RootVisitor: RootVisitor,
    pub filter_: *mut UnreachableObjectsFilter,
    pub marking_stack_: vector_Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnreachableObjectsFilter_MarkingVisitor_vtable {
    pub destroy: unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor),
    pub delete: unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor),
    pub VisitPointers: unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor, usize, usize),
    pub VisitTrustedPointer:
        unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor, usize, usize),
    pub VisitTrustedPointerTableEntry:
        unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor, usize),
    pub VisitRootPointers: unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor, Root, *const i8, usize, usize),
    pub VisitCompressedRootPointers:
        unsafe fn(*mut UnreachableObjectsFilter_MarkingVisitor, Root, *const i8, usize, usize),
}

impl rt::Destroy for UnreachableObjectsFilter_MarkingVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnreachableObjectsFilter_MarkingVisitor) {
        UnreachableObjectsFilter_MarkingVisitor::dtor(this)
    }
}

pub static UnreachableObjectsFilter_MarkingVisitor_VTABLE: rt::Const<(
    rt::VTable<UnreachableObjectsFilter_MarkingVisitor_vtable>,
    rt::VTable<RootVisitor_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnreachableObjectsFilter_MarkingVisitor_vtable {
            destroy: UnreachableObjectsFilter_MarkingVisitor::dtor,
            delete: |p0| unsafe {
                UnreachableObjectsFilter_MarkingVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointers: |p0, p1, p2, p3| unsafe {
                UnreachableObjectsFilter_MarkingVisitor::VisitPointers(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointers_2: |p0, p1, p2, p3| unsafe {
                UnreachableObjectsFilter_MarkingVisitor::VisitPointers_CompressedMaybeObjectSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
                UnreachableObjectsFilter_MarkingVisitor::VisitInstructionStreamPointer(
                    p0,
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
                ObjectVisitor::VisitPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitPointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitPointer_CompressedMaybeObjectSlot(
                    p0 as *mut ObjectVisitor,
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
                UnreachableObjectsFilter_MarkingVisitor::VisitCodeTarget(p0, rt::same_bytes(p1), p2)
            },
            VisitEmbeddedPointer: |p0, p1, p2| unsafe {
                UnreachableObjectsFilter_MarkingVisitor::VisitEmbeddedPointer(p0, rt::same_bytes(p1), p2)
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
                ObjectVisitor::VisitExternalPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitCppHeapPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCppHeapPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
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
                UnreachableObjectsFilter_MarkingVisitor::VisitMapPointer(p0, rt::same_bytes(p1))
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                UnreachableObjectsFilter_MarkingVisitor::VisitRootPointers(
                    p0,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
                UnreachableObjectsFilter_MarkingVisitor::VisitCompressedRootPointers(
                    p0,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
        },
    },
    rt::VTable {
        offset_to_top: -24,
        type_info: std::ptr::null(),
        slots: RootVisitor_vtable {
            destroy: |p0| unsafe {
                UnreachableObjectsFilter_MarkingVisitor::dtor(
                    (p0 as *mut u8).sub(24) as *mut UnreachableObjectsFilter_MarkingVisitor
                )
            },
            delete: |p0| unsafe {
                UnreachableObjectsFilter_MarkingVisitor::dtor(
                    (p0 as *mut u8).sub(24) as *mut UnreachableObjectsFilter_MarkingVisitor
                );
                rt::operator_delete((p0 as *mut u8).sub(24) as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                UnreachableObjectsFilter_MarkingVisitor::VisitRootPointers(
                    (p0 as *mut u8).sub(24) as *mut UnreachableObjectsFilter_MarkingVisitor,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe { RootVisitor::VisitRootPointer(p0, p1, p2, rt::same_bytes(p3)) },
            VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
                UnreachableObjectsFilter_MarkingVisitor::VisitCompressedRootPointers(
                    (p0 as *mut u8).sub(24) as *mut UnreachableObjectsFilter_MarkingVisitor,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRunningCode: |p0, p1, p2| unsafe {
                RootVisitor::VisitRunningCode(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0, p1) },
            collector: |p0| unsafe { RootVisitor::collector(p0) },
        },
    },
));

impl UnreachableObjectsFilter_MarkingVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base_ObjectVisitorWithCageBases.base.vptr =
            &raw const UnreachableObjectsFilter_MarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_RootVisitor.vptr =
            &raw const UnreachableObjectsFilter_MarkingVisitor_VTABLE.0.1.slots as *const rt::Table;
        vector_Tagged_HeapObject::__Cr_dtor_6810b(&raw mut (*this).marking_stack_);
        RootVisitor::dtor(&raw mut (*this).base_RootVisitor);
        ObjectVisitorWithCageBases::dtor(this as *mut ObjectVisitorWithCageBases);
    }

    #[inline]
    pub unsafe fn new(filter: *mut UnreachableObjectsFilter) -> Self {
        let mut this = Self {
            base_ObjectVisitorWithCageBases: ObjectVisitorWithCageBases::new((*filter).heap_),
            base_RootVisitor: RootVisitor::new(),
            filter_: filter,
            marking_stack_: vector_Tagged_HeapObject::new(),
        };
        this.base_ObjectVisitorWithCageBases.base.vptr =
            &raw const UnreachableObjectsFilter_MarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
        this.base_RootVisitor.vptr =
            &raw const UnreachableObjectsFilter_MarkingVisitor_VTABLE.0.1.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitMapPointer(this: *mut Self, object: Tagged_HeapObject) {
        Self::MarkHeapObject(
            this,
            internal_UncheckedCast_T_244_a746d::<Map, Map>(HeapObject::map(object.op_arrow())).base,
        );
    }

    #[inline]
    pub unsafe fn VisitPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::MarkPointersImpl_CompressedObjectSlot(this, start, end);
    }

    #[inline]
    pub unsafe fn VisitPointers_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        Self::MarkPointersImpl_CompressedMaybeObjectSlot(this, start, end);
    }

    #[inline]
    pub unsafe fn VisitInstructionStreamPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
    ) {
        let maybe_code = slot.base.internal_load_PtrComprCageBase_const_d5823(
            ObjectVisitorWithCageBases::code_cage_base(this as *const ObjectVisitorWithCageBases),
        );
        let mut heap_object = Tagged_HeapObject::new();
        if maybe_code
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                &raw mut heap_object,
            )
        {
            Self::MarkHeapObject(this, heap_object);
        }
    }

    #[inline]
    pub unsafe fn VisitCodeTarget(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
        let target = InstructionStream::FromTargetAddress(RelocInfo::target_address(rinfo));
        Self::MarkHeapObject(this, target.base);
    }

    #[inline]
    pub unsafe fn VisitEmbeddedPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
        Self::MarkHeapObject(this, RelocInfo::target_object(rinfo));
    }

    #[inline]
    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        Self::MarkPointersImpl_FullObjectSlot(this, start, end);
    }

    #[inline]
    pub unsafe fn VisitCompressedRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
        end: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
    ) {
        Self::MarkPointersImpl_OffHeapObjectSlot(this, start, end);
    }

    #[inline]
    pub unsafe fn TransitiveClosure(this: *mut Self) {
        while !vector_Tagged_HeapObject::empty(&raw const (*this).marking_stack_) {
            let obj = *vector_Tagged_HeapObject::back(&raw mut (*this).marking_stack_);
            vector_Tagged_HeapObject::__Cr_pop_back_a6347(&raw mut (*this).marking_stack_);
            VisitObject(
                Heap::isolate((*(*this).filter_).heap_),
                obj,
                &raw mut (*this).base_ObjectVisitorWithCageBases.base,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn MarkPointersImpl_CompressedMaybeObjectSlot(
        this: *mut Self,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        // Treat weak references as strong.
        let mut p = start;
        while p.base.op_lt(end.base) {
            let object = p.load_PtrComprCageBase(ObjectVisitorWithCageBases::cage_base(
                this as *const ObjectVisitorWithCageBases,
            ));
            let mut heap_object = Tagged_HeapObject::new();
            if object
                .base
                .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                    &raw mut heap_object,
                )
            {
                Self::MarkHeapObject(this, heap_object);
            }
            SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut p as *mut SlotBase_CompressedMaybeObjectSlot_u32_4,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn MarkPointersImpl_CompressedObjectSlot(
        this: *mut Self,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        // Treat weak references as strong.
        let mut p = start;
        while p.base.op_lt(end.base) {
            let object = p.load_PtrComprCageBase(ObjectVisitorWithCageBases::cage_base(
                this as *const ObjectVisitorWithCageBases,
            ));
            let mut heap_object = Tagged_HeapObject::new();
            if object
                .base
                .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                    &raw mut heap_object,
                )
            {
                Self::MarkHeapObject(this, heap_object);
            }
            SlotBase_CompressedObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut p as *mut SlotBase_CompressedObjectSlot_u32_4,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn MarkPointersImpl_FullObjectSlot(this: *mut Self, start: FullObjectSlot, end: FullObjectSlot) {
        // Treat weak references as strong.
        let mut p = start;
        while p.base.op_lt(end.base) {
            let object = p.load_PtrComprCageBase(ObjectVisitorWithCageBases::cage_base(
                this as *const ObjectVisitorWithCageBases,
            ));
            let mut heap_object = Tagged_HeapObject::new();
            if object
                .base
                .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                    &raw mut heap_object,
                )
            {
                Self::MarkHeapObject(this, heap_object);
            }
            SlotBase_FullObjectSlot_usize_8::op_inc::<{ internal_kSlotDataSize_e5c4a }>(
                &raw mut p as *mut SlotBase_FullObjectSlot_usize_8,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn MarkPointersImpl_OffHeapObjectSlot(
        this: *mut Self,
        start: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
        end: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
    ) {
        // Treat weak references as strong.
        let mut p = start;
        while p.base.base.op_lt(end.base.base) {
            let object = p.base.internal_load_PtrComprCageBase_const_df077(ObjectVisitorWithCageBases::cage_base(
                this as *const ObjectVisitorWithCageBases,
            ));
            let mut heap_object = Tagged_HeapObject::new();
            if object
                .base
                .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                    &raw mut heap_object,
                )
            {
                Self::MarkHeapObject(this, heap_object);
            }
            SlotBase_OffHeapObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut p as *mut SlotBase_OffHeapObjectSlot_u32_4,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn MarkHeapObject(this: *mut Self, heap_object: Tagged_HeapObject) {
        if IsInaccessible(heap_object) {
            return;
        }
        if UnreachableObjectsFilter::MarkAsReachable((*this).filter_, heap_object) {
            vector_Tagged_HeapObject::__Cr_push_back_T_7444b(&raw mut (*this).marking_stack_, heap_object);
        }
    }
}

impl UnreachableObjectsFilter {
    #[inline]
    pub unsafe fn MarkReachableObjects(this: *mut Self) {
        let mut visitor = UnreachableObjectsFilter_MarkingVisitor::new(this);
        let _visitor = rt::guard(&raw mut visitor);
        Stack::base_SetMarkerIfNeededAndCallback_Lambda_Lambda_78_0de86(
            Heap::stack((*this).heap_),
            UnreachableObjectsFilter_MarkReachableObjects_Lambda { this_: this, visitor: &raw mut visitor },
        );
        UnreachableObjectsFilter_MarkingVisitor::TransitiveClosure(&raw mut visitor);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnreachableObjectsFilter_MarkReachableObjects_Lambda {
    pub this_: *mut UnreachableObjectsFilter,
    pub visitor: *mut UnreachableObjectsFilter_MarkingVisitor,
}

impl UnreachableObjectsFilter_MarkReachableObjects_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        Heap::IterateRoots(
            (*(*this).this_).heap_,
            &raw mut (*(*this).visitor).base_RootVisitor,
            EnumSet::<i32, i32>::base_new_a428f(),
            heap_iterate_roots_mode::kMainIsolate,
        );
    }
}

impl HeapObjectIterator {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, filtering: HeapObjectIterator_HeapObjectsFiltering) {
        let p_1 = rt::operator_new(size_of::<SafepointScope>()) as *mut SafepointScope;
        SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
            p_1,
            Heap::isolate(heap),
            kGlobalSafepointForSharedSpaceIsolate,
        );
        Self::ctor_SafepointScope_ptr(this, heap, p_1, filtering);
    }

    /// .. when already in a SafepointScope:
    pub unsafe fn ctor_SafepointScope_ref(
        this: *mut Self,
        heap: *mut Heap,
        safepoint_scope: *const SafepointScope,
        filtering: HeapObjectIterator_HeapObjectsFiltering,
    ) {
        Self::ctor_SafepointScope_ptr(this, heap, std::ptr::null_mut::<SafepointScope>(), filtering);
    }

    pub unsafe fn ctor_SafepointScope_ptr(
        this: *mut Self,
        heap: *mut Heap,
        safepoint_scope_or_nullptr: *mut SafepointScope,
        filtering: HeapObjectIterator_HeapObjectsFiltering,
    ) {
        (*this).heap_ = heap;
        (*this).safepoint_scope_ = unique_ptr_SafepointScope::new_165(safepoint_scope_or_nullptr);
        (*this).filter_ = unique_ptr_HeapObjectsFilter::new_157();
        SpaceIterator::ctor(&raw mut (*this).space_iterator_, (*this).heap_);
        (*this).object_iterator_ = unique_ptr_ObjectIterator::new_157();
        Heap::MakeHeapIterable((*this).heap_, complete_sweeping_reason::kHeapObjectIterator);
        match filtering {
            Self::kFilterUnreachable => {
                unique_ptr_HeapObjectsFilter::op_assign_524c(
                    &raw mut (*this).filter_,
                    &mut rt::scoped(make_unique_UnreachableObjectsFilter_0((*this).heap_)).0,
                );
            }
            _ => {}
        }
        // Start the iteration.
        rt::check!(SpaceIterator::HasNext(&raw mut (*this).space_iterator_), V8_Fatal, c"space_iterator_.HasNext()");
        let this_1 = SpaceIterator::Next(&raw mut (*this).space_iterator_);
        unique_ptr_ObjectIterator::op_assign_unique_ptr_ObjectIterator_ref(
            &raw mut (*this).object_iterator_,
            &mut rt::scoped(((**(this_1 as *const *const Space_vtable)).GetObjectIterator)(this_1, (*this).heap_)).0,
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_ObjectIterator::__Cr_dtor_ef13e(&raw mut (*this).object_iterator_);
        SpaceIterator::dtor(&raw mut (*this).space_iterator_);
        unique_ptr_HeapObjectsFilter::__Cr_dtor_fe939(&raw mut (*this).filter_);
        unique_ptr_SafepointScope::__Cr_dtor_22b93(&raw mut (*this).safepoint_scope_);
    }

    pub unsafe fn Next(this: *mut Self) -> Tagged_HeapObject {
        if !(*this).filter_.to_bool() {
            return Self::NextObject(this);
        }
        let mut obj = Self::NextObject(this);
        while !obj.is_null() && {
            let this_1 = (*this).filter_.op_arrow();
            UnreachableObjectsFilter::SkipObject(this_1 as *mut UnreachableObjectsFilter, obj)
        } {
            obj = Self::NextObject(this);
        }
        obj
    }

    pub unsafe fn NextObject(this: *mut Self) -> Tagged_HeapObject {
        // No iterator means we are done.
        if !(*this).object_iterator_.to_bool() {
            return Tagged_HeapObject::new();
        }
        let this_1 = (*this).object_iterator_.op_arrow();
        let mut obj: Tagged_HeapObject = ((**(this_1 as *const *const ObjectIterator_vtable)).Next)(this_1);
        // If the current iterator has more objects we are fine.
        if !obj.is_null() {
            return obj;
        }
        // Go though the spaces looking for one that has objects.
        while SpaceIterator::HasNext(&raw mut (*this).space_iterator_) {
            let this_2 = SpaceIterator::Next(&raw mut (*this).space_iterator_);
            unique_ptr_ObjectIterator::op_assign_unique_ptr_ObjectIterator_ref(
                &raw mut (*this).object_iterator_,
                &mut rt::scoped(((**(this_2 as *const *const Space_vtable)).GetObjectIterator)(this_2, (*this).heap_))
                    .0,
            );
            let this_3 = (*this).object_iterator_.op_arrow();
            obj = ((**(this_3 as *const *const ObjectIterator_vtable)).Next)(this_3);
            if !obj.is_null() {
                return obj;
            }
        }
        // Done with the last space.
        unique_ptr_ObjectIterator::reset_ObjectIterator_ptr(
            &raw mut (*this).object_iterator_,
            std::ptr::null_mut::<ObjectIterator>(),
        );
        Tagged_HeapObject::new()
    }
}

impl Heap {
    pub unsafe fn UpdateTotalGCTime(this: *mut Self, duration: TimeDelta) {
        TimeDelta::op_add_assign(&raw mut (*this).total_gc_time_ms_, duration);
    }

    pub unsafe fn GetExternalStrinBytesForTesting(this: *const Self) -> usize {
        Heap_ExternalStringTable::GetBytes(&raw const (*this).external_string_table_)
    }
}

impl Heap_ExternalStringTable {
    /// Restores internal invariant and gets rid of collected strings. Must be
    /// called after each Iterate*() that modified the strings.
    pub unsafe fn CleanUp(this: *mut Self) {
        let mut last: usize = 0;
        let mut bytes: usize = 0;
        let mut i: usize = 0;
        while i < vector_TaggedImpl_1_usize::size(&raw const (*this).old_strings_) {
            'next: {
                let o = Tagged_Object::new_TaggedImpl_1_usize(*vector_TaggedImpl_1_usize::op_index(
                    &raw mut (*this).old_strings_,
                    i,
                ));
                if IsTheHole(o) {
                    break 'next;
                }
                // The real external string is already in one of these vectors and was or
                // will be processed. Re-processing it will add a duplicate to the vector.
                if IsThinString(o) {
                    break 'next;
                }
                *vector_TaggedImpl_1_usize::op_index(&raw mut (*this).old_strings_, last) = o.base;
                last = last.wrapping_add(1);
                bytes = bytes.wrapping_add(String_::length(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<ExternalString>(
                        o,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow() as *const String_,
                ) as usize);
            }
            i = i.wrapping_add(1);
        }
        vector_TaggedImpl_1_usize::__Cr_resize_usize_baa5e(&raw mut (*this).old_strings_, last);
        (*this).bytes_ = bytes;
        if FlagValues::verify_heap.to_bool() {
            Self::Verify(this);
        }
    }

    /// Finalize all registered external strings and clear tables.
    pub unsafe fn TearDown(this: *mut Self) {
        // The resources must be unaccounted while the isolate is alive, which the
        // resource wrapper finalizers can't guarantee: the CppHeap may outlive it.
        // TODO(crbug.com/562847435): Find a better solution.
        let mut i: usize = 0;
        while i < vector_TaggedImpl_1_usize::size(&raw const (*this).old_strings_) {
            'next: {
                let o = Tagged_Object::new_TaggedImpl_1_usize(*vector_TaggedImpl_1_usize::op_index(
                    &raw mut (*this).old_strings_,
                    i,
                ));
                // Dont finalize thin strings.
                if IsThinString(o) {
                    break 'next;
                }
                let wrapper = ExternalString::resource_wrapper(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<ExternalString>(
                        o,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    Heap::isolate((*this).heap_),
                );
                if !wrapper.is_null() {
                    ExternalStringResourceWrapper::DisposeResource(wrapper);
                }
            }
            i = i.wrapping_add(1);
        }
        vector_TaggedImpl_1_usize::__Cr_clear_b473f(&raw mut (*this).old_strings_);
    }
}

impl Heap {
    /// For post mortem debugging.
    pub unsafe fn RememberUnmappedPage(this: *mut Self, mut page: usize, compacted: bool) {
        // Tag the page pointer to make it findable in the dump file.
        if compacted {
            page ^= (0xC1EAD & (NormalPage::kPageSize - 1)) as usize; // Cleared.
        } else {
            page ^= (0x1D1ED & (NormalPage::kPageSize - 1)) as usize; // I died.
        }
        *(&raw mut (*this).remembered_unmapped_pages_ as *mut usize)
            .offset((*this).remembered_unmapped_pages_index_ as isize) = page;
        (*this).remembered_unmapped_pages_index_ = (*this).remembered_unmapped_pages_index_.wrapping_add(1);
        (*this).remembered_unmapped_pages_index_ =
            (*this).remembered_unmapped_pages_index_ % Self::kRememberedUnmappedPages;
    }

    pub unsafe fn UpdateExternalMemory(this: *mut Self, delta: isize) -> usize {
        let total_before = __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*this).external_memory_total_.base,
            delta as usize,
            memory_order_relaxed,
        );
        let _cmp = CmpGEImpl_isize_isize(total_before as isize, delta.wrapping_neg());
        rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(total_before) >= -delta");
        let total_after = total_before.wrapping_add(delta as usize);
        let low_since_mark_compact = HeapLimits::external_memory_low_since_last_gc(Self::limits(this));
        if total_after < low_since_mark_compact {
            HeapLimits::UpdateExternalMemoryLowSinceLastGC(Self::limits(this), total_after);
        }
        if delta <= 0 {
            return total_after;
        }
        // Only load the current LocalHeap for allocations (delta > 0). This is
        // because GC worker threads (which don't have a LocalHeap) can free external
        // memory.
        let local_heap = LocalHeap::Current();
        // UpdateExternalMemory() can only be called from the same isolate except for
        // the shared space isolate.
        let space: AllocationSpace = if this == LocalHeap::heap(local_heap) { OLD_SPACE } else { SHARED_SPACE };
        if Self::ReachedHeapLimit(this) {
            Self::CollectGarbageWithRetry(this, local_heap, space, garbage_collection_reason::kExternalMemoryPressure);
        } else if total_after > Self::external_memory_limit_for_interrupt(this) {
            HeapLimits::UpdateExternalMemoryLimitForInterrupt(Self::limits(this), Self::external_memory(this));
            let kGCCallbackFlagsForExternalMemory =
                kGCCallbackFlagSynchronousPhantomCallbackProcessing | kGCCallbackFlagCollectAllExternalMemory;
            Self::StartIncrementalMarkingIfAllocationLimitIsReached(
                this,
                local_heap,
                Self::GCFlagsForIncrementalMarking(this),
                kGCCallbackFlagsForExternalMemory,
            );
            if IncrementalMarking::IsMajorMarking(Self::incremental_marking(this))
                && Self::AllocationLimitOvershotByLargeMargin(this)
            {
                Self::CollectGarbageWithRetry(
                    this,
                    local_heap,
                    space,
                    garbage_collection_reason::kExternalMemoryPressure,
                );
            }
        }
        total_after
    }

    pub unsafe fn backing_store_bytes(this: *const Self) -> usize {
        Heap_ExternalStringTable::GetBytes(&raw const (*this).external_string_table_)
            .wrapping_add(ArrayBufferSweeper::GetBytes((*this).array_buffer_sweeper_.op_arrow()))
    }

    pub unsafe fn RegisterStrongRoots(
        this: *mut Self,
        label: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) -> *mut StrongRootsEntry {
        // We're either on the main thread, or in a background thread with an active
        // local heap.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).strong_roots_mutex_));
        let entry = rt::new_at(
            rt::operator_new(size_of::<StrongRootsEntry>()) as *mut StrongRootsEntry,
            StrongRootsEntry::new(label),
        );
        (*entry).start = start;
        (*entry).end = end;
        (*entry).prev = std::ptr::null_mut::<StrongRootsEntry>();
        (*entry).next = (*this).strong_roots_head_;
        if !(*this).strong_roots_head_.is_null() {
            (*(*this).strong_roots_head_).prev = entry;
        }
        (*this).strong_roots_head_ = entry;
        entry
    }

    pub unsafe fn UpdateStrongRoots(
        this: *mut Self,
        entry: *mut StrongRootsEntry,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        (*entry).start = start;
        (*entry).end = end;
    }

    pub unsafe fn UnregisterStrongRoots(this: *mut Self, entry: *mut StrongRootsEntry) {
        // We're either on the main thread, or in a background thread with an active
        // local heap.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).strong_roots_mutex_));
        let prev = (*entry).prev;
        let next = (*entry).next;
        if !prev.is_null() {
            (*prev).next = next;
        }
        if !next.is_null() {
            (*next).prev = prev;
        }
        if (*this).strong_roots_head_ == entry {
            (*this).strong_roots_head_ = next;
        }
        if !entry.is_null() {
            rt::operator_delete(entry as *mut rt::c_void);
        }
    }

    pub unsafe fn SetBuiltinsConstantsTable(
        this: *mut Self,
        cache: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
    ) {
        Self::set_builtins_constants_table(this, cache);
    }

    pub unsafe fn SetDetachedContexts(
        this: *mut Self,
        detached_contexts: internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject>,
    ) {
        Self::set_detached_contexts(this, detached_contexts);
    }

    pub unsafe fn HasDirtyJSFinalizationRegistries(this: *mut Self) -> bool {
        !IsUndefined(Self::dirty_js_finalization_registries_list(this))
    }

    pub unsafe fn PostFinalizationRegistryCleanupTaskIfNeeded(this: *mut Self) {
        // Only one cleanup task is posted at a time.
        if !Self::HasDirtyJSFinalizationRegistries(this) || (*this).is_finalization_registry_cleanup_task_posted_ {
            return;
        }
        let mut task = make_unique_640f(this);
        let _task = rt::guard(&raw mut task);
        TaskRunner::PostNonNestableTask(
            (*this).task_runner_.op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_76b4(&raw mut task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ac807.p() }),
        );
        (*this).is_finalization_registry_cleanup_task_posted_ = true;
    }

    pub unsafe fn EnqueueDirtyJSFinalizationRegistry(
        this: *mut Self,
        finalization_registry: internal_Tagged_c3d49<JSFinalizationRegistry, Tagged_HeapObject>,
        gc_notify_updated_slot: *mut __Cr_function_fn_667c0,
        write_barrier_mode: WriteBarrierMode,
    ) {
        // Add a FinalizationRegistry to the tail of the dirty list.
        JSFinalizationRegistry::set_scheduled_for_cleanup(finalization_registry.op_arrow(), true);
        if IsUndefined(Self::dirty_js_finalization_registries_list_tail(this)) {
            Self::set_dirty_js_finalization_registries_list(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(finalization_registry.base.base),
            );
            // dirty_js_finalization_registries_list_ is rescanned by
            // ProcessWeakListRoots.
        } else {
            let tail = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFinalizationRegistry>(
                Self::dirty_js_finalization_registries_list_tail(this),
                SourceLocation::CurrentIfDebug(),
            );
            JSFinalizationRegistry::set_next_dirty(
                tail.op_arrow(),
                Tagged_142c::internal_new_T_674_418ab::<JSFinalizationRegistry>(finalization_registry),
                write_barrier_mode,
            );
            __Cr_function_fn_667c0::__Cr_call_T_T_T_const_7be6d(
                gc_notify_updated_slot,
                tail.base,
                HeapObject::RawField(
                    tail.op_arrow() as *const HeapObject,
                    offset_of!(JSFinalizationRegistry, next_dirty_) as i32,
                ),
                finalization_registry.base,
            );
        }
        Self::set_dirty_js_finalization_registries_list_tail(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(finalization_registry.base.base),
        );
        // dirty_js_finalization_registries_list_tail_ is rescanned by
        // ProcessWeakListRoots.
    }

    pub unsafe fn DequeueDirtyJSFinalizationRegistry(this: *mut Self) -> MaybeDirectHandle<JSFinalizationRegistry> {
        // Take a FinalizationRegistry from the head of the dirty list for fairness.
        if Self::HasDirtyJSFinalizationRegistries(this) {
            let head = DirectHandle::<JSFinalizationRegistry>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFinalizationRegistry>(
                    Self::dirty_js_finalization_registries_list(this),
                    SourceLocation::CurrentIfDebug(),
                ),
                Self::isolate(this),
            );
            Self::set_dirty_js_finalization_registries_list(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(
                    JSFinalizationRegistry::next_dirty(head.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .base
                        .base,
                ),
            );
            JSFinalizationRegistry::set_next_dirty(
                head.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_142c::internal_new_T_674_75701::<Undefined>(ReadOnlyRoots::new(this).undefined_value()),
                UPDATE_WRITE_BARRIER,
            );
            if head
                .internal_op_deref_const_6bcd5()
                .base
                .base
                .op_eq::<1>(Self::dirty_js_finalization_registries_list_tail(this).base)
            {
                Self::set_dirty_js_finalization_registries_list_tail(
                    this,
                    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new(this).undefined_value().base.base.base),
                );
            }
            return MaybeDirectHandle::<JSFinalizationRegistry>::new_T_259::<JSFinalizationRegistry>(head);
        }
        MaybeDirectHandle::<JSFinalizationRegistry>::new()
    }

    /// Called from Heap::NotifyContextDisposed to remove all
    /// FinalizationRegistries with {context} from the dirty list when the context
    /// e.g. navigates away or is detached. If the dirty list is empty afterwards,
    /// the cleanup task is aborted if needed.
    pub unsafe fn RemoveDirtyFinalizationRegistriesOnContext(
        this: *mut Self,
        context: internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>,
    ) {
        let isolate = Self::isolate(this);
        let mut prev = Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
        let mut current = Self::dirty_js_finalization_registries_list(this);
        while !IsUndefined(current) {
            let finalization_registry = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFinalizationRegistry>(
                current,
                SourceLocation::CurrentIfDebug(),
            );
            if JSFinalizationRegistry::native_context(finalization_registry.op_arrow())
                .base
                .base
                .op_eq::<1>(context.base.base)
            {
                if IsUndefined(prev) {
                    Self::set_dirty_js_finalization_registries_list(
                        this,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            JSFinalizationRegistry::next_dirty(finalization_registry.op_arrow()).base.base,
                        ),
                    );
                } else {
                    JSFinalizationRegistry::set_next_dirty(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFinalizationRegistry>(
                            prev,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                        JSFinalizationRegistry::next_dirty(finalization_registry.op_arrow()),
                        UPDATE_WRITE_BARRIER,
                    );
                }
                JSFinalizationRegistry::set_scheduled_for_cleanup(finalization_registry.op_arrow(), false);
                Tagged_Object::op_assign(
                    &raw mut current,
                    JSFinalizationRegistry::next_dirty(finalization_registry.op_arrow()).base.base,
                );
                JSFinalizationRegistry::set_next_dirty(
                    finalization_registry.op_arrow(),
                    Tagged_142c::internal_new_T_674_75701::<Undefined>(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
            } else {
                prev = current;
                Tagged_Object::op_assign(
                    &raw mut current,
                    JSFinalizationRegistry::next_dirty(finalization_registry.op_arrow()).base.base,
                );
            }
        }
        Self::set_dirty_js_finalization_registries_list_tail(this, prev);
    }

    pub unsafe fn KeepDuringJob(this: *mut Self, target: DirectHandle<HeapObject>) {
        let mut table: Handle<OrderedHashSet> = if IsUndefined_Tagged_HeapObject(Self::weak_refs_keep_during_job(this))
        {
            Factory::NewOrderedHashSet(Isolate::factory(Self::isolate(this)))
        } else {
            internal_handle_T_Isolate_ptr_72_3c72b::<OrderedHashSet>(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<OrderedHashSet>(
                    Self::weak_refs_keep_during_job(this),
                    SourceLocation::CurrentIfDebug(),
                ),
                Self::isolate(this),
            )
        };
        let maybe_table = OrderedHashSet::Add_Handle(
            Self::isolate(this),
            table,
            DirectHandle::<Object>::new_T_669::<HeapObject>(target),
        );
        if !maybe_table.internal_ToHandle_T_const_64_1503d(&raw mut table) {
            Self::FatalProcessOutOfMemory(this, c"Fatal JavaScript error: Too many distinct WeakRef objects created or dereferenced during single event loop turn.".as_ptr());
        }
        Self::set_weak_refs_keep_during_job(this, table.internal_op_deref_const_a21ff().base);
    }

    pub unsafe fn ClearKeptObjects(this: *mut Self) {
        Self::set_weak_refs_keep_during_job(
            this,
            ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).undefined_value().base.base,
        );
    }

    // ===========================================================================
    // Object statistics tracking. ===============================================
    // ===========================================================================

    /// Returns the number of buckets used by object statistics tracking during a
    /// major GC. Note that the following methods fail gracefully when the bounds
    /// are exceeded though.
    pub unsafe fn NumberOfTrackedHeapObjectTypes(this: *mut Self) -> usize { ObjectStats::OBJECT_STATS_COUNT as usize }

    /// Returns object statistics about count and size at the last major GC.
    /// Objects are being grouped into buckets that roughly resemble existing
    /// instance types.
    pub unsafe fn ObjectCountAtLastGC(this: *mut Self, index: usize) -> usize {
        if op_eq::<ObjectStats, __Cr_default_delete_b7b17<ObjectStats>>(
            (*this).live_object_stats_,
            std::ptr::null_mut::<rt::c_void>(),
        ) || index >= ObjectStats::OBJECT_STATS_COUNT as usize
        {
            return 0;
        }
        ObjectStats::object_count_last_gc((*this).live_object_stats_.op_arrow(), index)
    }

    pub unsafe fn ObjectSizeAtLastGC(this: *mut Self, index: usize) -> usize {
        if op_eq::<ObjectStats, __Cr_default_delete_b7b17<ObjectStats>>(
            (*this).live_object_stats_,
            std::ptr::null_mut::<rt::c_void>(),
        ) || index >= ObjectStats::OBJECT_STATS_COUNT as usize
        {
            return 0;
        }
        ObjectStats::object_size_last_gc((*this).live_object_stats_.op_arrow(), index)
    }

    /// Retrieves names of buckets used by object statistics tracking.
    pub unsafe fn GetObjectTypeName(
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
    pub unsafe fn NumberOfNativeContexts(this: *mut Self) -> usize {
        let mut result: i32 = 0;
        let mut context = Self::native_contexts_list(this);
        while !IsUndefined(context) {
            result = result.wrapping_add(1);
            let native_context = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Context>(
                context,
                SourceLocation::CurrentIfDebug(),
            );
            context = Context::next_context_link(native_context.op_arrow());
        }
        result as usize
    }

    pub unsafe fn FindAllNativeContexts(ret: *mut vector_Handle_NativeContext, this: *mut Self) {
        *ret = vector_Handle_NativeContext::new();
        let _result = rt::guard(ret);
        let mut context = Self::native_contexts_list(this);
        while !IsUndefined(context) {
            let native_context = internal_Cast_Tagged_Object_SourceLocation_520_19179::<NativeContext>(
                context,
                SourceLocation::CurrentIfDebug(),
            );
            vector_Handle_NativeContext::__Cr_push_back_T_780bf(
                ret,
                internal_handle_T_Isolate_ptr_72_3c72b::<NativeContext>(native_context, Self::isolate(this)),
            );
            context = Context::next_context_link(native_context.op_arrow() as *const Context);
        }
        core::mem::forget(_result);
    }

    pub unsafe fn FindAllRetainedMaps(ret: *mut vector_Tagged_WeakArrayList, this: *mut Self) {
        *ret = vector_Tagged_WeakArrayList::new();
        let _result = rt::guard(ret);
        let mut context = Self::native_contexts_list(this);
        while !IsUndefined(context) {
            let native_context = internal_Cast_Tagged_Object_SourceLocation_520_19179::<NativeContext>(
                context,
                SourceLocation::CurrentIfDebug(),
            );
            vector_Tagged_WeakArrayList::__Cr_push_back_T_780bf(
                ret,
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<WeakArrayList>(
                    Context::retained_maps(native_context.op_arrow() as *const Context),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            context = Context::next_context_link(native_context.op_arrow() as *const Context);
        }
        core::mem::forget(_result);
    }

    /// The total number of native contexts that were detached but were not
    /// garbage collected yet.
    pub unsafe fn NumberOfDetachedContexts(this: *mut Self) -> usize {
        // The detached_contexts() array has two entries per detached context.
        (*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(
            Self::detached_contexts(this).op_arrow(),
        )) / 2) as usize
    }

    /// Checks whether the given object is allowed to be migrated from its
    /// current space into the given destination space. Used for debugging.
    pub unsafe fn AllowedToBeMigrated(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        object: Tagged_HeapObject,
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
        if map.base.base.op_eq::<1>(ReadOnlyRoots::new(this).one_pointer_filler_map().base.base.base) {
            return false;
        }
        let type_ = Map::instance_type(map.op_arrow());
        let chunk = MutablePage::FromHeapObject(Self::isolate(this), object);
        let src = BasePage::owner_identity(chunk as *const BasePage);
        match src {
            NEW_SPACE => return dst == NEW_SPACE || dst == OLD_SPACE,
            OLD_SPACE => return dst == OLD_SPACE,
            CODE_SPACE => return dst == CODE_SPACE && type_ == instance_types::INSTRUCTION_STREAM_TYPE,
            SHARED_SPACE => return dst == SHARED_SPACE,
            TRUSTED_SPACE => return dst == TRUSTED_SPACE,
            SHARED_TRUSTED_SPACE => return dst == SHARED_TRUSTED_SPACE,
            LO_SPACE
            | CODE_LO_SPACE
            | NEW_LO_SPACE
            | SHARED_LO_SPACE
            | TRUSTED_LO_SPACE
            | SHARED_TRUSTED_LO_SPACE
            | RO_SPACE => return false,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn EmbedderAllocationCounter(this: *const Self) -> usize {
        crate::src::heap::cppgc_js::cpp_heap::CppHeap::allocated_size(
            crate::src::heap::cppgc_js::cpp_heap::CppHeap::From((*this).cpp_heap_),
        )
    }

    pub unsafe fn ExternalAllocationCounter(this: *const Self) -> usize {
        (*this)
            .external_allocation_counter_at_last_gc_
            .wrapping_add(Self::AllocatedExternalMemorySinceMarkCompact(this))
    }

    /// Create ObjectStats if live_object_stats_ or dead_object_stats_ are nullptr.
    pub unsafe fn CreateObjectStats(this: *mut Self) {
        if !TracingFlags::is_gc_stats_enabled() {
            return;
        }
        if !(*this).live_object_stats_.to_bool() {
            let p_1 = rt::operator_new(size_of::<ObjectStats>()) as *mut ObjectStats;
            ObjectStats::ctor(p_1, this);
            unique_ptr_ObjectStats::reset_ObjectStats_ptr(&raw mut (*this).live_object_stats_, p_1);
        }
        if !(*this).dead_object_stats_.to_bool() {
            let p_2 = rt::operator_new(size_of::<ObjectStats>()) as *mut ObjectStats;
            ObjectStats::ctor(p_2, this);
            unique_ptr_ObjectStats::reset_ObjectStats_ptr(&raw mut (*this).dead_object_stats_, p_2);
        }
    }

    /// Returns the map of a HeapObject. Can be used during garbage collection,
    /// i.e. it supports a forwarded map.
    pub unsafe fn GcSafeMapOfHeapObject(
        this: *mut Self,
        object: Tagged_HeapObject,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        let map_word = HeapObject::map_word_RelaxedLoadTag(object.op_arrow(), kRelaxedLoad);
        if map_word.IsForwardingAddress() {
            return HeapObject::map(map_word.ToForwardingAddress(object).op_arrow());
        }
        map_word.ToMap()
    }

    /// Casts a heap object to an InstructionStream, DCHECKs that the
    /// inner_pointer is within the object, and returns the attached Code object.
    pub unsafe fn GcSafeGetCodeFromInstructionStream(
        this: *mut Self,
        instruction_stream: Tagged_HeapObject,
        inner_pointer: usize,
    ) -> internal_Tagged_c3d49<GcSafeCode, Tagged_HeapObject> {
        let istream = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<InstructionStream>(instruction_stream);
        internal_UncheckedCast_T_244_43efd::<internal_Union_e13b5<Smi, Code>, GcSafeCode>(InstructionStream::raw_code(
            istream.op_arrow(),
            kAcquireLoad,
        ))
    }

    /// Returns true if {addr} is contained within {instruction_stream} and false
    /// otherwise. Mostly useful for debugging.
    pub unsafe fn GcSafeInstructionStreamContains(
        this: *mut Self,
        instruction_stream: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        addr: usize,
    ) -> bool {
        let map = Self::GcSafeMapOfHeapObject(this, instruction_stream.base);
        let builtin_lookup_result = OffHeapInstructionStream::TryLookupCode(Self::isolate(this), addr);
        if Builtins::IsBuiltinId_Builtin(builtin_lookup_result) {
            // Builtins don't have InstructionStream objects.
            return false;
        }
        let start = instruction_stream.base.address();
        let end = start
            .wrapping_add(HeapObject::SizeFromMap(instruction_stream.op_arrow() as *const HeapObject, map) as usize);
        start <= addr && addr < end
    }

    pub unsafe fn GcSafeTryFindInstructionStreamForInnerPointer(
        this: *mut Self,
        inner_pointer: usize,
    ) -> optional_Tagged_InstructionStream {
        let mut start = ThreadIsolation::StartOfJitAllocationAt(
            inner_pointer,
            thread_isolation_jit_allocation_type::kInstructionStream,
        );
        if start.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return optional_Tagged_InstructionStream::__Cr_new_T_389_124fd(
                internal_UncheckedCast_Tagged_HeapObject_244_eea31::<InstructionStream>(HeapObject::FromAddress(
                    *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut start),
                )),
            );
        }
        optional_Tagged_InstructionStream::__Cr_new_0c043()
    }

    pub unsafe fn GcSafeTryFindCodeForInnerPointer(
        this: *mut Self,
        inner_pointer: usize,
    ) -> optional_Tagged_GcSafeCode {
        let maybe_builtin = OffHeapInstructionStream::TryLookupCode(Self::isolate(this), inner_pointer);
        if Builtins::IsBuiltinId_Builtin(maybe_builtin) {
            return optional_Tagged_GcSafeCode::__Cr_new_T_389_124fd(internal_Cast_T_SourceLocation_520_d1ea1::<
                Code,
                GcSafeCode,
            >(
                Builtins::code(Isolate::builtins(Self::isolate(this)), maybe_builtin),
                SourceLocation::CurrentIfDebug(),
            ));
        }
        let mut maybe_istream = Self::GcSafeTryFindInstructionStreamForInnerPointer(this, inner_pointer);
        if !maybe_istream.__Cr_to_bool_const_b2e93() {
            return optional_Tagged_GcSafeCode::__Cr_new_0c043();
        }
        optional_Tagged_GcSafeCode::__Cr_new_T_389_124fd(Self::GcSafeGetCodeFromInstructionStream(
            this,
            (*optional_Tagged_InstructionStream::__Cr_op_deref_67575(&raw mut maybe_istream)).base,
            inner_pointer,
        ))
    }

    pub unsafe fn FindCodeForInnerPointer(
        this: *mut Self,
        inner_pointer: usize,
    ) -> internal_Tagged_c3d49<Code, Tagged_HeapObject> {
        internal_TrustedCast_T_SourceLocation_390_8b37f::<GcSafeCode, Code>(
            Self::GcSafeFindCodeForInnerPointer(this, inner_pointer),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// Use the GcSafe family of functions if called while GC is in progress.
    pub unsafe fn GcSafeFindCodeForInnerPointer(
        this: *mut Self,
        inner_pointer: usize,
    ) -> internal_Tagged_c3d49<GcSafeCode, Tagged_HeapObject> {
        let mut maybe_code = Self::GcSafeTryFindCodeForInnerPointer(this, inner_pointer);
        // Callers expect that the code object is found.
        rt::check!(
            maybe_code.base.base.base.base.base.__Cr_has_value_const_bef97(),
            V8_Fatal,
            c"maybe_code.has_value()"
        );
        internal_UncheckedCast_T_244_a746d::<GcSafeCode, GcSafeCode>(*optional_Tagged_GcSafeCode::__Cr_value_f7c19(
            &raw mut maybe_code,
        ))
    }

    /// Only intended for use from the `jco` gdb macro.
    pub unsafe fn TryFindCodeForInnerPointerForPrinting(this: *mut Self, inner_pointer: usize) -> optional_Tagged_Code {
        if Self::InSpaceSlow(this, inner_pointer, CODE_SPACE)
            || Self::InSpaceSlow(this, inner_pointer, CODE_LO_SPACE)
            || OffHeapInstructionStream::PcIsOffHeap(Self::isolate(this), inner_pointer)
        {
            let mut maybe_code = Self::GcSafeTryFindCodeForInnerPointer(this, inner_pointer);
            if maybe_code.base.base.base.base.base.__Cr_has_value_const_bef97() {
                return optional_Tagged_Code::__Cr_new_T_389_124fd(internal_TrustedCast_T_SourceLocation_390_8b37f::<
                    GcSafeCode,
                    Code,
                >(
                    *optional_Tagged_GcSafeCode::__Cr_value_f7c19(&raw mut maybe_code),
                    SourceLocation::CurrentIfDebug(),
                ));
            }
        }
        optional_Tagged_Code::__Cr_new_0c043()
    }

    pub unsafe fn IsStressingScavenge(this: *mut Self) -> bool {
        (*v8_flags.p()).stress_scavenge.to_u32() > 0 && !Self::new_space(this).is_null()
    }

    pub unsafe fn SetMarkingFlag(this: *mut Self, flag: IsolateMarkingFlag, value: bool) {
        IsolateData::set_marking_flag(Isolate::isolate_data(Self::isolate(this)), flag, value);
    }

    pub unsafe fn SetIsMarkingFlag(this: *mut Self, value: bool) {
        Self::SetMarkingFlag(this, isolate_marking_flag::kLocalMajorMarking, value);
    }

    // ===========================================================================
    // Remembered set API. =======================================================
    // ===========================================================================

    /// Used for query incremental marking status in generated code.
    pub unsafe fn IsMarkingFlagAddress(this: *mut Self) -> *mut u8 {
        &raw mut (*Isolate::isolate_data(Self::isolate(this))).is_marking_flag_ as *mut u8
    }

    pub unsafe fn SetIsMinorMarkingFlag(this: *mut Self, value: bool) {
        Self::SetMarkingFlag(this, isolate_marking_flag::kLocalMinorMarking, value);
    }

    pub unsafe fn SetIsSharedMarkingFlag(this: *mut Self, value: bool) {
        Self::SetMarkingFlag(this, isolate_marking_flag::kSharedMarking, value);
    }

    pub unsafe fn PromotedSinceLastGC(this: *mut Self) -> usize {
        HeapLimits::PromotedSinceLastGC(Self::limits(this), Self::OldGenerationSizeOfObjects(this))
    }
}

impl StrongRootAllocatorBase {
    pub unsafe fn ctor_LocalHeap_ptr(this: *mut Self, heap: *mut LocalHeap) {
        *this = Self::new(LocalHeap::heap(heap));
    }

    pub unsafe fn internal_ctor_Isolate_ptr_ddcb9(this: *mut Self, isolate: *mut Isolate) {
        *this = Self::new(Isolate::heap(isolate));
    }

    pub unsafe fn internal_ctor_Isolate_ptr_719e4(this: *mut Self, isolate: *mut crate::include::v8_isolate::Isolate) {
        Self::internal_ctor_Isolate_ptr_ddcb9(this, isolate as *mut Isolate);
    }

    pub unsafe fn ctor_LocalIsolate_ptr(this: *mut Self, isolate: *mut LocalIsolate) {
        Self::ctor_LocalHeap_ptr(this, LocalIsolate::heap(isolate));
    }

    /// Allocate/deallocate a range of n elements of type internal::Address.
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
        let block = Malloc(size_of::<*mut StrongRootsEntry>().wrapping_add(n.wrapping_mul(size_of::<usize>())));
        let header = block as *mut *mut StrongRootsEntry;
        let ret_ = (block as *mut i8).add(size_of::<*mut StrongRootsEntry>()) as *mut usize;
        rt::memset(ret_ as *mut rt::c_void, kNullAddress as i32, n.wrapping_mul(size_of::<usize>()));
        *header = Heap::RegisterStrongRoots(
            (*this).heap(),
            c"StrongRootAllocator".as_ptr(),
            FullObjectSlot::new_usize_ptr(ret_),
            FullObjectSlot::new_usize_ptr(ret_.add(n)),
        );
        ret_
    }

    pub unsafe fn deallocate_impl(this: *mut Self, p: *mut usize, n: usize) {
        // The allocate method returns a pointer to Address 1, so the deallocate
        // method has to offset that pointer back by sizeof(StrongRootsEntry*).
        let block =
            (p as *mut i8).offset((size_of::<*mut StrongRootsEntry>() as isize).wrapping_neg()) as *mut rt::c_void;
        let header = block as *mut *mut StrongRootsEntry;
        Heap::UnregisterStrongRoots((*this).heap(), *header);
        Free(block);
    }
}

impl Heap {
    // =============================================================================

    pub unsafe fn set_allocation_timeout(this: *mut Self, allocation_timeout: i32) {
        HeapAllocator::SetAllocationTimeout((*this).heap_allocator_, allocation_timeout);
    }

    pub unsafe fn ResetAllocationTimeouts(this: *mut Self) {
        HeapAllocator::SetAllocationGcInterval((*v8_flags.p()).gc_interval.to_i32());
        HeapAllocator::UpdateAllocationTimeout((*this).heap_allocator_);
        Self::set_dispatch_table_gc_interval(this, (*v8_flags.p()).dispatch_table_gc_interval.to_i32());
        (*this).dispatch_table_allocations_ = 0;
    }

    /// Used on Minor GCs to finish sweeping for Major GCs if the sweeper tasks
    /// have run out of work. Finishes sweeping using EnsureSweepingCompleted() -
    /// but this should be a no-op as all sweeping is already done.
    pub unsafe fn FinishSweepingIfOutOfWork(this: *mut Self, reason: CompleteSweepingReason) {
        if Sweeper::major_sweeping_in_progress(Self::sweeper(this))
            && Sweeper::UsingMajorSweeperTasks(Self::sweeper(this))
            && !Sweeper::AreMajorSweeperTasksRunning(Self::sweeper(this))
        {
            // At this point we know that all concurrent sweeping tasks have run
            // out of work and quit: all pages are swept. The main thread still needs
            // to complete sweeping though.
            Self::EnsureSweepingCompleted(this, heap_sweeping_forced_finalization_mode::kV8Only, reason);
            if !HeapLimits::using_initial_limit(Self::limits(this)) {
                // Ensure that we don't update limits when starting incremental marking.
                // Shrinking limits there could lead to finalizing incremental marking
                // prematurely.
                // Make sure we don't increase heap limits here.
                let mut bounds = HeapLimits::AtMostCurrentLimits(Self::limits(this));
                // But don't go below the soft limits for starting incremental marking.
                let new_space_capacity = Self::NewSpaceCapacity(this);
                HeapLimitBounds::AtLeast(
                    &raw mut bounds,
                    Self::OldGenerationConsumedBytes(this).wrapping_add(new_space_capacity),
                    Self::GlobalConsumedBytes(this).wrapping_add(new_space_capacity),
                );
                HeapLimits::UpdateAllocationLimits(
                    Self::limits(this),
                    Self::CurrentHeapGrowingMode(this),
                    &raw const bounds,
                    c"FinishSweepingIfOutOfWork".as_ptr(),
                );
            }
        }
        // Ensure that sweeping is also completed for the C++ managed heap if it's
        // out of work.
        crate::src::heap::cppgc_js::cpp_heap::CppHeap::FinishSweepingIfOutOfWork(
            crate::src::heap::cppgc_js::cpp_heap::CppHeap::From(Self::cpp_heap(this)),
        );
    }

    pub unsafe fn EnsureSweepingCompleted(
        this: *mut Self,
        mode: Heap_SweepingForcedFinalizationMode,
        reason: CompleteSweepingReason,
    ) {
        let _gc_tracer_scope14 = rt::scoped(GCTracer_Scope::new(
            Self::tracer(this),
            GCTracer_Scope::HEAP_ENSURE_SWEEPING_COMPLETED,
            thread_kind::kMain,
        ));
        Self::CompleteArrayBufferSweeping(this);
        Self::EnsureQuarantinedPagesSweepingCompleted(this);
        if Sweeper::sweeping_in_progress(Self::sweeper(this)) {
            let was_minor_sweeping_in_progress = Self::minor_sweeping_in_progress(this);
            let was_major_sweeping_in_progress = Self::major_sweeping_in_progress(this);
            Sweeper::EnsureMajorCompleted(Self::sweeper(this));
            if was_major_sweeping_in_progress {
                let this_1 = Self::old_space(this) as *mut PagedSpaceBase;
                PagedSpaceBase::RefillFreeList(this_1);
                PagedSpaceBase::RefillFreeList(Self::code_space(this) as *mut PagedSpaceBase);
                if !Self::shared_space(this).is_null() {
                    PagedSpaceBase::RefillFreeList(Self::shared_space(this) as *mut PagedSpaceBase);
                    PagedSpaceBase::RefillFreeList(Self::shared_trusted_space(this) as *mut PagedSpaceBase);
                }
                PagedSpaceBase::RefillFreeList(Self::trusted_space(this) as *mut PagedSpaceBase);
            } else if FlagValues::sticky_mark_bits.to_bool() {
                // With sticky markbits there is no separate young gen. Minor sweeping
                // will thus sweep pages in old space, so old space freelist should be
                // refilled.
                let this_2 = Self::old_space(this) as *mut PagedSpaceBase;
                PagedSpaceBase::RefillFreeList(this_2);
            }
            if !FlagValues::sticky_mark_bits.to_bool()
                && (*v8_flags.p()).minor_ms.to_bool()
                && Self::use_new_space(this)
                && was_minor_sweeping_in_progress
            {
                let _gc_tracer_scope15 = rt::scoped(GCTracer_Scope::new(
                    Self::tracer(this),
                    GCTracer_Scope::MINOR_MS_COMPLETE_SWEEPING,
                    thread_kind::kMain,
                ));
                PagedSpaceBase::RefillFreeList(
                    PagedNewSpace::paged_space(Self::paged_new_space(this)) as *mut PagedSpaceBase
                );
            }
            GCTracer::NotifyFullSweepingCompletedAndStopCycleIfFinished(Self::tracer(this));
        }
        if mode == heap_sweeping_forced_finalization_mode::kUnifiedHeap {
            // Ensure that sweeping is also completed for the C++ managed heap.
            crate::src::heap::cppgc_js::cpp_heap::CppHeap::FinishSweepingIfRunning(
                crate::src::heap::cppgc_js::cpp_heap::CppHeap::From(Self::cpp_heap(this)),
            );
        }
    }

    pub unsafe fn EnsureQuarantinedPagesSweepingCompleted(this: *mut Self) {
        if (*v8_flags.p()).minor_ms.to_bool() {
            return;
        }
        ScavengerCollector::CompleteSweepingQuarantinedPagesIfNeeded((*this).scavenger_collector_.op_arrow());
    }

    pub unsafe fn EnsureYoungSweepingCompleted(this: *mut Self) {
        Self::CompleteArrayBufferSweeping(this);
        Self::EnsureQuarantinedPagesSweepingCompleted(this);
        if !Sweeper::minor_sweeping_in_progress(Self::sweeper(this)) {
            return;
        }
        let _gc_tracer_scope16 = rt::scoped(GCTracer_Scope::new(
            Self::tracer(this),
            GCTracer_Scope::MINOR_MS_COMPLETE_SWEEPING,
            thread_kind::kMain,
        ));
        Sweeper::EnsureMinorCompleted(Self::sweeper(this));
        PagedSpaceBase::RefillFreeList(PagedNewSpace::paged_space(Self::paged_new_space(this)) as *mut PagedSpaceBase);
        GCTracer::NotifyYoungSweepingCompletedAndStopCycleIfFinished(Self::tracer(this));
    }

    pub unsafe fn NotifyLoadingStarted(this: *mut Self) {
        Heap_GCHintState::NotifyStarted(&raw mut (*this).loading_state_, this);
    }

    pub unsafe fn NotifyLoadingEnded(this: *mut Self, context: LeaveHeapState) {
        Heap_GCHintState::NotifyEnded(&raw mut (*this).loading_state_, this);
        if context == leave_heap_state::kNotify {
            let job = IncrementalMarking::incremental_marking_job(Self::incremental_marking(this));
            if !job.is_null() {
                // The task will start incremental marking (if needed not already started)
                // and advance marking if incremental marking is active.
                IncrementalMarkingJob::ScheduleTask(job);
            }
        } else {
            // Nothing to do here because we only trigger this from a GC.
        }
    }

    pub unsafe fn NotifyInputHandlingStarted(this: *mut Self) {
        if Self::IsInputHandling(this) {
            return;
        }
        Heap_GCHintState::NotifyStarted(&raw mut (*this).input_handling_state_, this);
    }

    pub unsafe fn NotifyInputHandlingEnded(this: *mut Self, context: LeaveHeapState) {
        if !Self::IsInputHandlingInitialized(this) {
            return;
        }
        Heap_GCHintState::NotifyEnded(&raw mut (*this).input_handling_state_, this);
        // TODO(crbug.com/444705203): Merge this function with |NotifyLoadingEnded|
        // once the feature flag is removed.
        if !(*v8_flags.p()).optimize_for_input_handling.to_bool() {
            return;
        }
        if context == leave_heap_state::kNotify {
            let job = IncrementalMarking::incremental_marking_job(Self::incremental_marking(this));
            if !job.is_null() {
                // The task will start incremental marking (if needed not already
                // started) and advance marking if incremental marking is active.
                IncrementalMarkingJob::ScheduleTask(job);
            }
        } else {
            // Nothing to do here because we only trigger this from a GC.
        }
    }
}

impl Heap_GCHintState {
    pub unsafe fn ctor(
        this: *mut Self,
        max_time_ms: f64,
        track_name: *const i8,
        track_tag: *const i8,
        parent_track: *const NamedTrack,
    ) {
        (*this).start_time_ms_ = __Cr_atomic_93441::<f64>::new(Self::kInactive);
        (*this).max_time_ms_ = max_time_ms;
        (*this).track_ = make_unique_T_712::<NamedTrack>(NamedTrack::new::<StaticString>(
            StaticString::new_const_i8_ptr(track_name),
            0,
            Track { _empty: 0 },
        ));
        (*this).tag_ = track_tag;
    }

    pub unsafe fn dtor(this: *mut Self) { unique_ptr_NamedTrack::__Cr_dtor_e449d(&raw mut (*this).track_); }

    pub unsafe fn NotifyStarted(this: *mut Self, heap: *mut Heap) {
        Self::IsInitialized(this);
        let now_ms = Heap::MonotonicallyIncreasingTimeInMs(heap);
        __atomic_base_f64_0::store(&raw mut (*this).start_time_ms_.base, now_ms, memory_order_relaxed);
    }

    pub unsafe fn NotifyEnded(this: *mut Self, heap: *mut Heap) {
        __atomic_base_f64_0::store(&raw mut (*this).start_time_ms_.base, Self::kInactive, memory_order_relaxed);
    }
}

impl Heap {
    pub unsafe fn NextScriptId(this: *mut Self) -> i32 {
        let last_script_id_slot =
            FullObjectSlot::new_usize_ptr(RootsTable::op_index(Self::roots_table(this), root_index::kLastScriptId));
        let mut last_id = Cast_Smi_Object_Tagged(last_script_id_slot.Relaxed_Load(), SourceLocation::CurrentIfDebug());
        let mut new_id = Tagged_Smi::new();
        let mut last_id_before_cas = Tagged_Smi::new();
        loop {
            if last_id.value() == Smi::kMaxValue {
                new_id = Smi::FromInt(1);
            } else {
                new_id = Smi::FromInt(last_id.value().wrapping_add(1));
            }
            // CAS returns the old value on success, and the current value in the slot
            // on failure. Therefore, we want to break if the returned value matches the
            // old value (last_id), and keep looping (with the new last_id value) if it
            // doesn't.
            last_id_before_cas = last_id;
            last_id = Cast_Smi_Object_Tagged(
                last_script_id_slot.Relaxed_CompareAndSwap(
                    Tagged_Object::new_TaggedImpl_1_usize(last_id.base),
                    Tagged_Object::new_TaggedImpl_1_usize(new_id.base),
                ),
                SourceLocation::CurrentIfDebug(),
            );
            if !last_id.base.op_ne::<1>(last_id_before_cas.base) {
                break;
            }
        }
        new_id.value()
    }

    pub unsafe fn NextDebuggingId(this: *mut Self) -> i32 {
        let mut last_id = Self::last_debugging_id(this).value();
        if last_id as u32 == BitField_i32_4_20::base_kMax_753e4 {
            last_id = DebugInfo::kNoDebuggingId;
        }
        last_id = last_id.wrapping_add(1);
        Self::set_last_debugging_id(this, Smi::FromInt(last_id));
        last_id
    }

    pub unsafe fn NextStackTraceId(this: *mut Self) -> i32 {
        let mut last_id = Self::last_stack_trace_id(this).value();
        if last_id == Smi::kMaxValue {
            last_id = 0;
        }
        last_id = last_id.wrapping_add(1);
        Self::set_last_stack_trace_id(this, Smi::FromInt(last_id));
        last_id
    }

    pub unsafe fn GetTotalAllocatedBytes(this: *mut Self) -> usize {
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).total_allocated_bytes_.base.base,
            memory_order_relaxed,
        )
    }
}

impl EmbedderStackStateScope {
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        origin: EmbedderStackStateOrigin,
        stack_state: EmbedderStackState,
    ) {
        (*this).heap_ = heap;
        (*this).old_stack_state_ = (*(*this).heap_).embedder_stack_state_;
        (*this).old_origin_ = (*heap).embedder_stack_state_origin_;
        // Explicit scopes take precedence over implicit scopes.
        if origin == embedder_stack_state_origin::kExplicitInvocation
            || op_ne(
                &raw const (*(*this).heap_).embedder_stack_state_origin_,
                &embedder_stack_state_origin::kExplicitInvocation,
            )
        {
            (*(*this).heap_).embedder_stack_state_ = stack_state;
            (*(*this).heap_).embedder_stack_state_origin_ = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(origin);
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*(*this).heap_).embedder_stack_state_ = (*this).old_stack_state_;
        (*(*this).heap_).embedder_stack_state_origin_ = (*this).old_origin_;
    }
}

impl CppClassNamesAsHeapObjectNameScope {
    pub unsafe fn ctor(this: *mut Self, heap: *mut CppHeap) {
        (*this).scope_ = make_unique_ClassNameAsHeapObjectNameScope_0(
            crate::src::heap::cppgc_js::cpp_heap::CppHeap::From(heap) as *mut HeapBase,
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_ClassNameAsHeapObjectNameScope::__Cr_dtor_5e09b(&raw mut (*this).scope_);
    }
}

impl CodePageMemoryModificationScopeForDebugging {
    /// When we zap newly allocated MemoryChunks, the chunk is not initialized yet
    /// and we can't use the regular CodePageMemoryModificationScope since it will
    /// access the page header. Hence, use the VirtualMemory for tracking instead.
    pub unsafe fn ctor_Heap_ptr(
        this: *mut Self,
        heap: *mut Heap,
        reservation: *mut VirtualMemory,
        region: AddressRegion,
    ) {
        _ = RwxMemoryWriteScope::new(c"Write access for zapping.".as_ptr());
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ctor(this: *mut Self, chunk: *mut BasePage) {
        _ = RwxMemoryWriteScope::new(c"Write access for zapping.".as_ptr());
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn dtor(this: *mut Self) { RwxMemoryWriteScope::dtor(&raw mut (*this).rwx_write_scope_); }
}

impl ConservativePinningScope {
    /// `frame_address` is used an initial fast frame address. If it doesn't cover
    /// this scope, it will be ignored and replaced with a frame address that does
    /// include this scope.
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        (*this).heap_ = heap;
        // `frame_address` should be higher than `this`, but we observed that this
        // may not hold in some cases (e.g. due to missing inlining or unexpected
        // frame layouts). In such cases, we scan the stack either from the last
        // c_entry_fp or the whole stack.
        let c_entry_fp = *Isolate::c_entry_fp_address(Heap::isolate((*this).heap_));
        let frame_address: *const rt::c_void = if c_entry_fp == kNullAddress {
            Stack::stack_start(Heap::stack((*this).heap_))
        } else {
            c_entry_fp as *const rt::c_void
        };
        // The stack segment covered by this scope should include the scope itself.
        (*(*this).heap_).selective_stack_scan_start_address_ =
            __Cr_optional_15d95::<*const rt::c_void>::__Cr_new_T_389_124fd(frame_address);
    }

    pub unsafe fn dtor(this: *mut Self) {
        __Cr___optional_destruct_base_48189::<*const rt::c_void>::reset(
            &raw mut (*(*this).heap_).selective_stack_scan_start_address_.base.base.base.base.base.base,
        );
    }
}

impl Heap {
    pub unsafe fn IsPendingAllocationSlow(this: *mut Self, object: Tagged_HeapObject, chunk: *mut MemoryChunk) -> bool {
        let base_space = BasePage::owner(MemoryChunk::Metadata_Isolate_ptr(chunk, Self::isolate(this)));
        let addr = object.address();
        match BaseSpace::identity(base_space) {
            NEW_SPACE | NEW_LO_SPACE => {
                return YoungPendingAllocations::ContainsSynchronized(
                    (*this).young_pending_allocations_.op_arrow(),
                    addr,
                );
            }
            OLD_SPACE => {
                return MainAllocator::IsPendingAllocation(
                    HeapAllocator::old_space_allocator(Self::allocator(this)),
                    addr,
                );
            }
            CODE_SPACE => {
                return MainAllocator::IsPendingAllocation(
                    HeapAllocator::code_space_allocator(Self::allocator(this)),
                    addr,
                );
            }
            TRUSTED_SPACE => {
                return MainAllocator::IsPendingAllocation(
                    HeapAllocator::trusted_space_allocator(Self::allocator(this)),
                    addr,
                );
            }
            LO_SPACE | CODE_LO_SPACE | TRUSTED_LO_SPACE => {
                return addr == HeapAllocator::pending_large_object(Self::allocator(this));
            }
            SHARED_SPACE | SHARED_LO_SPACE | SHARED_TRUSTED_SPACE | SHARED_TRUSTED_LO_SPACE => {
                // TODO(v8:13267): Ensure that all shared space objects have a memory
                // barrier after initialization.
                return false;
            }
            RO_SPACE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub type SlotClearingMode = i32;
pub mod slot_clearing_mode {
    pub const kCheckSweeping: i32 = 0;
    pub const kUnconditional: i32 = 1;
}

pub type SkipRoot = i32;
pub mod skip_root {
    pub const kExternalStringTable: i32 = 0;
    pub const kGlobalHandles: i32 = 1;
    pub const kTracedHandles: i32 = 2;
    pub const kOldGeneration: i32 = 3;
    pub const kStack: i32 = 4;
    pub const kMainThreadHandles: i32 = 5;
    pub const kUnserializable: i32 = 6;
    pub const kWeak: i32 = 7;
    pub const kConservativeStack: i32 = 8;
    pub const kReadOnlyBuiltins: i32 = 9;
}

pub type EmbedderStackStateOrigin = i32;
pub mod embedder_stack_state_origin {
    pub const kImplicitThroughTask: i32 = 0;
    pub const kExplicitInvocation: i32 = 1;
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

pub type LeaveHeapState = i32;
pub mod leave_heap_state {
    pub const kNotify: i32 = 0;
    pub const kReachedTimeout: i32 = 1;
}

pub type GCFlag = u8;
pub mod gc_flag {
    pub const kNoFlags: u8 = 0;
    pub const kReduceMemoryFootprint: u8 = 1 << 0;
    /// GCs that are forced, either through testing configurations (requiring
    /// --expose-gc) or through DevTools (using LowMemoryNotification).
    pub const kForced: u8 = 1 << 1;
    pub const kLastResort: u8 = 1 << 2;
}

/// Temporarily enables CSS to conservatively scan the stack starting from the
/// current frame. This scope should not yet be used in production!
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativePinningScope {
    pub heap_: *mut Heap,
}

impl rt::Destroy for ConservativePinningScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConservativePinningScope) { ConservativePinningScope::dtor(this) }
}

#[inline]
pub unsafe fn op_not(val: GCFlag) -> Flags<u8, u8> { Flags::<u8, u8>::base_new_T_a7beb(val).base_op_not_const_9256f() }

pub type CompleteSweepingReason = i32;
pub mod complete_sweeping_reason {
    pub const kCollectCodeStatistics: i32 = 0;
    pub const kHeapObjectIterator: i32 = 1;
    pub const kStartMinorMarking: i32 = 2;
    pub const kStartMajorMarking: i32 = 3;
    pub const kMinorGC: i32 = 4;
    pub const kMajorGC: i32 = 5;
    pub const kHeapSnapshot: i32 = 6;
    pub const kTearDown: i32 = 7;
    pub const kFreeze: i32 = 8;
    pub const kTesting: i32 = 9;
    pub const kReadOnly: i32 = 10;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap {
    /// The amount of external memory registered through the API.
    pub external_memory_total_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// This can be calculated directly from a pointer to the heap; however, it is
    /// more expedient to get at the isolate directly from within Heap methods.
    pub isolate_: *mut Isolate,
    pub heap_allocator_: *mut HeapAllocator,
    /// These limits are initialized in Heap::ConfigureHeap based on the resource
    /// constraints and flags.
    pub code_range_size_: usize,
    pub max_semi_space_size_: usize,
    pub min_semi_space_size_: usize,
    pub initial_semispace_size_: usize,
    pub initial_max_old_generation_size_threshold_: usize,
    /// True if initial heap size was provided by the embedder.
    pub initial_size_overwritten_: bool,
    /// True if the old space size was preconfigured. This is different from
    /// initial_size_overwritten_ because it is not also minimum and because of
    /// different behavior in NotifyContextDisposed().
    pub preconfigured_old_generation_size_: bool,
    /// See HasHighYoungGenerationSurvivalRate().
    pub high_young_generation_survival_rate_: bool,
    pub old_generation_capacity_after_bootstrap_: usize,
    /// For keeping track of how much data has survived
    /// scavenge since last new space expansion.
    pub survived_since_last_expansion_: usize,
    /// This is not the depth of nested AlwaysAllocateScope's but rather a single
    /// count, as scopes can be acquired from multiple tasks (read: threads).
    pub always_allocate_scope_count_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// Stores the memory pressure level that set by MemoryPressureNotification
    /// and reset by a mark-compact garbage collection.
    pub memory_pressure_level_: __Cr_atomic_d82f7<i32, __atomic_base_i32_0>,
    pub near_heap_limit_callbacks_: __Cr_vector_pair_fn_void_ptr_f3cfc,
    /// For keeping track of context disposals.
    pub contexts_disposed_: i32,
    /// Spaces owned by this heap through space_.
    pub new_space_: *mut NewSpace,
    pub old_space_: *mut OldSpace,
    pub code_space_: *mut CodeSpace,
    pub shared_space_: *mut SharedSpace,
    pub lo_space_: *mut OldLargeObjectSpace,
    pub code_lo_space_: *mut CodeLargeObjectSpace,
    pub new_lo_space_: *mut NewLargeObjectSpace,
    pub shared_lo_space_: *mut SharedLargeObjectSpace,
    pub read_only_space_: *mut ReadOnlySpace,
    pub trusted_space_: *mut TrustedSpace,
    pub shared_trusted_space_: *mut SharedTrustedSpace,
    pub trusted_lo_space_: *mut TrustedLargeObjectSpace,
    pub shared_trusted_lo_space_: *mut SharedTrustedLargeObjectSpace,
    /// Either pointer to owned shared spaces or pointer to unowned shared spaces
    /// in another isolate.
    pub shared_allocation_space_: *mut PagedSpace,
    pub shared_lo_allocation_space_: *mut OldLargeObjectSpace,
    pub shared_trusted_allocation_space_: *mut SharedTrustedSpace,
    pub shared_trusted_lo_allocation_space_: *mut SharedTrustedLargeObjectSpace,
    /// Map from the space id to the space.
    pub space_: [unique_ptr_Space; (LAST_SPACE as i32 + 1) as usize],
    /// The spaces in the ExternalPointerTable containing entries owned by objects
    /// in this heap.
    pub young_external_pointer_space_: ExternalPointerTable_Space,
    pub old_external_pointer_space_: ExternalPointerTable_Space,
    /// Likewise but for slots in host objects in ReadOnlySpace.
    pub read_only_external_pointer_space_: ExternalPointerTable_Space,
    /// Space in the ExternalPointerTable containing entries owned by objects in
    /// this heap. The entries exclusively point to CppHeap objects.
    pub cpp_heap_pointer_space_: CppHeapPointerTable_Space,
    /// Likewise, but for the trusted pointer table.
    pub trusted_pointer_space_: ExternalEntityTable_Space<TrustedPointerTableEntry, 67108864>,
    pub read_only_trusted_pointer_space_: ExternalEntityTable_Space<TrustedPointerTableEntry, 67108864>,
    /// The spaces in the JSDispatchTable containing entries owned by objects
    /// in this heap
    pub js_dispatch_table_space_: ExternalEntityTable_Space<JSDispatchEntry, 536870912>,
    pub read_only_js_dispatch_table_space_: ExternalEntityTable_Space<JSDispatchEntry, 536870912>,
    pub main_thread_local_heap_: *mut LocalHeap,
    pub gc_state_: __Cr_atomic_d82f7<u32, __atomic_base_ForceState_0>,
    /// Starts marking when stress_marking_percentage_% of the marking start limit
    /// is reached.
    pub stress_marking_percentage_: i32,
    /// Observer that can cause early scavenge start.
    pub stress_scavenge_observer_: *mut StressScavengeObserver,
    /// The maximum percent of the marking limit reached without causing marking.
    /// This is tracked when specifying --fuzzer-gc-analysis.
    pub max_marking_limit_reached_: __Cr_atomic_93441<f64>,
    /// How many mark-sweep collections happened.
    pub ms_count_: u32,
    /// How many gc happened.
    pub gc_count_: StrongAlias<GCEpochTag, u32>,
    /// The number of Mark-Compact garbage collections that are considered as
    /// ineffective. See IsIneffectiveMarkCompact() predicate.
    pub consecutive_ineffective_mark_compacts_: atomic_i32,
    pub mmap_region_base_: usize,
    /// For post mortem debugging.
    pub remembered_unmapped_pages_index_: i32,
    pub remembered_unmapped_pages_: [usize; Heap::kRememberedUnmappedPages as usize],
    /// Weak list heads, threaded through the objects.
    /// List heads are initialized lazily and contain the undefined_value at start.
    /// {native_contexts_list_} is an Address instead of an Object to allow the use
    /// of atomic accessors.
    pub native_contexts_list_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub dirty_js_finalization_registries_list_: Tagged_Object,
    /// Weak list tails.
    pub dirty_js_finalization_registries_list_tail_: Tagged_Object,
    pub gc_prologue_callbacks_: GCCallbacks,
    pub gc_epilogue_callbacks_: GCCallbacks,
    /// Global list of GCRootsProvider objects. This should only be used for
    /// objects, which aren't strictly tied to a single thread/LocalHeap.
    pub global_gc_roots_providers_mutex_: Mutex,
    pub global_gc_roots_providers_: SmallVector_GCRootsProvider_ptr_4,
    pub external_memory_callback_: Option<unsafe fn() -> usize>,
    pub deferred_counters_: SmallVector_u32_8,
    pub promoted_objects_size_: usize,
    pub promotion_ratio_: f64,
    pub promotion_rate_: f64,
    pub new_space_surviving_object_size_: usize,
    pub previous_new_space_surviving_object_size_: usize,
    pub new_space_surviving_rate_: f64,
    pub nodes_died_in_new_space_: i32,
    pub nodes_copied_in_new_space_: i32,
    pub nodes_promoted_: i32,
    /// Total time spent in GC.
    pub total_gc_time_ms_: TimeDelta,
    /// Last time a garbage collection happened.
    pub last_gc_time_: f64,
    pub tracer_: unique_ptr_GCTracer,
    pub sweeper_: unique_ptr_Sweeper,
    pub mark_compact_collector_: unique_ptr_MarkCompactCollector,
    pub minor_mark_sweep_collector_: unique_ptr_MinorMarkSweepCollector,
    pub scavenger_collector_: unique_ptr_ScavengerCollector,
    pub array_buffer_sweeper_: unique_ptr_ArrayBufferSweeper,
    pub memory_allocator_: unique_ptr_MemoryAllocator,
    pub limits_: unique_ptr_HeapLimits,
    pub incremental_marking_: unique_ptr_IncrementalMarking,
    pub concurrent_marking_: unique_ptr_ConcurrentMarking,
    pub memory_measurement_: unique_ptr_MemoryMeasurement,
    pub memory_reducer_: unique_ptr_MemoryReducerBase,
    pub live_object_stats_: unique_ptr_ObjectStats,
    pub dead_object_stats_: unique_ptr_ObjectStats,
    pub minor_gc_job_: unique_ptr_MinorGCJob,
    pub stress_concurrent_allocation_observer_: unique_ptr_AllocationObserver,
    pub allocation_tracker_for_debugging_: unique_ptr_AllocationTrackerForDebugging,
    pub ephemeron_remembered_set_: unique_ptr_EphemeronRememberedSet,
    pub heap_profiler_: unique_ptr_HeapProfiler,
    pub task_runner_: shared_ptr<TaskRunner, *mut TaskRunner>,
    pub young_pending_allocations_: unique_ptr_YoungPendingAllocations,
    // This object controls virtual space reserved for code on the V8 heap. This
    // is only valid for 64-bit architectures where kPlatformRequiresCodeRange.
    //
    // Owned by the isolate group when V8_COMPRESS_POINTERS, otherwise owned by
    // the heap.
    pub code_range_: *mut CodeRange,
    /// V8 configuration where V8 owns the heap which is either created or passed
    /// in during Isolate initialization.
    pub owning_cpp_heap_: __Cr_unique_ptr_CppHeap_84e1f,
    /// Deprecated API where the heap is owned by the embedder. This field is
    /// always set, independent of which CppHeap configuration (owned, unowned) is
    /// used. As soon as Isolate::AttachCppHeap() is removed, this field should
    /// also be removed and we should exclusively rely on the owning version.
    pub cpp_heap_: *mut CppHeap,
    /// Owned by the embedder.
    pub embedder_roots_handler_: *mut EmbedderRootsHandler,
    pub embedder_stack_state_: EmbedderStackState,
    pub embedder_stack_state_origin_: __Cr_optional_15d95<i32>,
    pub stack_start_marker_: *const rt::c_void,
    pub strong_roots_head_: *mut StrongRootsEntry,
    pub strong_roots_mutex_: Mutex,
    pub heap_expansion_mutex_: Mutex,
    pub need_to_remove_stress_concurrent_allocation_observer_: bool,
    /// This counter is increased before each GC and never reset.
    /// To account for the bytes allocated since the last GC, use the
    /// NewSpaceAllocationCounter() function.
    pub new_space_allocation_counter_: usize,
    /// This counter is increased before each GC and never reset. To
    /// account for the bytes allocated since the last GC, use the
    /// OldGenerationAllocationCounter() function.
    pub old_generation_allocation_counter_at_last_gc_: usize,
    /// This counter is increased before each GC and never reset. To account for
    /// the bytes allocated since the last GC, use the ExternalAllocationCounter()
    /// function.
    pub external_allocation_counter_at_last_gc_: usize,
    pub trace_ring_buffer_: [i8; Heap::kTraceRingBufferSize as usize],
    /// If it's not full then the data is from 0 to ring_buffer_end_.  If it's
    /// full then the data is from ring_buffer_end_ to the end of the buffer and
    /// from 0 to ring_buffer_end_.
    pub ring_buffer_full_: bool,
    pub ring_buffer_end_: usize,
    /// Flag is set when the heap has been configured.  The heap can be repeatedly
    /// configured through the API until it is set up.
    pub configured_: bool,
    /// Currently set GC flags that are respected by all GC components.
    pub current_gc_flags_: Flags<u8, u8>,
    /// Currently set GC callback flags that are used to pass information between
    /// the embedder and V8's GC.
    pub current_gc_callback_flags_: GCCallbackFlags,
    pub safepoint_: unique_ptr_IsolateSafepoint,
    pub is_current_gc_forced_: bool,
    pub is_current_gc_for_heap_profiler_: bool,
    pub current_or_last_garbage_collector_: GarbageCollector,
    pub external_string_table_: Heap_ExternalStringTable,
    pub allocation_type_for_in_place_internalizable_strings_: AllocationType,
    pub collection_barrier_: unique_ptr_CollectionBarrier,
    pub ignore_local_gc_requests_depth_: i32,
    pub gc_callbacks_depth_: i32,
    pub deserialization_complete_: bool,
    pub inline_allocation_enabled_: bool,
    pub pause_allocation_observers_depth_: i32,
    /// Used for testing purposes.
    pub force_oom_: bool,
    pub force_gc_on_next_allocation_: bool,
    pub delay_sweeper_tasks_for_testing_: bool,
    pub dispatch_table_allocations_: i32,
    pub dispatch_table_gc_interval_: i32,
    pub allocation_trackers_: vector_HeapObjectAllocationTracker_ptr,
    pub is_finalization_registry_cleanup_task_posted_: bool,
    pub marking_state_: MarkingState,
    pub non_atomic_marking_state_: NonAtomicMarkingState,
    /// This field is used only when not running with MinorMS.
    pub resize_new_space_mode_: Heap_ResizeNewSpaceMode,
    pub mb_: unique_ptr_MemoryBalancer,
    pub tracing_track_: unique_ptr_NamedTrack,
    pub loading_state_: Heap_GCHintState,
    pub input_handling_state_: Heap_GCHintState,
    /// On-stack address used for selective consevative stack scanning. No value
    /// means that selective conservative stack scanning is not enabled.
    pub selective_stack_scan_start_address_: __Cr_optional_15d95<*const rt::c_void>,
    /// The amount of physical memory on the device passed in by the embedder. If
    /// no value was provided this will be 0.
    pub physical_memory_: usize,
    pub total_allocated_bytes_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub gc_tracing_category_enabled_: *const u8,
    pub gc_extra_tracing_category_enabled_: *const u8,
    pub notify_context_disposed_counter_: usize,
}

pub type Heap_HeapState = u32;
impl Heap {
    pub const NOT_IN_GC: Heap_HeapState = 0;
    pub const SCAVENGE: Heap_HeapState = 1;
    pub const MARK_COMPACT: Heap_HeapState = 2;
    pub const MINOR_MARK_SWEEP: Heap_HeapState = 3;
    pub const TEAR_DOWN: Heap_HeapState = 4;

    #[inline]
    pub unsafe fn increment_dispatch_table_allocations(this: *mut Self) -> i32 {
        (*this).dispatch_table_allocations_ = (*this).dispatch_table_allocations_.wrapping_add(1);
        (*this).dispatch_table_allocations_
    }

    #[inline]
    pub unsafe fn dispatch_table_gc_interval(this: *const Self) -> i32 { (*this).dispatch_table_gc_interval_ }

    #[inline]
    pub unsafe fn set_dispatch_table_gc_interval(this: *mut Self, interval: i32) {
        (*this).dispatch_table_gc_interval_ = interval;
    }
}

/// Emits GC events for DevTools timeline.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_DevToolsTraceEventScope {
    pub heap_: *mut Heap,
    pub event_name_: *const i8,
}

impl rt::Destroy for Heap_DevToolsTraceEventScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Heap_DevToolsTraceEventScope) { Heap_DevToolsTraceEventScope::dtor(this) }
}

impl Heap {
    /// These constants control heap configuration based on the physical memory.
    pub const kPhysicalMemoryToOldGenerationRatio: usize = 4;

    pub const kNewLargeObjectSpaceToSemiSpaceRatio: usize = 1;

    pub const kDefaultMinHeapSize: usize = (256 * MB as u32) as usize;

    pub const kDefaultMaxHeapSize: usize = 4 * GB as usize;

    // Limit on the max old generation size imposed by the underlying allocator.

    pub const kAllocatorLimitOnMaxOldGenerationSize: usize = kPtrComprCageReservationSize;
}

pub static Heap_kAllocatorLimitOnMaxOldGenerationSize_: rt::Const<usize> =
    rt::Const::new(Heap::kAllocatorLimitOnMaxOldGenerationSize);

impl Heap {
    pub const kTraceRingBufferSize: i32 = 512;

    /// The minimum size of a HeapObject on the heap.
    pub const kMinObjectSizeInTaggedWords: i32 = 2;

    #[inline]
    pub unsafe fn TryGetAllocationSpaceFromIndex(index: usize) -> __Cr_optional_15d95<u32> {
        if index > LAST_SPACE as usize {
            return __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt);
        }
        __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(index as AllocationSpace)
    }

    #[inline]
    pub unsafe fn IsYoungGenerationCollector(collector: GarbageCollector) -> bool {
        collector == garbage_collector::SCAVENGER || collector == garbage_collector::MINOR_MARK_SWEEPER
    }

    #[inline]
    pub unsafe fn YoungGenerationCollector() -> GarbageCollector {
        if (*v8_flags.p()).minor_ms.to_bool() {
            garbage_collector::MINOR_MARK_SWEEPER
        } else {
            garbage_collector::SCAVENGER
        }
    }

    #[inline]
    pub unsafe fn tracing_track(this: *const Self) -> *const NamedTrack { (*this).tracing_track_.op_deref() }

    #[inline]
    pub unsafe fn is_gc_tracing_category_enabled(this: *const Self) -> bool {
        *(*this).gc_tracing_category_enabled_ != 0
    }

    #[inline]
    pub unsafe fn is_gc_extra_tracing_category_enabled(this: *const Self) -> bool {
        *(*this).gc_extra_tracing_category_enabled_ != 0
    }
}

pub type Heap_StackScanMode = i32;
pub mod heap_stack_scan_mode {
    pub const kNone: i32 = 0;
    pub const kFull: i32 = 1;
    pub const kSelective: i32 = 2;
}

impl Heap {
    #[inline]
    pub unsafe fn ConservativeStackScanningModeForMinorGC(this: *const Self) -> Heap_StackScanMode {
        if (*v8_flags.p()).scavenger_conservative_object_pinning.to_bool() {
            return heap_stack_scan_mode::kFull;
        }
        if (*this).selective_stack_scan_start_address_.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return heap_stack_scan_mode::kSelective;
        }
        heap_stack_scan_mode::kNone
    }

    #[inline]
    pub unsafe fn ConservativeStackScanningModeForMajorGC(this: *const Self) -> Heap_StackScanMode {
        if (*v8_flags.p()).conservative_stack_scanning.to_bool() {
            return heap_stack_scan_mode::kFull;
        }
        if (*this).selective_stack_scan_start_address_.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return heap_stack_scan_mode::kSelective;
        }
        heap_stack_scan_mode::kNone
    }

    #[inline]
    pub unsafe fn ShouldUsePrecisePinningForMinorGC(this: *const Self) -> bool {
        (*v8_flags.p()).scavenger_precise_object_pinning.to_bool()
    }

    #[inline]
    pub unsafe fn ShouldUsePrecisePinningForMajorGC(this: *const Self) -> bool {
        (*v8_flags.p()).precise_object_pinning.to_bool()
    }

    #[inline]
    pub unsafe fn ephemeron_remembered_set(this: *mut Self) -> *mut EphemeronRememberedSet {
        (*this).ephemeron_remembered_set_.get()
    }

    #[inline]
    pub unsafe fn heap_profiler(this: *const Self) -> *mut HeapProfiler { (*this).heap_profiler_.get() }
}

pub type Heap_OldGenerationExpansionNotificationOrigin = i32;
pub mod heap_old_generation_expansion_notification_origin {
    /// Specifies that the notification is coming from the client heap.
    pub const kFromClientHeap: i32 = 0;
    /// Specifies that the notification is done within the same heap.
    pub const kFromSameHeap: i32 = 1;
}

impl Heap {
    #[inline]
    pub unsafe fn set_native_contexts_list(this: *mut Self, object: Tagged_Object) {
        __atomic_base_usize_0::store(
            &raw mut (*this).native_contexts_list_.base.base,
            object.base.ptr(),
            memory_order_release,
        );
    }

    #[inline]
    pub unsafe fn native_contexts_list(this: *const Self) -> Tagged_Object {
        Tagged_Object::new_usize(__atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).native_contexts_list_.base.base,
            memory_order_acquire,
        ))
    }

    #[inline]
    pub unsafe fn set_dirty_js_finalization_registries_list(this: *mut Self, object: Tagged_Object) {
        (*this).dirty_js_finalization_registries_list_ = object;
    }

    #[inline]
    pub unsafe fn dirty_js_finalization_registries_list(this: *mut Self) -> Tagged_Object {
        (*this).dirty_js_finalization_registries_list_
    }

    #[inline]
    pub unsafe fn set_dirty_js_finalization_registries_list_tail(this: *mut Self, object: Tagged_Object) {
        (*this).dirty_js_finalization_registries_list_tail_ = object;
    }

    #[inline]
    pub unsafe fn dirty_js_finalization_registries_list_tail(this: *mut Self) -> Tagged_Object {
        (*this).dirty_js_finalization_registries_list_tail_
    }

    /// Number of mark-sweeps.
    #[inline]
    pub unsafe fn ms_count(this: *const Self) -> i32 { (*this).ms_count_ as i32 }

    #[inline]
    pub unsafe fn gc_state(this: *const Self) -> Heap_HeapState {
        __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).gc_state_.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn IsTearingDown(this: *const Self) -> bool { Self::gc_state(this) == Self::TEAR_DOWN }

    #[inline]
    pub unsafe fn IsInGC(this: *const Self) -> bool {
        // Load state only once and store it in local variable. Otherwise multiples
        // loads could return different states on background threads.
        let state = Self::gc_state(this);
        state != Self::NOT_IN_GC && state != Self::TEAR_DOWN
    }

    #[inline]
    pub unsafe fn force_oom(this: *const Self) -> bool { (*this).force_oom_ }

    #[inline]
    pub unsafe fn ignore_local_gc_requests(this: *const Self) -> bool { (*this).ignore_local_gc_requests_depth_ > 0 }

    #[inline]
    pub unsafe fn IsAllocationObserverActive(this: *const Self) -> bool {
        (*this).pause_allocation_observers_depth_ == 0
    }

    #[inline]
    pub unsafe fn safepoint(this: *mut Self) -> *mut IsolateSafepoint { (*this).safepoint_.get() }

    #[inline]
    pub unsafe fn deserialization_complete(this: *const Self) -> bool { (*this).deserialization_complete_ }

    /// We can only invoke Safepoint() on the main thread local heap after
    /// deserialization is complete. Before that, main_thread_local_heap_ might be
    /// null.
    #[inline(always)]
    pub unsafe fn CanSafepoint(this: *const Self) -> bool { Self::deserialization_complete(this) }

    #[inline]
    pub unsafe fn HighMemoryPressure(this: *mut Self) -> bool {
        __atomic_base_i32_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).memory_pressure_level_.base,
            memory_order_relaxed,
        ) != memory_pressure_level::kNone
    }

    #[inline]
    pub unsafe fn new_space(this: *const Self) -> *mut NewSpace { (*this).new_space_ }

    #[inline]
    pub unsafe fn old_space(this: *const Self) -> *mut OldSpace { (*this).old_space_ }

    #[inline]
    pub unsafe fn code_space(this: *const Self) -> *mut CodeSpace { (*this).code_space_ }

    #[inline]
    pub unsafe fn shared_space(this: *const Self) -> *mut SharedSpace { (*this).shared_space_ }

    #[inline]
    pub unsafe fn lo_space(this: *const Self) -> *mut OldLargeObjectSpace { (*this).lo_space_ }

    #[inline]
    pub unsafe fn code_lo_space(this: *const Self) -> *mut CodeLargeObjectSpace { (*this).code_lo_space_ }

    #[inline]
    pub unsafe fn shared_lo_space(this: *const Self) -> *mut SharedLargeObjectSpace { (*this).shared_lo_space_ }

    #[inline]
    pub unsafe fn new_lo_space(this: *const Self) -> *mut NewLargeObjectSpace { (*this).new_lo_space_ }

    #[inline]
    pub unsafe fn read_only_space(this: *const Self) -> *mut ReadOnlySpace { (*this).read_only_space_ }

    #[inline]
    pub unsafe fn trusted_space(this: *const Self) -> *mut TrustedSpace { (*this).trusted_space_ }

    #[inline]
    pub unsafe fn shared_trusted_space(this: *const Self) -> *mut SharedTrustedSpace { (*this).shared_trusted_space_ }

    #[inline]
    pub unsafe fn trusted_lo_space(this: *const Self) -> *mut TrustedLargeObjectSpace { (*this).trusted_lo_space_ }

    #[inline]
    pub unsafe fn shared_trusted_lo_space(this: *const Self) -> *mut SharedTrustedLargeObjectSpace {
        (*this).shared_trusted_lo_space_
    }

    #[inline]
    pub unsafe fn shared_allocation_space(this: *const Self) -> *mut PagedSpace { (*this).shared_allocation_space_ }

    #[inline]
    pub unsafe fn shared_lo_allocation_space(this: *const Self) -> *mut OldLargeObjectSpace {
        (*this).shared_lo_allocation_space_
    }

    #[inline]
    pub unsafe fn shared_trusted_allocation_space(this: *const Self) -> *mut SharedTrustedSpace {
        (*this).shared_trusted_allocation_space_
    }

    #[inline]
    pub unsafe fn shared_trusted_lo_allocation_space(this: *const Self) -> *mut SharedTrustedLargeObjectSpace {
        (*this).shared_trusted_lo_allocation_space_
    }

    #[inline]
    pub unsafe fn young_external_pointer_space(this: *mut Self) -> *mut ExternalPointerTable_Space {
        &raw mut (*this).young_external_pointer_space_
    }

    #[inline]
    pub unsafe fn old_external_pointer_space(this: *mut Self) -> *mut ExternalPointerTable_Space {
        &raw mut (*this).old_external_pointer_space_
    }

    #[inline]
    pub unsafe fn read_only_external_pointer_space(this: *mut Self) -> *mut ExternalPointerTable_Space {
        &raw mut (*this).read_only_external_pointer_space_
    }

    #[inline]
    pub unsafe fn cpp_heap_pointer_space(this: *mut Self) -> *mut CppHeapPointerTable_Space {
        &raw mut (*this).cpp_heap_pointer_space_
    }

    #[inline]
    pub unsafe fn trusted_pointer_space(
        this: *mut Self,
    ) -> *mut ExternalEntityTable_Space<TrustedPointerTableEntry, 67108864> {
        &raw mut (*this).trusted_pointer_space_
    }

    #[inline]
    pub unsafe fn read_only_trusted_pointer_space(
        this: *mut Self,
    ) -> *mut ExternalEntityTable_Space<TrustedPointerTableEntry, 67108864> {
        &raw mut (*this).read_only_trusted_pointer_space_
    }

    #[inline]
    pub unsafe fn js_dispatch_table_space(
        this: *mut Self,
    ) -> *mut ExternalEntityTable_Space<JSDispatchEntry, 536870912> {
        &raw mut (*this).js_dispatch_table_space_
    }

    #[inline]
    pub unsafe fn read_only_js_dispatch_table_space(
        this: *mut Self,
    ) -> *mut ExternalEntityTable_Space<JSDispatchEntry, 536870912> {
        &raw mut (*this).read_only_js_dispatch_table_space_
    }

    // ===========================================================================
    // Getters to other components. ==============================================
    // ===========================================================================

    #[inline]
    pub unsafe fn tracer(this: *mut Self) -> *mut GCTracer { (*this).tracer_.get() }

    #[inline]
    pub unsafe fn memory_allocator(this: *mut Self) -> *mut MemoryAllocator { (*this).memory_allocator_.get() }

    #[inline]
    pub unsafe fn memory_allocator_const(this: *const Self) -> *const MemoryAllocator {
        (*this).memory_allocator_.get()
    }

    #[inline]
    pub unsafe fn mark_compact_collector(this: *mut Self) -> *mut MarkCompactCollector {
        (*this).mark_compact_collector_.get()
    }

    #[inline]
    pub unsafe fn minor_mark_sweep_collector(this: *mut Self) -> *mut MinorMarkSweepCollector {
        (*this).minor_mark_sweep_collector_.get()
    }

    #[inline]
    pub unsafe fn sweeper(this: *mut Self) -> *mut Sweeper { (*this).sweeper_.get() }

    #[inline]
    pub unsafe fn array_buffer_sweeper(this: *const Self) -> *mut ArrayBufferSweeper {
        (*this).array_buffer_sweeper_.get()
    }

    #[inline]
    pub unsafe fn code_range(this: *mut Self) -> *mut CodeRange { (*this).code_range_ }

    #[inline]
    pub unsafe fn main_thread_local_heap(this: *mut Self) -> *mut LocalHeap { (*this).main_thread_local_heap_ }

    #[inline]
    pub unsafe fn AsHeap(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn young_pending_allocations(this: *const Self) -> *mut YoungPendingAllocations {
        (*this).young_pending_allocations_.get()
    }

    #[inline]
    pub unsafe fn set_is_finalization_registry_cleanup_task_posted(this: *mut Self, posted: bool) {
        (*this).is_finalization_registry_cleanup_task_posted_ = posted;
    }

    #[inline]
    pub unsafe fn SetGetExternallyAllocatedMemoryInBytesCallback(
        this: *mut Self,
        callback: Option<unsafe fn() -> usize>,
    ) {
        (*this).external_memory_callback_ = callback;
    }
}

// ===========================================================================
// Iterators. ================================================================
// ===========================================================================

/// In the case of shared GC, kMainIsolate is used for the main isolate and
/// kClientIsolate for the (other) client isolates.
pub type Heap_IterateRootsMode = i32;
pub mod heap_iterate_roots_mode {
    pub const kMainIsolate: i32 = 0;
    pub const kClientIsolate: i32 = 1;
}

impl Heap {
    // ===========================================================================
    // Incremental marking API. ==================================================
    // ===========================================================================

    #[inline]
    pub unsafe fn GCFlagsForIncrementalMarking(this: *mut Self) -> Flags<u8, u8> {
        Flags::<u8, u8>::base_new_T_a7beb(if Self::ShouldOptimizeForMemoryUsage(this) {
            gc_flag::kReduceMemoryFootprint
        } else {
            gc_flag::kNoFlags
        })
    }

    #[inline]
    pub unsafe fn memory_reducer(this: *const Self) -> *mut MemoryReducerBase { (*this).memory_reducer_.get() }

    #[inline]
    pub unsafe fn limits(this: *const Self) -> *mut HeapLimits { (*this).limits_.get() }

    #[inline]
    pub unsafe fn incremental_marking(this: *const Self) -> *mut IncrementalMarking {
        (*this).incremental_marking_.get()
    }

    // ===========================================================================
    // Concurrent marking API. ===================================================
    // ===========================================================================

    #[inline]
    pub unsafe fn concurrent_marking(this: *const Self) -> *mut ConcurrentMarking { (*this).concurrent_marking_.get() }

    // ===========================================================================
    // Unified heap (C++) support. ===============================================
    // ===========================================================================

    #[inline]
    pub unsafe fn cpp_heap(this: *const Self) -> *mut CppHeap { (*this).cpp_heap_ }

    #[inline]
    pub unsafe fn MaxSemiSpaceSize(this: *mut Self) -> usize { (*this).max_semi_space_size_ }

    #[inline]
    pub unsafe fn InitialSemiSpaceSize(this: *mut Self) -> usize { (*this).initial_semispace_size_ }

    #[inline]
    pub unsafe fn physical_memory(this: *const Self) -> usize {
        // Prevent access before its initialization in ConfigureHeap().
        (*this).physical_memory_
    }

    #[inline]
    pub unsafe fn heap_expansion_mutex(this: *mut Self) -> *mut Mutex { &raw mut (*this).heap_expansion_mutex_ }

    #[inline]
    pub unsafe fn IncrementPromotedObjectsSize(this: *mut Self, object_size: usize) {
        (*this).promoted_objects_size_ = (*this).promoted_objects_size_.wrapping_add(object_size);
    }

    #[inline]
    pub unsafe fn promoted_objects_size(this: *mut Self) -> usize { (*this).promoted_objects_size_ }

    #[inline]
    pub unsafe fn IncrementNewSpaceSurvivingObjectSize(this: *mut Self, object_size: usize) {
        (*this).new_space_surviving_object_size_ = (*this).new_space_surviving_object_size_.wrapping_add(object_size);
    }

    #[inline]
    pub unsafe fn new_space_surviving_object_size(this: *mut Self) -> usize { (*this).new_space_surviving_object_size_ }

    #[inline]
    pub unsafe fn SurvivedYoungObjectSize(this: *mut Self) -> usize {
        (*this).promoted_objects_size_.wrapping_add((*this).new_space_surviving_object_size_)
    }

    #[inline]
    pub unsafe fn IncrementNodesDiedInNewSpace(this: *mut Self, count: i32) {
        (*this).nodes_died_in_new_space_ = (*this).nodes_died_in_new_space_.wrapping_add(count);
    }

    #[inline]
    pub unsafe fn IncrementNodesCopiedInNewSpace(this: *mut Self) {
        (*this).nodes_copied_in_new_space_ = (*this).nodes_copied_in_new_space_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn IncrementNodesPromoted(this: *mut Self) {
        (*this).nodes_promoted_ = (*this).nodes_promoted_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn IncrementYoungSurvivorsCounter(this: *mut Self, survived: usize) {
        (*this).survived_since_last_expansion_ = (*this).survived_since_last_expansion_.wrapping_add(survived);
    }

    /// Returns true if the last scavenge had a high survival rate, i.e., at least
    /// --scavenger-high-survival-threshold percent of the young generation
    /// capacity survived.
    #[inline]
    pub unsafe fn HasHighYoungGenerationSurvivalRate(this: *const Self) -> bool {
        (*this).high_young_generation_survival_rate_
    }

    #[inline]
    pub unsafe fn SetNewSpaceAllocationCounterForTesting(this: *mut Self, new_value: usize) {
        (*this).new_space_allocation_counter_ = new_value;
    }

    #[inline]
    pub unsafe fn UpdateOldGenerationAllocationCounter(this: *mut Self) {
        (*this).old_generation_allocation_counter_at_last_gc_ = Self::OldGenerationAllocationCounter(this);
    }

    #[inline]
    pub unsafe fn OldGenerationAllocationCounter(this: *mut Self) -> usize {
        (*this).old_generation_allocation_counter_at_last_gc_.wrapping_add(Self::PromotedSinceLastGC(this))
    }

    /// This should be used only for testing.
    #[inline]
    pub unsafe fn set_old_generation_allocation_counter_at_last_gc(this: *mut Self, new_value: usize) {
        (*this).old_generation_allocation_counter_at_last_gc_ = new_value;
    }

    #[inline]
    pub unsafe fn gc_count(this: *const Self) -> StrongAlias<GCEpochTag, u32> { (*this).gc_count_ }

    #[inline]
    pub unsafe fn is_current_gc_forced(this: *const Self) -> bool { (*this).is_current_gc_forced_ }

    #[inline]
    pub unsafe fn current_or_last_garbage_collector(this: *const Self) -> GarbageCollector {
        (*this).current_or_last_garbage_collector_
    }

    /// Returns whether the currently in-progress GC should avoid increasing the
    /// ages on any objects that live for a set number of collections.
    #[inline]
    pub unsafe fn ShouldCurrentGCKeepAgesUnchanged(this: *const Self) -> bool {
        (*this).is_current_gc_forced_ || (*this).is_current_gc_for_heap_profiler_
    }

    #[inline]
    pub unsafe fn has_heap_object_allocation_tracker(this: *const Self) -> bool {
        !vector_HeapObjectAllocationTracker_ptr::empty(&raw const (*this).allocation_trackers_)
    }

    // ===========================================================================
    // Sweeping. =================================================================
    // ===========================================================================

    #[inline]
    pub unsafe fn sweeping_in_progress(this: *const Self) -> bool {
        Sweeper::sweeping_in_progress((*this).sweeper_.op_arrow())
    }

    #[inline]
    pub unsafe fn sweeping_in_progress_for_space(this: *const Self, space: AllocationSpace) -> bool {
        Sweeper::sweeping_in_progress_for_space((*this).sweeper_.op_arrow(), space)
    }

    #[inline]
    pub unsafe fn minor_sweeping_in_progress(this: *const Self) -> bool {
        Sweeper::minor_sweeping_in_progress((*this).sweeper_.op_arrow())
    }

    #[inline]
    pub unsafe fn major_sweeping_in_progress(this: *const Self) -> bool {
        Sweeper::major_sweeping_in_progress((*this).sweeper_.op_arrow())
    }
}

pub type Heap_SweepingForcedFinalizationMode = i32;
pub mod heap_sweeping_forced_finalization_mode {
    pub const kUnifiedHeap: i32 = 0;
    pub const kV8Only: i32 = 1;
}

impl Heap {
    #[inline]
    pub unsafe fn GetRandomMmapAddr(this: *mut Self) -> *mut rt::c_void {
        let result = GetRandomMmapAddr();
        result
    }

    #[inline]
    pub unsafe fn ShouldReduceMemory(this: *const Self) -> bool {
        base_op_and_T_T_da37f((*this).current_gc_flags_, gc_flag::kReduceMemoryFootprint).base_to_u8_const_a53a3() != 0
    }

    #[inline]
    pub unsafe fn IsLastResortGC(this: *mut Self) -> bool {
        base_op_and_T_T_da37f((*this).current_gc_flags_, gc_flag::kLastResort).base_to_u8_const_a53a3() != 0
    }

    #[inline]
    pub unsafe fn marking_state(this: *mut Self) -> *mut MarkingState { &raw mut (*this).marking_state_ }

    #[inline]
    pub unsafe fn non_atomic_marking_state(this: *mut Self) -> *mut NonAtomicMarkingState {
        &raw mut (*this).non_atomic_marking_state_
    }

    #[inline]
    pub unsafe fn IsInlineAllocationEnabled(this: *const Self) -> bool { (*this).inline_allocation_enabled_ }

    #[inline]
    pub unsafe fn AddTotalAllocatedBytes(this: *mut Self, size: usize) {
        __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*this).total_allocated_bytes_.base,
            size,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut HeapAllocator { (*this).heap_allocator_ }

    #[inline]
    pub unsafe fn use_new_space(this: *const Self) -> bool {
        !Self::new_space(this).is_null() || FlagValues::sticky_mark_bits.to_bool()
    }
}

/// External strings table is a place where all external strings are
/// registered.  We need to keep track of such strings to properly
/// finalize them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_ExternalStringTable {
    pub heap_: *mut Heap,
    pub bytes_: usize,
    pub old_strings_: vector_TaggedImpl_1_usize,
    /// Used to protect access with --shared-string-table.
    pub mutex_: Mutex,
}

impl Heap_ExternalStringTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Mutex::dtor(&raw mut (*this).mutex_);
        vector_TaggedImpl_1_usize::__Cr_dtor_6810b(&raw mut (*this).old_strings_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        (*this).heap_ = heap;
        (*this).bytes_ = 0;
        (*this).old_strings_ = vector_TaggedImpl_1_usize::new();
        Mutex::ctor(&raw mut (*this).mutex_);
    }

    #[inline]
    pub unsafe fn GetBytes(this: *const Self) -> usize { (*this).bytes_ }
}

impl Heap {
    pub const kRememberedUnmappedPages: i32 = 128;
}

pub type Heap_ResizeNewSpaceMode = i32;
pub mod heap_resize_new_space_mode {
    pub const kShrink: i32 = 0;
    pub const kGrow: i32 = 1;
    pub const kNone: i32 = 2;
}

impl Heap {
    pub const kRetainMapEntrySize: i32 = 2;

    // ===========================================================================
    // Growing strategy. =========================================================
    // ===========================================================================

    /// For some webpages NotifyLoadingEnded() is never called.
    /// This constant limits the effect of load time on GC.
    /// The value is arbitrary and chosen as the largest load time observed in
    /// v8 browsing benchmarks.
    pub const kMaxLoadTimeMs: i32 = 7000;

    /// We use this timeout in case the embedder doesn't ever reset the input
    /// handling state. Note that input may actually be relatively long in a few
    /// cases, such as scrolling.
    /// The value is arbitrary; it was chosen to match a similar timeout in
    /// Chrome.
    pub const kMaxInputHandlingTimeMs: i32 = 3000;

    #[inline]
    pub unsafe fn always_allocate(this: *const Self) -> bool {
        __atomic_base_usize_0::to_usize(&raw const (*this).always_allocate_scope_count_.base.base) != 0
    }
}

pub type Heap_IncrementalMarkingLimit = i32;
pub mod heap_incremental_marking_limit {
    pub const kNoLimit: i32 = 0;
    pub const kSoftLimit: i32 = 1;
    pub const kHardLimit: i32 = 2;
    pub const kFallbackForEmbedderLimit: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_LimitsComputationResult {
    pub old_generation_allocation_limit: usize,
    pub global_allocation_limit: usize,
}

impl Heap {
    #[inline]
    pub unsafe fn minor_gc_job(this: *mut Self) -> *mut MinorGCJob { (*this).minor_gc_job_.get() }

    #[inline]
    pub unsafe fn set_force_oom(this: *mut Self, value: bool) { (*this).force_oom_ = value; }

    #[inline]
    pub unsafe fn set_force_gc_on_next_allocation(this: *mut Self, value: bool) {
        (*this).force_gc_on_next_allocation_ = value;
    }

    #[inline]
    pub unsafe fn memory_measurement(this: *mut Self) -> *mut MemoryMeasurement { (*this).memory_measurement_.get() }

    #[inline]
    pub unsafe fn allocation_type_for_in_place_internalizable_strings(this: *const Self) -> AllocationType {
        (*this).allocation_type_for_in_place_internalizable_strings_
    }

    pub const kMmapRegionMask: usize = 0xFFFFFFFF;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_GCHintState {
    /// The time that we entered high responsiveness mode, or |kInactive|.
    pub start_time_ms_: __Cr_atomic_93441<f64>,
    /// Maximum time spent in high responsiveness mode.
    pub max_time_ms_: f64,
    /// Track used to record whether or not high responsiveness mode is active.
    pub track_: unique_ptr_NamedTrack,
    /// What to tag |track_| with when high responsiveness mode is active.
    pub tag_: *const i8,
}

impl Heap_GCHintState {
    /// Maximum time spent in high responsiveness mode, in ms.
    #[inline]
    pub unsafe fn max_time(this: *const Self) -> f64 { (*this).max_time_ms_ }

    /// Sentinel value meaning that we are not currently in high responsiveness
    /// mode.
    pub const kInactive: f64 = -1.0;
}

/// When changing any of these fields please also update cs/crash::ReadHeapStats.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CageStats {
    pub start: StrongAlias<HexAddressTag, usize>,
    pub size: StrongAlias<ByteSizeTag, usize>,
    pub free_size: StrongAlias<ByteSizeTag, usize>,
    pub largest_free_region: StrongAlias<ByteSizeTag, usize>,
    pub last_allocation_status: BoundedPageAllocator_AllocationStatus,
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
    pub last_few_messages: [i8; (Heap::kTraceRingBufferSize + 1) as usize],
    pub end_marker: isize,
}

impl HeapStats {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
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
            last_allocation_status: 0,
        };
        (*this).trusted_cage = CageStats {
            start: rt::zeroed!(StrongAlias<HexAddressTag, usize>),
            size: rt::zeroed!(StrongAlias<ByteSizeTag, usize>),
            free_size: rt::zeroed!(StrongAlias<ByteSizeTag, usize>),
            largest_free_region: rt::zeroed!(StrongAlias<ByteSizeTag, usize>),
            last_allocation_status: 0,
        };
        (*this).code_cage = CageStats {
            start: rt::zeroed!(StrongAlias<HexAddressTag, usize>),
            size: rt::zeroed!(StrongAlias<ByteSizeTag, usize>),
            free_size: rt::zeroed!(StrongAlias<ByteSizeTag, usize>),
            largest_free_region: rt::zeroed!(StrongAlias<ByteSizeTag, usize>),
            last_allocation_status: 0,
        };
        (*this).last_few_messages = [0; (Heap::kTraceRingBufferSize + 1) as usize];
        (*this).end_marker = 0;
    }

    pub const kStartMarker: i32 = -557130240;

    pub const kEndMarker: i32 = -557130239;
}

/// Disables GC for all allocations. It should not be used
/// outside heap, deserializer, and isolate bootstrap.
/// Use AlwaysAllocateScopeForTesting in tests.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlwaysAllocateScope {
    pub heap_: *mut Heap,
}

impl rt::Destroy for AlwaysAllocateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut AlwaysAllocateScope) { AlwaysAllocateScope::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksScope {
    pub heap_: *mut Heap,
}

impl rt::Destroy for GCCallbacksScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut GCCallbacksScope) { GCCallbacksScope::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlwaysAllocateScopeForTesting {
    pub scope_: AlwaysAllocateScope,
}

impl rt::Destroy for AlwaysAllocateScopeForTesting {
    #[inline(always)]
    unsafe fn destroy(this: *mut AlwaysAllocateScopeForTesting) { AlwaysAllocateScopeForTesting::dtor(this) }
}

impl AlwaysAllocateScopeForTesting {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AlwaysAllocateScope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePageMemoryModificationScopeForDebugging {
    pub rwx_write_scope_: RwxMemoryWriteScope,
}

impl rt::Destroy for CodePageMemoryModificationScopeForDebugging {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodePageMemoryModificationScopeForDebugging) {
        CodePageMemoryModificationScopeForDebugging::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IgnoreLocalGCRequests {
    pub heap_: *mut Heap,
}

impl rt::Destroy for IgnoreLocalGCRequests {
    #[inline(always)]
    unsafe fn destroy(this: *mut IgnoreLocalGCRequests) { IgnoreLocalGCRequests::dtor(this) }
}

/// Space iterator for iterating over all the paged spaces of the heap: Map
/// space, old space and code space. Returns each space in turn, and null when it
/// is done.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpaceIterator {
    pub heap_: *const Heap,
    pub counter_: i32,
}

impl PagedSpaceIterator {
    #[inline]
    pub unsafe fn new(heap: *const Heap) -> Self { Self { heap_: heap, counter_: FIRST_GROWABLE_PAGED_SPACE as i32 } }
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
    pub heap_: *mut Heap,
    /// The safepoint scope pointer is null if a scope already existed when the
    /// iterator was created (i.e. when using the constructor that passes a
    /// safepoint_scope reference).
    /// nullable
    pub safepoint_scope_: unique_ptr_SafepointScope,
    pub filter_: unique_ptr_HeapObjectsFilter,
    /// Space iterator for iterating all the spaces.
    pub space_iterator_: SpaceIterator,
    /// Object iterator for the space currently being iterated.
    pub object_iterator_: unique_ptr_ObjectIterator,
}

impl rt::Destroy for HeapObjectIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut HeapObjectIterator) { HeapObjectIterator::dtor(this) }
}

pub type HeapObjectIterator_HeapObjectsFiltering = u32;
impl HeapObjectIterator {
    pub const kNoFiltering: HeapObjectIterator_HeapObjectsFiltering = 0;
    pub const kFilterUnreachable: HeapObjectIterator_HeapObjectsFiltering = 1;
}

/// Abstract base class for checking whether a weak object should be retained.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakObjectRetainer_vtable {
    pub destroy: unsafe fn(*mut WeakObjectRetainer),
    pub delete: unsafe fn(*mut WeakObjectRetainer),
    pub RetainAs: unsafe fn(*mut WeakObjectRetainer, usize) -> Tagged_Object,
    pub ShouldRecordSlots: unsafe fn(*const WeakObjectRetainer) -> bool,
    pub RecordSlot: unsafe fn(*mut WeakObjectRetainer, usize, usize, usize),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakObjectRetainer {
    pub vptr: *const rt::Table,
}

pub static WeakObjectRetainer_VTABLE: rt::Const<(rt::VTable<WeakObjectRetainer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakObjectRetainer_vtable {
            destroy: WeakObjectRetainer::dtor,
            delete: |p0| unsafe {
                WeakObjectRetainer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RetainAs: |p0, p1| rt::pure_virtual(),
            ShouldRecordSlots: |p0| rt::pure_virtual(),
            RecordSlot: |p0, p1, p2, p3| rt::pure_virtual(),
        },
    },));

impl WeakObjectRetainer {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const WeakObjectRetainer_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// -----------------------------------------------------------------------------
/// Allows observation of heap object allocations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectAllocationTracker_vtable {
    pub AllocationEvent: unsafe fn(*mut HeapObjectAllocationTracker, usize, i32),
    pub MoveEvent: unsafe fn(*mut HeapObjectAllocationTracker, usize, usize, i32),
    pub UpdateObjectSizeEvent: unsafe fn(*mut HeapObjectAllocationTracker, usize, i32),
    pub destroy: unsafe fn(*mut HeapObjectAllocationTracker),
    pub delete: unsafe fn(*mut HeapObjectAllocationTracker),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectAllocationTracker {
    pub vptr: *const rt::Table,
}

pub static HeapObjectAllocationTracker_VTABLE: rt::Const<(rt::VTable<HeapObjectAllocationTracker_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapObjectAllocationTracker_vtable {
            AllocationEvent: |p0, p1, p2| rt::pure_virtual(),
            MoveEvent: HeapObjectAllocationTracker::MoveEvent,
            UpdateObjectSizeEvent: HeapObjectAllocationTracker::UpdateObjectSizeEvent,
            destroy: HeapObjectAllocationTracker::dtor,
            delete: |p0| unsafe {
                HeapObjectAllocationTracker::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl HeapObjectAllocationTracker {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const HeapObjectAllocationTracker_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn MoveEvent(this: *mut Self, from: usize, to: usize, size: i32) {}

    #[inline]
    pub unsafe fn UpdateObjectSizeEvent(this: *mut Self, addr: usize, size: i32) {}

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// Specialized strong root allocator for blocks of Addresses, retained
/// as strong references.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocator_usize {
    pub base: StrongRootAllocatorBase,
}

impl StrongRootAllocator_usize {
    #[inline]
    pub unsafe fn new_Heap(heap_or_isolate: *mut Heap) -> Self {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderStackStateScope {
    pub heap_: *mut Heap,
    pub old_stack_state_: EmbedderStackState,
    pub old_origin_: __Cr_optional_15d95<i32>,
}

impl rt::Destroy for EmbedderStackStateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut EmbedderStackStateScope) { EmbedderStackStateScope::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisableConservativeStackScanningScopeForTesting {
    pub embedder_scope_: EmbedderStackStateScope,
}

impl rt::Destroy for DisableConservativeStackScanningScopeForTesting {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisableConservativeStackScanningScopeForTesting) {
        DisableConservativeStackScanningScopeForTesting::dtor(this)
    }
}

impl DisableConservativeStackScanningScopeForTesting {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmbedderStackStateScope::dtor(&raw mut (*this).embedder_scope_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        EmbedderStackStateScope::ctor(
            &raw mut (*this).embedder_scope_,
            heap,
            embedder_stack_state_origin::kExplicitInvocation,
            embedder_stack_state::kNoHeapPointers,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppClassNamesAsHeapObjectNameScope {
    pub scope_: unique_ptr_ClassNameAsHeapObjectNameScope,
}

impl rt::Destroy for CppClassNamesAsHeapObjectNameScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppClassNamesAsHeapObjectNameScope) { CppClassNamesAsHeapObjectNameScope::dtor(this) }
}

/// We cannot avoid stale handles to left-trimmed objects, but can only make
/// sure all handles still needed are updated. Filter out a stale pointer
/// and clear the slot to allow post processing of handles (needed because
/// the sweeper might actually free the underlying page).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearStaleLeftTrimmedPointerVisitor {
    pub base: RootVisitor,
    pub heap_: *mut Heap,
    pub visitor_: *mut RootVisitor,
    pub cage_base_: PtrComprCageBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearStaleLeftTrimmedPointerVisitor_vtable {
    pub destroy: unsafe fn(*mut ClearStaleLeftTrimmedPointerVisitor),
    pub delete: unsafe fn(*mut ClearStaleLeftTrimmedPointerVisitor),
    pub VisitRootPointers: unsafe fn(*mut ClearStaleLeftTrimmedPointerVisitor, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut ClearStaleLeftTrimmedPointerVisitor, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut ClearStaleLeftTrimmedPointerVisitor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut ClearStaleLeftTrimmedPointerVisitor, usize, usize),
    pub Synchronize: unsafe fn(*mut ClearStaleLeftTrimmedPointerVisitor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const ClearStaleLeftTrimmedPointerVisitor) -> GarbageCollector,
}

pub static ClearStaleLeftTrimmedPointerVisitor_VTABLE: rt::Const<(
    rt::VTable<ClearStaleLeftTrimmedPointerVisitor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ClearStaleLeftTrimmedPointerVisitor_vtable {
        destroy: ClearStaleLeftTrimmedPointerVisitor::dtor,
        delete: |p0| unsafe {
            ClearStaleLeftTrimmedPointerVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
            ClearStaleLeftTrimmedPointerVisitor::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
        },
        VisitRootPointer: |p0, p1, p2, p3| unsafe {
            ClearStaleLeftTrimmedPointerVisitor::VisitRootPointer(p0, p1, p2, rt::same_bytes(p3))
        },
        VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
            RootVisitor::VisitCompressedRootPointers(
                p0 as *mut RootVisitor,
                p1,
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        VisitRunningCode: |p0, p1, p2| unsafe {
            ClearStaleLeftTrimmedPointerVisitor::VisitRunningCode(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        Synchronize: ClearStaleLeftTrimmedPointerVisitor::Synchronize,
        collector: ClearStaleLeftTrimmedPointerVisitor::collector,
    },
},));

impl ClearStaleLeftTrimmedPointerVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RootVisitor::dtor(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn Synchronize(this: *mut Self, tag: VisitorSynchronization_SyncTag) {
        ((**((*this).visitor_ as *const *const RootVisitor_vtable)).Synchronize)((*this).visitor_, tag);
    }

    #[inline]
    pub unsafe fn collector(this: *const Self) -> GarbageCollector {
        ((**((*this).visitor_ as *const *const RootVisitor_vtable)).collector)((*this).visitor_)
    }
}
