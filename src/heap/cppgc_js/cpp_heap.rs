// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/cpp-heap.cc, src/heap/cppgc-js/cpp-heap.h

use crate::include::{v8_cppgc, v8_isolate};
use crate::include::cppgc::platform;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType, StackStartMarker, StackSupport};
use crate::include::cppgc::heap_consistency::{DisallowGarbageCollectionScope, NoGarbageCollectionScope};
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::heap_statistics::{DetailLevel, HeapStatistics};
use crate::include::cppgc::platform::AllocationSampler;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_callbacks::{GC_CALLBACK_SCHEDULE_IDLE_GARBAGE_COLLECTION, NO_GC_CALLBACK_FLAGS};
use crate::include::v8_cppgc::{CppHeapCreateParams, CustomSpaceStatisticsReceiver};
use crate::include::v8_internal::KB;
use crate::include::v8_isolate::GarbageCollectionType;
use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::include::v8_metrics::{
    GarbageCollectionFullMainThreadBatchedIncrementalMark, GarbageCollectionFullMainThreadBatchedIncrementalSweep,
    GarbageCollectionFullMainThreadIncrementalMark, GarbageCollectionFullMainThreadIncrementalSweep, RecorderContextId,
};
use crate::include::v8_platform::{
    JobHandle, JobTask, PageAllocator, Platform, Task, TaskPriority, TaskRunner, TracingController,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::absl::functional::function_ref;
use crate::lib::algorithm::min;
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::memory::{
    ConstructWithIsolate_2, Delete, allocator, default_delete, make_shared, make_unique, make_unique_8,
    make_unique_with_args_2, shared_ptr, unique_ptr,
};
use crate::lib::numeric::accumulate_base_page;
use crate::lib::optional::{
    NULLOPT, OptionalDestructBaseTrue, OptionalSweepingOnMutatorThreadForGlobalHandlesScope,
    OptionalWeakProcessingForGlobalHandlesScope, __optional_destruct_base, __optional_storage_base, optional,
};
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_138_VALUE, SOURCE_LOCATION_IMPL_189_VALUE, SOURCE_LOCATION_IMPL_645_VALUE, source_location,
};
use crate::lib::string::string;
use crate::lib::type_traits::Call_2;
use crate::lib::vector::{VectorCustomSpaceBase, vector};
use crate::src::base::flags::{Flags, GCFlags, bitand_4};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::{check, check_null, unimplemented, v8_fatal};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::{PerformHeapLimitCheck, PerformIneffectiveMarkCompactCheck};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::common::assert_scope::{DisallowJSObjectModification, DisallowJavascriptExecution};
use crate::src::common::globals::{AllocationSpace, AllocationType, GarbageCollectionReason};
use crate::src::copies::lib::memory::{
    make_unique_collect_custom_space_statistics_at_last_gc_task, make_unique_concurrent_unified_heap_marking_visitor,
    make_unique_cpp_heap, make_unique_embedder_stack_state_scope, make_unique_metric_recorder_adapter,
    make_unique_minor_gc_heap_growing, make_unique_sweeping_on_mutator_thread_for_global_handles_observer,
    make_unique_unified_heap_marker,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::v8threads::ThreadManager;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::base::incremental_marking_schedule::IncrementalMarkingSchedule;
use crate::src::heap::base::stack::{Stack, StackVisitor, StackVisitorVtable};
use crate::src::heap::cppgc_internal::compactor::Compactor;
use crate::src::heap::cppgc_internal::concurrent_marker::ConcurrentMarkerBase;
use crate::src::heap::cppgc_internal::garbage_collector::{GarbageCollector, GarbageCollectorVtable};
use crate::src::heap::cppgc_internal::globals::{MB, PAGE_SIZE};
use crate::src::heap::cppgc_internal::heap_base::{
    ClassNameAsHeapObjectNameScope, HeapBase, MoveListener, MoveListenerVtable,
};
use crate::src::heap::cppgc_internal::heap_config::{
    CollectionType, CompactableSpaceHandling, FreeMemoryHandling, GCConfig, IsForcedGC, MarkingConfig, SweepingConfig,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::heap_space::BaseSpace;
use crate::src::heap::cppgc_internal::marker::{MarkerBase, MarkerBaseWriteBarrierType};
use crate::src::heap::cppgc_internal::marking_state::{ConcurrentMarkingState, MarkingStateBase, MutatorMarkingState};
use crate::src::heap::cppgc_internal::marking_visitor::ConservativeMarkingVisitor;
use crate::src::heap::cppgc_internal::marking_worklists::MarkingWorklists;
use crate::src::heap::cppgc_internal::metric_recorder::{
    GCCycle, GCCycleType, MainThreadIncrementalMark, MainThreadIncrementalSweep, MetricRecorder,
};
use crate::src::heap::cppgc_internal::object_allocator::{AllocationHandle, ObjectAllocator};
use crate::src::heap::cppgc_internal::platform::{
    FatalOutOfMemoryHandler, get_global_oom_handler, get_global_page_allocator,
};
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::stats_collector::{
    InternalScope, ScopeContext, StatsCollector, StatsCollectorAllocationObserver,
    StatsCollectorAllocationObserverVtable, StatsCollectorScopeId, TraceCategory,
};
use crate::src::heap::cppgc_internal::sweeper::{Sweeper, SweepingOnMutatorThreadObserver};
use crate::src::heap::cppgc_internal::unmarker::SequentialUnmarker;
use crate::src::heap::cppgc_internal::visitor::ConservativeTracingVisitor;
use crate::src::heap::cppgc_js::cpp_marking_state::CppMarkingState;
use crate::src::heap::cppgc_js::cross_heap_remembered_set::CrossHeapRememberedSet;
use crate::src::heap::cppgc_js::unified_heap_marking_state::UnifiedHeapMarkingState;
use crate::src::heap::cppgc_js::unified_heap_marking_visitor::{
    ConcurrentUnifiedHeapMarkingVisitor, MutatorUnifiedHeapMarkingVisitor,
};
use crate::src::heap::gc_tracer::GCTracer;
use crate::src::heap::heap::{EmbedderStackStateOrigin, EmbedderStackStateScope, GCFlag, Heap};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::mark_compact::MarkCompactCollector;
use crate::src::heap::marking_worklist::MarkingWorklistsLocal;
use crate::src::heap::minor_mark_sweep::MinorMarkSweepCollector;
use crate::src::heap::traced_handles_marking_visitor::ConservativeTracedHandlesMarkingVisitor;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::logging::metrics::Recorder;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::tagged::TaggedUnion;
use crate::src::objects::union::UnionCppGCManagedBase;
use crate::src::profiler::heap_profiler::{HeapProfiler, HeapProfilerNativeMoveListener};
use rt::offset_of;

/// A C++ heap implementation used with V8 to implement unified heap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeap {
    pub base_heap_base: HeapBase,
    pub base_cpp_heap: v8_cppgc::CppHeap,
    pub base_allocation_observer: StatsCollectorAllocationObserver,
    pub base_garbage_collector: GarbageCollector,
    pub isolate: *mut Isolate,
    pub heap: *mut Heap,
    /// Token to indicate that the isolate is alive. The token is only reset to
    /// false when the CppHeap gets released from the isolate. Otherwise, the
    /// CppHeap dies together with the isolate, and therefore the token never has
    /// to be set to false.
    pub isolate_alive_token: shared_ptr<bool>,
    pub marking_done: bool,
    /// |collection_type| is initialized when marking is in progress.
    pub collection_type: optional<CollectionType>,
    pub current_gc_flags: Flags<GarbageCollectionFlagValues, u8>,
    pub minor_gc_heap_growing: unique_ptr<MinorGCHeapGrowing, default_delete<MinorGCHeapGrowing>>,
    pub cross_heap_remembered_set: CrossHeapRememberedSet,
    pub sweeping_on_mutator_thread_observer:
        unique_ptr<SweepingOnMutatorThreadObserver, default_delete<SweepingOnMutatorThreadObserver>>,
    /// Buffered allocated bytes. Reporting allocated bytes to V8 can trigger a GC
    /// atomic pause. Allocated bytes are buffer in case this is temporarily
    /// prohibited.
    pub buffered_allocated_bytes: isize,
    pub in_detached_testing_mode: bool,
    pub force_incremental_marking_for_testing: bool,
    pub force_incremental_sweeping_for_testing: bool,
    pub is_in_v8_marking_step: bool,
    /// Used size of objects. Reported to V8's regular heap growing strategy.
    pub used_size: atomic<usize, AtomicBaseTrue<usize>>,
    /// Total bytes allocated. Monotonically increasing value. Used to
    /// approximate allocation rate.
    pub allocated_size: usize,
    /// Limit for |allocated_size| in bytes to avoid checking for starting a GC
    /// on each increment.
    pub allocated_size_limit_for_check: usize,
    pub detached_override_stack_state: optional<EmbedderStackState>,
    pub override_stack_state_scope: unique_ptr<EmbedderStackStateScope, default_delete<EmbedderStackStateScope>>,
    /// Use standalone RNG to avoid initialization order dependency.
    pub allocation_timeout_rng: optional<RandomNumberGenerator>,
    pub is_detached: bool,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GarbageCollectionFlagValues {
    NoFlags = 0,
    ReduceMemory = 1 << 1,
    Forced = 1 << 2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderAdapter {
    pub base: MetricRecorder,
    pub cpp_heap: *mut CppHeap,
    pub incremental_mark_batched_events: GarbageCollectionFullMainThreadBatchedIncrementalMark,
    pub incremental_sweep_batched_events: GarbageCollectionFullMainThreadBatchedIncrementalSweep,
    pub last_full_gc_event: optional<GCCycle>,
    pub last_young_gc_event: optional<GCCycle>,
    pub last_incremental_mark_event: optional<MainThreadIncrementalMark>,
}

impl MetricRecorderAdapter {
    pub const MAX_BATCHED_EVENTS: i32 = 16;

    #[inline]
    pub unsafe fn construct(this: *mut Self, cpp_heap: *mut CppHeap) {
        *(this as *mut MetricRecorder) = MetricRecorder::new();
        (*this).base.vptr = rt::table!(METRIC_RECORDER_ADAPTER_VTABLE);
        (*this).cpp_heap = cpp_heap;
        (*this).incremental_mark_batched_events = GarbageCollectionFullMainThreadBatchedIncrementalMark::new();
        (*this).incremental_sweep_batched_events = GarbageCollectionFullMainThreadBatchedIncrementalSweep::new();
        optional::<GCCycle>::construct(&raw mut (*this).last_full_gc_event);
        optional::<GCCycle>::construct(&raw mut (*this).last_young_gc_event);
        (*this).last_incremental_mark_event = optional::<MainThreadIncrementalMark>::new();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderAdapterVtable {
    pub destroy: unsafe fn(*mut MetricRecorderAdapter),
    pub delete: unsafe fn(*mut MetricRecorderAdapter),
    pub add_main_thread_event: unsafe fn(*mut MetricRecorderAdapter, *const GCCycle),
    pub add_main_thread_event_2: unsafe fn(*mut MetricRecorderAdapter, *const MainThreadIncrementalMark),
    pub add_main_thread_event_3: unsafe fn(*mut MetricRecorderAdapter, *const MainThreadIncrementalSweep),
}

impl MetricRecorderAdapter {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MetricRecorderAdapterVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GarbageCollectionFullMainThreadBatchedIncrementalSweep::destroy(
            &raw mut (*this).incremental_sweep_batched_events,
        );
        GarbageCollectionFullMainThreadBatchedIncrementalMark::destroy(
            &raw mut (*this).incremental_mark_batched_events,
        );
        MetricRecorder::destroy(this as *mut MetricRecorder);
    }
}

pub static METRIC_RECORDER_ADAPTER_VTABLE: rt::Const<(rt::VTable<MetricRecorderAdapterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MetricRecorderAdapterVtable {
            destroy: MetricRecorderAdapter::destroy,
            delete: |p0| unsafe {
                MetricRecorderAdapter::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            add_main_thread_event: MetricRecorderAdapter::add_main_thread_event,
            add_main_thread_event_2: MetricRecorderAdapter::add_main_thread_event_main_thread_incremental_mark,
            add_main_thread_event_3: MetricRecorderAdapter::add_main_thread_event_main_thread_incremental_sweep,
        },
    },));

impl CppHeap {
    #[inline]
    pub unsafe fn from(heap: *mut v8_cppgc::CppHeap) -> *mut Self {
        if heap.is_null() {
            std::ptr::null_mut::<Self>()
        } else {
            (heap as *mut u8).sub(offset_of!(Self, base_cpp_heap)) as *mut Self
        }
    }

    #[inline]
    pub unsafe fn as_base(this: *mut Self) -> *mut HeapBase { this as *mut HeapBase }

    #[inline]
    pub unsafe fn reset_allocated_object_size(this: *mut Self, p1: usize) {}

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn isolate_alive_token(this: *const Self) -> shared_ptr<bool> {
        <shared_ptr<bool>>::new_copy((*this).isolate_alive_token)
    }

    #[inline]
    pub unsafe fn invalidate_isolate_alive_token(this: *mut Self) {
        *(*this).isolate_alive_token.deref() = false;
        <shared_ptr<bool>>::reset(&raw mut (*this).isolate_alive_token);
    }

    #[inline]
    pub unsafe fn used_size(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).used_size.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn allocated_size(this: *const Self) -> usize { (*this).allocated_size }

    /// Only meaningful for a heap attached to an isolate: compact_and_sweep()
    /// requires atomic sweeping when there is no isolate.
    #[inline]
    pub unsafe fn set_force_incremental_sweeping_for_testing(this: *mut Self, value: bool) {
        (*this).force_incremental_sweeping_for_testing = value;
    }

    #[inline]
    pub unsafe fn finalize_incremental_garbage_collection_if_needed(this: *mut Self, p1: EmbedderStackState) {
        // For unified heap, CppHeap shouldn't finalize independently (i.e.
        // finalization is not needed). We only mark marking has done so that V8
        // can observe that Oilpan is finished.
        (*this).marking_done = true;
    }

    #[inline]
    pub unsafe fn tracing_initialized(this: *const Self) -> bool {
        (*this).collection_type.base.base.base.base.base.has_value()
    }

    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap { (*this).heap }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapVtable {
    pub on_move: unsafe fn(*mut CppHeap, *mut u8, *mut u8, usize),
    pub destroy: unsafe fn(*mut CppHeap),
    pub delete: unsafe fn(*mut CppHeap),
    pub stack: unsafe fn(*mut CppHeap) -> *mut Stack,
    pub set_override_stack_state: unsafe fn(*mut CppHeap, i32),
    pub clear_overridden_stack_state: unsafe fn(*mut CppHeap),
    pub is_gc_forbidden: unsafe fn(*const CppHeap) -> bool,
    pub start_incremental_garbage_collection_for_testing: unsafe fn(*mut CppHeap),
    pub finalize_incremental_garbage_collection_for_testing: unsafe fn(*mut CppHeap, i32),
    pub current_thread_is_heap_thread: unsafe fn(*const CppHeap) -> bool,
    pub finalize_incremental_garbage_collection_if_needed: unsafe fn(*mut CppHeap, i32),
    pub is_gc_allowed: unsafe fn(*const CppHeap) -> bool,
    pub allocated_object_size_increased: unsafe fn(*mut CppHeap, usize),
    pub allocated_object_size_decreased: unsafe fn(*mut CppHeap, usize),
    pub reset_allocated_object_size: unsafe fn(*mut CppHeap, usize),
    pub collect_garbage: unsafe fn(*mut CppHeap, GCConfig),
    pub overridden_stack_state: unsafe fn(*const CppHeap) -> optional<EmbedderStackState>,
    pub start_incremental_garbage_collection: unsafe fn(*mut CppHeap, GCConfig),
    pub retry_allocate: unsafe fn(*mut CppHeap, FunctionRef<unsafe fn(usize) -> bool>) -> bool,
    pub epoch: unsafe fn(*const CppHeap) -> usize,
    pub update_allocation_timeout: unsafe fn(*mut CppHeap) -> optional<i32>,
}

#[cfg(not(feature = "libv8.so"))]
pub static CPP_HEAP_VTABLE: rt::Const<(
    rt::VTable<CppHeapVtable>,
    rt::VTable<v8_cppgc::CppHeapVtable>,
    rt::VTable<StatsCollectorAllocationObserverVtable>,
    rt::VTable<GarbageCollectorVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CppHeapVtable {
            on_move: |p0, p1, p2, p3| unsafe { HeapBase::on_move(p0 as *mut HeapBase, p1, p2, p3) },
            destroy: CppHeap::destroy,
            delete: |p0| unsafe {
                CppHeap::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            stack: CppHeap::stack,
            set_override_stack_state: |p0, p1| unsafe {
                CppHeap::set_override_stack_state(p0, EmbedderStackState::from_raw(p1))
            },
            clear_overridden_stack_state: CppHeap::clear_overridden_stack_state,
            is_gc_forbidden: |p0| unsafe { HeapBase::is_gc_forbidden(p0 as *const HeapBase) },
            start_incremental_garbage_collection_for_testing: CppHeap::start_incremental_garbage_collection_for_testing,
            finalize_incremental_garbage_collection_for_testing: |p0, p1| unsafe {
                CppHeap::finalize_incremental_garbage_collection_for_testing(p0, EmbedderStackState::from_raw(p1))
            },
            current_thread_is_heap_thread: CppHeap::current_thread_is_heap_thread,
            finalize_incremental_garbage_collection_if_needed: |p0, p1| unsafe {
                CppHeap::finalize_incremental_garbage_collection_if_needed(p0, EmbedderStackState::from_raw(p1))
            },
            is_gc_allowed: CppHeap::is_gc_allowed,
            allocated_object_size_increased: CppHeap::allocated_object_size_increased,
            allocated_object_size_decreased: CppHeap::allocated_object_size_decreased,
            reset_allocated_object_size: CppHeap::reset_allocated_object_size,
            collect_garbage: CppHeap::collect_garbage,
            overridden_stack_state: CppHeap::overridden_stack_state,
            start_incremental_garbage_collection: CppHeap::start_incremental_garbage_collection,
            retry_allocate: CppHeap::retry_allocate,
            epoch: CppHeap::epoch,
            update_allocation_timeout: CppHeap::update_allocation_timeout,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(CppHeap, base_cpp_heap) as isize),
        type_info: std::ptr::null(),
        slots: v8_cppgc::CppHeapVtable {
            destroy: |p0| unsafe {
                CppHeap::destroy((p0 as *mut u8).sub(offset_of!(CppHeap, base_cpp_heap)) as *mut CppHeap)
            },
            delete: |p0| unsafe {
                CppHeap::destroy((p0 as *mut u8).sub(offset_of!(CppHeap, base_cpp_heap)) as *mut CppHeap);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(CppHeap, base_cpp_heap)) as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(CppHeap, base_allocation_observer) as isize),
        type_info: std::ptr::null(),
        slots: StatsCollectorAllocationObserverVtable {
            allocated_object_size_increased: |p0, p1| unsafe {
                CppHeap::allocated_object_size_increased(
                    (p0 as *mut u8).sub(offset_of!(CppHeap, base_allocation_observer)) as *mut CppHeap,
                    p1,
                )
            },
            allocated_object_size_decreased: |p0, p1| unsafe {
                CppHeap::allocated_object_size_decreased(
                    (p0 as *mut u8).sub(offset_of!(CppHeap, base_allocation_observer)) as *mut CppHeap,
                    p1,
                )
            },
            reset_allocated_object_size: |p0, p1| unsafe {
                CppHeap::reset_allocated_object_size(
                    (p0 as *mut u8).sub(offset_of!(CppHeap, base_allocation_observer)) as *mut CppHeap,
                    p1,
                )
            },
            allocated_size_increased: |p0, p1| unsafe {
                StatsCollectorAllocationObserver::allocated_size_increased(p0, p1)
            },
            allocated_size_decreased: |p0, p1| unsafe {
                StatsCollectorAllocationObserver::allocated_size_decreased(p0, p1)
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(CppHeap, base_garbage_collector) as isize),
        type_info: std::ptr::null(),
        slots: GarbageCollectorVtable {
            collect_garbage: |p0, p1| unsafe {
                CppHeap::collect_garbage(
                    (p0 as *mut u8).sub(offset_of!(CppHeap, base_garbage_collector)) as *mut CppHeap,
                    p1,
                )
            },
            start_incremental_garbage_collection: |p0, p1| unsafe {
                CppHeap::start_incremental_garbage_collection(
                    (p0 as *mut u8).sub(offset_of!(CppHeap, base_garbage_collector)) as *mut CppHeap,
                    p1,
                )
            },
            retry_allocate: |p0, p1| unsafe {
                CppHeap::retry_allocate(
                    (p0 as *mut u8).sub(offset_of!(CppHeap, base_garbage_collector)) as *mut CppHeap,
                    p1,
                )
            },
            epoch: |p0| unsafe {
                CppHeap::epoch((p0 as *const u8).sub(offset_of!(CppHeap, base_garbage_collector)) as *const CppHeap)
            },
            overridden_stack_state: |p0| unsafe {
                CppHeap::overridden_stack_state(
                    (p0 as *const u8).sub(offset_of!(CppHeap, base_garbage_collector)) as *const CppHeap
                )
            },
            set_override_stack_state: |p0, p1| unsafe {
                CppHeap::set_override_stack_state(
                    (p0 as *mut u8).sub(offset_of!(CppHeap, base_garbage_collector)) as *mut CppHeap,
                    EmbedderStackState::from_raw(p1),
                )
            },
            clear_overridden_stack_state: |p0| unsafe {
                CppHeap::clear_overridden_stack_state(
                    (p0 as *mut u8).sub(offset_of!(CppHeap, base_garbage_collector)) as *mut CppHeap
                )
            },
            update_allocation_timeout: |p0| unsafe {
                CppHeap::update_allocation_timeout(
                    (p0 as *mut u8).sub(offset_of!(CppHeap, base_garbage_collector)) as *mut CppHeap
                )
            },
        },
    },
));

rt::forward!(MetricRecorderAdapter as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl CppHeap {
    #[inline(always)]
    pub unsafe fn remember_cross_heap_reference_if_needed(
        this: *mut Self,
        host_obj: TaggedUnion<UnionCppGCManagedBase>,
        value: *mut rt::c_void,
    ) {
        if !HeapBase::generational_gc_supported(this as *const HeapBase) {
            return;
        }
        CrossHeapRememberedSet::remember_reference_if_needed(
            &raw mut (*this).cross_heap_remembered_set,
            (*this).isolate,
            host_obj,
            value,
        );
    }

    #[inline]
    pub unsafe fn visit_cross_heap_remembered_set_if_needed(
        this: *mut Self,
        f: impl Fn(TaggedUnion<UnionCppGCManagedBase>) + Copy,
    ) {
        if !HeapBase::generational_gc_supported(this as *const HeapBase) {
            return;
        }
        CrossHeapRememberedSet::visit(&raw mut (*this).cross_heap_remembered_set, (*this).isolate, f);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCHeapGrowing {
    pub base: StatsCollectorAllocationObserver,
    pub stats_collector: *mut StatsCollector,
    pub initial_heap_size: usize,
    /// See configure_limit().
    pub limit_for_atomic_gc: usize,
}

impl MinorGCHeapGrowing {
    #[inline]
    pub unsafe fn construct(this: *mut Self, stats_collector: *mut StatsCollector) {
        *(this as *mut StatsCollectorAllocationObserver) = StatsCollectorAllocationObserver::new();
        (*this).base.vptr = rt::table!(MINOR_GC_HEAP_GROWING_VTABLE);
        (*this).stats_collector = stats_collector;
        (*this).initial_heap_size = 1 * MB;
        (*this).limit_for_atomic_gc = 0;
        StatsCollector::register_observer(stats_collector, this as *mut StatsCollectorAllocationObserver);
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MinorGCHeapGrowingVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn allocated_object_size_increased(this: *mut Self, p1: usize) {}

    #[inline]
    pub unsafe fn allocated_object_size_decreased(this: *mut Self, p1: usize) {}

    #[inline]
    pub unsafe fn reset_allocated_object_size(this: *mut Self, allocated_object_size: usize) {
        Self::configure_limit(this, allocated_object_size);
    }

    #[inline]
    pub unsafe fn configure_limit(this: *mut Self, allocated_object_size: usize) {
        // Constant growing factor for growing the heap limit.
        // For smaller heaps, allow allocating at least LAB in each regular space
        // before triggering GC again.
        let size = allocated_object_size.max((*this).initial_heap_size);
        (*this).limit_for_atomic_gc =
            rt::f64_to_usize(size as f64 * GROWING_FACTOR).max(size.wrapping_add(MIN_LIMIT_INCREASE));
    }
}

/// Constant growing factor for growing the heap limit.
pub const GROWING_FACTOR: f64 = 1.5;

/// For smaller heaps, allow allocating at least LAB in each regular space
/// before triggering GC again.
pub const MIN_LIMIT_INCREASE: usize = PAGE_SIZE * RawHeap::NUMBER_OF_REGULAR_SPACES;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCHeapGrowingVtable {
    pub allocated_object_size_increased: unsafe fn(*mut MinorGCHeapGrowing, usize),
    pub allocated_object_size_decreased: unsafe fn(*mut MinorGCHeapGrowing, usize),
    pub reset_allocated_object_size: unsafe fn(*mut MinorGCHeapGrowing, usize),
    pub allocated_size_increased: unsafe fn(*mut MinorGCHeapGrowing, usize),
    pub allocated_size_decreased: unsafe fn(*mut MinorGCHeapGrowing, usize),
    pub destroy: unsafe fn(*mut MinorGCHeapGrowing),
    pub delete: unsafe fn(*mut MinorGCHeapGrowing),
}

pub static MINOR_GC_HEAP_GROWING_VTABLE: rt::Const<(rt::VTable<MinorGCHeapGrowingVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MinorGCHeapGrowingVtable {
            allocated_object_size_increased: MinorGCHeapGrowing::allocated_object_size_increased,
            allocated_object_size_decreased: MinorGCHeapGrowing::allocated_object_size_decreased,
            reset_allocated_object_size: MinorGCHeapGrowing::reset_allocated_object_size,
            allocated_size_increased: |p0, p1| unsafe {
                StatsCollectorAllocationObserver::allocated_size_increased(
                    p0 as *mut StatsCollectorAllocationObserver,
                    p1,
                )
            },
            allocated_size_decreased: |p0, p1| unsafe {
                StatsCollectorAllocationObserver::allocated_size_decreased(
                    p0 as *mut StatsCollectorAllocationObserver,
                    p1,
                )
            },
            destroy: MinorGCHeapGrowing::destroy,
            delete: |p0| unsafe {
                MinorGCHeapGrowing::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

rt::forward!(MinorGCHeapGrowing as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl v8_cppgc::CppHeap {
    pub unsafe fn create(
        platform: *mut Platform,
        params: *const CppHeapCreateParams,
    ) -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::from_unique_ptr_2::<CppHeap, HeapBase>(
            &mut rt::scoped(make_unique_cpp_heap(
                platform,
                &raw const (*params).custom_spaces,
                (*params).marking_support,
                (*params).sweeping_support,
                (*params).stack_start_marker,
                (*params).allocation_sampler,
            ))
            .0,
        )
    }

    /// \returns the opaque handle for allocating objects using
    /// `MakeGarbageCollected()`.
    pub unsafe fn get_allocation_handle(this: *mut Self) -> *mut AllocationHandle {
        HeapBase::object_allocator(CppHeap::from(this) as *mut HeapBase) as *mut AllocationHandle
    }

    /// \returns the opaque heap handle which may be used to refer to this heap in
    ///  other APIs. Valid as long as the underlying `CppHeap` is alive.
    pub unsafe fn get_heap_handle(this: *mut Self) -> *mut HeapHandle {
        &raw mut (*CppHeap::from(this)).base_heap_base.base_heap_handle
    }

    /// \param detail_level specifies whether should return detailed
    ///  statistics or only brief summary statistics.
    /// \returns current CppHeap statistics regarding memory consumption
    ///  and utilization.
    pub unsafe fn collect_statistics(ret: *mut HeapStatistics, this: *mut Self, detail_level: DetailLevel) {
        HeapBase::collect_statistics(ret, CppHeap::as_base(CppHeap::from(this)), detail_level);
    }

    /// Collects statistics for the given spaces and reports them to the receiver.
    ///
    /// \param custom_spaces a collection of custom space indices.
    /// \param receiver an object that gets the results.
    pub unsafe fn collect_custom_space_statistics_at_last_gc(
        this: *mut Self,
        custom_spaces: *mut vector<CustomSpaceIndex, allocator<CustomSpaceIndex>>,
        mut receiver: unique_ptr<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>,
    ) {
        let _receiver = rt::guard(&raw mut receiver);
        CppHeap::collect_custom_space_statistics_at_last_gc(
            CppHeap::from(this),
            &mut rt::scoped(vector::<CustomSpaceIndex, allocator<CustomSpaceIndex>>::new_move(custom_spaces)).0,
            unique_ptr::<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>::new_move(
                &raw mut receiver,
            ),
        );
    }

    /// Enables a detached mode that allows testing garbage collection using
    /// `cppgc::testing` APIs. Once used, the heap cannot be attached to an
    /// `Isolate` anymore.
    pub unsafe fn enable_detached_garbage_collections_for_testing(this: *mut Self) {
        CppHeap::enable_detached_garbage_collections_for_testing(CppHeap::from(this));
    }

    /// Performs a stop-the-world garbage collection for testing purposes.
    ///
    /// \param stack_state The stack state to assume for the garbage collection.
    pub unsafe fn collect_garbage_for_testing(this: *mut Self, stack_state: EmbedderStackState) {
        CppHeap::collect_garbage_for_testing(CppHeap::from(this), CollectionType::Major, stack_state);
    }

    /// Performs a stop-the-world minor garbage collection for testing purposes.
    ///
    /// \param stack_state The stack state to assume for the garbage collection.
    pub unsafe fn collect_garbage_in_young_generation_for_testing(this: *mut Self, stack_state: EmbedderStackState) {
        CppHeap::collect_garbage_for_testing(CppHeap::from(this), CollectionType::Minor, stack_state);
    }

    /// Controls whether forced garbage collections sweep atomically.
    ///
    /// A forced garbage collection (including
    /// `Isolate::request_garbage_collection_for_testing()`) normally sweeps
    /// atomically, so finalizers have already run by the time the collection
    /// returns. When this is enabled, forced collections instead sweep according
    /// to the heap's sweeping support, leaving finalization deferred as it would
    /// be in a natural garbage collection. This lets a test observe an object in
    /// the window between being discovered unreachable and being finalized.
    ///
    /// Note that sweeping may then be concurrent; pass `--single-threaded-gc` for
    /// sweeping that only makes progress on the main thread, and use
    /// `finish_sweeping_for_testing()` to close the window deterministically.
    pub unsafe fn set_force_incremental_sweeping_for_testing(this: *mut Self, value: bool) {
        CppHeap::set_force_incremental_sweeping_for_testing(CppHeap::from(this), value);
    }

    /// Finishes any in-progress sweeping, running the finalizers it discovers.
    pub unsafe fn finish_sweeping_for_testing(this: *mut Self) {
        CppHeap::finish_sweeping_if_running(CppHeap::from(this));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcPlatformAdapter {
    pub base: platform::Platform,
    pub platform: *mut Platform,
    pub page_allocator: *mut PageAllocator,
    pub isolate: *mut v8_isolate::Isolate,
    pub is_in_detached_mode: bool,
}

impl CppgcPlatformAdapter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { platform::Platform::destroy(this as *mut platform::Platform); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(platform: *mut Platform) -> Self {
        let mut this = Self {
            base: platform::Platform::new(),
            platform,
            page_allocator: if !Platform::dyn_get_page_allocator(platform).is_null() {
                Platform::dyn_get_page_allocator(platform)
            } else {
                get_global_page_allocator()
            },
            isolate: std::ptr::null_mut::<v8_isolate::Isolate>(),
            is_in_detached_mode: false,
        };
        this.base.vptr = rt::table!(CPPGC_PLATFORM_ADAPTER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn get_page_allocator(this: *mut Self) -> *mut PageAllocator { (*this).page_allocator }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn monotonically_increasing_time(this: *mut Self) -> f64 {
        Platform::monotonically_increasing_time((*this).platform)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn get_foreground_task_runner(this: *mut Self, priority: TaskPriority) -> shared_ptr<TaskRunner> {
        // If no Isolate has been set, there's no task runner to leverage for
        // foreground tasks. In detached mode the original platform handles the
        // task runner retrieval.
        if (*this).isolate.is_null() && !(*this).is_in_detached_mode {
            return <shared_ptr<TaskRunner>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        Platform::get_foreground_task_runner_with_priority((*this).platform, (*this).isolate, priority)
    }

    #[inline]
    pub unsafe fn post_job(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        let _job_task = rt::guard(&raw mut job_task);
        Platform::post_job(
            (*this).platform,
            priority,
            unique_ptr::<JobTask, default_delete<JobTask>>::new_move(&raw mut job_task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_189_VALUE.p() }),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn get_tracing_controller(this: *mut Self) -> *mut TracingController {
        Platform::get_tracing_controller((*this).platform)
    }

    #[inline]
    pub unsafe fn set_isolate(this: *mut Self, isolate: *mut v8_isolate::Isolate) { (*this).isolate = isolate; }

    #[inline]
    pub unsafe fn enable_detached_mode_for_testing(this: *mut Self) { (*this).is_in_detached_mode = true; }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcPlatformAdapterVtable {
    pub destroy: unsafe fn(*mut CppgcPlatformAdapter),
    pub delete: unsafe fn(*mut CppgcPlatformAdapter),
    pub get_page_allocator: unsafe fn(*mut CppgcPlatformAdapter) -> *mut PageAllocator,
    pub monotonically_increasing_time: unsafe fn(*mut CppgcPlatformAdapter) -> f64,
    pub get_foreground_task_runner: unsafe fn(*mut CppgcPlatformAdapter) -> shared_ptr<TaskRunner>,
    pub get_foreground_task_runner_2: unsafe fn(*mut CppgcPlatformAdapter, u8) -> shared_ptr<TaskRunner>,
    pub post_job: unsafe fn(*mut CppgcPlatformAdapter, u8, usize) -> unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub get_tracing_controller: unsafe fn(*mut CppgcPlatformAdapter) -> *mut TracingController,
}

#[cfg(not(feature = "libv8.so"))]
pub static CPPGC_PLATFORM_ADAPTER_VTABLE: rt::Const<(rt::VTable<CppgcPlatformAdapterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CppgcPlatformAdapterVtable {
            destroy: CppgcPlatformAdapter::destroy,
            delete: |p0| unsafe {
                CppgcPlatformAdapter::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_page_allocator: CppgcPlatformAdapter::get_page_allocator,
            monotonically_increasing_time: CppgcPlatformAdapter::monotonically_increasing_time,
            get_foreground_task_runner: |p0| unsafe {
                platform::Platform::get_foreground_task_runner(p0 as *mut platform::Platform)
            },
            get_foreground_task_runner_2: |p0, p1| unsafe {
                CppgcPlatformAdapter::get_foreground_task_runner(p0, TaskPriority::from_raw(p1))
            },
            post_job: |p0, p1, p2| unsafe {
                CppgcPlatformAdapter::post_job(p0, TaskPriority::from_raw(p1), rt::same_bytes(p2))
            },
            get_tracing_controller: CppgcPlatformAdapter::get_tracing_controller,
        },
    },));

rt::forward!(CppgcPlatformAdapter as NewWithZone<*mut Platform, (), false, (), (), false>: new(platform: *mut Platform) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapConcurrentMarker {
    pub base: ConcurrentMarkerBase,
    pub v8_heap: *mut Heap,
    pub collection_type: CollectionType,
}

impl UnifiedHeapConcurrentMarker {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConcurrentMarkerBase::destroy(this as *mut ConcurrentMarkerBase); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut HeapBase,
        v8_heap: *mut Heap,
        marking_worklists: *mut MarkingWorklists,
        incremental_marking_schedule: *mut IncrementalMarkingSchedule,
        platform: *mut platform::Platform,
        unified_heap_marking_state: *mut UnifiedHeapMarkingState,
        collection_type: CollectionType,
    ) {
        ConcurrentMarkerBase::construct(
            this as *mut ConcurrentMarkerBase,
            heap,
            marking_worklists,
            incremental_marking_schedule,
            platform,
        );
        (*this).base.vptr = rt::table!(UNIFIED_HEAP_CONCURRENT_MARKER_VTABLE);
        (*this).v8_heap = v8_heap;
        (*this).collection_type = collection_type;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapConcurrentMarkerVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapConcurrentMarker),
    pub delete: unsafe fn(*mut UnifiedHeapConcurrentMarker),
    pub create_concurrent_marking_visitor: unsafe fn(
        *const UnifiedHeapConcurrentMarker,
        *mut ConcurrentMarkingState,
    ) -> unique_ptr<Visitor, default_delete<Visitor>>,
}

pub static UNIFIED_HEAP_CONCURRENT_MARKER_VTABLE: rt::Const<(rt::VTable<UnifiedHeapConcurrentMarkerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnifiedHeapConcurrentMarkerVtable {
            destroy: UnifiedHeapConcurrentMarker::destroy,
            delete: |p0| unsafe {
                UnifiedHeapConcurrentMarker::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            create_concurrent_marking_visitor: UnifiedHeapConcurrentMarker::create_concurrent_marking_visitor,
        },
    },));

impl UnifiedHeapConcurrentMarker {
    pub unsafe fn create_concurrent_marking_visitor(
        this: *const Self,
        marking_state: *mut ConcurrentMarkingState,
    ) -> unique_ptr<Visitor, default_delete<Visitor>> {
        unique_ptr::<Visitor, default_delete<Visitor>>::from_unique_ptr::<
            unique_ptr<ConcurrentUnifiedHeapMarkingVisitor, default_delete<ConcurrentUnifiedHeapMarkingVisitor>>,
            ConcurrentUnifiedHeapMarkingVisitor,
        >(
            &mut rt::scoped(make_unique_concurrent_unified_heap_marking_visitor(
                ConcurrentMarkerBase::heap(this as *const ConcurrentMarkerBase),
                (*this).v8_heap,
                marking_state,
                (*this).collection_type,
            ))
            .0,
        )
    }
}

pub unsafe fn fatal_out_of_memory_handler_impl_plain(p0: *const string, p1: usize, p2: *mut HeapBase) {
    fatal_out_of_memory_handler_impl(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn fatal_out_of_memory_handler_impl(reason: *const string, p2: SourceLocation, heap: *mut HeapBase) {
    let cpp_heap = heap as *mut CppHeap;
    let isolate = CppHeap::isolate(cpp_heap);
    if V8_FLAGS.heap_snapshot_on_oom.to_bool() && !Isolate::has_active_deserializer(isolate) {
        rt::object!(names_scope = ClassNameAsHeapObjectNameScope::construct(CppHeap::as_base(cpp_heap)));
        HeapProfiler::write_snapshot_to_disk_after_gc(
            Heap::heap_profiler(Isolate::heap_mut(isolate)),
            HeapProfiler::get_default_heap_snapshot_options_for_testing_usage(),
        );
    }
    V8::fatal_process_out_of_memory(isolate, string::c_str(reason), NO_OOM_DETAILS.p())
}

pub unsafe fn global_fatal_out_of_memory_handler_impl_plain(p0: *const string, p1: usize, p2: *mut HeapBase) {
    global_fatal_out_of_memory_handler_impl(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn global_fatal_out_of_memory_handler_impl(reason: *const string, p2: SourceLocation, heap: *mut HeapBase) {
    V8::fatal_process_out_of_memory(std::ptr::null_mut::<Isolate>(), string::c_str(reason), NO_OOM_DETAILS.p())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapConservativeMarkingVisitor {
    pub base: ConservativeMarkingVisitor,
    pub marking_visitor:
        unique_ptr<ConservativeTracedHandlesMarkingVisitor, default_delete<ConservativeTracedHandlesMarkingVisitor>>,
}

impl UnifiedHeapConservativeMarkingVisitor {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut HeapBase,
        mutator_marking_state: *mut MutatorMarkingState,
        visitor: *mut Visitor,
    ) {
        ConservativeMarkingVisitor::construct(
            this as *mut ConservativeMarkingVisitor,
            heap,
            mutator_marking_state,
            visitor,
        );
        (*this).base.base_conservative_tracing_visitor.vptr =
            rt::table!(UNIFIED_HEAP_CONSERVATIVE_MARKING_VISITOR_VTABLE);
        (*this).base.base_stack_visitor.vptr = rt::table!(UNIFIED_HEAP_CONSERVATIVE_MARKING_VISITOR_VTABLE, 1);
        (*this).marking_visitor = unique_ptr::<
            ConservativeTracedHandlesMarkingVisitor,
            default_delete<ConservativeTracedHandlesMarkingVisitor>,
        >::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<ConservativeTracedHandlesMarkingVisitor, default_delete<ConservativeTracedHandlesMarkingVisitor>>::destroy::<(), (), ()>(&raw mut (*this).marking_visitor);
        ConservativeMarkingVisitor::destroy(this as *mut ConservativeMarkingVisitor);
    }

    #[inline]
    pub unsafe fn set_conservative_traced_handles_marking_visitor(
        this: *mut Self,
        mut global_handle_marking_visitor: unique_ptr<
            ConservativeTracedHandlesMarkingVisitor,
            default_delete<ConservativeTracedHandlesMarkingVisitor>,
        >,
    ) {
        let _global_handle_marking_visitor = rt::guard(&raw mut global_handle_marking_visitor);
        unique_ptr::<ConservativeTracedHandlesMarkingVisitor, default_delete<ConservativeTracedHandlesMarkingVisitor>>::assign_move::<(), (), ()>(&raw mut (*this).marking_visitor, &raw mut global_handle_marking_visitor);
    }

    #[inline]
    pub unsafe fn trace_conservatively_if_needed(this: *mut Self, address: *const rt::c_void) {
        ConservativeTracingVisitor::trace_conservatively_if_needed(this as *mut ConservativeTracingVisitor, address);
        if (*this).marking_visitor.to_bool() {
            ConservativeTracedHandlesMarkingVisitor::visit_pointer((*this).marking_visitor.arrow(), address);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapConservativeMarkingVisitorVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapConservativeMarkingVisitor),
    pub delete: unsafe fn(*mut UnifiedHeapConservativeMarkingVisitor),
    pub trace_conservatively_if_needed: unsafe fn(*mut UnifiedHeapConservativeMarkingVisitor, *const rt::c_void),
    pub visit_fully_constructed_conservatively:
        unsafe fn(*mut UnifiedHeapConservativeMarkingVisitor, *mut HeapObjectHeader),
    pub visit_in_construction_conservatively: unsafe fn(
        *mut UnifiedHeapConservativeMarkingVisitor,
        *mut HeapObjectHeader,
        Option<unsafe fn(*mut ConservativeTracingVisitor, *const HeapObjectHeader)>,
    ),
    pub visit_pointer: unsafe fn(*mut UnifiedHeapConservativeMarkingVisitor, *const rt::c_void),
}

pub static UNIFIED_HEAP_CONSERVATIVE_MARKING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapConservativeMarkingVisitorVtable>,
    rt::VTable<StackVisitorVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnifiedHeapConservativeMarkingVisitorVtable {
            destroy: UnifiedHeapConservativeMarkingVisitor::destroy,
            delete: |p0| unsafe {
                UnifiedHeapConservativeMarkingVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            trace_conservatively_if_needed: UnifiedHeapConservativeMarkingVisitor::trace_conservatively_if_needed,
            visit_fully_constructed_conservatively: |p0, p1| unsafe {
                ConservativeMarkingVisitor::visit_fully_constructed_conservatively(
                    p0 as *mut ConservativeMarkingVisitor,
                    p1,
                )
            },
            visit_in_construction_conservatively: |p0, p1, p2| unsafe {
                ConservativeMarkingVisitor::visit_in_construction_conservatively(
                    p0 as *mut ConservativeMarkingVisitor,
                    p1,
                    p2,
                )
            },
            visit_pointer: |p0, p1| unsafe {
                ConservativeMarkingVisitor::visit_pointer(p0 as *mut ConservativeMarkingVisitor, p1)
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(UnifiedHeapConservativeMarkingVisitor, base.base_stack_visitor) as isize),
        type_info: std::ptr::null(),
        slots: StackVisitorVtable {
            destroy: |p0| unsafe {
                UnifiedHeapConservativeMarkingVisitor::destroy(
                    (p0 as *mut u8).sub(offset_of!(UnifiedHeapConservativeMarkingVisitor, base.base_stack_visitor))
                        as *mut UnifiedHeapConservativeMarkingVisitor,
                )
            },
            delete: |p0| unsafe {
                UnifiedHeapConservativeMarkingVisitor::destroy(
                    (p0 as *mut u8).sub(offset_of!(UnifiedHeapConservativeMarkingVisitor, base.base_stack_visitor))
                        as *mut UnifiedHeapConservativeMarkingVisitor,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(UnifiedHeapConservativeMarkingVisitor, base.base_stack_visitor))
                        as *mut rt::c_void,
                );
            },
            visit_pointer: |p0, p1| unsafe {
                ConservativeMarkingVisitor::visit_pointer(
                    (p0 as *mut u8).sub(offset_of!(ConservativeMarkingVisitor, base_stack_visitor))
                        as *mut ConservativeMarkingVisitor,
                    p1,
                )
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapMarker {
    pub base: MarkerBase,
    pub mutator_unified_heap_marking_state: UnifiedHeapMarkingState,
    pub marking_visitor: MutatorUnifiedHeapMarkingVisitor,
    pub conservative_marking_visitor: UnifiedHeapConservativeMarkingVisitor,
    pub schedule: shared_ptr<IncrementalMarkingSchedule>,
    pub concurrent_marker: UnifiedHeapConcurrentMarker,
}

impl UnifiedHeapMarker {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const UnifiedHeapMarkerVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnifiedHeapConcurrentMarker::destroy(&raw mut (*this).concurrent_marker);
        <shared_ptr<IncrementalMarkingSchedule>>::destroy(&raw mut (*this).schedule);
        UnifiedHeapConservativeMarkingVisitor::destroy(&raw mut (*this).conservative_marking_visitor);
        MutatorUnifiedHeapMarkingVisitor::destroy(&raw mut (*this).marking_visitor);
        MarkerBase::destroy(this as *mut MarkerBase);
    }

    #[inline]
    pub unsafe fn get_marking_worklists(this: *mut Self) -> *mut MarkingWorklists {
        &raw mut (*this).base.marking_worklists
    }

    #[inline]
    pub unsafe fn get_mutator_marking_state(this: *mut Self) -> *mut MutatorMarkingState {
        (*this).marking_visitor.base.marking_state as *mut MutatorMarkingState
    }

    #[inline]
    pub unsafe fn get_mutator_unified_heap_marking_state(this: *mut Self) -> *mut UnifiedHeapMarkingState {
        &raw mut (*this).mutator_unified_heap_marking_state
    }

    #[inline]
    pub unsafe fn conservative_visitor(this: *mut Self) -> *mut UnifiedHeapConservativeMarkingVisitor {
        &raw mut (*this).conservative_marking_visitor
    }

    #[inline]
    pub unsafe fn schedule_incremental_marking_task(this: *mut Self) {
        if V8_FLAGS.incremental_marking_unified_schedule.to_bool() {
            // Not using stand-alone task from CppHeap.
            return;
        }
        MarkerBase::schedule_incremental_marking_task(this as *mut MarkerBase);
    }

    #[inline]
    pub unsafe fn advance_marking_on_allocation_impl(this: *mut Self) {
        if V8_FLAGS.incremental_marking_unified_schedule.to_bool() {
            IncrementalMarking::advance_on_allocation(Heap::incremental_marking(UnifiedHeapMarkingState::heap(
                &raw const (*this).mutator_unified_heap_marking_state,
            )));
            return;
        }
        MarkerBase::advance_marking_on_allocation_impl(this as *mut MarkerBase);
    }

    #[inline]
    pub unsafe fn advance_marking_on_step(
        this: *mut Self,
        max_duration: TimeDelta,
        mut marked_bytes_limit: optional<usize>,
        stack_state: EmbedderStackState,
    ) -> bool {
        // This is similar to MarkerBase::incremental_marking_step() with the
        // difference that we accept a duration instead of using the default
        // duration and that the bytes limit is
        if matches!(stack_state, EmbedderStackState::NoHeapPointers) {
            MutatorMarkingState::flush_not_fully_constructed_objects(&raw mut (*this).base.mutator_marking_state);
        }
        if !marked_bytes_limit.base.base.base.base.base.has_value() {
            optional::<usize>::emplace(
                &raw mut marked_bytes_limit,
                &mut IncrementalMarkingSchedule::get_next_incremental_step_duration(
                    Self::schedule(this),
                    StatsCollector::allocated_object_size(HeapBase::stats_collector(MarkerBase::heap(
                        this as *mut MarkerBase,
                    ))),
                ),
            );
        }
        MarkerBase::advance_marking_with_limits(
            this as *mut MarkerBase,
            max_duration,
            *optional::<usize>::deref_mut(&raw mut marked_bytes_limit),
        )
    }

    #[inline]
    pub unsafe fn visitor(this: *mut Self) -> *mut Visitor { &raw mut (*this).marking_visitor.base.base.base }

    #[inline]
    pub unsafe fn stack_visitor(this: *mut Self) -> *mut StackVisitor {
        &raw mut (*this).conservative_marking_visitor.base.base_stack_visitor
    }

    #[inline]
    pub unsafe fn concurrent_marker(this: *mut Self) -> *mut ConcurrentMarkerBase {
        &raw mut (*this).concurrent_marker.base
    }

    #[inline]
    pub unsafe fn schedule(this: *mut Self) -> *mut IncrementalMarkingSchedule { (*this).schedule.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapMarkerVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapMarker),
    pub delete: unsafe fn(*mut UnifiedHeapMarker),
    pub visitor: unsafe fn(*mut UnifiedHeapMarker) -> *mut Visitor,
    pub conservative_visitor: unsafe fn(*mut UnifiedHeapMarker) -> *mut UnifiedHeapConservativeMarkingVisitor,
    pub stack_visitor: unsafe fn(*mut UnifiedHeapMarker) -> *mut StackVisitor,
    pub concurrent_marker: unsafe fn(*mut UnifiedHeapMarker) -> *mut ConcurrentMarkerBase,
    pub schedule: unsafe fn(*mut UnifiedHeapMarker) -> *mut IncrementalMarkingSchedule,
    pub schedule_incremental_marking_task: unsafe fn(*mut UnifiedHeapMarker),
    pub advance_marking_on_allocation_impl: unsafe fn(*mut UnifiedHeapMarker),
}

pub static UNIFIED_HEAP_MARKER_VTABLE: rt::Const<(rt::VTable<UnifiedHeapMarkerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnifiedHeapMarkerVtable {
            destroy: UnifiedHeapMarker::destroy,
            delete: |p0| unsafe {
                UnifiedHeapMarker::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visitor: UnifiedHeapMarker::visitor,
            conservative_visitor: UnifiedHeapMarker::conservative_visitor,
            stack_visitor: UnifiedHeapMarker::stack_visitor,
            concurrent_marker: UnifiedHeapMarker::concurrent_marker,
            schedule: UnifiedHeapMarker::schedule,
            schedule_incremental_marking_task: UnifiedHeapMarker::schedule_incremental_marking_task,
            advance_marking_on_allocation_impl: UnifiedHeapMarker::advance_marking_on_allocation_impl,
        },
    },));

rt::forward!(UnifiedHeapMarker as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl UnifiedHeapMarker {
    pub unsafe fn construct(
        this: *mut Self,
        v8_heap: *mut Heap,
        heap: *mut HeapBase,
        mut incremental_schedule: shared_ptr<IncrementalMarkingSchedule>,
        platform: *mut platform::Platform,
        config: MarkingConfig,
    ) {
        let _incremental_schedule = rt::guard(&raw mut incremental_schedule);
        MarkerBase::construct(this as *mut MarkerBase, heap, platform, config);
        (*this).base.vptr = rt::table!(UNIFIED_HEAP_MARKER_VTABLE);
        UnifiedHeapMarkingState::construct(
            &raw mut (*this).mutator_unified_heap_marking_state,
            v8_heap,
            std::ptr::null_mut::<MarkingWorklistsLocal>(),
            config.collection_type,
        );
        MutatorUnifiedHeapMarkingVisitor::construct(
            &raw mut (*this).marking_visitor,
            heap,
            &raw mut (*this).base.mutator_marking_state,
            &raw mut (*this).mutator_unified_heap_marking_state,
        );
        UnifiedHeapConservativeMarkingVisitor::construct(
            &raw mut (*this).conservative_marking_visitor,
            heap,
            &raw mut (*this).base.mutator_marking_state,
            &raw mut (*this).marking_visitor.base.base.base,
        );
        (*this).schedule = <shared_ptr<IncrementalMarkingSchedule>>::new_move(&raw mut incremental_schedule);
        UnifiedHeapConcurrentMarker::construct(
            &raw mut (*this).concurrent_marker,
            (*this).base.heap,
            v8_heap,
            &raw mut (*this).base.marking_worklists,
            Self::schedule(this),
            (*this).base.platform,
            &raw mut (*this).mutator_unified_heap_marking_state,
            config.collection_type,
        );
    }
}

impl MetricRecorderAdapter {
    pub unsafe fn add_main_thread_event(this: *mut Self, cppgc_event: *const GCCycle) {
        let tracer = Heap::tracer(Isolate::heap_mut(Self::get_isolate(this)));
        if matches!((*cppgc_event).type_, GCCycleType::Minor) {
            optional::<GCCycle>::assign_v_gc_cycle(&raw mut (*this).last_young_gc_event, cppgc_event);
            GCTracer::notify_young_cpp_gc_completed(tracer);
        } else {
            optional::<GCCycle>::assign_v_gc_cycle(&raw mut (*this).last_full_gc_event, cppgc_event);
            GCTracer::notify_full_cpp_gc_completed(tracer);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn add_main_thread_event_main_thread_incremental_mark(
        this: *mut Self,
        cppgc_event: *const MainThreadIncrementalMark,
    ) {
        // Incremental marking steps might be nested in V8 marking steps. In such
        // cases, stash the relevant values and delegate to V8 to report them. For
        // non-nested steps, report to the Recorder directly.
        if (*(*this).cpp_heap).is_in_v8_marking_step {
            optional::<MainThreadIncrementalMark>::assign_v(&raw mut (*this).last_incremental_mark_event, *cppgc_event);
            return;
        }
        // This is a standalone incremental marking step.
        let recorder = Isolate::metrics_recorder(Self::get_isolate(this));
        if !Recorder::has_embedder_recorder((*recorder).arrow()) {
            return;
        }
        vector::<
            GarbageCollectionFullMainThreadIncrementalMark,
            allocator<GarbageCollectionFullMainThreadIncrementalMark>,
        >::emplace_back_2(&raw mut (*this).incremental_mark_batched_events.events);
        (*vector::<
            GarbageCollectionFullMainThreadIncrementalMark,
            allocator<GarbageCollectionFullMainThreadIncrementalMark>,
        >::back_mut(&raw mut (*this).incremental_mark_batched_events.events))
        .cpp_wall_clock_duration_in_us = (*cppgc_event).duration_us;
        if vector::<
            GarbageCollectionFullMainThreadIncrementalMark,
            allocator<GarbageCollectionFullMainThreadIncrementalMark>,
        >::size(&raw const (*this).incremental_mark_batched_events.events)
            == Self::MAX_BATCHED_EVENTS as usize
        {
            Recorder::add_main_thread_event::<GarbageCollectionFullMainThreadBatchedIncrementalMark>(
                (*recorder).arrow(),
                &raw const (*this).incremental_mark_batched_events,
                Self::get_context_id(this),
            );
            GarbageCollectionFullMainThreadBatchedIncrementalMark::assign_move(
                &raw mut (*this).incremental_mark_batched_events,
                &mut rt::scoped(GarbageCollectionFullMainThreadBatchedIncrementalMark {
                    events: vector::<
                        GarbageCollectionFullMainThreadIncrementalMark,
                        allocator<GarbageCollectionFullMainThreadIncrementalMark>,
                    >::new(),
                })
                .0,
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn add_main_thread_event_main_thread_incremental_sweep(
        this: *mut Self,
        cppgc_event: *const MainThreadIncrementalSweep,
    ) {
        // Incremental sweeping steps are never nested inside V8 sweeping steps, so
        // report to the Recorder directly.
        let recorder = Isolate::metrics_recorder(Self::get_isolate(this));
        if !Recorder::has_embedder_recorder((*recorder).arrow()) {
            return;
        }
        vector::<
            GarbageCollectionFullMainThreadIncrementalSweep,
            allocator<GarbageCollectionFullMainThreadIncrementalSweep>,
        >::emplace_back_2(&raw mut (*this).incremental_sweep_batched_events.events);
        (*vector::<
            GarbageCollectionFullMainThreadIncrementalSweep,
            allocator<GarbageCollectionFullMainThreadIncrementalSweep>,
        >::back_mut(&raw mut (*this).incremental_sweep_batched_events.events))
        .cpp_wall_clock_duration_in_us = (*cppgc_event).duration_us;
        if vector::<
            GarbageCollectionFullMainThreadIncrementalSweep,
            allocator<GarbageCollectionFullMainThreadIncrementalSweep>,
        >::size(&raw const (*this).incremental_sweep_batched_events.events)
            == Self::MAX_BATCHED_EVENTS as usize
        {
            Recorder::add_main_thread_event::<GarbageCollectionFullMainThreadBatchedIncrementalSweep>(
                (*recorder).arrow(),
                &raw const (*this).incremental_sweep_batched_events,
                Self::get_context_id(this),
            );
            GarbageCollectionFullMainThreadBatchedIncrementalSweep::assign_move(
                &raw mut (*this).incremental_sweep_batched_events,
                &mut rt::scoped(GarbageCollectionFullMainThreadBatchedIncrementalSweep {
                    events: vector::<
                        GarbageCollectionFullMainThreadIncrementalSweep,
                        allocator<GarbageCollectionFullMainThreadIncrementalSweep>,
                    >::new(),
                })
                .0,
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn flush_batched_incremental_events(this: *mut Self) {
        let recorder = Isolate::metrics_recorder(Self::get_isolate(this));
        if !vector::<
            GarbageCollectionFullMainThreadIncrementalMark,
            allocator<GarbageCollectionFullMainThreadIncrementalMark>,
        >::empty(&raw const (*this).incremental_mark_batched_events.events)
        {
            Recorder::add_main_thread_event::<GarbageCollectionFullMainThreadBatchedIncrementalMark>(
                (*recorder).arrow(),
                &raw const (*this).incremental_mark_batched_events,
                Self::get_context_id(this),
            );
            GarbageCollectionFullMainThreadBatchedIncrementalMark::assign_move(
                &raw mut (*this).incremental_mark_batched_events,
                &mut rt::scoped(GarbageCollectionFullMainThreadBatchedIncrementalMark {
                    events: vector::<
                        GarbageCollectionFullMainThreadIncrementalMark,
                        allocator<GarbageCollectionFullMainThreadIncrementalMark>,
                    >::new(),
                })
                .0,
            );
        }
        if !vector::<
            GarbageCollectionFullMainThreadIncrementalSweep,
            allocator<GarbageCollectionFullMainThreadIncrementalSweep>,
        >::empty(&raw const (*this).incremental_sweep_batched_events.events)
        {
            Recorder::add_main_thread_event::<GarbageCollectionFullMainThreadBatchedIncrementalSweep>(
                (*recorder).arrow(),
                &raw const (*this).incremental_sweep_batched_events,
                Self::get_context_id(this),
            );
            GarbageCollectionFullMainThreadBatchedIncrementalSweep::assign_move(
                &raw mut (*this).incremental_sweep_batched_events,
                &mut rt::scoped(GarbageCollectionFullMainThreadBatchedIncrementalSweep {
                    events: vector::<
                        GarbageCollectionFullMainThreadIncrementalSweep,
                        allocator<GarbageCollectionFullMainThreadIncrementalSweep>,
                    >::new(),
                })
                .0,
            );
        }
    }

    /// The following methods are only used for reporting nested cpp events
    /// through V8. Standalone events are reported directly.
    pub unsafe fn full_gc_metrics_report_pending(this: *const Self) -> bool {
        __optional_storage_base::<GCCycle, OptionalDestructBaseTrue<GCCycle>>::has_value_2(
            &raw const (*this).last_full_gc_event.base.base.base.base.base,
        )
    }

    pub unsafe fn young_gc_metrics_report_pending(this: *const Self) -> bool {
        __optional_storage_base::<GCCycle, OptionalDestructBaseTrue<GCCycle>>::has_value_2(
            &raw const (*this).last_young_gc_event.base.base.base.base.base,
        )
    }

    pub unsafe fn extract_last_full_gc_event(this: *mut Self) -> optional<GCCycle> {
        let res = (*this).last_full_gc_event;
        OptionalDestructBaseTrue::<GCCycle>::reset(&raw mut (*this).last_full_gc_event.base.base.base.base.base.base);
        res
    }

    pub unsafe fn extract_last_young_gc_event(this: *mut Self) -> optional<GCCycle> {
        let res = (*this).last_young_gc_event;
        OptionalDestructBaseTrue::<GCCycle>::reset(&raw mut (*this).last_young_gc_event.base.base.base.base.base.base);
        res
    }

    pub unsafe fn extract_last_incremental_mark_event(this: *mut Self) -> optional<MainThreadIncrementalMark> {
        let res = (*this).last_incremental_mark_event;
        OptionalDestructBaseTrue::<MainThreadIncrementalMark>::reset(
            &raw mut (*this).last_incremental_mark_event.base.base.base.base.base.base,
        );
        res
    }

    pub unsafe fn clear_cached_events(this: *mut Self) {
        vector::<
            GarbageCollectionFullMainThreadIncrementalMark,
            allocator<GarbageCollectionFullMainThreadIncrementalMark>,
        >::clear(&raw mut (*this).incremental_mark_batched_events.events);
        vector::<
            GarbageCollectionFullMainThreadIncrementalSweep,
            allocator<GarbageCollectionFullMainThreadIncrementalSweep>,
        >::clear(&raw mut (*this).incremental_sweep_batched_events.events);
        OptionalDestructBaseTrue::<MainThreadIncrementalMark>::reset(
            &raw mut (*this).last_incremental_mark_event.base.base.base.base.base.base,
        );
        OptionalDestructBaseTrue::<GCCycle>::reset(&raw mut (*this).last_full_gc_event.base.base.base.base.base.base);
    }

    pub unsafe fn clear_cached_young_events(this: *mut Self) {
        OptionalDestructBaseTrue::<GCCycle>::reset(&raw mut (*this).last_young_gc_event.base.base.base.base.base.base);
    }

    pub unsafe fn get_isolate(this: *const Self) -> *mut Isolate { CppHeap::isolate((*this).cpp_heap) }

    pub unsafe fn get_context_id(this: *const Self) -> RecorderContextId {
        if Isolate::context(Self::get_isolate(this)).base.is_null() {
            return RecorderContextId::empty();
        }
        let _scope = rt::scoped(HandleScope::new(Self::get_isolate(this)));
        Isolate::get_or_register_recorder_context_id(
            Self::get_isolate(this),
            DirectHandle::<NativeContext>::from_handle(Isolate::native_context(Self::get_isolate(this))),
        )
    }
}

impl CppHeap {
    pub unsafe fn initialize_once_per_process() {
        FatalOutOfMemoryHandler::set_custom_handler(
            get_global_oom_handler(),
            Some(global_fatal_out_of_memory_handler_impl_plain),
        );
    }

    pub unsafe fn construct(
        this: *mut Self,
        platform: *mut Platform,
        custom_spaces: *const VectorCustomSpaceBase,
        marking_support: HeapMarkingType,
        sweeping_support: HeapSweepingType,
        stack_start_marker: optional<StackStartMarker>,
        allocation_sampler: *mut AllocationSampler,
    ) {
        (*this).base_heap_base.base_move_listener.vptr = rt::table!(CPP_HEAP_VTABLE);
        (*this).base_cpp_heap.vptr = rt::table!(CPP_HEAP_VTABLE, 1);
        (*this).base_allocation_observer.vptr = rt::table!(CPP_HEAP_VTABLE, 2);
        (*this).base_garbage_collector.vptr = rt::table!(CPP_HEAP_VTABLE, 3);
        HeapBase::construct(
            this as *mut HeapBase,
            <shared_ptr<platform::Platform>>::from_shared_ptr::<CppgcPlatformAdapter>(
                &mut rt::scoped(make_shared::<*mut Platform, CppgcPlatformAdapter, *mut *mut Platform>(platform)).0,
            ),
            custom_spaces,
            StackSupport::SupportsConservativeStackScan,
            marking_support,
            sweeping_support,
            &raw mut (*this).base_garbage_collector,
            stack_start_marker,
            allocation_sampler,
        );
        *rt::base_after::<HeapBase, _, v8_cppgc::CppHeap>(this) = v8_cppgc::CppHeap::new();
        (*this).base_allocation_observer = StatsCollectorAllocationObserver::new();
        (*this).base_garbage_collector = GarbageCollector::new();
        (*this).base_heap_base.base_move_listener.vptr = rt::table!(CPP_HEAP_VTABLE);
        (*this).base_cpp_heap.vptr = rt::table!(CPP_HEAP_VTABLE, 1);
        (*this).base_allocation_observer.vptr = rt::table!(CPP_HEAP_VTABLE, 2);
        (*this).base_garbage_collector.vptr = rt::table!(CPP_HEAP_VTABLE, 3);
        (*this).isolate = std::ptr::null_mut::<Isolate>();
        (*this).heap = std::ptr::null_mut::<Heap>();
        (*this).isolate_alive_token = <shared_ptr<bool>>::new();
        (*this).marking_done = true;
        (*this).collection_type = optional::<CollectionType>::new_collection_type();
        (*this).current_gc_flags = <Flags<GarbageCollectionFlagValues, u8>>::new();
        (*this).minor_gc_heap_growing =
            make_unique_minor_gc_heap_growing(HeapBase::stats_collector(this as *mut HeapBase));
        (*this).cross_heap_remembered_set = CrossHeapRememberedSet::new(this as *mut HeapBase);
        (*this).sweeping_on_mutator_thread_observer =
            unique_ptr::<SweepingOnMutatorThreadObserver, default_delete<SweepingOnMutatorThreadObserver>>::new();
        (*this).buffered_allocated_bytes = 0;
        (*this).in_detached_testing_mode = false;
        (*this).force_incremental_marking_for_testing = false;
        (*this).force_incremental_sweeping_for_testing = false;
        (*this).is_in_v8_marking_step = false;
        (*this).used_size = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
        (*this).allocated_size = 0;
        (*this).allocated_size_limit_for_check = 0;
        (*this).detached_override_stack_state = optional::<EmbedderStackState>::new_embedder_stack_state();
        (*this).override_stack_state_scope =
            unique_ptr::<EmbedderStackStateScope, default_delete<EmbedderStackStateScope>>::new();
        (*this).allocation_timeout_rng = optional::<RandomNumberGenerator>::new();
        (*this).is_detached = true;
        // Enter no GC scope. `attach_isolate()` removes this and allows triggering
        // garbage collections.
        (*this).base_heap_base.no_gc_scope = (*this).base_heap_base.no_gc_scope.wrapping_add(1);
        StatsCollector::register_observer(
            HeapBase::stats_collector(this as *mut HeapBase),
            &raw mut (*this).base_allocation_observer,
        );
        ObjectAllocator::update_allocation_timeout(HeapBase::object_allocator(this as *mut HeapBase));
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const CppHeapVtable)).delete)(this) }

    pub unsafe fn destroy(this: *mut Self) {
        // Must not be attached to a heap when invoking termination GCs.
        check!((*this).isolate.is_null(), c"!isolate_");
        // Gracefully terminate the C++ heap invoking destructors.
        HeapBase::terminate(this as *mut HeapBase);
        unique_ptr::<EmbedderStackStateScope, default_delete<EmbedderStackStateScope>>::destroy_2::<()>(
            &raw mut (*this).override_stack_state_scope,
        );
        unique_ptr::<SweepingOnMutatorThreadObserver, default_delete<SweepingOnMutatorThreadObserver>>::destroy::<
            (),
            (),
            (),
        >(&raw mut (*this).sweeping_on_mutator_thread_observer);
        CrossHeapRememberedSet::destroy(&raw mut (*this).cross_heap_remembered_set);
        unique_ptr::<MinorGCHeapGrowing, default_delete<MinorGCHeapGrowing>>::destroy::<(), (), ()>(
            &raw mut (*this).minor_gc_heap_growing,
        );
        <shared_ptr<bool>>::destroy(&raw mut (*this).isolate_alive_token);
        v8_cppgc::CppHeap::destroy(rt::base_after::<HeapBase, _, _>(this));
        HeapBase::destroy(this as *mut HeapBase);
    }
}

rt::forward!(CppHeap as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepingOnMutatorThreadForGlobalHandlesScope {
    pub isolate: *mut Isolate,
    /// Mutator-thread sweeping runs CppHeap pre-finalizers and C++ destructors
    /// (both during the atomic pause and outside it via incremental sweep tasks or
    /// lazy sweeping on Oilpan allocation). Disallow JS execution and JSObject
    /// modification during these embedder finalizers.
    pub no_js: DisallowJavascriptExecution,
    pub no_js_object_modification: DisallowJSObjectModification,
}

impl SweepingOnMutatorThreadForGlobalHandlesScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        DisallowJavascriptExecution::construct_with_isolate(&raw mut (*this).no_js, isolate);
        DisallowJSObjectModification::construct_with_isolate(&raw mut (*this).no_js_object_modification, isolate);
        TracedHandles::set_is_sweeping_on_mutator_thread(Isolate::traced_handles((*this).isolate), true);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TracedHandles::set_is_sweeping_on_mutator_thread(Isolate::traced_handles((*this).isolate), false);
        DisallowJSObjectModification::destroy(&raw mut (*this).no_js_object_modification);
        DisallowJavascriptExecution::destroy(&raw mut (*this).no_js);
    }
}

rt::forward!(SweepingOnMutatorThreadForGlobalHandlesScope as ConstructWithIsolate_2<Isolate>: construct(this: *mut Self, isolate: *mut Isolate) = Self::construct);
rt::forward!(SweepingOnMutatorThreadForGlobalHandlesScope as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakProcessingForGlobalHandlesScope {
    pub traced_handles: *mut TracedHandles,
}

impl WeakProcessingForGlobalHandlesScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, traced_handles: *mut TracedHandles) {
        (*this).traced_handles = traced_handles;
        TracedHandles::set_is_processing_weakness((*this).traced_handles, true);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TracedHandles::set_is_processing_weakness((*this).traced_handles, false); }
}

rt::forward!(WeakProcessingForGlobalHandlesScope as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepingOnMutatorThreadForGlobalHandlesObserver {
    pub base: SweepingOnMutatorThreadObserver,
    pub isolate: *mut Isolate,
    pub scope: OptionalSweepingOnMutatorThreadForGlobalHandlesScope,
}

impl SweepingOnMutatorThreadForGlobalHandlesObserver {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const SweepingOnMutatorThreadForGlobalHandlesObserverVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        OptionalSweepingOnMutatorThreadForGlobalHandlesScope::destroy(&raw mut (*this).scope);
        SweepingOnMutatorThreadObserver::destroy(this as *mut SweepingOnMutatorThreadObserver);
    }
}

rt::forward!(SweepingOnMutatorThreadForGlobalHandlesObserver as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl SweepingOnMutatorThreadForGlobalHandlesObserver {
    #[inline]
    pub unsafe fn construct(this: *mut Self, cpp_heap: *mut CppHeap, isolate: *mut Isolate) {
        SweepingOnMutatorThreadObserver::construct(
            this as *mut SweepingOnMutatorThreadObserver,
            HeapBase::sweeper_mut(cpp_heap as *mut HeapBase),
        );
        (*this).base.vptr = rt::table!(SWEEPING_ON_MUTATOR_THREAD_FOR_GLOBAL_HANDLES_OBSERVER_VTABLE);
        (*this).isolate = isolate;
        (*this).scope = OptionalSweepingOnMutatorThreadForGlobalHandlesScope::new();
    }

    #[inline]
    pub unsafe fn start(this: *mut Self) {
        OptionalSweepingOnMutatorThreadForGlobalHandlesScope::emplace_isolate_ref(
            &raw mut (*this).scope,
            (*this).isolate,
        );
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) {
        __optional_destruct_base::<SweepingOnMutatorThreadForGlobalHandlesScope>::reset(
            &raw mut (*this).scope.base.base.base.base.base.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepingOnMutatorThreadForGlobalHandlesObserverVtable {
    pub destroy: unsafe fn(*mut SweepingOnMutatorThreadForGlobalHandlesObserver),
    pub delete: unsafe fn(*mut SweepingOnMutatorThreadForGlobalHandlesObserver),
    pub start: unsafe fn(*mut SweepingOnMutatorThreadForGlobalHandlesObserver),
    pub end: unsafe fn(*mut SweepingOnMutatorThreadForGlobalHandlesObserver),
}

pub static SWEEPING_ON_MUTATOR_THREAD_FOR_GLOBAL_HANDLES_OBSERVER_VTABLE: rt::Const<(
    rt::VTable<SweepingOnMutatorThreadForGlobalHandlesObserverVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweepingOnMutatorThreadForGlobalHandlesObserverVtable {
        destroy: SweepingOnMutatorThreadForGlobalHandlesObserver::destroy,
        delete: |p0| unsafe {
            SweepingOnMutatorThreadForGlobalHandlesObserver::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        start: SweepingOnMutatorThreadForGlobalHandlesObserver::start,
        end: SweepingOnMutatorThreadForGlobalHandlesObserver::end,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveListenerImpl {
    pub base_heap_profiler_native_move_listener: HeapProfilerNativeMoveListener,
    pub base_move_listener: MoveListener,
    pub heap: *mut CppHeap,
    pub active: bool,
}

impl MoveListenerImpl {
    #[inline]
    pub unsafe fn new(profiler: *mut HeapProfiler, heap: *mut CppHeap) -> Self {
        let mut this = Self {
            base_heap_profiler_native_move_listener: HeapProfilerNativeMoveListener::new(profiler),
            base_move_listener: MoveListener::new(),
            heap,
            active: false,
        };
        this.base_heap_profiler_native_move_listener.vptr = rt::table!(MOVE_LISTENER_IMPL_VTABLE);
        this.base_move_listener.vptr = rt::table!(MOVE_LISTENER_IMPL_VTABLE, 1);
        this
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MoveListenerImplVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).active {
            HeapBase::unregister_move_listener((*this).heap as *mut HeapBase, &raw mut (*this).base_move_listener);
        }
        HeapProfilerNativeMoveListener::destroy(this as *mut HeapProfilerNativeMoveListener);
    }

    /// HeapProfilerNativeMoveListener implementation:
    #[inline]
    pub unsafe fn start_listening(this: *mut Self) {
        if (*this).active {
            return;
        }
        (*this).active = true;
        HeapBase::register_move_listener((*this).heap as *mut HeapBase, &raw mut (*this).base_move_listener);
    }

    #[inline]
    pub unsafe fn stop_listening(this: *mut Self) {
        if !(*this).active {
            return;
        }
        (*this).active = false;
        HeapBase::unregister_move_listener((*this).heap as *mut HeapBase, &raw mut (*this).base_move_listener);
    }

    /// cppgc::internal::MoveListener implementation:
    #[inline]
    pub unsafe fn on_move(this: *mut Self, from: *mut u8, to: *mut u8, size_including_header: usize) {
        HeapProfilerNativeMoveListener::object_move_event(
            this as *mut HeapProfilerNativeMoveListener,
            from as usize,
            to as usize,
            size_including_header as i32,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveListenerImplVtable {
    pub destroy: unsafe fn(*mut MoveListenerImpl),
    pub delete: unsafe fn(*mut MoveListenerImpl),
    pub start_listening: unsafe fn(*mut MoveListenerImpl),
    pub stop_listening: unsafe fn(*mut MoveListenerImpl),
    pub on_move: unsafe fn(*mut MoveListenerImpl, *mut u8, *mut u8, usize),
}

pub static MOVE_LISTENER_IMPL_VTABLE: rt::Const<(rt::VTable<MoveListenerImplVtable>, rt::VTable<MoveListenerVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: MoveListenerImplVtable {
                destroy: MoveListenerImpl::destroy,
                delete: |p0| unsafe {
                    MoveListenerImpl::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                start_listening: MoveListenerImpl::start_listening,
                stop_listening: MoveListenerImpl::stop_listening,
                on_move: MoveListenerImpl::on_move,
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(MoveListenerImpl, base_move_listener) as isize),
            type_info: std::ptr::null(),
            slots: MoveListenerVtable {
                on_move: |p0, p1, p2, p3| unsafe {
                    MoveListenerImpl::on_move(
                        (p0 as *mut u8).sub(offset_of!(MoveListenerImpl, base_move_listener)) as *mut MoveListenerImpl,
                        p1,
                        p2,
                        p3,
                    )
                },
            },
        },
    ));

rt::forward!(MoveListenerImpl as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl CppHeap {
    pub unsafe fn attach_isolate(this: *mut Self, isolate: *mut Isolate) {
        // Since a new isolate is attached, we are also allowed to detach it again.
        (*this).is_detached = false;
        check!(!(*this).in_detached_testing_mode, c"!in_detached_testing_mode_");
        check_null!((*this).isolate, c"(isolate_) == nullptr");
        (*this).isolate = isolate;
        (*this).heap = Isolate::heap_mut(isolate);
        <shared_ptr<bool>>::assign_move(
            &raw mut (*this).isolate_alive_token,
            &mut rt::scoped(make_shared::<bool, bool, bool>(true)).0,
        );
        Stack::set_scan_simulator_callback(
            (*this).base_heap_base.stack.arrow(),
            Some(Isolate::iterate_registers_and_stack_of_simulator),
        );
        CppgcPlatformAdapter::set_isolate(
            HeapBase::platform(this as *mut HeapBase) as *mut CppgcPlatformAdapter,
            (*this).isolate as *mut v8_isolate::Isolate,
        );
        let heap_profiler = Heap::heap_profiler(Self::heap(this));
        if !heap_profiler.is_null() {
            HeapProfiler::set_native_move_listener(heap_profiler, unique_ptr::<HeapProfilerNativeMoveListener, default_delete<HeapProfilerNativeMoveListener>>::from_unique_ptr::<unique_ptr<MoveListenerImpl, default_delete<MoveListenerImpl>>, MoveListenerImpl>(&mut rt::scoped(make_unique::<MoveListenerImpl, unique_ptr<MoveListenerImpl, default_delete<MoveListenerImpl>>>(MoveListenerImpl::new(heap_profiler, this))).0));
        }
        HeapBase::set_metric_recorder(
            this as *mut HeapBase,
            unique_ptr::<MetricRecorder, default_delete<MetricRecorder>>::from_unique_ptr::<
                unique_ptr<MetricRecorderAdapter, default_delete<MetricRecorderAdapter>>,
                MetricRecorderAdapter,
            >(&mut rt::scoped(make_unique_metric_recorder_adapter(this)).0),
        );
        FatalOutOfMemoryHandler::set_custom_handler(
            HeapBase::oom_handler(this as *mut HeapBase),
            Some(fatal_out_of_memory_handler_impl_plain),
        );
        Self::update_gc_capabilities_from_flags(this);
        unique_ptr::<SweepingOnMutatorThreadObserver, default_delete<SweepingOnMutatorThreadObserver>>::assign::<
            SweepingOnMutatorThreadForGlobalHandlesObserver,
            default_delete<SweepingOnMutatorThreadForGlobalHandlesObserver>,
        >(
            &raw mut (*this).sweeping_on_mutator_thread_observer,
            &mut rt::scoped(make_unique_sweeping_on_mutator_thread_for_global_handles_observer(this, (*this).isolate))
                .0,
        );
        (*this).base_heap_base.no_gc_scope = (*this).base_heap_base.no_gc_scope.wrapping_sub(1);
        // Propagate overridden stack state to the attached heap, if necessary.
        // TODO(b/326503098): This should not be required, to be removed when the
        // issue is resolved.
        check!(!(*this).override_stack_state_scope.to_bool(), c"!override_stack_state_scope_");
        if (*this).detached_override_stack_state.to_bool() {
            unique_ptr::<EmbedderStackStateScope, default_delete<EmbedderStackStateScope>>::assign_move_unique_ptr(
                &raw mut (*this).override_stack_state_scope,
                &mut rt::scoped(make_unique_embedder_stack_state_scope(
                    (*this).heap,
                    EmbedderStackStateOrigin::ExplicitInvocation,
                    *optional::<EmbedderStackState>::value_mut(&raw mut (*this).detached_override_stack_state),
                ))
                .0,
            );
            OptionalDestructBaseTrue::<EmbedderStackState>::reset(
                &raw mut (*this).detached_override_stack_state.base.base.base.base.base.base,
            );
        }
    }

    pub unsafe fn start_detaching_isolate(this: *mut Self) {
        (*this).is_detached = true;
        // TODO(chromium:1056170): Investigate whether this can be enforced with a
        // CHECK across all relevant embedders and setups.
        if (*this).isolate.is_null() {
            return;
        }
        // Store the last thread that owned the isolate, as it is the thread CppHeap
        // should also get terminated with.
        (*this).base_heap_base.heap_thread_id = OS::get_current_thread_id();
        // Finish any ongoing garbage collection.
        if IncrementalMarking::is_marking(Heap::incremental_marking(Isolate::heap_mut((*this).isolate))) {
            Heap::finalize_incremental_marking_atomically(
                Isolate::heap_mut((*this).isolate),
                GarbageCollectionReason::ExternalFinalize,
            );
        }
        Sweeper::finish_if_running(&raw mut (*this).base_heap_base.sweeper);
    }

    pub unsafe fn detach_isolate(this: *mut Self) {
        unique_ptr::<SweepingOnMutatorThreadObserver, default_delete<SweepingOnMutatorThreadObserver>>::reset_ptr::<
            (),
            (),
            (),
        >(
            &raw mut (*this).sweeping_on_mutator_thread_observer,
            std::ptr::null_mut::<SweepingOnMutatorThreadObserver>(),
        );
        let heap_profiler = Heap::heap_profiler(Self::heap(this));
        if !heap_profiler.is_null() {
            HeapProfiler::set_native_move_listener(heap_profiler, unique_ptr::<HeapProfilerNativeMoveListener, default_delete<HeapProfilerNativeMoveListener>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()));
        }
        HeapBase::set_metric_recorder(
            this as *mut HeapBase,
            unique_ptr::<MetricRecorder, default_delete<MetricRecorder>>::from_mutrtcvoid(std::ptr::null_mut::<
                rt::c_void,
            >()),
        );
        // Propagate overridden stack state from the attached heap, if necessary.
        // TODO(b/326503098): This should not be required, to be removed when the
        // issue is resolved.
        check!(!(*this).detached_override_stack_state.to_bool(), c"!detached_override_stack_state_");
        if (*this).override_stack_state_scope.to_bool() {
            (*this).detached_override_stack_state = Heap::overridden_stack_state((*this).heap);
            unique_ptr::<EmbedderStackStateScope, default_delete<EmbedderStackStateScope>>::reset::<()>(
                &raw mut (*this).override_stack_state_scope,
                std::ptr::null_mut::<EmbedderStackStateScope>(),
            );
        }
        (*this).isolate = std::ptr::null_mut::<Isolate>();
        (*this).heap = std::ptr::null_mut::<Heap>();
        // Any future garbage collections will ignore the V8->C++ references.
        FatalOutOfMemoryHandler::set_custom_handler(HeapBase::oom_handler(this as *mut HeapBase), None);
        // Enter no GC scope.
        (*this).base_heap_base.no_gc_scope = (*this).base_heap_base.no_gc_scope.wrapping_add(1);
    }

    pub unsafe fn stack(this: *mut Self) -> *mut Stack {
        if !(*this).isolate.is_null() {
            Heap::stack_mut(Isolate::heap_mut((*this).isolate))
        } else {
            HeapBase::stack(this as *mut HeapBase)
        }
    }
}

pub unsafe fn is_memory_reducing_gc(flags: Flags<GarbageCollectionFlagValues, u8>) -> bool {
    bitand_4::<GarbageCollectionFlagValues, u8>(flags, GarbageCollectionFlagValues::ReduceMemory).to_u8() != 0
}

pub unsafe fn is_force_gc(flags: Flags<GarbageCollectionFlagValues, u8>) -> bool {
    bitand_4::<GarbageCollectionFlagValues, u8>(flags, GarbageCollectionFlagValues::Forced).to_u8() != 0
}

pub unsafe fn should_reduce_memory(flags: Flags<GarbageCollectionFlagValues, u8>) -> bool {
    is_memory_reducing_gc(flags) || is_force_gc(flags)
}

pub const INCREMENTAL_MARKING_CHECK_INTERVAL: usize = (128 * KB) as usize;

impl CppHeap {
    pub unsafe fn select_marking_type(this: *const Self) -> HeapMarkingType {
        // For now, force atomic marking for minor collections.
        if matches!(*optional::<CollectionType>::deref(&raw const (*this).collection_type), CollectionType::Minor) {
            return HeapMarkingType::Atomic;
        }
        if is_force_gc((*this).current_gc_flags) && !(*this).force_incremental_marking_for_testing {
            return HeapMarkingType::Atomic;
        }
        let marking_type = HeapBase::marking_support(this as *const HeapBase);
        // CollectionType is major at this point. Check the surrounding
        // MarkCompactCollector for whether we should rely on background threads in
        // this GC cycle.
        if matches!(marking_type, HeapMarkingType::IncrementalAndConcurrent)
            && !(*this).heap.is_null()
            && !MarkCompactCollector::use_background_threads_in_cycle(Heap::mark_compact_collector((*this).heap))
        {
            return HeapMarkingType::Incremental;
        }
        HeapBase::marking_support(this as *const HeapBase)
    }

    pub unsafe fn select_sweeping_type(this: *const Self) -> HeapSweepingType {
        // A forced GC normally sweeps atomically, which runs finalizers before the
        // collection returns. Tests that need to observe an object after it has been
        // found unreachable but before it is finalized opt out via
        // set_force_incremental_sweeping_for_testing(), which leaves sweeping deferred as
        // it would be in a natural GC.
        if is_force_gc((*this).current_gc_flags) && !(*this).force_incremental_sweeping_for_testing {
            return HeapSweepingType::Atomic;
        }
        HeapBase::sweeping_support(this as *const HeapBase)
    }

    pub unsafe fn update_gc_capabilities_from_flags(this: *mut Self) {
        // Runtime flags may only reduce what the embedder requested via
        // CppHeapCreateParams; they must never grant more. The std::min calls below
        // do that directly. The marking else-branch does it by assigning Atomic,
        // which is the least capable value. All of this depends on the enumerators
        // being ordered from least to most capable; reordering them would silently
        // grant more than was requested.
        const { assert!((HeapMarkingType::Atomic as u8) < HeapMarkingType::Incremental as u8) };
        const { assert!((HeapMarkingType::Incremental as u8) < HeapMarkingType::IncrementalAndConcurrent as u8) };
        const { assert!((HeapSweepingType::Atomic as u8) < HeapSweepingType::Incremental as u8) };
        const { assert!((HeapSweepingType::Incremental as u8) < HeapSweepingType::IncrementalAndConcurrent as u8) };
        rt::check!(
            !V8_FLAGS.cppheap_concurrent_marking.to_bool() || V8_FLAGS.cppheap_incremental_marking.to_bool(),
            v8_fatal,
            c"v8_flags.cppheap_concurrent_marking implies v8_flags.cppheap_incremental_marking"
        );
        if V8_FLAGS.cppheap_concurrent_marking.to_bool() {
            (*this).base_heap_base.marking_support = *min::<HeapMarkingType>(
                &raw const (*this).base_heap_base.marking_support,
                &HeapMarkingType::IncrementalAndConcurrent,
            );
        } else if V8_FLAGS.cppheap_incremental_marking.to_bool() {
            (*this).base_heap_base.marking_support = *min::<HeapMarkingType>(
                &raw const (*this).base_heap_base.marking_support,
                &HeapMarkingType::Incremental,
            );
        } else {
            (*this).base_heap_base.marking_support = HeapMarkingType::Atomic;
        }
        // Assigning unconditionally here would raise an embedder-requested Atomic
        // back up, silently ignoring CppHeapCreateParams::sweeping_support.
        (*this).base_heap_base.sweeping_support = *min::<HeapSweepingType>(
            &raw const (*this).base_heap_base.sweeping_support,
            &if V8_FLAGS.single_threaded_gc.to_bool() {
                HeapSweepingType::Incremental
            } else {
                HeapSweepingType::IncrementalAndConcurrent
            },
        );
    }

    pub unsafe fn initialize_marking(
        this: *mut Self,
        collection_type: CollectionType,
        mut schedule: shared_ptr<IncrementalMarkingSchedule>,
        mut gc_flags: Flags<GarbageCollectionFlagValues, u8>,
    ) {
        let _schedule = rt::guard(&raw mut schedule);
        if matches!(collection_type, CollectionType::Minor) {
            if !HeapBase::generational_gc_supported(this as *const HeapBase) {
                return;
            }
            // Notify GC tracer that CppGC started young GC cycle.
            GCTracer::notify_young_cpp_gc_running(Heap::tracer(Isolate::heap_mut((*this).isolate)));
        }
        (*this).collection_type = optional::<CollectionType>::from_v_ref(collection_type);
        check!(
            !Sweeper::is_sweeping_in_progress(&raw const (*this).base_heap_base.sweeper),
            c"!sweeper_.IsSweepingInProgress()"
        );
        // Check that previous cycle metrics for the same collection type have been
        // reported.
        if !Self::get_metric_recorder(this).is_null() {}
        if HeapBase::generational_gc_supported(this as *const HeapBase)
            && matches!(*optional::<CollectionType>::deref_mut(&raw mut (*this).collection_type), CollectionType::Major)
        {
            StatsCollector::notify_unmarking_started(
                HeapBase::stats_collector(this as *mut HeapBase),
                *optional::<CollectionType>::deref_mut(&raw mut (*this).collection_type),
            );
            let _stats_scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                HeapBase::stats_collector(this as *mut HeapBase),
                StatsCollectorScopeId::Unmark,
            ));
            rt::local!(unmarker = SequentialUnmarker::construct(HeapBase::raw_heap_mut(this as *mut HeapBase)));
        }
        if gc_flags.eq_2(GarbageCollectionFlagValues::NoFlags) {
            if Heap::is_current_gc_forced(Self::heap(this)) {
                <Flags<GarbageCollectionFlagValues, u8>>::bitor_assign(
                    &raw mut gc_flags,
                    GarbageCollectionFlagValues::Forced,
                );
            }
            if Heap::should_reduce_memory(Self::heap(this)) {
                <Flags<GarbageCollectionFlagValues, u8>>::bitor_assign(
                    &raw mut gc_flags,
                    GarbageCollectionFlagValues::ReduceMemory,
                );
            }
        }
        (*this).current_gc_flags = gc_flags;
        let marking_config = MarkingConfig {
            collection_type: *optional::<CollectionType>::deref_mut(&raw mut (*this).collection_type),
            stack_state: EmbedderStackState::NoHeapPointers,
            marking_type: Self::select_marking_type(this),
            is_forced_gc: if is_force_gc((*this).current_gc_flags) {
                IsForcedGC::Forced
            } else {
                IsForcedGC::NotForced
            },
        };
        if should_reduce_memory((*this).current_gc_flags) {
            // Only enable compaction when in a memory reduction garbage collection as
            // it may significantly increase the final garbage collection pause.
            Compactor::initialize_if_should_compact(
                &raw mut (*this).base_heap_base.compactor,
                marking_config.marking_type,
                marking_config.stack_state,
            );
        }
        if !schedule.to_bool() {
            <shared_ptr<IncrementalMarkingSchedule>>::assign_unique_ptr::<
                unique_ptr<IncrementalMarkingSchedule, default_delete<IncrementalMarkingSchedule>>,
                default_delete<IncrementalMarkingSchedule>,
            >(
                &raw mut schedule, &mut rt::scoped(IncrementalMarkingSchedule::create(V8_FLAGS.predictable.to_bool())).0
            );
        }
        unique_ptr::<MarkerBase, default_delete<MarkerBase>>::assign::<
            UnifiedHeapMarker,
            default_delete<UnifiedHeapMarker>,
        >(
            &raw mut (*this).base_heap_base.marker,
            &mut rt::scoped(make_unique_unified_heap_marker(
                if !(*this).isolate.is_null() {
                    Isolate::heap_mut(Self::isolate(this))
                } else {
                    std::ptr::null_mut::<Heap>()
                },
                Self::as_base(this),
                schedule,
                &mut (*this).base_heap_base.platform.get(),
                &raw const marking_config,
            ))
            .0,
        );
    }
}

pub unsafe fn get_v8_marking_worklists(
    isolate: *mut Isolate,
    collection_type: CollectionType,
) -> *mut MarkingWorklistsLocal {
    let heap = Isolate::heap_mut(isolate);
    if matches!(collection_type, CollectionType::Major) {
        MarkCompactCollector::local_marking_worklists(Heap::mark_compact_collector(heap))
    } else {
        MinorMarkSweepCollector::local_marking_worklists(Heap::minor_mark_sweep_collector(heap))
    }
}

impl CppHeap {
    pub unsafe fn start_marking(this: *mut Self) {
        check!((*this).marking_done, c"marking_done_");
        if !Self::tracing_initialized(this) {
            return;
        }
        if !(*this).isolate.is_null() {
            // Reuse the same local worklist for the mutator marking state which results
            // in directly processing the objects by the JS logic. Also avoids
            // publishing local objects.
            UnifiedHeapMarkingState::update(
                UnifiedHeapMarker::get_mutator_unified_heap_marking_state(MarkerBase::to(
                    (*this).base_heap_base.marker.arrow(),
                )),
                get_v8_marking_worklists(
                    (*this).isolate,
                    *optional::<CollectionType>::deref_mut(&raw mut (*this).collection_type),
                ),
            );
        }
        MarkerBase::start_marking((*this).base_heap_base.marker.arrow());
        (*this).marking_done = false;
    }

    pub unsafe fn last_bytes_marked(this: *const Self) -> usize {
        if Self::tracing_initialized(this) {
            MarkerBase::last_bytes_marked((*this).base_heap_base.marker.arrow())
        } else {
            0
        }
    }

    pub unsafe fn advance_marking(
        this: *mut Self,
        max_duration: TimeDelta,
        marked_bytes_limit: optional<usize>,
        stack_state: EmbedderStackState,
    ) -> bool {
        if !Self::tracing_initialized(this) {
            return true;
        }
        (*this).is_in_v8_marking_step = true;
        let _stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            HeapBase::stats_collector(this as *mut HeapBase),
            if (*this).base_heap_base.in_atomic_pause {
                StatsCollectorScopeId::AtomicMark
            } else {
                StatsCollectorScopeId::IncrementalMark
            },
        ));
        if (*this).base_heap_base.in_atomic_pause {
            MarkerBase::notify_concurrent_marking_of_work_if_needed(
                (*this).base_heap_base.marker.arrow(),
                TaskPriority::UserBlocking,
            );
        }
        (*this).marking_done = UnifiedHeapMarker::advance_marking_on_step(
            MarkerBase::to((*this).base_heap_base.marker.arrow()),
            max_duration,
            marked_bytes_limit,
            stack_state,
        );
        (*this).is_in_v8_marking_step = false;
        (*this).marking_done
    }

    pub unsafe fn is_marking_done(this: *const Self) -> bool {
        !Self::tracing_initialized(this) || (*this).marking_done
    }

    pub unsafe fn should_finalize_incremental_marking(this: *const Self) -> bool {
        !HeapBase::incremental_marking_supported(this as *const HeapBase) || Self::is_marking_done(this)
    }

    pub unsafe fn enter_process_global_atomic_pause(this: *mut Self) {
        if !Self::tracing_initialized(this) {
            return;
        }
        MarkerBase::enter_process_global_atomic_pause(
            MarkerBase::to((*this).base_heap_base.marker.arrow()) as *mut MarkerBase
        );
    }

    pub unsafe fn enter_final_pause(this: *mut Self, stack_state: EmbedderStackState) {
        check!(!HeapBase::is_gc_forbidden(this as *const HeapBase), c"!IsGCForbidden()");
        // Enter atomic pause even if tracing is not initialized. This is needed to
        // make sure that we always enable young generation from the atomic pause.
        (*this).base_heap_base.in_atomic_pause = true;
        if !Self::tracing_initialized(this) {
            return;
        }
        let marker = MarkerBase::to((*this).base_heap_base.marker.arrow());
        // Scan global handles conservatively in case we are attached to an Isolate.
        // TODO(1029379): Support global handle marking visitors with minor GC.
        if !(*this).isolate.is_null() {
            let heap = Isolate::heap_mut(Self::isolate(this));
            UnifiedHeapConservativeMarkingVisitor::set_conservative_traced_handles_marking_visitor(
                UnifiedHeapMarker::conservative_visitor(marker),
                make_unique_8::<
                    Heap,
                    *mut MarkingWorklistsLocal,
                    CollectionType,
                    ConservativeTracedHandlesMarkingVisitor,
                >(
                    heap,
                    get_v8_marking_worklists(
                        (*this).isolate,
                        *optional::<CollectionType>::deref_mut(&raw mut (*this).collection_type),
                    ),
                    *optional::<CollectionType>::deref_mut(&raw mut (*this).collection_type),
                ),
            );
        }
        MarkerBase::enter_atomic_pause(marker as *mut MarkerBase, stack_state);
        Compactor::cancel_if_should_not_compact(
            &raw mut (*this).base_heap_base.compactor,
            HeapMarkingType::Atomic,
            stack_state,
        );
    }

    pub unsafe fn finish_concurrent_marking_if_needed(this: *mut Self) -> bool {
        if !Self::tracing_initialized(this) {
            return true;
        }
        MarkerBase::join_concurrent_marking_if_needed((*this).base_heap_base.marker.arrow())
    }

    /// This method is used to re-enable concurrent marking when the isolate is
    /// moved into the foreground. This method expects that concurrent marking was
    /// not started initially because the isolate was in the background but is
    /// still generally supported.
    pub unsafe fn re_enable_concurrent_marking(this: *mut Self) {
        check!(!(*this).base_heap_base.in_atomic_pause, c"!in_atomic_pause_");
        MarkerBase::re_enable_concurrent_marking((*this).base_heap_base.marker.arrow());
    }

    pub unsafe fn write_barrier(this: *mut Self, object: *mut rt::c_void) {
        let header = HeapObjectHeader::from_object_mut(object);
        MarkerBase::write_barrier_for_object::<{ MarkerBaseWriteBarrierType::Dijkstra as i32 }>(
            (*this).base_heap_base.marker.arrow(),
            header,
        );
    }
}

pub unsafe fn record_embedder_marking_speed(tracer: *mut GCTracer, marking_time: TimeDelta, marked_bytes: usize) {
    GCTracer::record_embedder_marking_speed(tracer, marked_bytes, marking_time);
}

impl CppHeap {
    pub unsafe fn process_cross_thread_weakness(this: *mut Self) {
        check!((*this).base_heap_base.in_atomic_pause, c"in_atomic_pause_");
        check!((*this).marking_done, c"marking_done_");
        if !Self::tracing_initialized(this) {
            return;
        }
        MarkerBase::process_cross_thread_weakness_if_needed((*this).base_heap_base.marker.arrow());
    }

    pub unsafe fn finish_marking_and_process_weakness(this: *mut Self) {
        check!((*this).base_heap_base.in_atomic_pause, c"in_atomic_pause_");
        check!((*this).marking_done, c"marking_done_");
        // Check if the young generation was enabled via flag. We must enable young
        // generation before calling the custom weak callbacks to make sure that the
        // callbacks for old objects are registered in the remembered set.
        if V8_FLAGS.cppgc_young_generation.to_bool() {
            HeapBase::enable_generational_gc(this as *mut HeapBase);
        }
        if !Self::tracing_initialized(this) {
            (*this).base_heap_base.in_atomic_pause = false;
            return;
        }
        {
            rt::object!(
                disallow_gc_scope =
                    DisallowGarbageCollectionScope::construct(&raw mut (*this).base_heap_base.base_heap_handle)
            );
            rt::scoped!(
                OptionalWeakProcessingForGlobalHandlesScope,
                global_handles_scope = OptionalWeakProcessingForGlobalHandlesScope::new()
            );
            if !(*this).isolate.is_null() {
                OptionalWeakProcessingForGlobalHandlesScope::emplace_traced_handles(
                    &raw mut global_handles_scope,
                    Isolate::traced_handles((*this).isolate),
                );
            }
            MarkerBase::leave_atomic_pause((*this).base_heap_base.marker.arrow());
        }
        unique_ptr::<MarkerBase, default_delete<MarkerBase>>::reset_ptr::<(), (), ()>(
            &raw mut (*this).base_heap_base.marker,
            std::ptr::null_mut::<MarkerBase>(),
        );
        if !(*this).isolate.is_null() {
            // The size is used for recomputing the global heap limit.
            atomic::<usize, AtomicBaseTrue<usize>>::assign(
                &raw mut (*this).used_size,
                StatsCollector::marked_bytes((*this).base_heap_base.stats_collector.arrow()),
            );
            // Force a check next time increased memory is reported. This allows for
            // setting limits close to actual heap sizes.
            (*this).allocated_size_limit_for_check = 0;
            record_embedder_marking_speed(
                Heap::tracer(Isolate::heap_mut((*this).isolate)),
                StatsCollector::marking_time((*this).base_heap_base.stats_collector.arrow()),
                __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(&raw const (*this).used_size.base.base),
            );
        }
    }

    pub unsafe fn compact_and_sweep(this: *mut Self) {
        if !Self::tracing_initialized(this) {
            return;
        }
        // The allocated bytes counter in v8 was reset to the current marked bytes, so
        // any pending allocated bytes updates should be discarded.
        (*this).buffered_allocated_bytes = 0;
        let bytes_allocated_in_prefinalizers: usize = {
            // Pre-finalizers may reset `TracedReference`s of objects that are about to
            // be destroyed, either directly or through some method they invoke. Traced
            // nodes of dead references have already been reclaimed in
            // `TracedHandles::reset_dead_nodes()` in the atomic pause, so freeing them
            // eagerly here would free the same node twice, corrupting the free list.
            // Running pre-finalizers as sweeping on the mutator thread makes
            // `TracedHandles::Destroy()` skip reclamation; still-in-use nodes are
            // reclaimed in the next GC cycle instead.
            rt::scoped!(
                OptionalSweepingOnMutatorThreadForGlobalHandlesScope,
                global_handles_scope = OptionalSweepingOnMutatorThreadForGlobalHandlesScope::new()
            );
            if !(*this).isolate.is_null() {
                OptionalSweepingOnMutatorThreadForGlobalHandlesScope::emplace_isolate_ref(
                    &raw mut global_handles_scope,
                    (*this).isolate,
                );
            }
            HeapBase::execute_pre_finalizers(this as *mut HeapBase)
        };
        HeapBase::reset_remembered_set(this as *mut HeapBase);
        // We can reset the remembered set on each GC because surviving Oilpan objects
        // are immediately considered old.
        Self::reset_cross_heap_remembered_set(this);
        HeapBase::filter_sampled_objects(this as *mut HeapBase);
        {
            rt::object!(no_gc = NoGarbageCollectionScope::construct(&raw mut (*this).base_heap_base.base_heap_handle));
            let mut compactable_space_handling = CompactableSpaceHandling::Sweep;
            {
                rt::scoped!(
                    OptionalSweepingOnMutatorThreadForGlobalHandlesScope,
                    global_handles_scope = OptionalSweepingOnMutatorThreadForGlobalHandlesScope::new()
                );
                if !(*this).isolate.is_null() {
                    OptionalSweepingOnMutatorThreadForGlobalHandlesScope::emplace_isolate_ref(
                        &raw mut global_handles_scope,
                        (*this).isolate,
                    );
                }
                compactable_space_handling =
                    Compactor::compact_spaces_if_enabled(&raw mut (*this).base_heap_base.compactor);
            }
            let sweeping_config = SweepingConfig {
                sweeping_type: Self::select_sweeping_type(this),
                compactable_space_handling,
                free_memory_handling: if should_reduce_memory((*this).current_gc_flags) {
                    FreeMemoryHandling::ReleaseMemory
                } else {
                    FreeMemoryHandling::RetainMemory
                },
            };
            Sweeper::start(HeapBase::sweeper_mut(this as *mut HeapBase), sweeping_config);
        }
        (*this).base_heap_base.in_atomic_pause = false;
        OptionalDestructBaseTrue::<CollectionType>::reset(
            &raw mut (*this).collection_type.base.base.base.base.base.base,
        );
    }

    /// StatsCollector::AllocationObserver interface.
    pub unsafe fn allocated_object_size_increased(this: *mut Self, bytes: usize) {
        (*this).buffered_allocated_bytes = (*this).buffered_allocated_bytes.wrapping_add(bytes as isize);
        Self::report_buffered_allocation_size_if_possible(this);
    }

    pub unsafe fn allocated_object_size_decreased(this: *mut Self, bytes: usize) {
        (*this).buffered_allocated_bytes = (*this).buffered_allocated_bytes.wrapping_sub(bytes as isize);
        Self::report_buffered_allocation_size_if_possible(this);
    }

    pub unsafe fn report_buffered_allocation_size_if_possible(this: *mut Self) {
        // Reporting memory to V8 may trigger GC.
        if !Self::is_gc_allowed(this) {
            return;
        }
        // We are in attached state.
        // The calls below may trigger full GCs that are synchronous and also execute
        // epilogue callbacks. Since such callbacks may allocate, the counter must
        // already be zeroed by that time.
        let bytes_to_report = (*this).buffered_allocated_bytes;
        (*this).buffered_allocated_bytes = 0;
        if bytes_to_report < 0 {
            AtomicBaseTrue::<usize>::fetch_sub(
                &raw mut (*this).used_size.base,
                bytes_to_report.wrapping_neg() as usize,
                MEMORY_ORDER_RELAXED,
            );
        } else {
            AtomicBaseTrue::<usize>::fetch_add(
                &raw mut (*this).used_size.base,
                bytes_to_report as usize,
                MEMORY_ORDER_RELAXED,
            );
            (*this).allocated_size = (*this).allocated_size.wrapping_add(bytes_to_report as usize);
            let heap = Isolate::heap_mut((*this).isolate);
            if (*this).allocated_size > (*this).allocated_size_limit_for_check {
                if V8_FLAGS.incremental_marking.to_bool() {
                    Heap::start_incremental_marking_if_allocation_limit_is_reached(
                        heap,
                        Heap::main_thread_local_heap(heap),
                        Heap::gc_flags_for_incremental_marking(heap),
                        GC_CALLBACK_SCHEDULE_IDLE_GARBAGE_COLLECTION,
                    );
                    if IncrementalMarking::is_major_marking(Heap::incremental_marking(heap)) {
                        if Heap::allocation_limit_overshot_by_large_margin(heap) {
                            Heap::finalize_incremental_marking_atomically(
                                heap,
                                GarbageCollectionReason::ExternalFinalize,
                            );
                        } else {
                            IncrementalMarking::advance_on_allocation(Heap::incremental_marking(heap));
                        }
                    }
                } else if Heap::deserialization_complete(heap) {
                    if Heap::global_space_available(heap) == 0 || Heap::old_generation_space_available(heap) == 0 {
                        Heap::collect_garbage(
                            heap,
                            AllocationSpace::OLD_SPACE,
                            if Heap::old_generation_space_available(heap) == 0 {
                                GarbageCollectionReason::AllocationLimit
                            } else {
                                GarbageCollectionReason::GlobalAllocationLimit
                            },
                            NO_GC_CALLBACK_FLAGS,
                            PerformHeapLimitCheck::new(true),
                            PerformIneffectiveMarkCompactCheck::new(true),
                        );
                    }
                }
                (*this).allocated_size_limit_for_check =
                    (*this).allocated_size.wrapping_add(INCREMENTAL_MARKING_CHECK_INTERVAL);
            }
        }
    }

    pub unsafe fn collect_garbage_for_testing(
        this: *mut Self,
        collection_type: CollectionType,
        stack_state: EmbedderStackState,
    ) {
        if !Self::is_detached_gc_allowed(this) {
            return;
        }
        // Finish sweeping in case it is still running.
        Sweeper::finish_if_running(HeapBase::sweeper_mut(this as *mut HeapBase));
        if !(*this).isolate.is_null() {
            v8_isolate::Isolate::request_garbage_collection_for_testing_with_stack_state(
                (*this).isolate as *mut v8_isolate::Isolate,
                GarbageCollectionType::FullGarbageCollection,
                stack_state,
            );
            return;
        }
        Stack::set_marker_if_needed_and_callback(
            Self::stack(this),
            function_ref::FunctionRef::<unsafe fn(usize)>::new::<
                *mut CollectGarbageForTestingClosure,
                CollectGarbageForTestingClosure,
            >(&mut CollectGarbageForTestingClosure { this_: this, collection_type, stack_state }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectGarbageForTestingClosure {
    pub this_: *mut CppHeap,
    pub collection_type: CollectionType,
    pub stack_state: EmbedderStackState,
}

impl CollectGarbageForTestingClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // Perform an atomic GC, with starting incremental/concurrent marking and
        // immediately finalizing the garbage collection.
        if !HeapBase::is_marking((*this).this_ as *const HeapBase) {
            CppHeap::initialize_marking(
                (*this).this_,
                (*this).collection_type,
                <shared_ptr<IncrementalMarkingSchedule>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                <Flags<GarbageCollectionFlagValues, u8>>::from_flag_garbage_collection_flag_values(
                    GarbageCollectionFlagValues::Forced,
                ),
            );
            CppHeap::start_marking((*this).this_);
        }
        CppHeap::enter_final_pause((*this).this_, (*this).stack_state);
        CppHeap::enter_process_global_atomic_pause((*this).this_);
        check!(
            CppHeap::advance_marking(
                (*this).this_,
                TimeDelta::max(),
                optional::<usize>::from_v(usize::MAX),
                EmbedderStackState::MayContainHeapPointers
            ),
            c"AdvanceMarking(v8::base::TimeDelta::Max(), SIZE_MAX, StackState::kMayContainHeapPointers)"
        );
        if CppHeap::finish_concurrent_marking_if_needed((*this).this_) {
            check!(
                CppHeap::advance_marking(
                    (*this).this_,
                    TimeDelta::max(),
                    optional::<usize>::from_v(usize::MAX),
                    EmbedderStackState::MayContainHeapPointers
                ),
                c"AdvanceMarking(v8::base::TimeDelta::Max(), SIZE_MAX, StackState::kMayContainHeapPointers)"
            );
        }
        CppHeap::finish_marking_and_process_weakness((*this).this_);
        CppHeap::compact_and_sweep((*this).this_);
        CppHeap::finish_atomic_sweeping_if_running((*this).this_);
    }
}

rt::forward!(CollectGarbageForTestingClosure as Call_2: call(this: *const Self) = Self::call);

impl CppHeap {
    /// Testing-only APIs.
    pub unsafe fn enable_detached_garbage_collections_for_testing(this: *mut Self) {
        check!(!(*this).in_detached_testing_mode, c"!in_detached_testing_mode_");
        check_null!((*this).isolate, c"(isolate_) == nullptr");
        (*this).base_heap_base.no_gc_scope = (*this).base_heap_base.no_gc_scope.wrapping_sub(1);
        (*this).in_detached_testing_mode = true;
        CppgcPlatformAdapter::enable_detached_mode_for_testing(
            HeapBase::platform(this as *mut HeapBase) as *mut CppgcPlatformAdapter
        );
    }

    pub unsafe fn start_incremental_garbage_collection_for_testing(this: *mut Self) {
        if HeapBase::is_marking(this as *const HeapBase) {
            return;
        }
        (*this).force_incremental_marking_for_testing = true;
        Self::initialize_marking(
            this,
            CollectionType::Major,
            <shared_ptr<IncrementalMarkingSchedule>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            <Flags<GarbageCollectionFlagValues, u8>>::from_flag_garbage_collection_flag_values(
                GarbageCollectionFlagValues::Forced,
            ),
        );
        Self::start_marking(this);
        (*this).force_incremental_marking_for_testing = false;
    }

    pub unsafe fn finalize_incremental_garbage_collection_for_testing(
        this: *mut Self,
        stack_state: EmbedderStackState,
    ) {
        if HeapBase::is_marking(this as *const HeapBase) {
            Self::collect_garbage_for_testing(this, CollectionType::Major, stack_state);
        }
        Sweeper::finish_if_running(&raw mut (*this).base_heap_base.sweeper);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn report_custom_space_statistics(
    raw_heap: *mut RawHeap,
    custom_spaces: *mut vector<CustomSpaceIndex, allocator<CustomSpaceIndex>>,
    mut receiver: unique_ptr<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>,
) {
    let _receiver = rt::guard(&raw mut receiver);
    for custom_space_index in rt::values(
        vector::<CustomSpaceIndex, allocator<CustomSpaceIndex>>::begin_mut(custom_spaces).__i,
        vector::<CustomSpaceIndex, allocator<CustomSpaceIndex>>::end_mut(custom_spaces).__i,
    ) {
        let space = RawHeap::custom_space(raw_heap, custom_space_index) as *const BaseSpace;
        let allocated_bytes = accumulate_base_page(
            BaseSpace::begin(space),
            BaseSpace::end(space),
            0,
            ReportCustomSpaceStatisticsClosure { _empty: 0 },
        ) as usize;
        CustomSpaceStatisticsReceiver::allocated_bytes(receiver.arrow(), custom_space_index, allocated_bytes);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReportCustomSpaceStatisticsClosure {
    pub _empty: u8,
}

impl ReportCustomSpaceStatisticsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, sum: usize, page: *mut BasePage) -> usize {
        sum.wrapping_add(BasePage::allocated_bytes_at_last_gc(page))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectCustomSpaceStatisticsAtLastGCTask {
    pub base: Task,
    pub heap: *mut HeapBase,
    pub custom_spaces: vector<CustomSpaceIndex, allocator<CustomSpaceIndex>>,
    pub receiver: unique_ptr<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>,
}

#[cfg(not(feature = "libv8.so"))]
impl CollectCustomSpaceStatisticsAtLastGCTask {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const CollectCustomSpaceStatisticsAtLastGCTaskVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>::destroy::<(), (), ()>(
            &raw mut (*this).receiver,
        );
        vector::<CustomSpaceIndex, allocator<CustomSpaceIndex>>::destroy(&raw mut (*this).custom_spaces);
        Task::destroy(this as *mut Task);
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(CollectCustomSpaceStatisticsAtLastGCTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl CollectCustomSpaceStatisticsAtLastGCTask {
    pub const TASK_DELAY_MS: TimeDelta = TimeDelta { delta: 10000 };
}

pub static TASK_DELAY_MS_STATIC: rt::Const<TimeDelta> =
    rt::Const::new(CollectCustomSpaceStatisticsAtLastGCTask::TASK_DELAY_MS);

impl CollectCustomSpaceStatisticsAtLastGCTask {
    #[inline]
    pub unsafe fn new(
        heap: *mut HeapBase,
        custom_spaces: *mut vector<CustomSpaceIndex, allocator<CustomSpaceIndex>>,
        mut receiver: unique_ptr<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>,
    ) -> Self {
        let _receiver = rt::guard(&raw mut receiver);
        let mut this = Self {
            base: Task::new(),
            heap,
            custom_spaces: vector::<CustomSpaceIndex, allocator<CustomSpaceIndex>>::new_move(custom_spaces),
            receiver:
                unique_ptr::<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>::new_move(
                    &raw mut receiver,
                ),
        };
        this.base.vptr = rt::table!(COLLECT_CUSTOM_SPACE_STATISTICS_AT_LAST_GC_TASK_VTABLE);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let sweeper = HeapBase::sweeper_mut((*this).heap);
        if Sweeper::perform_sweep_on_mutator_thread(
            sweeper,
            Self::STEP_SIZE_MS,
            StatsCollectorScopeId::SweepInTaskForStatistics,
        ) {
            // Sweeping is done.
            report_custom_space_statistics(
                HeapBase::raw_heap_mut((*this).heap),
                &mut rt::scoped(vector::<CustomSpaceIndex, allocator<CustomSpaceIndex>>::new_move(
                    &raw mut (*this).custom_spaces,
                ))
                .0,
                unique_ptr::<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>::new_move(
                    &raw mut (*this).receiver,
                ),
            );
        } else {
            TaskRunner::post_delayed_task(
                rt::scoped(platform::Platform::get_foreground_task_runner(HeapBase::platform((*this).heap))).0.arrow(),
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr::<unique_ptr<Self, default_delete<Self>>, Self>(
                    &mut rt::scoped(make_unique_collect_custom_space_statistics_at_last_gc_task(
                        (*this).heap,
                        &raw mut (*this).custom_spaces,
                        &raw mut (*this).receiver,
                    ))
                    .0,
                ),
                TimeDelta::in_seconds_f(TASK_DELAY_MS_STATIC.p()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_645_VALUE.p() }),
            );
        }
    }

    pub const STEP_SIZE_MS: TimeDelta = TimeDelta { delta: 5000 };
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectCustomSpaceStatisticsAtLastGCTaskVtable {
    pub destroy: unsafe fn(*mut CollectCustomSpaceStatisticsAtLastGCTask),
    pub delete: unsafe fn(*mut CollectCustomSpaceStatisticsAtLastGCTask),
    pub run: unsafe fn(*mut CollectCustomSpaceStatisticsAtLastGCTask),
}

#[cfg(not(feature = "libv8.so"))]
pub static COLLECT_CUSTOM_SPACE_STATISTICS_AT_LAST_GC_TASK_VTABLE: rt::Const<(
    rt::VTable<CollectCustomSpaceStatisticsAtLastGCTaskVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CollectCustomSpaceStatisticsAtLastGCTaskVtable {
        destroy: CollectCustomSpaceStatisticsAtLastGCTask::destroy,
        delete: |p0| unsafe {
            CollectCustomSpaceStatisticsAtLastGCTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: CollectCustomSpaceStatisticsAtLastGCTask::run,
    },
},));

impl CppHeap {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn collect_custom_space_statistics_at_last_gc(
        this: *mut Self,
        custom_spaces: *mut vector<CustomSpaceIndex, allocator<CustomSpaceIndex>>,
        mut receiver: unique_ptr<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>,
    ) {
        let _receiver = rt::guard(&raw mut receiver);
        if Sweeper::is_sweeping_in_progress(HeapBase::sweeper_mut(this as *mut HeapBase)) {
            TaskRunner::post_delayed_task(
                rt::scoped(platform::Platform::get_foreground_task_runner(HeapBase::platform(this as *mut HeapBase)))
                    .0
                    .arrow(),
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr::<
                    unique_ptr<
                        CollectCustomSpaceStatisticsAtLastGCTask,
                        default_delete<CollectCustomSpaceStatisticsAtLastGCTask>,
                    >,
                    CollectCustomSpaceStatisticsAtLastGCTask,
                >(
                    &mut rt::scoped(make_unique_collect_custom_space_statistics_at_last_gc_task(
                        Self::as_base(this),
                        custom_spaces,
                        &raw mut receiver,
                    ))
                    .0,
                ),
                TimeDelta::in_seconds_f(TASK_DELAY_MS_STATIC.p()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_138_VALUE.p() }),
            );
            return;
        }
        report_custom_space_statistics(
            HeapBase::raw_heap_mut(this as *mut HeapBase),
            &mut rt::scoped(vector::<CustomSpaceIndex, allocator<CustomSpaceIndex>>::new_move(custom_spaces)).0,
            unique_ptr::<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>::new_move(
                &raw mut receiver,
            ),
        );
    }

    pub unsafe fn get_metric_recorder(this: *const Self) -> *mut MetricRecorderAdapter {
        StatsCollector::get_metric_recorder((*this).base_heap_base.stats_collector.arrow())
            as *mut MetricRecorderAdapter
    }

    pub unsafe fn finish_sweeping_if_running(this: *mut Self) {
        Sweeper::finish_if_running(&raw mut (*this).base_heap_base.sweeper);
        if !(*this).isolate.is_null() && should_reduce_memory((*this).current_gc_flags) {
            TracedHandles::delete_empty_blocks(Isolate::traced_handles((*this).isolate));
        }
    }

    pub unsafe fn finish_atomic_sweeping_if_running(this: *mut Self) {
        // Young generation GCs are optional and as such sweeping is not necessarily
        // running.
        if Sweeper::is_sweeping_in_progress(&raw const (*this).base_heap_base.sweeper)
            && matches!(Self::select_sweeping_type(this), HeapSweepingType::Atomic)
        {
            Self::finish_sweeping_if_running(this);
        }
    }

    pub unsafe fn finish_sweeping_if_out_of_work(this: *mut Self) {
        Sweeper::finish_if_out_of_work(&raw mut (*this).base_heap_base.sweeper);
    }

    pub unsafe fn create_cpp_marking_state(
        this: *mut Self,
    ) -> unique_ptr<CppMarkingState, default_delete<CppMarkingState>> {
        if !Self::tracing_initialized(this) {
            return unique_ptr::new();
        }
        make_unique_with_args_2::<
            *mut unique_ptr<MarkingStateBase, default_delete<MarkingStateBase>>,
            CppMarkingState,
            unique_ptr<MarkingStateBase, default_delete<MarkingStateBase>>,
        >(
            &mut rt::scoped(make_unique::<
                MarkingStateBase,
                unique_ptr<MarkingStateBase, default_delete<MarkingStateBase>>,
            >(MarkingStateBase::new(
                Self::as_base(this),
                UnifiedHeapMarker::get_marking_worklists(MarkerBase::to(HeapBase::marker(this as *const HeapBase))),
            )))
            .0,
        )
    }

    pub unsafe fn create_cpp_marking_state_for_mutator_thread(
        this: *mut Self,
    ) -> unique_ptr<CppMarkingState, default_delete<CppMarkingState>> {
        if !Self::tracing_initialized(this) {
            return unique_ptr::new();
        }
        make_unique::<CppMarkingState, unique_ptr<CppMarkingState, default_delete<CppMarkingState>>>(
            CppMarkingState::new(UnifiedHeapMarker::get_mutator_marking_state(MarkerBase::to(HeapBase::marker(
                this as *const HeapBase,
            ))) as *mut MarkingStateBase),
        )
    }

    /// cppgc::internal::GarbageCollector interface.
    pub unsafe fn collect_garbage(this: *mut Self, config: GCConfig) {
        if !Self::is_gc_allowed(this) {
            return;
        }
        // TODO(mlippautz): Respect full config.
        let flags: GCFlag = if matches!(config.free_memory_handling, FreeMemoryHandling::ReleaseMemory) {
            GCFlag::ReduceMemoryFootprint
        } else {
            GCFlag::NoFlags
        };
        Heap::collect_all_garbage(
            Isolate::heap_mut((*this).isolate),
            GCFlags::from_flag_gc_flag(flags),
            GarbageCollectionReason::CppHeapAllocationFailure,
            NO_GC_CALLBACK_FLAGS,
            PerformHeapLimitCheck::new(true),
        );
    }

    pub unsafe fn overridden_stack_state(this: *const Self) -> optional<EmbedderStackState> {
        if !(*this).heap.is_null() {
            Heap::overridden_stack_state((*this).heap)
        } else {
            (*this).detached_override_stack_state
        }
    }

    pub unsafe fn set_override_stack_state(this: *mut Self, state: EmbedderStackState) {
        check!(!(*this).detached_override_stack_state.to_bool(), c"!detached_override_stack_state_");
        check!(!(*this).override_stack_state_scope.to_bool(), c"!override_stack_state_scope_");
        if !(*this).heap.is_null() {
            unique_ptr::<EmbedderStackStateScope, default_delete<EmbedderStackStateScope>>::assign_move_unique_ptr(
                &raw mut (*this).override_stack_state_scope,
                &mut rt::scoped(make_unique_embedder_stack_state_scope(
                    (*this).heap,
                    EmbedderStackStateOrigin::ExplicitInvocation,
                    state,
                ))
                .0,
            );
        } else {
            (*this).detached_override_stack_state = optional::<EmbedderStackState>::from_v_ref(state);
        }
    }

    pub unsafe fn clear_overridden_stack_state(this: *mut Self) {
        if !(*this).heap.is_null() {
            check!(!(*this).detached_override_stack_state.to_bool(), c"!detached_override_stack_state_");
            rt::check!((*this).override_stack_state_scope.to_bool(), v8_fatal, c"override_stack_state_scope_");
            unique_ptr::<EmbedderStackStateScope, default_delete<EmbedderStackStateScope>>::reset::<()>(
                &raw mut (*this).override_stack_state_scope,
                std::ptr::null_mut::<EmbedderStackStateScope>(),
            );
        } else {
            rt::check!((*this).detached_override_stack_state.to_bool(), v8_fatal, c"detached_override_stack_state_");
            check!(!(*this).override_stack_state_scope.to_bool(), c"!override_stack_state_scope_");
            OptionalDestructBaseTrue::<EmbedderStackState>::reset(
                &raw mut (*this).detached_override_stack_state.base.base.base.base.base.base,
            );
        }
    }

    pub unsafe fn start_incremental_garbage_collection(this: *mut Self, p1: GCConfig) { unimplemented!() }

    pub unsafe fn retry_allocate(this: *mut Self, allocate: FunctionRef<unsafe fn(usize) -> bool>) -> bool {
        if !Self::is_gc_allowed(this) {
            return false;
        }
        HeapAllocator::retry_custom_allocate(
            Heap::allocator(Isolate::heap_mut((*this).isolate)),
            allocate,
            AllocationType::Old,
            GarbageCollectionReason::AllocationFailure,
        )
    }

    pub unsafe fn epoch(this: *const Self) -> usize { unimplemented!() }

    pub unsafe fn update_allocation_timeout(this: *mut Self) -> optional<i32> {
        if V8_FLAGS.cppgc_random_gc_interval.to_i32() == 0 {
            return optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        if !optional::<RandomNumberGenerator>::to_bool_2(&raw const (*this).allocation_timeout_rng) {
            optional::<RandomNumberGenerator>::emplace_i32(
                &raw mut (*this).allocation_timeout_rng,
                &raw mut (*V8_FLAGS.p()).fuzzer_random_seed,
            );
        }
        optional::from_v(
            RandomNumberGenerator::next_int_with_max(
                optional::<RandomNumberGenerator>::arrow_mut(&raw mut (*this).allocation_timeout_rng),
                V8_FLAGS.cppgc_random_gc_interval.to_i32(),
            )
            .wrapping_add(1),
        )
    }

    pub unsafe fn reset_cross_heap_remembered_set(this: *mut Self) {
        if !HeapBase::generational_gc_supported(this as *const HeapBase) {
            return;
        }
        CrossHeapRememberedSet::reset(&raw mut (*this).cross_heap_remembered_set, (*this).isolate);
    }

    pub unsafe fn update_gc_capabilities_from_flags_for_testing(this: *mut Self) {
        Self::update_gc_capabilities_from_flags(this);
    }

    pub unsafe fn is_detached_gc_allowed(this: *const Self) -> bool {
        (!(*this).isolate.is_null() || (*this).in_detached_testing_mode)
            && HeapBase::is_gc_allowed(this as *const HeapBase)
    }

    pub unsafe fn is_gc_allowed(this: *const Self) -> bool {
        !(*this).isolate.is_null() && HeapBase::is_gc_allowed(this as *const HeapBase)
    }

    pub unsafe fn current_thread_is_heap_thread(this: *const Self) -> bool {
        if !(*this).is_detached && !(*this).isolate.is_null() && Isolate::was_locker_ever_used((*this).isolate) {
            // If v8::Locker has been used, we only check if the isolate is now locked
            // by the current thread.
            return ThreadManager::is_locked_by_current_thread(Isolate::thread_manager((*this).isolate));
        }
        HeapBase::current_thread_is_heap_thread(this as *const HeapBase)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_js/cpp_heap.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
