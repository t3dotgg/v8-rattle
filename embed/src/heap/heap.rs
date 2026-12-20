// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/heap-inl.h, src/heap/heap.cc, src/heap/heap.h
// What libv8.so has in another form than src/heap/heap.rs, or alone.

use super::*;
use crate::include::v8_array_buffer::ArrayBufferAllocatorVtable;
use crate::include::v8_platform::{PlatformVtable, TaskRunnerVtable, TracingControllerVtable};
use crate::include::v8_statistics::MeasureMemoryDelegateVtable;
use crate::lib::memory::ConstructWithHeap_2;
use crate::lib::utility::make_pair_fn;
use crate::src::base::logging::unreachable;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap {
    /// The amount of external memory registered through the API.
    pub external_memory_total: atomic<usize, AtomicBaseTrue<usize>>,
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
    pub always_allocate_scope_count: atomic<usize, AtomicBaseTrue<usize>>,
    /// Stores the memory pressure level that set by memory_pressure_notification
    /// and reset by a mark-compact garbage collection.
    pub memory_pressure_level: AtomicMemoryPressureLevel,
    pub near_heap_limit_callbacks: vector<PairFn, allocator<PairFn>>,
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
    pub main_thread_local_heap: *mut LocalHeap,
    pub gc_state: AtomicHeapState,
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
    pub gc_count: GCEpoch,
    /// The number of Mark-Compact garbage collections that are considered as
    /// ineffective. See is_ineffective_mark_compact() predicate.
    pub consecutive_ineffective_mark_compacts: atomic<i32, AtomicBaseTrue<i32>>,
    pub mmap_region_base: usize,
    /// For post mortem debugging.
    pub remembered_unmapped_pages_index: i32,
    pub remembered_unmapped_pages: [usize; Heap::REMEMBERED_UNMAPPED_PAGES as usize],
    /// Weak list heads, threaded through the objects.
    /// List heads are initialized lazily and contain the undefined_value at start.
    /// {native_contexts_list} is an Address instead of an Object to allow the use
    /// of atomic accessors.
    pub native_contexts_list: atomic<usize, AtomicBaseTrue<usize>>,
    pub dirty_js_finalization_registries_list: TaggedObject,
    /// Weak list tails.
    pub dirty_js_finalization_registries_list_tail: TaggedObject,
    pub gc_prologue_callbacks: GCCallbacks,
    pub gc_epilogue_callbacks: GCCallbacks,
    /// Global list of GCRootsProvider objects. This should only be used for
    /// objects, which aren't strictly tied to a single thread/LocalHeap.
    pub global_gc_roots_providers_mutex: Mutex,
    pub global_gc_roots_providers: SmallVector<*mut GCRootsProvider, 4>,
    pub external_memory_callback: Option<unsafe extern "C" fn() -> usize>,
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
    pub code_range: *mut CodeRange,
    /// V8 configuration where V8 owns the heap which is either created or passed
    /// in during Isolate initialization.
    pub owning_cpp_heap: unique_ptr<CppHeap, default_delete<CppHeap>>,
    /// Deprecated API where the heap is owned by the embedder. This field is
    /// always set, independent of which CppHeap configuration (owned, unowned) is
    /// used. As soon as Isolate::AttachCppHeap() is removed, this field should
    /// also be removed and we should exclusively rely on the owning version.
    pub cpp_heap: *mut v8_cppgc::CppHeap,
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
    pub allocation_trackers: vector<*mut HeapObjectAllocationTracker, allocator<*mut HeapObjectAllocationTracker>>,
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
    pub selective_stack_scan_start_address: optional<*const rt::c_void>,
    /// The amount of physical memory on the device passed in by the embedder. If
    /// no value was provided this will be 0.
    pub physical_memory: usize,
    pub total_allocated_bytes: atomic<usize, AtomicBaseTrue<usize>>,
    pub gc_tracing_category_enabled: *const u8,
    pub gc_extra_tracing_category_enabled: *const u8,
    pub notify_context_disposed_counter: usize,
}

impl Heap {
    #[inline]
    pub unsafe fn set_get_externally_allocated_memory_in_bytes_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn() -> usize>,
    ) {
        (*this).external_memory_callback = callback;
    }
}

rt::forward!(AllocationTrackerForDebugging as ConstructWithHeap_2<Heap>: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

impl Heap {
    pub unsafe fn construct(this: *mut Self) {
        (*this).external_memory_total = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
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
        (*this).always_allocate_scope_count = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
        (*this).memory_pressure_level = AtomicMemoryPressureLevel::from_d(MemoryPressureLevel::None);
        (*this).near_heap_limit_callbacks = vector::<PairFn, allocator<PairFn>>::new();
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
        rt::construct_array(
            &raw mut (*this).space as *mut unique_ptr<Space, default_delete<Space>>,
            rt::len(&raw const (*this).space),
            |e_1| *e_1 = unique_ptr::<Space, default_delete<Space>>::new(),
        );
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
        (*this).gc_state = AtomicHeapState::from_d(HeapState::NOT_IN_GC);
        (*this).stress_marking_percentage = 0;
        (*this).stress_scavenge_observer = std::ptr::null_mut::<StressScavengeObserver>();
        (*this).max_marking_limit_reached = atomic_2::<f64>::new(0.0);
        (*this).ms_count = 0;
        (*this).gc_count = INITIAL_GC_EPOCH;
        (*this).consecutive_ineffective_mark_compacts = atomic::<i32, AtomicBaseTrue<i32>>::from_d(0);
        (*this).mmap_region_base = 0;
        (*this).remembered_unmapped_pages_index = 0;
        (*this).native_contexts_list = atomic::<usize, AtomicBaseTrue<usize>>::new();
        (*this).dirty_js_finalization_registries_list = TaggedObject::from_tagged_impl(Smi::zero().base);
        (*this).dirty_js_finalization_registries_list_tail = TaggedObject::from_tagged_impl(Smi::zero().base);
        (*this).gc_prologue_callbacks = GCCallbacks::new();
        (*this).gc_epilogue_callbacks = GCCallbacks::new();
        Mutex::construct(&raw mut (*this).global_gc_roots_providers_mutex);
        <SmallVector<*mut GCRootsProvider, 4>>::construct::<{ INLINE_SIZE_4 }>(
            &raw mut (*this).global_gc_roots_providers,
        );
        <SmallVector<UseCounterFeature, 8>>::construct::<{ INLINE_SIZE_8 }>(&raw mut (*this).deferred_counters);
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
        (*this).tracer = unique_ptr::<GCTracer, default_delete<GCTracer>>::new();
        (*this).sweeper = unique_ptr::<Sweeper, default_delete<Sweeper>>::new();
        (*this).mark_compact_collector =
            unique_ptr::<MarkCompactCollector, default_delete<MarkCompactCollector>>::new();
        (*this).minor_mark_sweep_collector =
            unique_ptr::<MinorMarkSweepCollector, default_delete<MinorMarkSweepCollector>>::new();
        (*this).scavenger_collector = unique_ptr::<ScavengerCollector, default_delete<ScavengerCollector>>::new();
        (*this).array_buffer_sweeper = unique_ptr::<ArrayBufferSweeper, default_delete<ArrayBufferSweeper>>::new();
        (*this).memory_allocator = unique_ptr::<MemoryAllocator, default_delete<MemoryAllocator>>::new();
        (*this).limits = unique_ptr::<HeapLimits, default_delete<HeapLimits>>::new();
        (*this).incremental_marking = unique_ptr::<IncrementalMarking, default_delete<IncrementalMarking>>::new();
        (*this).concurrent_marking = unique_ptr::<ConcurrentMarking, default_delete<ConcurrentMarking>>::new();
        (*this).memory_measurement = unique_ptr::<MemoryMeasurement, default_delete<MemoryMeasurement>>::new();
        (*this).memory_reducer = unique_ptr::<MemoryReducerBase, default_delete<MemoryReducerBase>>::new();
        (*this).live_object_stats = unique_ptr::<ObjectStats, default_delete<ObjectStats>>::new();
        (*this).dead_object_stats = unique_ptr::<ObjectStats, default_delete<ObjectStats>>::new();
        (*this).minor_gc_job = unique_ptr::<MinorGCJob, default_delete<MinorGCJob>>::new();
        (*this).stress_concurrent_allocation_observer =
            unique_ptr::<AllocationObserver, default_delete<AllocationObserver>>::new();
        (*this).allocation_tracker_for_debugging =
            unique_ptr::<AllocationTrackerForDebugging, default_delete<AllocationTrackerForDebugging>>::new();
        (*this).ephemeron_remembered_set =
            unique_ptr::<EphemeronRememberedSet, default_delete<EphemeronRememberedSet>>::new();
        (*this).heap_profiler = unique_ptr::<HeapProfiler, default_delete<HeapProfiler>>::new();
        (*this).task_runner = <shared_ptr<TaskRunner>>::new();
        (*this).young_pending_allocations =
            unique_ptr::<YoungPendingAllocations, default_delete<YoungPendingAllocations>>::new();
        (*this).code_range = std::ptr::null_mut::<CodeRange>();
        (*this).owning_cpp_heap = unique_ptr::<CppHeap, default_delete<CppHeap>>::new();
        (*this).cpp_heap = std::ptr::null_mut::<v8_cppgc::CppHeap>();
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
        (*this).current_gc_flags = GCFlags::from_flag_gc_flag(GCFlag::NoFlags);
        (*this).current_gc_callback_flags = NO_GC_CALLBACK_FLAGS;
        (*this).safepoint = make_unique_5::<Self, IsolateSafepoint>(this);
        (*this).is_current_gc_forced = false;
        (*this).is_current_gc_for_heap_profiler = false;
        (*this).current_or_last_garbage_collector = GarbageCollector::SCAVENGER;
        ExternalStringTable::construct(&raw mut (*this).external_string_table, this);
        (*this).allocation_type_for_in_place_internalizable_strings =
            if FlagValues::SHARED_STRING_TABLE.to_bool() { AllocationType::SharedOld } else { AllocationType::Old };
        (*this).collection_barrier = unique_ptr::<CollectionBarrier, default_delete<CollectionBarrier>>::new();
        (*this).ignore_local_gc_requests_depth = 0;
        (*this).gc_callbacks_depth = 0;
        (*this).deserialization_complete = false;
        (*this).inline_allocation_enabled = true;
        (*this).pause_allocation_observers_depth = 0;
        (*this).force_oom = false;
        (*this).force_gc_on_next_allocation = false;
        (*this).delay_sweeper_tasks_for_testing = false;
        (*this).dispatch_table_allocations = 0;
        (*this).dispatch_table_gc_interval = V8_FLAGS.dispatch_table_gc_interval.to_i32();
        (*this).allocation_trackers =
            vector::<*mut HeapObjectAllocationTracker, allocator<*mut HeapObjectAllocationTracker>>::new();
        (*this).is_finalization_registry_cleanup_task_posted = false;
        (*this).marking_state = MarkingState::new((*this).isolate);
        (*this).non_atomic_marking_state = NonAtomicMarkingState::new((*this).isolate);
        (*this).resize_new_space_mode = ResizeNewSpaceMode::None;
        (*this).mb = unique_ptr::<MemoryBalancer, default_delete<MemoryBalancer>>::new();
        (*this).tracing_track = make_unique::<NamedTrack, unique_ptr<NamedTrack, default_delete<NamedTrack>>>(
            NamedTrack::disable_sibling_merge(&mut NamedTrack::from_pointer(
                c"v8::Heap".as_ptr(),
                this as *const rt::c_void,
            )),
        );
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
        (*this).selective_stack_scan_start_address = optional::<*const rt::c_void>::new_2();
        (*this).total_allocated_bytes = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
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
}

impl TaskOnContextDispose {
    #[inline]
    pub unsafe fn try_post_job(heap: *mut Heap, id: usize, gc_count: GCEpoch) {
        rt::scoped!(
            shared_ptr<TaskRunner>,
            task_runner = Heap::get_foreground_task_runner(heap, TaskPriority::UserVisible)
        );
        let object = task_runner.arrow() as *const TaskRunner;
        let non_nestable_tasks_enabled: bool =
            ((**(object as *const *const TaskRunnerVtable)).non_nestable_tasks_enabled)(object);
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, task = make_unique_task_on_context_dispose(Heap::isolate(heap), if non_nestable_tasks_enabled { EmbedderStackState::NoHeapPointers } else { EmbedderStackState::MayContainHeapPointers }, id, gc_count));
        if non_nestable_tasks_enabled {
            TaskRunner::post_non_nestable_task(
                task_runner.arrow(),
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_task_on_context_dispose(&raw mut task),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_255_VALUE.p() }),
            );
        } else {
            TaskRunner::post_task(
                task_runner.arrow(),
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_task_on_context_dispose(&raw mut task),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_449_VALUE.p() }),
            );
        }
    }
}

unsafe extern "C" fn task_on_context_dispose_vtable_destroy(p0: *mut Task) {
    TaskOnContextDispose::destroy(
        (p0 as *mut u8).sub(offset_of!(TaskOnContextDispose, base.base_task)) as *mut TaskOnContextDispose
    )
}

unsafe extern "C" fn task_on_context_dispose_vtable_delete(p0: *mut Task) {
    TaskOnContextDispose::destroy(
        (p0 as *mut u8).sub(offset_of!(TaskOnContextDispose, base.base_task)) as *mut TaskOnContextDispose
    );
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(TaskOnContextDispose, base.base_task)) as *mut rt::c_void);
}

unsafe extern "C" fn task_on_context_dispose_vtable_run(p0: *mut Task) {
    CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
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
                destroy: task_on_context_dispose_vtable_destroy,
                delete: task_on_context_dispose_vtable_delete,
                run: task_on_context_dispose_vtable_run,
            },
        },
    ));

impl Heap {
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
                    PerformHeapLimitCheck::new(true),
                    PerformIneffectiveMarkCompactCheck::new(true),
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
                function_ref::FunctionRef::<unsafe fn(usize) -> bool>::new::<AllocateExternalBackingStoreClosure>(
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

unsafe extern "C" fn activate_memory_reducer_task_vtable_destroy(p0: *mut Task) {
    ActivateMemoryReducerTask::destroy(
        (p0 as *mut u8).sub(offset_of!(ActivateMemoryReducerTask, base.base_task)) as *mut ActivateMemoryReducerTask
    )
}

unsafe extern "C" fn activate_memory_reducer_task_vtable_delete(p0: *mut Task) {
    ActivateMemoryReducerTask::destroy(
        (p0 as *mut u8).sub(offset_of!(ActivateMemoryReducerTask, base.base_task)) as *mut ActivateMemoryReducerTask
    );
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(ActivateMemoryReducerTask, base.base_task)) as *mut rt::c_void);
}

unsafe extern "C" fn activate_memory_reducer_task_vtable_run(p0: *mut Task) {
    CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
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
            destroy: activate_memory_reducer_task_vtable_destroy,
            delete: activate_memory_reducer_task_vtable_delete,
            run: activate_memory_reducer_task_vtable_run,
        },
    },
));

rt::forward!(ActivateMemoryReducerTask as ConstructWithHeap_2<Heap>: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

impl Heap {
    pub unsafe fn monotonically_increasing_time_in_ms(this: *const Self) -> f64 {
        let object = V8::get_current_platform();
        ((**(object as *const *const PlatformVtable)).monotonically_increasing_time)(object)
            * TimeConstants::MILLISECONDS_PER_SECOND as f64
    }
}

unsafe extern "C" fn memory_pressure_interrupt_task_vtable_destroy(p0: *mut Task) {
    MemoryPressureInterruptTask::destroy((p0 as *mut u8).sub(offset_of!(MemoryPressureInterruptTask, base.base_task))
        as *mut MemoryPressureInterruptTask)
}

unsafe extern "C" fn memory_pressure_interrupt_task_vtable_delete(p0: *mut Task) {
    MemoryPressureInterruptTask::destroy((p0 as *mut u8).sub(offset_of!(MemoryPressureInterruptTask, base.base_task))
        as *mut MemoryPressureInterruptTask);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(MemoryPressureInterruptTask, base.base_task)) as *mut rt::c_void);
}

unsafe extern "C" fn memory_pressure_interrupt_task_vtable_run(p0: *mut Task) {
    CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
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
            destroy: memory_pressure_interrupt_task_vtable_destroy,
            delete: memory_pressure_interrupt_task_vtable_delete,
            run: memory_pressure_interrupt_task_vtable_run,
        },
    },
));

rt::forward!(MemoryPressureInterruptTask as ConstructWithHeap_2<Heap>: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

impl Heap {
    pub unsafe fn add_near_heap_limit_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>,
        data: *mut rt::c_void,
    ) {
        let max_callbacks: usize = 100;
        check_lt_3!(
            vector::<PairFn, allocator<PairFn>>::size(&raw const (*this).near_heap_limit_callbacks),
            max_callbacks,
            c"near_heap_limit_callbacks_.size() < kMaxCallbacks"
        );
        for callback_data in rt::values(
            vector::<PairFn, allocator<PairFn>>::begin_mut(&raw mut (*this).near_heap_limit_callbacks).__i,
            vector::<PairFn, allocator<PairFn>>::end_mut(&raw mut (*this).near_heap_limit_callbacks).__i,
        ) {
            let _cmp = cmp_ne_impl_fn(callback_data.first, callback);
            rt::check!(_cmp, v8_fatal, c"callback_data.first != callback");
        }
        vector::<PairFn, allocator<PairFn>>::push_back_move(
            &raw mut (*this).near_heap_limit_callbacks,
            make_pair_fn::<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>(callback, data),
        );
    }

    pub unsafe fn remove_near_heap_limit_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>,
        heap_limit: usize,
    ) {
        let mut i: usize = 0;
        while i < vector::<PairFn, allocator<PairFn>>::size(&raw const (*this).near_heap_limit_callbacks) {
            if rt::fn_address(
                (*vector::<PairFn, allocator<PairFn>>::index_mut(&raw mut (*this).near_heap_limit_callbacks, i)).first,
            ) == rt::fn_address(callback)
            {
                vector::<PairFn, allocator<PairFn>>::erase_pair(
                    &raw mut (*this).near_heap_limit_callbacks,
                    __wrap_iter::<*const PairFn>::from_ptr(
                        vector::<PairFn, allocator<PairFn>>::begin_mut(&raw mut (*this).near_heap_limit_callbacks)
                            .add(i as isize),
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

    pub unsafe fn measure_memory(
        this: *mut Self,
        mut delegate: unique_ptr<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>>,
        execution: MeasureMemoryExecution,
    ) -> bool {
        let _delegate = rt::guard(&raw mut delegate);
        let _handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        rt::object!(VectorNativeContext, contexts = Self::find_all_native_contexts(this));
        rt::scoped!(VectorNativeContext, to_measure = VectorNativeContext::new());
        for current in
            rt::each(VectorNativeContext::begin_mut(contexts).__i, VectorNativeContext::end_mut(contexts).__i)
        {
            let object = delegate.arrow();
            if ((**(object as *const *const MeasureMemoryDelegateVtable)).should_measure)(
                object,
                rt::same_bytes(Utils::to_local::<NativeContext, v8_context::Context>(*current)),
            ) {
                VectorNativeContext::push_back_copy(&raw mut to_measure, *current);
            }
        }
        MemoryMeasurement::enqueue_request(
            (*this).memory_measurement.arrow(),
            unique_ptr::<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>>::new_move(&raw mut delegate),
            execution,
            &raw const to_measure,
        )
    }
}

impl Heap {
    /// Prepares the heap, setting up for deserialization.
    pub unsafe fn set_up(this: *mut Self, main_thread_local_heap: *mut LocalHeap) {
        (*this).main_thread_local_heap = main_thread_local_heap;
        (*this).heap_allocator = &raw mut (*main_thread_local_heap).heap_allocator;
        unique_ptr::<YoungPendingAllocations, default_delete<YoungPendingAllocations>>::assign_move_unique_ptr(
            &raw mut (*this).young_pending_allocations,
            &mut rt::scoped(make_unique_5::<Self, YoungPendingAllocations>(this)).0,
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
            if V8_FLAGS.log.to_bool() {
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
        unique_ptr::<CollectionBarrier, default_delete<CollectionBarrier>>::reset::<()>(
            &raw mut (*this).collection_barrier,
            p,
        );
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
        unique_ptr::<MemoryAllocator, default_delete<MemoryAllocator>>::reset::<()>(
            &raw mut (*this).memory_allocator,
            p_2,
        );
        let p_3 = rt::operator_new(size_of::<Sweeper>()) as *mut Sweeper;
        Sweeper::construct(p_3, this);
        unique_ptr::<Sweeper, default_delete<Sweeper>>::reset::<()>(&raw mut (*this).sweeper, p_3);
        let p_4 = rt::operator_new(size_of::<MarkCompactCollector>()) as *mut MarkCompactCollector;
        MarkCompactCollector::construct(p_4, this);
        unique_ptr::<MarkCompactCollector, default_delete<MarkCompactCollector>>::reset::<()>(
            &raw mut (*this).mark_compact_collector,
            p_4,
        );
        let p_5 = rt::operator_new(size_of::<ScavengerCollector>()) as *mut ScavengerCollector;
        ScavengerCollector::construct(p_5, this);
        unique_ptr::<ScavengerCollector, default_delete<ScavengerCollector>>::reset::<()>(
            &raw mut (*this).scavenger_collector,
            p_5,
        );
        let p_6 = rt::operator_new(size_of::<MinorMarkSweepCollector>()) as *mut MinorMarkSweepCollector;
        MinorMarkSweepCollector::construct(p_6, this);
        unique_ptr::<MinorMarkSweepCollector, default_delete<MinorMarkSweepCollector>>::reset::<()>(
            &raw mut (*this).minor_mark_sweep_collector,
            p_6,
        );
        let p_7 = rt::operator_new(size_of::<EphemeronRememberedSet>()) as *mut EphemeronRememberedSet;
        *p_7 = rt::zeroed!(EphemeronRememberedSet);
        EphemeronRememberedSet::construct(p_7);
        unique_ptr::<EphemeronRememberedSet, default_delete<EphemeronRememberedSet>>::reset::<()>(
            &raw mut (*this).ephemeron_remembered_set,
            p_7,
        );
        let p_8 = rt::operator_new(size_of::<IncrementalMarking>()) as *mut IncrementalMarking;
        IncrementalMarking::construct(
            p_8,
            this,
            MarkCompactCollector::weak_objects((*this).mark_compact_collector.arrow()),
        );
        unique_ptr::<IncrementalMarking, default_delete<IncrementalMarking>>::reset::<()>(
            &raw mut (*this).incremental_marking,
            p_8,
        );
        if V8_FLAGS.concurrent_marking.to_bool() || V8_FLAGS.parallel_marking.to_bool() {
            let p_9 = rt::operator_new(size_of::<ConcurrentMarking>()) as *mut ConcurrentMarking;
            ConcurrentMarking::construct(
                p_9,
                this,
                MarkCompactCollector::weak_objects((*this).mark_compact_collector.arrow()),
            );
            unique_ptr::<ConcurrentMarking, default_delete<ConcurrentMarking>>::reset::<()>(
                &raw mut (*this).concurrent_marking,
                p_9,
            );
        } else {
            let p_9 = rt::operator_new(size_of::<ConcurrentMarking>()) as *mut ConcurrentMarking;
            ConcurrentMarking::construct(p_9, this, std::ptr::null_mut::<WeakObjects>());
            unique_ptr::<ConcurrentMarking, default_delete<ConcurrentMarking>>::reset::<()>(
                &raw mut (*this).concurrent_marking,
                p_9,
            );
        }
        // Set up layout tracing callback.
        if V8_FLAGS.trace_gc_heap_layout.to_bool() {
            let mut gc_type = GC_TYPE_MARK_SWEEP_COMPACT;
            if !V8_FLAGS.trace_gc_heap_layout_ignore_minor_gc.to_bool() {
                gc_type = gc_type | GC_TYPE_SCAVENGE | GC_TYPE_MINOR_MARK_SWEEP;
            }
            Self::add_gc_prologue_callback(
                this,
                Some(HeapLayoutTracer::gc_prologue_print_heap_layout_c),
                gc_type,
                std::ptr::null_mut::<rt::c_void>(),
            );
            Self::add_gc_epilogue_callback(
                this,
                Some(HeapLayoutTracer::gc_epilogue_print_heap_layout_c),
                gc_type,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
    }
}

unsafe extern "C" fn stress_concurrent_allocation_task_vtable_destroy(p0: *mut Task) {
    StressConcurrentAllocationTask::destroy(
        (p0 as *mut u8).sub(offset_of!(StressConcurrentAllocationTask, base.base_task))
            as *mut StressConcurrentAllocationTask,
    )
}

unsafe extern "C" fn stress_concurrent_allocation_task_vtable_delete(p0: *mut Task) {
    StressConcurrentAllocationTask::destroy(
        (p0 as *mut u8).sub(offset_of!(StressConcurrentAllocationTask, base.base_task))
            as *mut StressConcurrentAllocationTask,
    );
    rt::operator_delete(
        (p0 as *mut u8).sub(offset_of!(StressConcurrentAllocationTask, base.base_task)) as *mut rt::c_void
    );
}

unsafe extern "C" fn stress_concurrent_allocation_task_vtable_run(p0: *mut Task) {
    CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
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
            destroy: stress_concurrent_allocation_task_vtable_destroy,
            delete: stress_concurrent_allocation_task_vtable_delete,
            run: stress_concurrent_allocation_task_vtable_run,
        },
    },
));

pub unsafe extern "C" fn return_null_c() -> usize { return_null() }

impl Heap {
    /// Sets up the heap memory without creating any objects.
    pub unsafe fn set_up_spaces(this: *mut Self) {
        // Ensure SetUpFromReadOnlySpace has been ran.
        if FlagValues::STICKY_MARK_BITS.to_bool() {
            unique_ptr::<Space, default_delete<Space>>::assign::<StickySpace, default_delete<StickySpace>>(
                &raw mut (*this).space[AllocationSpace::OLD_SPACE as usize],
                &mut rt::scoped(make_unique_sticky_space(this)).0,
            );
            (*this).old_space = (*this).space[AllocationSpace::OLD_SPACE as usize].get() as *mut OldSpace;
        } else {
            unique_ptr::<Space, default_delete<Space>>::assign::<OldSpace, default_delete<OldSpace>>(
                &raw mut (*this).space[AllocationSpace::OLD_SPACE as usize],
                &mut rt::scoped(make_unique_heap::<OldSpace>(this)).0,
            );
            (*this).old_space = (*this).space[AllocationSpace::OLD_SPACE as usize].get() as *mut OldSpace;
        }
        if !FlagValues::SINGLE_GENERATION.to_bool() {
            if !FlagValues::STICKY_MARK_BITS.to_bool() {
                if V8_FLAGS.minor_ms.to_bool() {
                    unique_ptr::<Space, default_delete<Space>>::assign::<PagedNewSpace, default_delete<PagedNewSpace>>(
                        &raw mut (*this).space[AllocationSpace::NEW_SPACE as usize],
                        &mut rt::scoped(make_unique_paged_new_space(
                            this,
                            (*this).initial_semispace_size,
                            (*this).min_semi_space_size,
                            (*this).max_semi_space_size,
                        ))
                        .0,
                    );
                } else {
                    unique_ptr::<Space, default_delete<Space>>::assign::<
                        SemiSpaceNewSpace,
                        default_delete<SemiSpaceNewSpace>,
                    >(
                        &raw mut (*this).space[AllocationSpace::NEW_SPACE as usize],
                        &mut rt::scoped(make_unique_semi_space_new_space(
                            this,
                            (*this).initial_semispace_size,
                            (*this).min_semi_space_size,
                            (*this).max_semi_space_size,
                        ))
                        .0,
                    );
                }
                (*this).new_space = (*this).space[AllocationSpace::NEW_SPACE as usize].get() as *mut NewSpace;
            }
            unique_ptr::<Space, default_delete<Space>>::assign::<
                NewLargeObjectSpace,
                default_delete<NewLargeObjectSpace>,
            >(
                &raw mut (*this).space[AllocationSpace::NEW_LO_SPACE as usize],
                &mut rt::scoped(make_unique_new_large_object_space(this, Self::new_space_capacity(this))).0,
            );
            (*this).new_lo_space =
                (*this).space[AllocationSpace::NEW_LO_SPACE as usize].get() as *mut NewLargeObjectSpace;
        }
        unique_ptr::<Space, default_delete<Space>>::assign::<CodeSpace, default_delete<CodeSpace>>(
            &raw mut (*this).space[AllocationSpace::CODE_SPACE as usize],
            &mut rt::scoped(make_unique_heap::<CodeSpace>(this)).0,
        );
        (*this).code_space = (*this).space[AllocationSpace::CODE_SPACE as usize].get() as *mut CodeSpace;
        unique_ptr::<Space, default_delete<Space>>::assign::<OldLargeObjectSpace, default_delete<OldLargeObjectSpace>>(
            &raw mut (*this).space[AllocationSpace::LO_SPACE as usize],
            &mut rt::scoped(make_unique_heap::<OldLargeObjectSpace>(this)).0,
        );
        (*this).lo_space = (*this).space[AllocationSpace::LO_SPACE as usize].get() as *mut OldLargeObjectSpace;
        unique_ptr::<Space, default_delete<Space>>::assign::<CodeLargeObjectSpace, default_delete<CodeLargeObjectSpace>>(
            &raw mut (*this).space[AllocationSpace::CODE_LO_SPACE as usize],
            &mut rt::scoped(make_unique_heap::<CodeLargeObjectSpace>(this)).0,
        );
        (*this).code_lo_space =
            (*this).space[AllocationSpace::CODE_LO_SPACE as usize].get() as *mut CodeLargeObjectSpace;
        unique_ptr::<Space, default_delete<Space>>::assign::<TrustedSpace, default_delete<TrustedSpace>>(
            &raw mut (*this).space[AllocationSpace::TRUSTED_SPACE as usize],
            &mut rt::scoped(make_unique_heap::<TrustedSpace>(this)).0,
        );
        (*this).trusted_space = (*this).space[AllocationSpace::TRUSTED_SPACE as usize].get() as *mut TrustedSpace;
        unique_ptr::<Space, default_delete<Space>>::assign::<
            TrustedLargeObjectSpace,
            default_delete<TrustedLargeObjectSpace>,
        >(
            &raw mut (*this).space[AllocationSpace::TRUSTED_LO_SPACE as usize],
            &mut rt::scoped(make_unique_heap::<TrustedLargeObjectSpace>(this)).0,
        );
        (*this).trusted_lo_space =
            (*this).space[AllocationSpace::TRUSTED_LO_SPACE as usize].get() as *mut TrustedLargeObjectSpace;
        if Isolate::is_shared_space_isolate(Self::isolate(this)) {
            unique_ptr::<Space, default_delete<Space>>::assign::<SharedSpace, default_delete<SharedSpace>>(
                &raw mut (*this).space[AllocationSpace::SHARED_SPACE as usize],
                &mut rt::scoped(make_unique_heap::<SharedSpace>(this)).0,
            );
            (*this).shared_space = (*this).space[AllocationSpace::SHARED_SPACE as usize].get() as *mut SharedSpace;
            unique_ptr::<Space, default_delete<Space>>::assign::<
                SharedLargeObjectSpace,
                default_delete<SharedLargeObjectSpace>,
            >(
                &raw mut (*this).space[AllocationSpace::SHARED_LO_SPACE as usize],
                &mut rt::scoped(make_unique_heap::<SharedLargeObjectSpace>(this)).0,
            );
            (*this).shared_lo_space =
                (*this).space[AllocationSpace::SHARED_LO_SPACE as usize].get() as *mut SharedLargeObjectSpace;
            unique_ptr::<Space, default_delete<Space>>::assign::<SharedTrustedSpace, default_delete<SharedTrustedSpace>>(
                &raw mut (*this).space[AllocationSpace::SHARED_TRUSTED_SPACE as usize],
                &mut rt::scoped(make_unique_heap::<SharedTrustedSpace>(this)).0,
            );
            (*this).shared_trusted_space =
                (*this).space[AllocationSpace::SHARED_TRUSTED_SPACE as usize].get() as *mut SharedTrustedSpace;
            unique_ptr::<Space, default_delete<Space>>::assign::<
                SharedTrustedLargeObjectSpace,
                default_delete<SharedTrustedLargeObjectSpace>,
            >(
                &raw mut (*this).space[AllocationSpace::SHARED_TRUSTED_LO_SPACE as usize],
                &mut rt::scoped(make_unique_heap::<SharedTrustedLargeObjectSpace>(this)).0,
            );
            (*this).shared_trusted_lo_space = (*this).space[AllocationSpace::SHARED_TRUSTED_LO_SPACE as usize].get()
                as *mut SharedTrustedLargeObjectSpace;
        }
        if Isolate::has_shared_space(Self::isolate(this)) {
            let heap = Isolate::heap_mut(Isolate::shared_space_isolate(Self::isolate(this)));
            (*this).shared_allocation_space = (*heap).shared_space as *mut PagedSpace;
            (*this).shared_lo_allocation_space = (*heap).shared_lo_space as *mut OldLargeObjectSpace;
            (*this).shared_trusted_allocation_space = (*heap).shared_trusted_space;
            (*this).shared_trusted_lo_allocation_space = (*heap).shared_trusted_lo_space;
        }
        LocalHeap::set_up_main_thread(Self::main_thread_local_heap(this));
        let startup_time = TimeTicks::now();
        let p = rt::operator_new(size_of::<GCTracer>()) as *mut GCTracer;
        GCTracer::construct(p, this, startup_time, GarbageCollectionReason::Unknown);
        unique_ptr::<GCTracer, default_delete<GCTracer>>::reset::<()>(&raw mut (*this).tracer, p);
        let p_2 = rt::operator_new(size_of::<ArrayBufferSweeper>()) as *mut ArrayBufferSweeper;
        ArrayBufferSweeper::construct(p_2, this);
        unique_ptr::<ArrayBufferSweeper, default_delete<ArrayBufferSweeper>>::reset::<()>(
            &raw mut (*this).array_buffer_sweeper,
            p_2,
        );
        let p_3 = rt::operator_new(size_of::<MemoryMeasurement>()) as *mut MemoryMeasurement;
        MemoryMeasurement::construct(p_3, Self::isolate(this));
        unique_ptr::<MemoryMeasurement, default_delete<MemoryMeasurement>>::reset::<()>(
            &raw mut (*this).memory_measurement,
            p_3,
        );
        if V8_FLAGS.memory_reducer.to_bool() {
            unique_ptr::<MemoryReducerBase, default_delete<MemoryReducerBase>>::assign_move::<(), (), ()>(
                &raw mut (*this).memory_reducer,
                &mut rt::scoped(MemoryReducerBase::create(this)).0,
            );
        }
        if TracingFlags::is_gc_stats_enabled() {
            let p_4 = rt::operator_new(size_of::<ObjectStats>()) as *mut ObjectStats;
            ObjectStats::construct(p_4, this);
            unique_ptr::<ObjectStats, default_delete<ObjectStats>>::reset::<()>(
                &raw mut (*this).live_object_stats,
                p_4,
            );
            let p_5 = rt::operator_new(size_of::<ObjectStats>()) as *mut ObjectStats;
            ObjectStats::construct(p_5, this);
            unique_ptr::<ObjectStats, default_delete<ObjectStats>>::reset::<()>(
                &raw mut (*this).dead_object_stats,
                p_5,
            );
        }
        if AllocationTrackerForDebugging::is_needed() {
            unique_ptr::<AllocationTrackerForDebugging, default_delete<AllocationTrackerForDebugging>>::assign_move::<
                (),
                (),
                (),
            >(
                &raw mut (*this).allocation_tracker_for_debugging,
                &mut rt::scoped(make_unique_5::<Self, AllocationTrackerForDebugging>(this)).0,
            );
        }
        if V8_FLAGS.log.to_bool() {
            V8FileLogger::int_ptr_t_event(
                Isolate::v8_file_logger((*this).isolate),
                c"heap-capacity".as_ptr(),
                Self::capacity(this) as isize,
            );
        }
        if V8_FLAGS.log.to_bool() {
            V8FileLogger::int_ptr_t_event(
                Isolate::v8_file_logger((*this).isolate),
                c"heap-available".as_ptr(),
                Self::available(this) as isize,
            );
        }
        Self::set_get_externally_allocated_memory_in_bytes_callback(this, Some(return_null_c));
        if !Self::new_space(this).is_null() || FlagValues::STICKY_MARK_BITS.to_bool() {
            let p_4 = rt::operator_new(size_of::<MinorGCJob>()) as *mut MinorGCJob;
            MinorGCJob::construct(p_4, this);
            unique_ptr::<MinorGCJob, default_delete<MinorGCJob>>::reset::<()>(&raw mut (*this).minor_gc_job, p_4);
        }
        if V8_FLAGS.stress_marking.to_u32() > 0 {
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
        if V8_FLAGS.memory_balancer.to_bool() {
            let p_4 = rt::operator_new(size_of::<MemoryBalancer>()) as *mut MemoryBalancer;
            MemoryBalancer::construct(p_4, this, startup_time);
            unique_ptr::<MemoryBalancer, default_delete<MemoryBalancer>>::reset_ptr_2(&raw mut (*this).mb, p_4);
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

    pub unsafe fn add_gc_prologue_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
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
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        GCCallbacks::remove(&raw mut (*this).gc_prologue_callbacks, callback, data);
    }

    pub unsafe fn add_gc_epilogue_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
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
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        GCCallbacks::remove(&raw mut (*this).gc_epilogue_callbacks, callback, data);
    }
}

rt::forward!(UnreachableObjectsFilter as ConstructWithHeap_2<Heap>: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

pub unsafe fn strong_root_allocator_base_construct_for_cxx(i0: usize, i1: usize) -> usize {
    StrongRootAllocatorBase::construct(i0 as *mut StrongRootAllocatorBase, i1 as *mut LocalHeap);
    0
}

pub unsafe fn strong_root_allocator_base_construct_for_cxx_isolate(i0: usize, i1: usize) -> usize {
    StrongRootAllocatorBase::construct_from_isolate(i0 as *mut StrongRootAllocatorBase, i1 as *mut Isolate);
    0
}

pub unsafe fn strong_root_allocator_base_construct_for_cxx_isolate_2(i0: usize, i1: usize) -> usize {
    StrongRootAllocatorBase::construct_from_isolate_2(
        i0 as *mut StrongRootAllocatorBase,
        i1 as *mut v8_isolate::Isolate,
    );
    0
}

pub unsafe fn strong_root_allocator_base_construct_for_cxx_local_isolate(i0: usize, i1: usize) -> usize {
    StrongRootAllocatorBase::construct_from_local_isolate(i0 as *mut StrongRootAllocatorBase, i1 as *mut LocalIsolate);
    0
}

pub unsafe fn strong_root_allocator_base_allocate_impl_for_cxx(i0: usize, i1: usize) -> usize {
    let r = StrongRootAllocatorBase::allocate_impl(i0 as *mut StrongRootAllocatorBase, i1 as usize);
    r as usize
}

pub unsafe fn strong_root_allocator_base_deallocate_impl_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    StrongRootAllocatorBase::deallocate_impl(i0 as *mut StrongRootAllocatorBase, i1 as *mut usize, i2 as usize);
    0
}
