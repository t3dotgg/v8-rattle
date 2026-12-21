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
use crate::lib::iterator::WrapIterFnPair;
use crate::lib::utility::make_pair_fn;
use crate::lib::vector::VectorFnPair;
use crate::src::base::logging::unreachable;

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
    pub near_heap_limit_callbacks: VectorFnPair,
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

impl Heap {
    #[inline]
    pub unsafe fn set_get_externally_allocated_memory_in_bytes_callback(
        &self,
        callback: Option<unsafe extern "C" fn() -> usize>,
    ) {
        self.m().external_memory_callback = callback;
    }
}

impl Heap {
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
        self.m().near_heap_limit_callbacks = VectorFnPair::new();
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
        let object = TraceEventHelper::get_tracing_controller();
        self.m().gc_tracing_category_enabled = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
            .get_category_group_enabled)(
            object.raw(), c"disabled-by-default-v8.gc".as_ptr()
        ));
        let object_2 = TraceEventHelper::get_tracing_controller();
        self.m().gc_extra_tracing_category_enabled = Ptr::new(((*object_2.cast::<Ptr<TracingControllerVtable>>())
            .get_category_group_enabled)(
            object_2.raw(),
            c"disabled-by-default-v8.gc_extra".as_ptr(),
        ));
        self.m().notify_context_disposed_counter = 1;
        self.set_native_contexts_list(TaggedObject::from_tagged_impl(Smi::zero().base));
        // Put a dummy entry in the remembered pages so we can find the list the
        // minidump even if there are no real unmapped pages.
        self.remember_unmapped_page(NULL_ADDRESS, false);
    }
}

impl TaskOnContextDispose {
    #[inline]
    pub unsafe fn try_post_job(heap: Ptr<Heap>, id: usize, gc_count: GCEpoch) {
        rt::scoped!(shared_ptr<TaskRunner>, task_runner = heap.get_foreground_task_runner(TaskPriority::UserVisible));
        let object = task_runner.arrow();
        let non_nestable_tasks_enabled: bool =
            ((*object.cast::<Ptr<TaskRunnerVtable>>()).non_nestable_tasks_enabled)(object.raw());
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
}

unsafe extern "C" fn task_on_context_dispose_vtable_destroy(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(TaskOnContextDispose, base.base_task))
        .cast::<TaskOnContextDispose>()
        .destroy()
}

unsafe extern "C" fn task_on_context_dispose_vtable_delete(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(TaskOnContextDispose, base.base_task))
        .cast::<TaskOnContextDispose>()
        .destroy();
    rt::operator_delete(
        Ptr::new(p0 as *mut u8).sub(offset_of!(TaskOnContextDispose, base.base_task)).cast::<rt::c_void>(),
    );
}

unsafe extern "C" fn task_on_context_dispose_vtable_run(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
}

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
                destroy: task_on_context_dispose_vtable_destroy,
                delete: task_on_context_dispose_vtable_delete,
                run: task_on_context_dispose_vtable_run,
            },
        },
    ));

impl Heap {
    pub unsafe fn allocate_external_backing_store(
        &self,
        allocate: Ptr<function_2<usize, *mut rt::c_void>>,
        mut byte_length: usize,
    ) -> Ptr<rt::c_void> {
        let object = self.isolate().array_buffer_allocator();
        let max: usize = ((*object.cast::<Ptr<ArrayBufferAllocatorVtable>>()).max_allocation_size)(object.raw());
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

unsafe extern "C" fn activate_memory_reducer_task_vtable_destroy(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(ActivateMemoryReducerTask, base.base_task))
        .cast::<ActivateMemoryReducerTask>()
        .destroy()
}

unsafe extern "C" fn activate_memory_reducer_task_vtable_delete(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(ActivateMemoryReducerTask, base.base_task))
        .cast::<ActivateMemoryReducerTask>()
        .destroy();
    rt::operator_delete(
        Ptr::new(p0 as *mut u8).sub(offset_of!(ActivateMemoryReducerTask, base.base_task)).cast::<rt::c_void>(),
    );
}

unsafe extern "C" fn activate_memory_reducer_task_vtable_run(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
}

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
            destroy: activate_memory_reducer_task_vtable_destroy,
            delete: activate_memory_reducer_task_vtable_delete,
            run: activate_memory_reducer_task_vtable_run,
        },
    },
));

impl Heap {
    pub unsafe fn monotonically_increasing_time_in_ms(&self) -> f64 {
        let object = V8::get_current_platform();
        ((*object.cast::<Ptr<PlatformVtable>>()).monotonically_increasing_time)(object.raw())
            * TimeConstants::MILLISECONDS_PER_SECOND as f64
    }
}

unsafe extern "C" fn memory_pressure_interrupt_task_vtable_destroy(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(MemoryPressureInterruptTask, base.base_task))
        .cast::<MemoryPressureInterruptTask>()
        .destroy()
}

unsafe extern "C" fn memory_pressure_interrupt_task_vtable_delete(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(MemoryPressureInterruptTask, base.base_task))
        .cast::<MemoryPressureInterruptTask>()
        .destroy();
    rt::operator_delete(
        Ptr::new(p0 as *mut u8).sub(offset_of!(MemoryPressureInterruptTask, base.base_task)).cast::<rt::c_void>(),
    );
}

unsafe extern "C" fn memory_pressure_interrupt_task_vtable_run(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
}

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
            destroy: memory_pressure_interrupt_task_vtable_destroy,
            delete: memory_pressure_interrupt_task_vtable_delete,
            run: memory_pressure_interrupt_task_vtable_run,
        },
    },
));

impl Heap {
    pub unsafe fn add_near_heap_limit_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>,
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
        self.near_heap_limit_callbacks.push_back_move(make_pair_fn::<rt::c_void, usize, usize, usize>(callback, data));
    }

    pub unsafe fn remove_near_heap_limit_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>,
        heap_limit: usize,
    ) {
        let mut i: usize = 0;
        while i < self.near_heap_limit_callbacks.size() {
            if rt::fn_address(self.near_heap_limit_callbacks.index_mut(i).first) == rt::fn_address(callback) {
                self.near_heap_limit_callbacks
                    .erase_pair(WrapIterFnPair::from_ptr(self.near_heap_limit_callbacks.begin_mut().add(i as isize)));
                if heap_limit != 0 {
                    self.restore_heap_limit(heap_limit);
                }
                return;
            }
            i += 1;
        }
        unreachable!()
    }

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
            let object = delegate.arrow();
            if ((*object.cast::<Ptr<MeasureMemoryDelegateVtable>>()).should_measure)(
                object.raw(),
                rt::same_bytes(Utils::to_local::<NativeContext, _, v8_context::Context>(*current)),
            ) {
                to_measure.push_back_copy(*current);
            }
        }
        self.memory_measurement.enqueue_request(unique_ptr::new_move(delegate.p()), execution, to_measure.p())
    }
}

impl Heap {
    /// Prepares the heap, setting up for deserialization.
    pub unsafe fn set_up(&self, main_thread_local_heap: Ptr<LocalHeap>) {
        self.m().main_thread_local_heap = main_thread_local_heap;
        self.m().heap_allocator = main_thread_local_heap.heap_allocator.p();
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
                Some(HeapLayoutTracer::gc_prologue_print_heap_layout_c),
                gc_type,
                Ptr::null(),
            );
            self.add_gc_epilogue_callback(
                Some(HeapLayoutTracer::gc_epilogue_print_heap_layout_c),
                gc_type,
                Ptr::null(),
            );
        }
    }
}

unsafe extern "C" fn stress_concurrent_allocation_task_vtable_destroy(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(StressConcurrentAllocationTask, base.base_task))
        .cast::<StressConcurrentAllocationTask>()
        .destroy()
}

unsafe extern "C" fn stress_concurrent_allocation_task_vtable_delete(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(StressConcurrentAllocationTask, base.base_task))
        .cast::<StressConcurrentAllocationTask>()
        .destroy();
    rt::operator_delete(
        Ptr::new(p0 as *mut u8).sub(offset_of!(StressConcurrentAllocationTask, base.base_task)).cast::<rt::c_void>(),
    );
}

unsafe extern "C" fn stress_concurrent_allocation_task_vtable_run(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
}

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
            destroy: stress_concurrent_allocation_task_vtable_destroy,
            delete: stress_concurrent_allocation_task_vtable_delete,
            run: stress_concurrent_allocation_task_vtable_run,
        },
    },
));

pub unsafe extern "C" fn return_null_c() -> usize { return_null() }

impl Heap {
    /// Sets up the heap memory without creating any objects.
    pub unsafe fn set_up_spaces(&self) {
        // Ensure SetUpFromReadOnlySpace has been ran.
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
        self.set_get_externally_allocated_memory_in_bytes_callback(Some(return_null_c));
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

    pub unsafe fn get_foreground_task_runner(&self, priority: TaskPriority) -> shared_ptr<TaskRunner> {
        let object = V8::get_current_platform();
        rt::same_bytes(((*object.cast::<Ptr<PlatformVtable>>()).get_foreground_task_runner)(
            object.raw(),
            self.isolate().raw() as *mut v8_isolate::Isolate,
            priority as u8,
        ))
    }

    pub unsafe fn add_gc_prologue_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        gc_type: GCType,
        data: Ptr<rt::c_void>,
    ) {
        self.gc_prologue_callbacks.add(callback, self.isolate().cast(), gc_type, data);
    }

    pub unsafe fn remove_gc_prologue_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        self.gc_prologue_callbacks.remove(callback, data);
    }

    pub unsafe fn add_gc_epilogue_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        gc_type: GCType,
        data: Ptr<rt::c_void>,
    ) {
        self.gc_epilogue_callbacks.add(callback, self.isolate().cast(), gc_type, data);
    }

    pub unsafe fn remove_gc_epilogue_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        self.gc_epilogue_callbacks.remove(callback, data);
    }
}

pub unsafe fn strong_root_allocator_base_construct_for_cxx(i0: usize, i1: usize) -> usize {
    StrongRootAllocatorBase::construct(
        rt::this(Ptr::new(i0 as *mut StrongRootAllocatorBase)),
        Ptr::new(i1 as *mut LocalHeap),
    );
    0
}

pub unsafe fn strong_root_allocator_base_construct_for_cxx_isolate(i0: usize, i1: usize) -> usize {
    StrongRootAllocatorBase::construct_from_isolate(
        rt::this(Ptr::new(i0 as *mut StrongRootAllocatorBase)),
        Ptr::new(i1 as *mut Isolate),
    );
    0
}

pub unsafe fn strong_root_allocator_base_construct_for_cxx_isolate_2(i0: usize, i1: usize) -> usize {
    StrongRootAllocatorBase::construct_from_isolate_2(
        rt::this(Ptr::new(i0 as *mut StrongRootAllocatorBase)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
    );
    0
}

pub unsafe fn strong_root_allocator_base_construct_for_cxx_local_isolate(i0: usize, i1: usize) -> usize {
    StrongRootAllocatorBase::construct_from_local_isolate(
        rt::this(Ptr::new(i0 as *mut StrongRootAllocatorBase)),
        Ptr::new(i1 as *mut LocalIsolate),
    );
    0
}

pub unsafe fn strong_root_allocator_base_allocate_impl_for_cxx(i0: usize, i1: usize) -> usize {
    let r = StrongRootAllocatorBase::allocate_impl(rt::this(Ptr::new(i0 as *mut StrongRootAllocatorBase)), i1 as usize);
    r.raw() as usize
}

pub unsafe fn strong_root_allocator_base_deallocate_impl_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    StrongRootAllocatorBase::deallocate_impl(
        rt::this(Ptr::new(i0 as *mut StrongRootAllocatorBase)),
        Ptr::new(i1 as *mut usize),
        i2 as usize,
    );
    0
}
