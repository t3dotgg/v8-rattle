// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/cpp-heap.cc, src/heap/cppgc-js/cpp-heap.h

use std::ptr;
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
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_metrics::{
    GarbageCollectionFullMainThreadBatchedIncrementalMark, GarbageCollectionFullMainThreadBatchedIncrementalSweep,
    RecorderContextId,
};
use crate::include::v8_platform::{
    JobHandle, JobTask, PageAllocator, Platform, Task, TaskPriority, TaskRunner, TracingController,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::min;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::memory::{
    allocator, default_delete, make_shared_with_arg, make_unique, make_unique_with_args_2, shared_ptr, unique_ptr,
};
use crate::lib::numeric::accumulate_base_page;
use crate::lib::optional::{
    NULLOPT, OptionalSweepingOnMutatorThreadForGlobalHandlesScope, OptionalWeakProcessingForGlobalHandlesScope,
    __optional_destruct_base, optional_2, optional_3,
};
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_126_VALUE, SOURCE_LOCATION_IMPL_160_VALUE, SOURCE_LOCATION_IMPL_309_VALUE, source_location,
};
use crate::lib::string::string;
use crate::lib::vector::{VectorCustomSpaceBase, vector};
use crate::src::base::flags::{Flags, GCFlags, bitand_4};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::{check, check_5, check_null, unimplemented, v8_fatal};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::{PerformHeapLimitCheck, PerformIneffectiveMarkCompactCheck};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::common::assert_scope::{DisallowJSObjectModification, DisallowJavascriptExecution};
use crate::src::common::globals::{AllocationSpace, AllocationType, GarbageCollectionReason};
use crate::src::copies::lib::memory::{
    make_unique_concurrent_unified_heap_marking_visitor, make_unique_conservative_traced_handles_marking_visitor,
    make_unique_cpp_heap, make_unique_embedder_stack_state_scope, make_unique_metric_recorder_adapter,
    make_unique_minor_gc_heap_growing, make_unique_sweeping_on_mutator_thread_for_global_handles_observer,
    make_unique_with_args_collect_custom_space_statistics_at_last_gc_task, make_unique_with_args_unified_heap_marker,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::base::incremental_marking_schedule::IncrementalMarkingSchedule;
use crate::src::heap::base::stack::{Stack, StackVisitor, StackVisitorVtable};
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
use crate::src::heap::cppgc_internal::marker::{MarkerBase, MarkerBaseWriteBarrierType};
use crate::src::heap::cppgc_internal::marking_state::{ConcurrentMarkingState, MarkingStateBase, MutatorMarkingState};
use crate::src::heap::cppgc_internal::marking_visitor::ConservativeMarkingVisitor;
use crate::src::heap::cppgc_internal::marking_worklists::MarkingWorklists;
use crate::src::heap::cppgc_internal::metric_recorder::{
    GCCycle, GCCycleType, MainThreadIncrementalMark, MainThreadIncrementalSweep, MetricRecorder,
};
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::platform::{get_global_oom_handler, get_global_page_allocator};
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::stats_collector::{
    InternalScope, ScopeContext, StatsCollector, StatsCollectorAllocationObserver,
    StatsCollectorAllocationObserverVtable, StatsCollectorScopeId, TraceCategory,
};
use crate::src::heap::cppgc_internal::sweeper::SweepingOnMutatorThreadObserver;
use crate::src::heap::cppgc_internal::unmarker::SequentialUnmarker;
use crate::src::heap::cppgc_internal::visitor::ConservativeTracingVisitor;
use crate::src::heap::cppgc_js::cpp_marking_state::CppMarkingState;
use crate::src::heap::cppgc_js::cross_heap_remembered_set::CrossHeapRememberedSet;
use crate::src::heap::cppgc_js::unified_heap_marking_state::UnifiedHeapMarkingState;
use crate::src::heap::cppgc_js::unified_heap_marking_visitor::MutatorUnifiedHeapMarkingVisitor;
use crate::src::heap::gc_tracer::GCTracer;
use crate::src::heap::heap::{EmbedderStackStateOrigin, EmbedderStackStateScope, GCFlag, Heap};
use crate::src::heap::marking_worklist::MarkingWorklistsLocal;
use crate::src::heap::traced_handles_marking_visitor::ConservativeTracedHandlesMarkingVisitor;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::objects::tagged::TaggedUnion;
use crate::src::objects::union::UnionCppGCManagedBase;
use crate::src::profiler::heap_profiler::{HeapProfiler, HeapProfilerNativeMoveListener};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::common::assert_scope::AllowJSObjectModification, src::common::assert_scope::AllowJavascriptExecution};

/// A C++ heap implementation used with V8 to implement unified heap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeap {
    pub base_heap_base: HeapBase,
    pub base_cpp_heap: v8_cppgc::CppHeap,
    pub base_allocation_observer: StatsCollectorAllocationObserver,
    pub base_garbage_collector: GarbageCollector,
    pub isolate: Ptr<Isolate>,
    pub heap: Ptr<Heap>,
    /// Token to indicate that the isolate is alive. The token is only reset to
    /// false when the CppHeap gets released from the isolate. Otherwise, the
    /// CppHeap dies together with the isolate, and therefore the token never has
    /// to be set to false.
    pub isolate_alive_token: shared_ptr<bool>,
    pub marking_done: bool,
    /// |collection_type| is initialized when marking is in progress.
    pub collection_type: optional_2<CollectionType>,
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
    pub used_size: atomic<usize, __atomic_base<usize>>,
    /// Total bytes allocated. Monotonically increasing value. Used to
    /// approximate allocation rate.
    pub allocated_size: usize,
    /// Limit for |allocated_size| in bytes to avoid checking for starting a GC
    /// on each increment.
    pub allocated_size_limit_for_check: usize,
    pub detached_override_stack_state: optional_2<EmbedderStackState>,
    pub override_stack_state_scope: unique_ptr<EmbedderStackStateScope, default_delete<EmbedderStackStateScope>>,
    /// Use standalone RNG to avoid initialization order dependency.
    pub allocation_timeout_rng: optional_3<RandomNumberGenerator>,
    pub is_detached: bool,
}

rt::derives!(CppHeap, base_heap_base: HeapBase);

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
    pub cpp_heap: Ptr<CppHeap>,
    pub incremental_mark_batched_events: GarbageCollectionFullMainThreadBatchedIncrementalMark,
    pub incremental_sweep_batched_events: GarbageCollectionFullMainThreadBatchedIncrementalSweep,
    pub last_full_gc_event: optional_3<GCCycle>,
    pub last_young_gc_event: optional_3<GCCycle>,
    pub last_incremental_mark_event: optional_3<MainThreadIncrementalMark>,
}

rt::derives!(MetricRecorderAdapter, base: MetricRecorder);

impl MetricRecorderAdapter {
    pub const MAX_BATCHED_EVENTS: i32 = 16;

    #[inline]
    pub unsafe fn construct(&self, cpp_heap: Ptr<CppHeap>) {
        *self.p().cast::<MetricRecorder>().m() = MetricRecorder::new();
        self.m().vptr = Ptr::new(rt::table!(METRIC_RECORDER_ADAPTER_VTABLE));
        self.m().cpp_heap = cpp_heap;
        self.m().incremental_mark_batched_events = GarbageCollectionFullMainThreadBatchedIncrementalMark::new();
        self.m().incremental_sweep_batched_events = GarbageCollectionFullMainThreadBatchedIncrementalSweep::new();
        self.last_full_gc_event.construct();
        self.last_young_gc_event.construct();
        self.m().last_incremental_mark_event = optional_3::<MainThreadIncrementalMark>::new();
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
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MetricRecorderAdapterVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.incremental_sweep_batched_events.destroy();
        self.incremental_mark_batched_events.destroy();
        MetricRecorder::destroy(self);
    }
}

pub static METRIC_RECORDER_ADAPTER_VTABLE: rt::Const<(rt::VTable<MetricRecorderAdapterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MetricRecorderAdapterVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            add_main_thread_event: |p0, p1| unsafe { (*p0).add_main_thread_event(Ptr::new(p1)) },
            add_main_thread_event_2: |p0, p1| unsafe {
                (*p0).add_main_thread_event_main_thread_incremental_mark(Ptr::new(p1))
            },
            add_main_thread_event_3: |p0, p1| unsafe {
                (*p0).add_main_thread_event_main_thread_incremental_sweep(Ptr::new(p1))
            },
        },
    },));

impl CppHeap {
    #[inline]
    pub unsafe fn from(heap: Ptr<v8_cppgc::CppHeap>) -> Ptr<Self> {
        if heap.is_null() { Ptr::null() } else { heap.cast::<u8>().sub(offset_of!(Self, base_cpp_heap)).cast() }
    }

    #[inline]
    pub unsafe fn as_base(&self) -> Ptr<HeapBase> { self.p().cast() }

    #[inline]
    pub unsafe fn reset_allocated_object_size(&self, p1: usize) {}

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn isolate_alive_token(&self) -> shared_ptr<bool> { shared_ptr::new_copy(self.isolate_alive_token) }

    #[inline]
    pub unsafe fn invalidate_isolate_alive_token(&self) {
        *self.isolate_alive_token.deref().m() = false;
        self.isolate_alive_token.reset();
    }

    #[inline]
    pub unsafe fn used_size(&self) -> usize { self.used_size.load(MEMORY_ORDER_RELAXED) }

    #[inline]
    pub unsafe fn allocated_size(&self) -> usize { self.allocated_size }

    /// Only meaningful for a heap attached to an isolate: compact_and_sweep()
    /// requires atomic sweeping when there is no isolate.
    #[inline]
    pub unsafe fn set_force_incremental_sweeping_for_testing(&self, value: bool) {
        rt::dcheck!(!value || !self.isolate.is_null());
        self.m().force_incremental_sweeping_for_testing = value;
    }

    #[inline]
    pub unsafe fn finalize_incremental_garbage_collection_if_needed(&self, p1: EmbedderStackState) {
        // For unified heap, CppHeap shouldn't finalize independently (i.e.
        // finalization is not needed). We only mark marking has done so that V8
        // can observe that Oilpan is finished.
        self.m().marking_done = true;
    }

    #[inline]
    pub unsafe fn tracing_initialized(&self) -> bool { self.collection_type.has_value() }

    #[inline]
    pub unsafe fn heap(&self) -> Ptr<Heap> { self.heap }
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
    pub overridden_stack_state: unsafe fn(*const CppHeap) -> optional_2<EmbedderStackState>,
    pub start_incremental_garbage_collection: unsafe fn(*mut CppHeap, GCConfig),
    pub retry_allocate: unsafe fn(*mut CppHeap, FunctionRef<unsafe fn(usize) -> bool>) -> bool,
    pub epoch: unsafe fn(*const CppHeap) -> usize,
    pub update_allocation_timeout: unsafe fn(*mut CppHeap) -> optional_2<i32>,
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
        type_info: ptr::null(),
        slots: CppHeapVtable {
            on_move: |p0, p1, p2, p3| unsafe { Ptr::new(p0 as *mut HeapBase).on_move(Ptr::new(p1), Ptr::new(p2), p3) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            stack: |p0| unsafe {
                let p_ = (*p0).stack();
                p_.raw()
            },
            set_override_stack_state: |p0, p1| unsafe {
                (*p0).set_override_stack_state(EmbedderStackState::from_raw(p1))
            },
            clear_overridden_stack_state: |p0| unsafe { (*p0).clear_overridden_stack_state() },
            is_gc_forbidden: |p0| unsafe { Ptr::new(p0 as *mut HeapBase).is_gc_forbidden() },
            start_incremental_garbage_collection_for_testing: |p0| unsafe {
                (*p0).start_incremental_garbage_collection_for_testing()
            },
            finalize_incremental_garbage_collection_for_testing: |p0, p1| unsafe {
                (*p0).finalize_incremental_garbage_collection_for_testing(EmbedderStackState::from_raw(p1))
            },
            current_thread_is_heap_thread: |p0| unsafe { (*p0).current_thread_is_heap_thread() },
            finalize_incremental_garbage_collection_if_needed: |p0, p1| unsafe {
                (*p0).finalize_incremental_garbage_collection_if_needed(EmbedderStackState::from_raw(p1))
            },
            is_gc_allowed: |p0| unsafe { (*p0).is_gc_allowed() },
            allocated_object_size_increased: |p0, p1| unsafe { (*p0).allocated_object_size_increased(p1) },
            allocated_object_size_decreased: |p0, p1| unsafe { (*p0).allocated_object_size_decreased(p1) },
            reset_allocated_object_size: |p0, p1| unsafe { (*p0).reset_allocated_object_size(p1) },
            collect_garbage: |p0, p1| unsafe { (*p0).collect_garbage(p1) },
            overridden_stack_state: |p0| unsafe { (*p0).overridden_stack_state() },
            start_incremental_garbage_collection: |p0, p1| unsafe { (*p0).start_incremental_garbage_collection(p1) },
            retry_allocate: |p0, p1| unsafe { (*p0).retry_allocate(p1) },
            epoch: |p0| unsafe { (*p0).epoch() },
            update_allocation_timeout: |p0| unsafe { (*p0).update_allocation_timeout() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(CppHeap, base_cpp_heap) as isize),
        type_info: ptr::null(),
        slots: v8_cppgc::CppHeapVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(CppHeap, base_cpp_heap)).cast::<CppHeap>().destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(CppHeap, base_cpp_heap)).cast::<CppHeap>().destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8).sub(offset_of!(CppHeap, base_cpp_heap)).cast::<rt::c_void>(),
                );
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(CppHeap, base_allocation_observer) as isize),
        type_info: ptr::null(),
        slots: StatsCollectorAllocationObserverVtable {
            allocated_object_size_increased: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(CppHeap, base_allocation_observer))
                    .cast::<CppHeap>()
                    .allocated_object_size_increased(p1)
            },
            allocated_object_size_decreased: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(CppHeap, base_allocation_observer))
                    .cast::<CppHeap>()
                    .allocated_object_size_decreased(p1)
            },
            reset_allocated_object_size: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(CppHeap, base_allocation_observer))
                    .cast::<CppHeap>()
                    .reset_allocated_object_size(p1)
            },
            allocated_size_increased: |p0, p1| unsafe { (*p0).allocated_size_increased(p1) },
            allocated_size_decreased: |p0, p1| unsafe { (*p0).allocated_size_decreased(p1) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(CppHeap, base_garbage_collector) as isize),
        type_info: ptr::null(),
        slots: GarbageCollectorVtable {
            collect_garbage: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(CppHeap, base_garbage_collector))
                    .cast::<CppHeap>()
                    .collect_garbage(p1)
            },
            start_incremental_garbage_collection: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(CppHeap, base_garbage_collector))
                    .cast::<CppHeap>()
                    .start_incremental_garbage_collection(p1)
            },
            retry_allocate: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(CppHeap, base_garbage_collector))
                    .cast::<CppHeap>()
                    .retry_allocate(p1)
            },
            epoch: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(CppHeap, base_garbage_collector)).cast::<CppHeap>().epoch()
            },
            overridden_stack_state: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(CppHeap, base_garbage_collector))
                    .cast::<CppHeap>()
                    .overridden_stack_state()
            },
            set_override_stack_state: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(CppHeap, base_garbage_collector))
                    .cast::<CppHeap>()
                    .set_override_stack_state(EmbedderStackState::from_raw(p1))
            },
            clear_overridden_stack_state: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(CppHeap, base_garbage_collector))
                    .cast::<CppHeap>()
                    .clear_overridden_stack_state()
            },
            update_allocation_timeout: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(CppHeap, base_garbage_collector))
                    .cast::<CppHeap>()
                    .update_allocation_timeout()
            },
        },
    },
));

impl CppHeap {
    #[inline(always)]
    pub unsafe fn remember_cross_heap_reference_if_needed(
        &self,
        host_obj: TaggedUnion<UnionCppGCManagedBase>,
        value: Ptr<rt::c_void>,
    ) {
        if !self.generational_gc_supported() {
            return;
        }
        rt::dcheck!(!self.isolate.is_null());
        self.cross_heap_remembered_set.remember_reference_if_needed(self.isolate, host_obj, value);
    }

    #[inline]
    pub unsafe fn visit_cross_heap_remembered_set_if_needed(
        &self,
        f: impl Fn(TaggedUnion<UnionCppGCManagedBase>) + Copy,
    ) {
        if !self.generational_gc_supported() {
            return;
        }
        // DCHECK(isolate);
        self.cross_heap_remembered_set.visit(self.isolate, f);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCHeapGrowing {
    pub base: StatsCollectorAllocationObserver,
    pub stats_collector: Ptr<StatsCollector>,
    pub initial_heap_size: usize,
    /// See configure_limit().
    pub limit_for_atomic_gc: usize,
}

rt::derives!(MinorGCHeapGrowing, base: StatsCollectorAllocationObserver);

impl MinorGCHeapGrowing {
    #[inline]
    pub unsafe fn construct(&self, stats_collector: Ptr<StatsCollector>) {
        *self.p().cast::<StatsCollectorAllocationObserver>().m() = StatsCollectorAllocationObserver::new();
        self.m().vptr = Ptr::new(rt::table!(MINOR_GC_HEAP_GROWING_VTABLE));
        self.m().stats_collector = stats_collector;
        self.m().initial_heap_size = 1 * MB;
        self.m().limit_for_atomic_gc = 0;
        stats_collector.register_observer(self.p().cast());
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MinorGCHeapGrowingVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline]
    pub unsafe fn allocated_object_size_increased(&self, p1: usize) {}

    #[inline]
    pub unsafe fn allocated_object_size_decreased(&self, p1: usize) {}

    #[inline]
    pub unsafe fn reset_allocated_object_size(&self, allocated_object_size: usize) {
        self.configure_limit(allocated_object_size);
    }

    #[inline]
    pub unsafe fn configure_limit(&self, allocated_object_size: usize) {
        // Constant growing factor for growing the heap limit.
        // For smaller heaps, allow allocating at least LAB in each regular space
        // before triggering GC again.
        let size = allocated_object_size.max(self.initial_heap_size);
        self.m().limit_for_atomic_gc =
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
        type_info: ptr::null(),
        slots: MinorGCHeapGrowingVtable {
            allocated_object_size_increased: |p0, p1| unsafe { (*p0).allocated_object_size_increased(p1) },
            allocated_object_size_decreased: |p0, p1| unsafe { (*p0).allocated_object_size_decreased(p1) },
            reset_allocated_object_size: |p0, p1| unsafe { (*p0).reset_allocated_object_size(p1) },
            allocated_size_increased: |p0, p1| unsafe {
                Ptr::new(p0 as *mut StatsCollectorAllocationObserver).allocated_size_increased(p1)
            },
            allocated_size_decreased: |p0, p1| unsafe {
                Ptr::new(p0 as *mut StatsCollectorAllocationObserver).allocated_size_decreased(p1)
            },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

impl v8_cppgc::CppHeap {
    pub unsafe fn create(
        platform: Ptr<Platform>,
        params: Ptr<CppHeapCreateParams>,
    ) -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::from_unique_ptr_2::<_, HeapBase>(Ptr::to(
            &mut rt::scoped(make_unique_cpp_heap(
                platform,
                params.custom_spaces.p(),
                params.marking_support,
                params.sweeping_support,
                params.stack_start_marker,
                params.allocation_sampler,
            ))
            .0,
        ))
    }

    /// \returns the opaque handle for allocating objects using
    /// `make_garbage_collected()`.
    pub unsafe fn get_allocation_handle(&self) -> Ptr<AllocationHandle> {
        CppHeap::from(self.p()).object_allocator().cast()
    }

    /// \returns the opaque heap handle which may be used to refer to this heap in
    ///  other APIs. Valid as long as the underlying `CppHeap` is alive.
    pub unsafe fn get_heap_handle(&self) -> Ptr<HeapHandle> { CppHeap::from(self.p()).base_heap_handle.p() }

    /// \param detail_level specifies whether should return detailed
    ///  statistics or only brief summary statistics.
    /// \returns current CppHeap statistics regarding memory consumption
    ///  and utilization.
    pub unsafe fn collect_statistics(&self, ret: Ptr<HeapStatistics>, detail_level: DetailLevel) {
        CppHeap::from(self.p()).as_base().collect_statistics(ret, detail_level);
    }

    /// Collects statistics for the given spaces and reports them to the receiver.
    ///
    /// \param custom_spaces a collection of custom space indices.
    /// \param receiver an object that gets the results.
    pub unsafe fn collect_custom_space_statistics_at_last_gc(
        &self,
        custom_spaces: Ptr<vector<CustomSpaceIndex, allocator<CustomSpaceIndex>>>,
        mut receiver: unique_ptr<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>,
    ) {
        let _receiver = rt::guard(receiver.p());
        CppHeap::from(self.p()).collect_custom_space_statistics_at_last_gc(
            Ptr::to(&mut rt::scoped(vector::new_move(custom_spaces)).0),
            unique_ptr::new_move(receiver.p()),
        );
    }

    /// Enables a detached mode that allows testing garbage collection using
    /// `cppgc::testing` APIs. Once used, the heap cannot be attached to an
    /// `Isolate` anymore.
    pub unsafe fn enable_detached_garbage_collections_for_testing(&self) {
        CppHeap::from(self.p()).enable_detached_garbage_collections_for_testing();
    }

    /// Performs a stop-the-world garbage collection for testing purposes.
    ///
    /// \param stack_state The stack state to assume for the garbage collection.
    pub unsafe fn collect_garbage_for_testing(&self, stack_state: EmbedderStackState) {
        CppHeap::from(self.p()).collect_garbage_for_testing(CollectionType::Major, stack_state);
    }

    /// Performs a stop-the-world minor garbage collection for testing purposes.
    ///
    /// \param stack_state The stack state to assume for the garbage collection.
    pub unsafe fn collect_garbage_in_young_generation_for_testing(&self, stack_state: EmbedderStackState) {
        CppHeap::from(self.p()).collect_garbage_for_testing(CollectionType::Minor, stack_state);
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
    pub unsafe fn set_force_incremental_sweeping_for_testing(&self, value: bool) {
        CppHeap::from(self.p()).set_force_incremental_sweeping_for_testing(value);
    }

    /// Finishes any in-progress sweeping, running the finalizers it discovers.
    pub unsafe fn finish_sweeping_for_testing(&self) { CppHeap::from(self.p()).finish_sweeping_if_running(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcPlatformAdapter {
    pub base: platform::Platform,
    pub platform: Ptr<Platform>,
    pub page_allocator: Ptr<PageAllocator>,
    pub isolate: Ptr<v8_isolate::Isolate>,
    pub is_in_detached_mode: bool,
}

rt::derives!(CppgcPlatformAdapter, base: platform::Platform);

impl CppgcPlatformAdapter {
    #[inline]
    pub unsafe fn destroy(&self) { platform::Platform::destroy(self); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(platform: Ptr<Platform>) -> Self {
        let mut this = Self {
            base: platform::Platform::new(),
            platform,
            page_allocator: if !platform.dyn_get_page_allocator().is_null() {
                platform.dyn_get_page_allocator()
            } else {
                get_global_page_allocator()
            },
            isolate: Ptr::null(),
            is_in_detached_mode: false,
        };
        this.vptr = Ptr::new(rt::table!(CPPGC_PLATFORM_ADAPTER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_page_allocator(&self) -> Ptr<PageAllocator> { self.page_allocator }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn monotonically_increasing_time(&self) -> f64 { self.platform.monotonically_increasing_time() }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn get_foreground_task_runner(&self, priority: TaskPriority) -> shared_ptr<TaskRunner> {
        // If no Isolate has been set, there's no task runner to leverage for
        // foreground tasks. In detached mode the original platform handles the
        // task runner retrieval.
        if self.isolate.is_null() && !self.is_in_detached_mode {
            return shared_ptr::from_ptrrtcvoid(Ptr::null());
        }
        self.platform.get_foreground_task_runner_with_priority(self.isolate, priority)
    }

    #[inline]
    pub unsafe fn post_job(
        &self,
        priority: TaskPriority,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        let _job_task = rt::guard(job_task.p());
        self.platform.post_job(
            priority,
            unique_ptr::new_move(job_task.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_160_VALUE.p() }),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn get_tracing_controller(&self) -> Ptr<TracingController> { self.platform.get_tracing_controller() }

    #[inline]
    pub unsafe fn set_isolate(&self, isolate: Ptr<v8_isolate::Isolate>) { self.m().isolate = isolate; }

    #[inline]
    pub unsafe fn enable_detached_mode_for_testing(&self) { self.m().is_in_detached_mode = true; }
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
        type_info: ptr::null(),
        slots: CppgcPlatformAdapterVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_page_allocator: |p0| unsafe {
                let p_ = (*p0).get_page_allocator();
                p_.raw()
            },
            monotonically_increasing_time: |p0| unsafe { (*p0).monotonically_increasing_time() },
            get_foreground_task_runner: |p0| unsafe {
                Ptr::new(p0 as *mut platform::Platform).get_foreground_task_runner()
            },
            get_foreground_task_runner_2: |p0, p1| unsafe {
                (*p0).get_foreground_task_runner(TaskPriority::from_raw(p1))
            },
            post_job: |p0, p1, p2| unsafe { (*p0).post_job(TaskPriority::from_raw(p1), rt::same_bytes(p2)) },
            get_tracing_controller: |p0| unsafe {
                let p_ = (*p0).get_tracing_controller();
                p_.raw()
            },
        },
    },));

rt::forward!(CppgcPlatformAdapter as NewWithZone<Ptr<Platform>, false, (), (), (), false>: new(platform: Ptr<Platform>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapConcurrentMarker {
    pub base: ConcurrentMarkerBase,
    pub v8_heap: Ptr<Heap>,
    pub collection_type: CollectionType,
}

rt::derives!(UnifiedHeapConcurrentMarker, base: ConcurrentMarkerBase);

impl UnifiedHeapConcurrentMarker {
    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentMarkerBase::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        heap: Ptr<HeapBase>,
        v8_heap: Ptr<Heap>,
        marking_worklists: Ptr<MarkingWorklists>,
        incremental_marking_schedule: Ptr<IncrementalMarkingSchedule>,
        platform: Ptr<platform::Platform>,
        unified_heap_marking_state: Ptr<UnifiedHeapMarkingState>,
        collection_type: CollectionType,
    ) {
        ConcurrentMarkerBase::construct(self, heap, marking_worklists, incremental_marking_schedule, platform);
        self.m().vptr = Ptr::new(rt::table!(UNIFIED_HEAP_CONCURRENT_MARKER_VTABLE));
        self.m().v8_heap = v8_heap;
        self.m().collection_type = collection_type;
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
        type_info: ptr::null(),
        slots: UnifiedHeapConcurrentMarkerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            create_concurrent_marking_visitor: |p0, p1| unsafe {
                (*p0).create_concurrent_marking_visitor(Ptr::new(p1))
            },
        },
    },));

impl UnifiedHeapConcurrentMarker {
    pub unsafe fn create_concurrent_marking_visitor(
        &self,
        marking_state: Ptr<ConcurrentMarkingState>,
    ) -> unique_ptr<Visitor, default_delete<Visitor>> {
        unique_ptr::<Visitor, default_delete<Visitor>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_concurrent_unified_heap_marking_visitor(
                self.heap(),
                self.v8_heap,
                marking_state,
                self.collection_type,
            ))
            .0,
        ))
    }
}

pub unsafe fn fatal_out_of_memory_handler_impl_plain(p0: *const string, p1: usize, p2: *mut HeapBase) {
    fatal_out_of_memory_handler_impl(Ptr::new(p0), rt::same_bytes(p1), Ptr::new(p2))
}

pub unsafe fn fatal_out_of_memory_handler_impl(reason: Ptr<string>, p2: SourceLocation, heap: Ptr<HeapBase>) {
    let cpp_heap = heap.cast::<CppHeap>();
    let isolate = cpp_heap.isolate();
    rt::dcheck!(!isolate.is_null());
    if V8_FLAGS.heap_snapshot_on_oom.to_value() && !isolate.has_active_deserializer() {
        rt::object!(names_scope = ClassNameAsHeapObjectNameScope::construct(cpp_heap.as_base()));
        isolate
            .heap_mut()
            .heap_profiler()
            .write_snapshot_to_disk_after_gc(HeapProfiler::get_default_heap_snapshot_options_for_testing_usage());
    }
    V8::fatal_process_out_of_memory(isolate, reason.c_str(), NO_OOM_DETAILS.p())
}

pub unsafe fn global_fatal_out_of_memory_handler_impl_plain(p0: *const string, p1: usize, p2: *mut HeapBase) {
    global_fatal_out_of_memory_handler_impl(Ptr::new(p0), rt::same_bytes(p1), Ptr::new(p2))
}

pub unsafe fn global_fatal_out_of_memory_handler_impl(reason: Ptr<string>, p2: SourceLocation, heap: Ptr<HeapBase>) {
    V8::fatal_process_out_of_memory(Ptr::null(), reason.c_str(), NO_OOM_DETAILS.p())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapConservativeMarkingVisitor {
    pub base: ConservativeMarkingVisitor,
    pub marking_visitor:
        unique_ptr<ConservativeTracedHandlesMarkingVisitor, default_delete<ConservativeTracedHandlesMarkingVisitor>>,
}

rt::derives!(UnifiedHeapConservativeMarkingVisitor, base: ConservativeMarkingVisitor);

impl UnifiedHeapConservativeMarkingVisitor {
    #[inline]
    pub unsafe fn construct(
        &self,
        heap: Ptr<HeapBase>,
        mutator_marking_state: Ptr<MutatorMarkingState>,
        visitor: Ptr<Visitor>,
    ) {
        ConservativeMarkingVisitor::construct(self, heap, mutator_marking_state, visitor);
        self.m().vptr = Ptr::new(rt::table!(UNIFIED_HEAP_CONSERVATIVE_MARKING_VISITOR_VTABLE));
        self.m().base_stack_visitor.vptr = Ptr::new(rt::table!(UNIFIED_HEAP_CONSERVATIVE_MARKING_VISITOR_VTABLE, 1));
        self.m().marking_visitor = unique_ptr::<
            ConservativeTracedHandlesMarkingVisitor,
            default_delete<ConservativeTracedHandlesMarkingVisitor>,
        >::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.marking_visitor.destroy::<(), (), (), ()>();
        ConservativeMarkingVisitor::destroy(self);
    }

    #[inline]
    pub unsafe fn set_conservative_traced_handles_marking_visitor(
        &self,
        mut global_handle_marking_visitor: unique_ptr<
            ConservativeTracedHandlesMarkingVisitor,
            default_delete<ConservativeTracedHandlesMarkingVisitor>,
        >,
    ) {
        let _global_handle_marking_visitor = rt::guard(global_handle_marking_visitor.p());
        self.marking_visitor.assign_move::<(), (), ()>(global_handle_marking_visitor.p());
    }

    #[inline]
    pub unsafe fn trace_conservatively_if_needed(&self, address: Ptr<rt::c_void>) {
        ConservativeTracingVisitor::trace_conservatively_if_needed(self, address);
        if self.marking_visitor.to_bool() {
            self.marking_visitor.visit_pointer(address);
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
        type_info: ptr::null(),
        slots: UnifiedHeapConservativeMarkingVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            trace_conservatively_if_needed: |p0, p1| unsafe { (*p0).trace_conservatively_if_needed(Ptr::new(p1)) },
            visit_fully_constructed_conservatively: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ConservativeMarkingVisitor).visit_fully_constructed_conservatively(Ptr::new(p1))
            },
            visit_in_construction_conservatively: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ConservativeMarkingVisitor).visit_in_construction_conservatively(Ptr::new(p1), p2)
            },
            visit_pointer: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ConservativeMarkingVisitor).visit_pointer(Ptr::new(p1))
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(UnifiedHeapConservativeMarkingVisitor, base.base_stack_visitor) as isize),
        type_info: ptr::null(),
        slots: StackVisitorVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(UnifiedHeapConservativeMarkingVisitor, base.base_stack_visitor))
                    .cast::<UnifiedHeapConservativeMarkingVisitor>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(UnifiedHeapConservativeMarkingVisitor, base.base_stack_visitor))
                    .cast::<UnifiedHeapConservativeMarkingVisitor>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(UnifiedHeapConservativeMarkingVisitor, base.base_stack_visitor))
                        .cast::<rt::c_void>(),
                );
            },
            visit_pointer: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ConservativeMarkingVisitor, base_stack_visitor))
                    .cast::<ConservativeMarkingVisitor>()
                    .visit_pointer(Ptr::new(p1))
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

rt::derives!(UnifiedHeapMarker, base: MarkerBase);

impl UnifiedHeapMarker {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<UnifiedHeapMarkerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.concurrent_marker.destroy();
        self.schedule.destroy();
        self.conservative_marking_visitor.destroy();
        self.marking_visitor.destroy();
        MarkerBase::destroy(self);
    }

    #[inline]
    pub unsafe fn get_marking_worklists(&self) -> Ptr<MarkingWorklists> { self.marking_worklists.p() }

    #[inline]
    pub unsafe fn get_mutator_marking_state(&self) -> Ptr<MutatorMarkingState> {
        self.marking_visitor.marking_state.cast()
    }

    #[inline]
    pub unsafe fn get_mutator_unified_heap_marking_state(&self) -> Ptr<UnifiedHeapMarkingState> {
        self.mutator_unified_heap_marking_state.p()
    }

    #[inline]
    pub unsafe fn conservative_visitor(&self) -> Ptr<UnifiedHeapConservativeMarkingVisitor> {
        self.conservative_marking_visitor.p()
    }

    #[inline]
    pub unsafe fn schedule_incremental_marking_task(&self) {
        if V8_FLAGS.incremental_marking_unified_schedule.to_value() {
            // Not using stand-alone task from CppHeap.
            return;
        }
        MarkerBase::schedule_incremental_marking_task(self);
    }

    #[inline]
    pub unsafe fn advance_marking_on_allocation_impl(&self) {
        if V8_FLAGS.incremental_marking_unified_schedule.to_value() {
            self.mutator_unified_heap_marking_state.heap().incremental_marking().advance_on_allocation();
            return;
        }
        MarkerBase::advance_marking_on_allocation_impl(self);
    }

    #[inline]
    pub unsafe fn advance_marking_on_step(
        &self,
        max_duration: TimeDelta,
        marked_bytes_limit: optional_2<usize>,
        stack_state: EmbedderStackState,
    ) -> bool {
        // This is similar to MarkerBase::incremental_marking_step() with the
        // difference that we accept a duration instead of using the default
        // duration and that the bytes limit is
        if matches!(stack_state, EmbedderStackState::NoHeapPointers) {
            self.mutator_marking_state.flush_not_fully_constructed_objects();
        }
        if !marked_bytes_limit.has_value() {
            marked_bytes_limit.emplace::<usize>(Ptr::to(
                &mut self
                    .schedule()
                    .get_next_incremental_step_duration(self.heap().stats_collector().allocated_object_size()),
            ));
        }
        self.advance_marking_with_limits(max_duration, *marked_bytes_limit.deref_mut())
    }

    #[inline]
    pub unsafe fn visitor(&self) -> Ptr<Visitor> { self.marking_visitor.base.base.base.p() }

    #[inline]
    pub unsafe fn stack_visitor(&self) -> Ptr<StackVisitor> { self.conservative_marking_visitor.base_stack_visitor.p() }

    #[inline]
    pub unsafe fn concurrent_marker(&self) -> Ptr<ConcurrentMarkerBase> { self.concurrent_marker.base.p() }

    #[inline]
    pub unsafe fn schedule(&self) -> Ptr<IncrementalMarkingSchedule> { self.schedule.get() }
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
        type_info: ptr::null(),
        slots: UnifiedHeapMarkerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visitor: |p0| unsafe {
                let p_ = (*p0).visitor();
                p_.raw()
            },
            conservative_visitor: |p0| unsafe {
                let p_ = (*p0).conservative_visitor();
                p_.raw()
            },
            stack_visitor: |p0| unsafe {
                let p_ = (*p0).stack_visitor();
                p_.raw()
            },
            concurrent_marker: |p0| unsafe {
                let p_ = (*p0).concurrent_marker();
                p_.raw()
            },
            schedule: |p0| unsafe {
                let p_ = (*p0).schedule();
                p_.raw()
            },
            schedule_incremental_marking_task: |p0| unsafe { (*p0).schedule_incremental_marking_task() },
            advance_marking_on_allocation_impl: |p0| unsafe { (*p0).advance_marking_on_allocation_impl() },
        },
    },));

impl UnifiedHeapMarker {
    pub unsafe fn construct(
        &self,
        v8_heap: Ptr<Heap>,
        heap: Ptr<HeapBase>,
        mut incremental_schedule: shared_ptr<IncrementalMarkingSchedule>,
        platform: Ptr<platform::Platform>,
        config: MarkingConfig,
    ) {
        let _incremental_schedule = rt::guard(incremental_schedule.p());
        MarkerBase::construct(self, heap, platform, config);
        self.m().vptr = Ptr::new(rt::table!(UNIFIED_HEAP_MARKER_VTABLE));
        self.mutator_unified_heap_marking_state.construct(v8_heap, Ptr::null(), config.collection_type);
        self.marking_visitor.construct(
            heap,
            self.mutator_marking_state.p(),
            self.mutator_unified_heap_marking_state.p(),
        );
        self.conservative_marking_visitor.construct(
            heap,
            self.mutator_marking_state.p(),
            self.marking_visitor.base.base.base.p(),
        );
        self.m().schedule = shared_ptr::new_move(incremental_schedule.p());
        self.concurrent_marker.construct(
            self.heap,
            v8_heap,
            self.marking_worklists.p(),
            self.schedule(),
            self.platform,
            self.mutator_unified_heap_marking_state.p(),
            config.collection_type,
        );
        // DCHECK_NOT_NULL(schedule);
    }
}

impl MetricRecorderAdapter {
    pub unsafe fn add_main_thread_event(&self, cppgc_event: Ptr<GCCycle>) {
        let tracer = self.get_isolate().heap_mut().tracer();
        if matches!(cppgc_event.type_, GCCycleType::Minor) {
            // DCHECK(!last_young_gc_event);
            self.last_young_gc_event.assign_value_gc_cycle(cppgc_event);
            tracer.notify_young_cpp_gc_completed();
        } else {
            // DCHECK(!last_full_gc_event);
            self.last_full_gc_event.assign_value_gc_cycle(cppgc_event);
            tracer.notify_full_cpp_gc_completed();
        }
    }

    pub unsafe fn add_main_thread_event_main_thread_incremental_mark(
        &self,
        cppgc_event: Ptr<MainThreadIncrementalMark>,
    ) {
        // Incremental marking steps might be nested in V8 marking steps. In such
        // cases, stash the relevant values and delegate to V8 to report them. For
        // non-nested steps, report to the Recorder directly.
        if self.cpp_heap.is_in_v8_marking_step {
            self.last_incremental_mark_event.assign_value_3(*cppgc_event);
            return;
        }
        // This is a standalone incremental marking step.
        let recorder = self.get_isolate().metrics_recorder();
        // DCHECK_NOT_NULL(recorder);
        if !recorder.has_embedder_recorder() {
            return;
        }
        self.incremental_mark_batched_events.events.emplace_back();
        self.incremental_mark_batched_events.events.back_mut().m().cpp_wall_clock_duration_in_us =
            cppgc_event.duration_us;
        if self.incremental_mark_batched_events.events.size() == Self::MAX_BATCHED_EVENTS as usize {
            recorder.add_main_thread_event(self.incremental_mark_batched_events.p(), self.get_context_id());
            self.incremental_mark_batched_events.assign_move(Ptr::to(
                &mut rt::scoped(GarbageCollectionFullMainThreadBatchedIncrementalMark { events: vector::new() }).0,
            ));
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn add_main_thread_event_main_thread_incremental_sweep(
        &self,
        cppgc_event: Ptr<MainThreadIncrementalSweep>,
    ) {
        // Incremental sweeping steps are never nested inside V8 sweeping steps, so
        // report to the Recorder directly.
        let recorder = self.get_isolate().metrics_recorder();
        // DCHECK_NOT_NULL(recorder);
        if !recorder.has_embedder_recorder() {
            return;
        }
        self.incremental_sweep_batched_events.events.emplace_back();
        self.incremental_sweep_batched_events.events.back_mut().m().cpp_wall_clock_duration_in_us =
            cppgc_event.duration_us;
        if self.incremental_sweep_batched_events.events.size() == Self::MAX_BATCHED_EVENTS as usize {
            recorder.add_main_thread_event(self.incremental_sweep_batched_events.p(), self.get_context_id());
            self.incremental_sweep_batched_events.assign_move(Ptr::to(
                &mut rt::scoped(GarbageCollectionFullMainThreadBatchedIncrementalSweep { events: vector::new() }).0,
            ));
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn flush_batched_incremental_events(&self) {
        let recorder = self.get_isolate().metrics_recorder();
        // DCHECK_NOT_NULL(recorder);
        if !self.incremental_mark_batched_events.events.empty() {
            recorder.add_main_thread_event(self.incremental_mark_batched_events.p(), self.get_context_id());
            self.incremental_mark_batched_events.assign_move(Ptr::to(
                &mut rt::scoped(GarbageCollectionFullMainThreadBatchedIncrementalMark { events: vector::new() }).0,
            ));
        }
        if !self.incremental_sweep_batched_events.events.empty() {
            recorder.add_main_thread_event(self.incremental_sweep_batched_events.p(), self.get_context_id());
            self.incremental_sweep_batched_events.assign_move(Ptr::to(
                &mut rt::scoped(GarbageCollectionFullMainThreadBatchedIncrementalSweep { events: vector::new() }).0,
            ));
        }
    }

    /// The following methods are only used for reporting nested cpp events
    /// through V8. Standalone events are reported directly.
    pub unsafe fn full_gc_metrics_report_pending(&self) -> bool { self.last_full_gc_event.base.has_value_2() }

    pub unsafe fn young_gc_metrics_report_pending(&self) -> bool { self.last_young_gc_event.base.has_value_2() }

    pub unsafe fn extract_last_full_gc_event(&self) -> optional_3<GCCycle> {
        let res = self.last_full_gc_event;
        self.last_full_gc_event.base.reset();
        res
    }

    pub unsafe fn extract_last_young_gc_event(&self) -> optional_3<GCCycle> {
        let res = self.last_young_gc_event;
        self.last_young_gc_event.base.reset();
        res
    }

    pub unsafe fn extract_last_incremental_mark_event(&self) -> optional_3<MainThreadIncrementalMark> {
        let res = self.last_incremental_mark_event;
        self.last_incremental_mark_event.base.reset();
        res
    }

    pub unsafe fn clear_cached_events(&self) {
        // DCHECK(!last_young_gc_event.has_value());
        self.incremental_mark_batched_events.events.clear();
        self.incremental_sweep_batched_events.events.clear();
        self.last_incremental_mark_event.base.reset();
        self.last_full_gc_event.base.reset();
    }

    pub unsafe fn clear_cached_young_events(&self) {
        // DCHECK(incremental_mark_batched_events.events.empty());
        // DCHECK(!last_incremental_mark_event.has_value());
        self.last_young_gc_event.base.reset();
    }

    // DCHECK_NOT_NULL(cpp_heap.isolate());
    pub unsafe fn get_isolate(&self) -> Ptr<Isolate> { self.cpp_heap.isolate() }

    pub unsafe fn get_context_id(&self) -> RecorderContextId {
        rt::dcheck!(!self.get_isolate().is_null());
        if self.get_isolate().context().base.is_null() {
            return RecorderContextId::empty();
        }
        let _scope = rt::scoped(HandleScope::new(self.get_isolate()));
        self.get_isolate()
            .get_or_register_recorder_context_id(DirectHandle::from_handle(self.get_isolate().native_context()))
    }
}

impl CppHeap {
    pub unsafe fn initialize_once_per_process() {
        get_global_oom_handler().set_custom_handler(Some(global_fatal_out_of_memory_handler_impl_plain));
    }

    pub unsafe fn construct(
        &self,
        platform: Ptr<Platform>,
        custom_spaces: Ptr<VectorCustomSpaceBase>,
        marking_support: HeapMarkingType,
        sweeping_support: HeapSweepingType,
        stack_start_marker: optional_3<StackStartMarker>,
        allocation_sampler: Ptr<AllocationSampler>,
    ) {
        self.m().vptr = Ptr::new(rt::table!(CPP_HEAP_VTABLE));
        self.m().base_cpp_heap.vptr = Ptr::new(rt::table!(CPP_HEAP_VTABLE, 1));
        self.m().base_allocation_observer.vptr = Ptr::new(rt::table!(CPP_HEAP_VTABLE, 2));
        self.m().base_garbage_collector.vptr = Ptr::new(rt::table!(CPP_HEAP_VTABLE, 3));
        HeapBase::construct(
            self,
            shared_ptr::from_shared_ptr(Ptr::to(
                &mut rt::scoped(make_shared_with_arg::<CppgcPlatformAdapter, _, _>(platform)).0,
            )),
            custom_spaces,
            StackSupport::SupportsConservativeStackScan,
            marking_support,
            sweeping_support,
            self.base_garbage_collector.p(),
            stack_start_marker,
            allocation_sampler,
        );
        *rt::base_after!(self.p(), HeapBase, v8_cppgc::CppHeap).m() = v8_cppgc::CppHeap::new();
        self.m().base_allocation_observer = StatsCollectorAllocationObserver::new();
        self.m().base_garbage_collector = GarbageCollector::new();
        self.m().vptr = Ptr::new(rt::table!(CPP_HEAP_VTABLE));
        self.m().base_cpp_heap.vptr = Ptr::new(rt::table!(CPP_HEAP_VTABLE, 1));
        self.m().base_allocation_observer.vptr = Ptr::new(rt::table!(CPP_HEAP_VTABLE, 2));
        self.m().base_garbage_collector.vptr = Ptr::new(rt::table!(CPP_HEAP_VTABLE, 3));
        self.m().isolate = Ptr::null();
        self.m().heap = Ptr::null();
        self.m().isolate_alive_token = <shared_ptr<bool>>::new();
        self.m().marking_done = true;
        self.m().collection_type = optional_2::<CollectionType>::new();
        self.m().current_gc_flags = <Flags<GarbageCollectionFlagValues, u8>>::new();
        self.m().minor_gc_heap_growing = make_unique_minor_gc_heap_growing(self.stats_collector());
        self.m().cross_heap_remembered_set = CrossHeapRememberedSet::new(self.p().cast());
        self.m().sweeping_on_mutator_thread_observer =
            unique_ptr::<SweepingOnMutatorThreadObserver, default_delete<SweepingOnMutatorThreadObserver>>::new();
        self.m().buffered_allocated_bytes = 0;
        self.m().in_detached_testing_mode = false;
        self.m().force_incremental_marking_for_testing = false;
        self.m().force_incremental_sweeping_for_testing = false;
        self.m().is_in_v8_marking_step = false;
        self.m().used_size = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().allocated_size = 0;
        self.m().allocated_size_limit_for_check = 0;
        self.m().detached_override_stack_state = optional_2::<EmbedderStackState>::new();
        self.m().override_stack_state_scope =
            unique_ptr::<EmbedderStackStateScope, default_delete<EmbedderStackStateScope>>::new();
        self.m().allocation_timeout_rng = optional_3::<RandomNumberGenerator>::new();
        self.m().is_detached = true;
        // Enter no GC scope. `attach_isolate()` removes this and allows triggering
        // garbage collections.
        self.m().no_gc_scope = self.no_gc_scope.wrapping_add(1);
        self.stats_collector().register_observer(self.base_allocation_observer.p());
        self.object_allocator().update_allocation_timeout();
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CppHeapVtable>>()).delete)(self.p().raw()) }

    pub unsafe fn destroy(&self) {
        // Must not be attached to a heap when invoking termination GCs.
        check!(self.isolate.is_null(), c"!isolate_");
        // Gracefully terminate the C++ heap invoking destructors.
        self.terminate();
        self.override_stack_state_scope.destroy::<(), (), (), ()>();
        self.sweeping_on_mutator_thread_observer.destroy::<(), (), (), ()>();
        self.cross_heap_remembered_set.destroy();
        self.minor_gc_heap_growing.destroy::<(), (), (), ()>();
        self.isolate_alive_token.destroy();
        rt::base_after!(self.p(), HeapBase, v8_cppgc::CppHeap).destroy();
        HeapBase::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepingOnMutatorThreadForGlobalHandlesScope {
    pub isolate: Ptr<Isolate>,
    /// Mutator-thread sweeping runs CppHeap pre-finalizers and C++ destructors
    /// (both during the atomic pause and outside it via incremental sweep tasks or
    /// lazy sweeping on Oilpan allocation). Disallow JS execution and JSObject
    /// modification during these embedder finalizers.
    pub no_js: DisallowJavascriptExecution,
    pub no_js_object_modification: DisallowJSObjectModification,
}

impl SweepingOnMutatorThreadForGlobalHandlesScope {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.no_js.construct_with_isolate(isolate);
        self.no_js_object_modification.construct_with_isolate(isolate);
        self.isolate.traced_handles().set_is_sweeping_on_mutator_thread(true);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.isolate.traced_handles().set_is_sweeping_on_mutator_thread(false);
        self.no_js_object_modification.destroy();
        self.no_js.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakProcessingForGlobalHandlesScope {
    pub traced_handles: Ptr<TracedHandles>,
}

impl WeakProcessingForGlobalHandlesScope {
    #[inline]
    pub unsafe fn construct(&self, traced_handles: Ptr<TracedHandles>) {
        self.m().traced_handles = traced_handles;
        self.traced_handles.set_is_processing_weakness(true);
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.traced_handles.set_is_processing_weakness(false); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepingOnMutatorThreadForGlobalHandlesObserver {
    pub base: SweepingOnMutatorThreadObserver,
    pub isolate: Ptr<Isolate>,
    pub scope: OptionalSweepingOnMutatorThreadForGlobalHandlesScope,
}

rt::derives!(SweepingOnMutatorThreadForGlobalHandlesObserver, base: SweepingOnMutatorThreadObserver);

impl SweepingOnMutatorThreadForGlobalHandlesObserver {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<SweepingOnMutatorThreadForGlobalHandlesObserverVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.scope.destroy();
        SweepingOnMutatorThreadObserver::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, cpp_heap: Ptr<CppHeap>, isolate: Ptr<Isolate>) {
        SweepingOnMutatorThreadObserver::construct(self, cpp_heap.sweeper_mut());
        self.m().vptr = Ptr::new(rt::table!(SWEEPING_ON_MUTATOR_THREAD_FOR_GLOBAL_HANDLES_OBSERVER_VTABLE));
        self.m().isolate = isolate;
        self.m().scope = OptionalSweepingOnMutatorThreadForGlobalHandlesScope::new();
    }

    #[inline]
    pub unsafe fn start(&self) { self.scope.emplace_with_arg::<Ptr<Isolate>, Isolate, ()>(self.isolate); }

    #[inline]
    pub unsafe fn end(&self) {
        __optional_destruct_base::<SweepingOnMutatorThreadForGlobalHandlesScope>::reset_sweeping_on_mutator_thread_for_global_handles_scope(&self.scope.base);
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
    type_info: ptr::null(),
    slots: SweepingOnMutatorThreadForGlobalHandlesObserverVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        start: |p0| unsafe { (*p0).start() },
        end: |p0| unsafe { (*p0).end() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveListenerImpl {
    pub base_heap_profiler_native_move_listener: HeapProfilerNativeMoveListener,
    pub base_move_listener: MoveListener,
    pub heap: Ptr<CppHeap>,
    pub active: bool,
}

rt::derives!(MoveListenerImpl, base_heap_profiler_native_move_listener: HeapProfilerNativeMoveListener);

impl MoveListenerImpl {
    #[inline]
    pub unsafe fn new(profiler: Ptr<HeapProfiler>, heap: Ptr<CppHeap>) -> Self {
        let mut this = Self {
            base_heap_profiler_native_move_listener: HeapProfilerNativeMoveListener::new(profiler),
            base_move_listener: MoveListener::new(),
            heap,
            active: false,
        };
        this.vptr = Ptr::new(rt::table!(MOVE_LISTENER_IMPL_VTABLE));
        this.base_move_listener.vptr = Ptr::new(rt::table!(MOVE_LISTENER_IMPL_VTABLE, 1));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MoveListenerImplVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.active {
            self.heap.unregister_move_listener(self.base_move_listener.p());
        }
        HeapProfilerNativeMoveListener::destroy(self);
    }

    /// HeapProfilerNativeMoveListener implementation:
    #[inline]
    pub unsafe fn start_listening(&self) {
        if self.active {
            return;
        }
        self.m().active = true;
        self.heap.register_move_listener(self.base_move_listener.p());
    }

    #[inline]
    pub unsafe fn stop_listening(&self) {
        if !self.active {
            return;
        }
        self.m().active = false;
        self.heap.unregister_move_listener(self.base_move_listener.p());
    }

    /// cppgc::internal::MoveListener implementation:
    #[inline]
    pub unsafe fn on_move(&self, from: Ptr<u8>, to: Ptr<u8>, size_including_header: usize) {
        self.object_move_event(from.raw() as usize, to.raw() as usize, size_including_header as i32);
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
            type_info: ptr::null(),
            slots: MoveListenerImplVtable {
                destroy: |p0| unsafe { (*p0).destroy() },
                delete: |p0| unsafe {
                    (*p0).destroy();
                    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
                },
                start_listening: |p0| unsafe { (*p0).start_listening() },
                stop_listening: |p0| unsafe { (*p0).stop_listening() },
                on_move: |p0, p1, p2, p3| unsafe { (*p0).on_move(Ptr::new(p1), Ptr::new(p2), p3) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(MoveListenerImpl, base_move_listener) as isize),
            type_info: ptr::null(),
            slots: MoveListenerVtable {
                on_move: |p0, p1, p2, p3| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MoveListenerImpl, base_move_listener))
                        .cast::<MoveListenerImpl>()
                        .on_move(Ptr::new(p1), Ptr::new(p2), p3)
                },
            },
        },
    ));

impl CppHeap {
    pub unsafe fn attach_isolate(&self, isolate: Ptr<Isolate>) {
        // Since a new isolate is attached, we are also allowed to detach it again.
        self.m().is_detached = false;
        check!(!self.in_detached_testing_mode, c"!in_detached_testing_mode_");
        check_null!(self.isolate, c"(isolate_) == nullptr");
        self.m().isolate = isolate;
        self.m().heap = isolate.heap_mut();
        self.isolate_alive_token.assign_move(Ptr::to(&mut rt::scoped(make_shared_with_arg::<bool, _, _>(true)).0));
        self.stack.set_scan_simulator_callback(Some(Isolate::iterate_registers_and_stack_of_simulator_plain));
        self.platform().cast::<CppgcPlatformAdapter>().set_isolate(self.isolate.cast());
        let heap_profiler = self.heap().heap_profiler();
        if !heap_profiler.is_null() {
            heap_profiler.set_native_move_listener(unique_ptr::<
                HeapProfilerNativeMoveListener,
                default_delete<HeapProfilerNativeMoveListener>,
            >::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique::<_, unique_ptr<MoveListenerImpl, default_delete<MoveListenerImpl>>>(
                    MoveListenerImpl::new(heap_profiler, self.p()),
                ))
                .0,
            )));
        }
        self.set_metric_recorder(unique_ptr::<MetricRecorder, default_delete<MetricRecorder>>::from_unique_ptr(
            Ptr::to(&mut rt::scoped(make_unique_metric_recorder_adapter(self.p())).0),
        ));
        self.oom_handler().set_custom_handler(Some(fatal_out_of_memory_handler_impl_plain));
        self.update_gc_capabilities_from_flags();
        self.sweeping_on_mutator_thread_observer.assign(Ptr::to(
            &mut rt::scoped(make_unique_sweeping_on_mutator_thread_for_global_handles_observer(self.p(), self.isolate))
                .0,
        ));
        self.m().no_gc_scope = self.no_gc_scope.wrapping_sub(1);
        // Propagate overridden stack state to the attached heap, if necessary.
        // TODO(b/326503098): This should not be required, to be removed when the
        // issue is resolved.
        check!(!self.override_stack_state_scope.to_bool(), c"!override_stack_state_scope_");
        if self.detached_override_stack_state.to_bool() {
            self.override_stack_state_scope.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique_embedder_stack_state_scope(
                    self.heap,
                    EmbedderStackStateOrigin::ExplicitInvocation,
                    *self.detached_override_stack_state.value_mut(),
                ))
                .0,
            ));
            self.detached_override_stack_state.reset();
        }
    }

    pub unsafe fn start_detaching_isolate(&self) {
        rt::dcheck!(!self.is_detached);
        self.m().is_detached = true;
        // TODO(chromium:1056170): Investigate whether this can be enforced with a
        // CHECK across all relevant embedders and setups.
        if self.isolate.is_null() {
            return;
        }
        // Store the last thread that owned the isolate, as it is the thread CppHeap
        // should also get terminated with.
        self.m().heap_thread_id = OS::get_current_thread_id();
        // Finish any ongoing garbage collection.
        if self.isolate.heap_mut().incremental_marking().is_marking() {
            self.isolate.heap_mut().finalize_incremental_marking_atomically(GarbageCollectionReason::ExternalFinalize);
        }
        self.sweeper.finish_if_running();
    }

    pub unsafe fn detach_isolate(&self) {
        self.sweeping_on_mutator_thread_observer.reset::<(), (), (), ()>(Ptr::null());
        let heap_profiler = self.heap().heap_profiler();
        if !heap_profiler.is_null() {
            heap_profiler.set_native_move_listener(unique_ptr::from_ptrrtcvoid(Ptr::null()));
        }
        self.set_metric_recorder(unique_ptr::from_ptrrtcvoid(Ptr::null()));
        // Propagate overridden stack state from the attached heap, if necessary.
        // TODO(b/326503098): This should not be required, to be removed when the
        // issue is resolved.
        check!(!self.detached_override_stack_state.to_bool(), c"!detached_override_stack_state_");
        if self.override_stack_state_scope.to_bool() {
            self.m().detached_override_stack_state = self.heap.overridden_stack_state();
            self.override_stack_state_scope.reset::<(), (), (), ()>(Ptr::null());
        }
        self.m().isolate = Ptr::null();
        self.m().heap = Ptr::null();
        // Any future garbage collections will ignore the V8->C++ references.
        self.oom_handler().set_custom_handler(None);
        // Enter no GC scope.
        self.m().no_gc_scope = self.no_gc_scope.wrapping_add(1);
    }

    pub unsafe fn stack(&self) -> Ptr<Stack> {
        if !self.isolate.is_null() { self.isolate.heap_mut().stack_mut() } else { HeapBase::stack(self) }
    }
}

pub unsafe fn is_memory_reducing_gc(flags: Flags<GarbageCollectionFlagValues, u8>) -> bool {
    bitand_4(flags, GarbageCollectionFlagValues::ReduceMemory).to_mask_type() != 0
}

pub unsafe fn is_force_gc(flags: Flags<GarbageCollectionFlagValues, u8>) -> bool {
    bitand_4(flags, GarbageCollectionFlagValues::Forced).to_mask_type() != 0
}

pub unsafe fn should_reduce_memory(flags: Flags<GarbageCollectionFlagValues, u8>) -> bool {
    is_memory_reducing_gc(flags) || is_force_gc(flags)
}

pub const INCREMENTAL_MARKING_CHECK_INTERVAL: usize = (128 * KB) as usize;

impl CppHeap {
    pub unsafe fn select_marking_type(&self) -> HeapMarkingType {
        // For now, force atomic marking for minor collections.
        if matches!(*self.collection_type.deref(), CollectionType::Minor) {
            return HeapMarkingType::Atomic;
        }
        if is_force_gc(self.current_gc_flags) && !self.force_incremental_marking_for_testing {
            return HeapMarkingType::Atomic;
        }
        let marking_type = self.marking_support();
        // CollectionType is major at this point. Check the surrounding
        // MarkCompactCollector for whether we should rely on background threads in
        // this GC cycle.
        if matches!(marking_type, HeapMarkingType::IncrementalAndConcurrent)
            && !self.heap.is_null()
            && !self.heap.mark_compact_collector().use_background_threads_in_cycle()
        {
            return HeapMarkingType::Incremental;
        }
        self.marking_support()
    }

    pub unsafe fn select_sweeping_type(&self) -> HeapSweepingType {
        // A forced GC normally sweeps atomically, which runs finalizers before the
        // collection returns. Tests that need to observe an object after it has been
        // found unreachable but before it is finalized opt out via
        // set_force_incremental_sweeping_for_testing(), which leaves sweeping deferred as
        // it would be in a natural GC.
        if is_force_gc(self.current_gc_flags) && !self.force_incremental_sweeping_for_testing {
            return HeapSweepingType::Atomic;
        }
        self.sweeping_support()
    }

    pub unsafe fn update_gc_capabilities_from_flags(&self) {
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
            !V8_FLAGS.cppheap_concurrent_marking.to_value() || V8_FLAGS.cppheap_incremental_marking.to_value(),
            v8_fatal,
            c"v8_flags.cppheap_concurrent_marking implies v8_flags.cppheap_incremental_marking"
        );
        if V8_FLAGS.cppheap_concurrent_marking.to_value() {
            self.m().marking_support =
                *min(self.marking_support.p(), Ptr::to(&mut HeapMarkingType::IncrementalAndConcurrent));
        } else if V8_FLAGS.cppheap_incremental_marking.to_value() {
            self.m().marking_support = *min(self.marking_support.p(), Ptr::to(&mut HeapMarkingType::Incremental));
        } else {
            self.m().marking_support = HeapMarkingType::Atomic;
        }
        // Assigning unconditionally here would raise an embedder-requested Atomic
        // back up, silently ignoring CppHeapCreateParams::sweeping_support.
        self.m().sweeping_support = *min(
            self.sweeping_support.p(),
            Ptr::to(&mut if V8_FLAGS.single_threaded_gc.to_value() {
                HeapSweepingType::Incremental
            } else {
                HeapSweepingType::IncrementalAndConcurrent
            }),
        );
    }

    pub unsafe fn initialize_marking(
        &self,
        collection_type: CollectionType,
        mut schedule: shared_ptr<IncrementalMarkingSchedule>,
        gc_flags: Flags<GarbageCollectionFlagValues, u8>,
    ) {
        let _schedule = rt::guard(schedule.p());
        // DCHECK(!collection_type);
        if matches!(collection_type, CollectionType::Minor) {
            if !self.generational_gc_supported() {
                return;
            }
            // Notify GC tracer that CppGC started young GC cycle.
            self.isolate.heap_mut().tracer().notify_young_cpp_gc_running();
        }
        self.m().collection_type = optional_2::from_value_2(collection_type);
        check!(!self.sweeper.is_sweeping_in_progress(), c"!sweeper_.IsSweepingInProgress()");
        // Check that previous cycle metrics for the same collection type have been
        // reported.
        // DCHECK(!get_metric_recorder()->full_gc_metrics_report_pending());
        // DCHECK(!get_metric_recorder()->young_gc_metrics_report_pending());
        if !self.get_metric_recorder().is_null() {}
        if self.generational_gc_supported() && matches!(*self.collection_type.deref_mut(), CollectionType::Major) {
            self.stats_collector().notify_unmarking_started(*self.collection_type.deref_mut());
            let _stats_scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(self.stats_collector(), StatsCollectorScopeId::Unmark));
            rt::local!(unmarker = SequentialUnmarker::construct(self.raw_heap_mut()));
        }
        if gc_flags.eq_2(GarbageCollectionFlagValues::NoFlags) {
            if self.heap().is_current_gc_forced() {
                gc_flags.bitor_assign(GarbageCollectionFlagValues::Forced);
            }
            if self.heap().should_reduce_memory() {
                gc_flags.bitor_assign(GarbageCollectionFlagValues::ReduceMemory);
            }
        }
        self.m().current_gc_flags = gc_flags;
        let marking_config = MarkingConfig {
            collection_type: *self.collection_type.deref_mut(),
            stack_state: EmbedderStackState::NoHeapPointers,
            marking_type: self.select_marking_type(),
            is_forced_gc: if is_force_gc(self.current_gc_flags) { IsForcedGC::Forced } else { IsForcedGC::NotForced },
        };
        rt::dcheck!(
            !self.isolate.is_null()
                || (matches!(marking_config.marking_type, HeapMarkingType::Atomic)
                    || self.force_incremental_marking_for_testing)
        );
        if should_reduce_memory(self.current_gc_flags) {
            // Only enable compaction when in a memory reduction garbage collection as
            // it may significantly increase the final garbage collection pause.
            self.compactor.initialize_if_should_compact(marking_config.marking_type, marking_config.stack_state);
        }
        if !schedule.to_bool() {
            schedule.assign_unique_ptr::<default_delete<IncrementalMarkingSchedule>, _>(Ptr::to(
                &mut rt::scoped(IncrementalMarkingSchedule::create(V8_FLAGS.predictable.to_value())).0,
            ));
        }
        self.marker.assign(Ptr::to(
            &mut rt::scoped(make_unique_with_args_unified_heap_marker(
                if !self.isolate.is_null() { self.isolate().heap_mut() } else { Ptr::null() },
                self.as_base(),
                schedule,
                Ptr::to(&mut self.platform.get()),
                marking_config.p(),
            ))
            .0,
        ));
    }
}

pub unsafe fn get_v8_marking_worklists(
    isolate: Ptr<Isolate>,
    collection_type: CollectionType,
) -> Ptr<MarkingWorklistsLocal> {
    let heap = isolate.heap_mut();
    if matches!(collection_type, CollectionType::Major) {
        heap.mark_compact_collector().local_marking_worklists()
    } else {
        heap.minor_mark_sweep_collector().local_marking_worklists()
    }
}

impl CppHeap {
    pub unsafe fn start_marking(&self) {
        check!(self.marking_done, c"marking_done_");
        if !self.tracing_initialized() {
            return;
        }
        if !self.isolate.is_null() {
            // Reuse the same local worklist for the mutator marking state which results
            // in directly processing the objects by the JS logic. Also avoids
            // publishing local objects.
            self.marker
                .to()
                .get_mutator_unified_heap_marking_state()
                .update(get_v8_marking_worklists(self.isolate, *self.collection_type.deref_mut()));
        }
        self.marker.start_marking();
        self.m().marking_done = false;
    }

    pub unsafe fn last_bytes_marked(&self) -> usize {
        rt::dcheck!(self.tracing_initialized());
        if self.tracing_initialized() { self.marker.last_bytes_marked() } else { 0 }
    }

    pub unsafe fn advance_marking(
        &self,
        max_duration: TimeDelta,
        marked_bytes_limit: optional_2<usize>,
        stack_state: EmbedderStackState,
    ) -> bool {
        if !self.tracing_initialized() {
            return true;
        }
        self.m().is_in_v8_marking_step = true;
        let _stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            self.stats_collector(),
            if self.in_atomic_pause {
                StatsCollectorScopeId::AtomicMark
            } else {
                StatsCollectorScopeId::IncrementalMark
            },
        ));
        // DCHECK_NOT_NULL(marker);
        if self.in_atomic_pause {
            self.marker.notify_concurrent_marking_of_work_if_needed(TaskPriority::UserBlocking);
        }
        self.m().marking_done = self.marker.to().advance_marking_on_step(max_duration, marked_bytes_limit, stack_state);
        rt::dcheck!(!self.in_atomic_pause || self.marking_done);
        self.m().is_in_v8_marking_step = false;
        self.marking_done
    }

    pub unsafe fn is_marking_done(&self) -> bool { !self.tracing_initialized() || self.marking_done }

    pub unsafe fn should_finalize_incremental_marking(&self) -> bool {
        !self.incremental_marking_supported() || self.is_marking_done()
    }

    pub unsafe fn enter_process_global_atomic_pause(&self) {
        if !self.tracing_initialized() {
            return;
        }
        rt::dcheck!(self.in_atomic_pause);
        self.marker.to().enter_process_global_atomic_pause();
    }

    pub unsafe fn enter_final_pause(&self, stack_state: EmbedderStackState) {
        check!(!self.is_gc_forbidden(), c"!IsGCForbidden()");
        // Enter atomic pause even if tracing is not initialized. This is needed to
        // make sure that we always enable young generation from the atomic pause.
        self.m().in_atomic_pause = true;
        if !self.tracing_initialized() {
            return;
        }
        let marker = self.marker.to();
        // Scan global handles conservatively in case we are attached to an Isolate.
        // TODO(1029379): Support global handle marking visitors with minor GC.
        if !self.isolate.is_null() {
            let heap = self.isolate().heap_mut();
            marker.conservative_visitor().set_conservative_traced_handles_marking_visitor(
                make_unique_conservative_traced_handles_marking_visitor(
                    heap,
                    get_v8_marking_worklists(self.isolate, *self.collection_type.deref_mut()),
                    *self.collection_type.deref_mut(),
                ),
            );
        }
        marker.enter_atomic_pause(stack_state);
        self.compactor.cancel_if_should_not_compact(HeapMarkingType::Atomic, stack_state);
    }

    pub unsafe fn finish_concurrent_marking_if_needed(&self) -> bool {
        if !self.tracing_initialized() {
            return true;
        }
        self.marker.join_concurrent_marking_if_needed()
    }

    /// This method is used to re-enable concurrent marking when the isolate is
    /// moved into the foreground. This method expects that concurrent marking was
    /// not started initially because the isolate was in the background but is
    /// still generally supported.
    pub unsafe fn re_enable_concurrent_marking(&self) {
        check!(!self.in_atomic_pause, c"!in_atomic_pause_");
        self.marker.re_enable_concurrent_marking();
    }

    pub unsafe fn write_barrier(&self, object: Ptr<rt::c_void>) {
        let header = HeapObjectHeader::from_object_mut(object);
        self.marker.write_barrier_for_object::<{ MarkerBaseWriteBarrierType::Dijkstra as i32 }>(header);
    }
}

pub unsafe fn record_embedder_marking_speed(tracer: Ptr<GCTracer>, marking_time: TimeDelta, marked_bytes: usize) {
    tracer.record_embedder_marking_speed(marked_bytes, marking_time);
}

impl CppHeap {
    pub unsafe fn process_cross_thread_weakness(&self) {
        check!(self.in_atomic_pause, c"in_atomic_pause_");
        check!(self.marking_done, c"marking_done_");
        if !self.tracing_initialized() {
            return;
        }
        self.marker.process_cross_thread_weakness_if_needed();
    }

    pub unsafe fn finish_marking_and_process_weakness(&self) {
        check!(self.in_atomic_pause, c"in_atomic_pause_");
        check!(self.marking_done, c"marking_done_");
        // Check if the young generation was enabled via flag. We must enable young
        // generation before calling the custom weak callbacks to make sure that the
        // callbacks for old objects are registered in the remembered set.
        if V8_FLAGS.cppgc_young_generation.to_value() {
            self.enable_generational_gc();
        }
        if !self.tracing_initialized() {
            self.m().in_atomic_pause = false;
            return;
        }
        {
            rt::object!(disallow_gc_scope = DisallowGarbageCollectionScope::construct(self.base_heap_handle.p()));
            rt::scoped!(
                OptionalWeakProcessingForGlobalHandlesScope,
                global_handles_scope = OptionalWeakProcessingForGlobalHandlesScope::new()
            );
            if !self.isolate.is_null() {
                rt::dcheck!(!AllowJavascriptExecution::is_allowed(self.isolate));
                rt::dcheck!(!AllowJSObjectModification::is_allowed(self.isolate));
                global_handles_scope
                    .emplace_with_arg::<Ptr<TracedHandles>, TracedHandles, ()>(self.isolate.traced_handles());
            }
            self.marker.leave_atomic_pause();
        }
        self.marker.reset::<(), (), (), ()>(Ptr::null());
        if !self.isolate.is_null() {
            // The size is used for recomputing the global heap limit.
            self.used_size.assign(self.stats_collector.marked_bytes());
            // Force a check next time increased memory is reported. This allows for
            // setting limits close to actual heap sizes.
            self.m().allocated_size_limit_for_check = 0;
            record_embedder_marking_speed(
                self.isolate.heap_mut().tracer(),
                self.stats_collector.marking_time(),
                self.used_size.to_value(),
            );
        }
    }

    pub unsafe fn compact_and_sweep(&self) {
        if !self.tracing_initialized() {
            return;
        }
        // The allocated bytes counter in v8 was reset to the current marked bytes, so
        // any pending allocated bytes updates should be discarded.
        self.m().buffered_allocated_bytes = 0;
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
            if !self.isolate.is_null() {
                global_handles_scope.emplace_with_arg::<Ptr<Isolate>, Isolate, ()>(self.isolate);
            }
            self.execute_pre_finalizers()
        };
        self.reset_remembered_set();
        // We can reset the remembered set on each GC because surviving Oilpan objects
        // are immediately considered old.
        self.reset_cross_heap_remembered_set();
        self.filter_sampled_objects();
        {
            rt::object!(no_gc = NoGarbageCollectionScope::construct(self.base_heap_handle.p()));
            let mut compactable_space_handling = CompactableSpaceHandling::Sweep;
            {
                rt::scoped!(
                    OptionalSweepingOnMutatorThreadForGlobalHandlesScope,
                    global_handles_scope = OptionalSweepingOnMutatorThreadForGlobalHandlesScope::new()
                );
                if !self.isolate.is_null() {
                    global_handles_scope.emplace_with_arg::<Ptr<Isolate>, Isolate, ()>(self.isolate);
                }
                compactable_space_handling = self.compactor.compact_spaces_if_enabled();
            }
            let sweeping_config = SweepingConfig {
                sweeping_type: self.select_sweeping_type(),
                compactable_space_handling,
                free_memory_handling: if should_reduce_memory(self.current_gc_flags) {
                    FreeMemoryHandling::ReleaseMemory
                } else {
                    FreeMemoryHandling::RetainMemory
                },
            };
            rt::dcheck!(!self.isolate.is_null() || matches!(sweeping_config.sweeping_type, HeapSweepingType::Atomic));
            self.sweeper_mut().start(sweeping_config);
        }
        self.m().in_atomic_pause = false;
        self.collection_type.reset();
    }

    /// StatsCollector::AllocationObserver interface.
    pub unsafe fn allocated_object_size_increased(&self, bytes: usize) {
        self.m().buffered_allocated_bytes = self.buffered_allocated_bytes.wrapping_add(bytes as isize);
        self.report_buffered_allocation_size_if_possible();
    }

    pub unsafe fn allocated_object_size_decreased(&self, bytes: usize) {
        self.m().buffered_allocated_bytes = self.buffered_allocated_bytes.wrapping_sub(bytes as isize);
        self.report_buffered_allocation_size_if_possible();
    }

    pub unsafe fn report_buffered_allocation_size_if_possible(&self) {
        // Reporting memory to V8 may trigger GC.
        if !self.is_gc_allowed() {
            return;
        }
        // We are in attached state.
        rt::dcheck!(!self.isolate.is_null());
        // The calls below may trigger full GCs that are synchronous and also execute
        // epilogue callbacks. Since such callbacks may allocate, the counter must
        // already be zeroed by that time.
        let bytes_to_report = self.buffered_allocated_bytes;
        self.m().buffered_allocated_bytes = 0;
        if bytes_to_report < 0 {
            // DCHECK_GE(used_size.load(std::memory_order_relaxed), bytes_to_report);
            self.used_size.fetch_sub(bytes_to_report.wrapping_neg() as usize, MEMORY_ORDER_RELAXED);
        } else {
            self.used_size.fetch_add(bytes_to_report as usize, MEMORY_ORDER_RELAXED);
            self.m().allocated_size = self.allocated_size.wrapping_add(bytes_to_report as usize);
            let heap = self.isolate.heap_mut();
            if self.allocated_size > self.allocated_size_limit_for_check {
                if V8_FLAGS.incremental_marking.to_value() {
                    heap.start_incremental_marking_if_allocation_limit_is_reached(
                        heap.main_thread_local_heap(),
                        heap.gc_flags_for_incremental_marking(),
                        GC_CALLBACK_SCHEDULE_IDLE_GARBAGE_COLLECTION,
                    );
                    if heap.incremental_marking().is_major_marking() {
                        if heap.allocation_limit_overshot_by_large_margin() {
                            heap.finalize_incremental_marking_atomically(GarbageCollectionReason::ExternalFinalize);
                        } else {
                            heap.incremental_marking().advance_on_allocation();
                        }
                    }
                } else if heap.deserialization_complete() {
                    if heap.global_space_available() == 0 || heap.old_generation_space_available() == 0 {
                        heap.collect_garbage(
                            AllocationSpace::OLD_SPACE,
                            if heap.old_generation_space_available() == 0 {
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
                self.m().allocated_size_limit_for_check =
                    self.allocated_size.wrapping_add(INCREMENTAL_MARKING_CHECK_INTERVAL);
            }
        }
    }

    pub unsafe fn collect_garbage_for_testing(&self, collection_type: CollectionType, stack_state: EmbedderStackState) {
        if !self.is_detached_gc_allowed() {
            return;
        }
        // Finish sweeping in case it is still running.
        self.sweeper_mut().finish_if_running();
        if !self.isolate.is_null() {
            self.isolate.cast::<v8_isolate::Isolate>().request_garbage_collection_for_testing_with_stack_state(
                GarbageCollectionType::FullGarbageCollection,
                stack_state,
            );
            return;
        }
        self.stack().set_marker_if_needed_and_callback(rt::function_ref!(move || {
            // Perform an atomic GC, with starting incremental/concurrent marking and
            // immediately finalizing the garbage collection.
            if !self.is_marking() {
                self.initialize_marking(
                    collection_type,
                    shared_ptr::from_ptrrtcvoid(Ptr::null()),
                    <Flags<GarbageCollectionFlagValues, u8>>::from_flag_garbage_collection_flag_values(
                        GarbageCollectionFlagValues::Forced,
                    ),
                );
                self.start_marking();
            }
            self.enter_final_pause(stack_state);
            self.enter_process_global_atomic_pause();
            check!(
                self.advance_marking(
                    TimeDelta::max(),
                    optional_2::<usize>::from_value(usize::MAX),
                    EmbedderStackState::MayContainHeapPointers
                ),
                c"AdvanceMarking(v8::base::TimeDelta::Max(), SIZE_MAX, StackState::kMayContainHeapPointers)"
            );
            if self.finish_concurrent_marking_if_needed() {
                check!(
                    self.advance_marking(
                        TimeDelta::max(),
                        optional_2::<usize>::from_value(usize::MAX),
                        EmbedderStackState::MayContainHeapPointers
                    ),
                    c"AdvanceMarking(v8::base::TimeDelta::Max(), SIZE_MAX, StackState::kMayContainHeapPointers)"
                );
            }
            self.finish_marking_and_process_weakness();
            self.compact_and_sweep();
            self.finish_atomic_sweeping_if_running();
        }));
    }

    /// Testing-only APIs.
    pub unsafe fn enable_detached_garbage_collections_for_testing(&self) {
        check!(!self.in_detached_testing_mode, c"!in_detached_testing_mode_");
        check_null!(self.isolate, c"(isolate_) == nullptr");
        self.m().no_gc_scope = self.no_gc_scope.wrapping_sub(1);
        self.m().in_detached_testing_mode = true;
        self.platform().cast::<CppgcPlatformAdapter>().enable_detached_mode_for_testing();
    }

    pub unsafe fn start_incremental_garbage_collection_for_testing(&self) {
        rt::dcheck!(!HeapBase::in_no_gc_scope(self));
        rt::dcheck!(self.isolate.is_null());
        if self.is_marking() {
            return;
        }
        self.m().force_incremental_marking_for_testing = true;
        self.initialize_marking(
            CollectionType::Major,
            shared_ptr::from_ptrrtcvoid(Ptr::null()),
            <Flags<GarbageCollectionFlagValues, u8>>::from_flag_garbage_collection_flag_values(
                GarbageCollectionFlagValues::Forced,
            ),
        );
        self.start_marking();
        self.m().force_incremental_marking_for_testing = false;
    }

    pub unsafe fn finalize_incremental_garbage_collection_for_testing(&self, stack_state: EmbedderStackState) {
        rt::dcheck!(!HeapBase::in_no_gc_scope(self));
        rt::dcheck!(self.isolate.is_null());
        rt::dcheck!(HeapBase::is_marking(self));
        if self.is_marking() {
            self.collect_garbage_for_testing(CollectionType::Major, stack_state);
        }
        self.sweeper.finish_if_running();
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn report_custom_space_statistics(
    raw_heap: Ptr<RawHeap>,
    custom_spaces: Ptr<vector<CustomSpaceIndex, allocator<CustomSpaceIndex>>>,
    mut receiver: unique_ptr<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>,
) {
    let _receiver = rt::guard(receiver.p());
    for custom_space_index in rt::values(custom_spaces.begin_mut().__i, custom_spaces.end_mut().__i) {
        let space = raw_heap.custom_space(custom_space_index);
        let allocated_bytes =
            accumulate_base_page(space.begin(), space.end(), 0, ReportCustomSpaceStatisticsClosure { _empty: 0 })
                as usize;
        receiver.allocated_bytes(custom_space_index, allocated_bytes);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReportCustomSpaceStatisticsClosure {
    pub _empty: u8,
}

impl ReportCustomSpaceStatisticsClosure {
    #[inline]
    pub unsafe fn call(&self, sum: usize, page: Ptr<BasePage>) -> usize {
        sum.wrapping_add(page.allocated_bytes_at_last_gc())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectCustomSpaceStatisticsAtLastGCTask {
    pub base: Task,
    pub heap: Ptr<HeapBase>,
    pub custom_spaces: vector<CustomSpaceIndex, allocator<CustomSpaceIndex>>,
    pub receiver: unique_ptr<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>,
}

rt::derives!(CollectCustomSpaceStatisticsAtLastGCTask, base: Task);

impl CollectCustomSpaceStatisticsAtLastGCTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<CollectCustomSpaceStatisticsAtLastGCTaskVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.receiver.destroy::<(), (), (), ()>();
        self.custom_spaces.destroy();
        Task::destroy(self);
    }

    pub const TASK_DELAY_MS: TimeDelta = TimeDelta { delta: 10000 };
}

pub static TASK_DELAY_MS_STATIC: rt::Const<TimeDelta> =
    rt::Const::new(CollectCustomSpaceStatisticsAtLastGCTask::TASK_DELAY_MS);

impl CollectCustomSpaceStatisticsAtLastGCTask {
    #[inline]
    pub unsafe fn new(
        heap: Ptr<HeapBase>,
        custom_spaces: Ptr<vector<CustomSpaceIndex, allocator<CustomSpaceIndex>>>,
        mut receiver: unique_ptr<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>,
    ) -> Self {
        let _receiver = rt::guard(receiver.p());
        let mut this = Self {
            base: Task::new(),
            heap,
            custom_spaces: vector::new_move(custom_spaces),
            receiver: unique_ptr::new_move(receiver.p()),
        };
        this.vptr = Ptr::new(rt::table!(COLLECT_CUSTOM_SPACE_STATISTICS_AT_LAST_GC_TASK_VTABLE));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(&self) {
        let sweeper = self.heap.sweeper_mut();
        if sweeper.perform_sweep_on_mutator_thread(Self::STEP_SIZE_MS, StatsCollectorScopeId::SweepInTaskForStatistics)
        {
            // Sweeping is done.
            rt::dcheck!(!sweeper.is_sweeping_in_progress());
            report_custom_space_statistics(
                self.heap.raw_heap_mut(),
                Ptr::to(&mut rt::scoped(vector::new_move(self.custom_spaces.p())).0),
                unique_ptr::new_move(self.receiver.p()),
            );
        } else {
            rt::scoped(self.heap.platform().get_foreground_task_runner()).0.post_delayed_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique_with_args_collect_custom_space_statistics_at_last_gc_task(
                        self.heap,
                        self.custom_spaces.p(),
                        self.receiver.p(),
                    ))
                    .0,
                )),
                TASK_DELAY_MS_STATIC.p().in_seconds_f(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_309_VALUE.p() }),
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
    type_info: ptr::null(),
    slots: CollectCustomSpaceStatisticsAtLastGCTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
    },
},));

impl CppHeap {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn collect_custom_space_statistics_at_last_gc(
        &self,
        custom_spaces: Ptr<vector<CustomSpaceIndex, allocator<CustomSpaceIndex>>>,
        mut receiver: unique_ptr<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>,
    ) {
        let _receiver = rt::guard(receiver.p());
        if self.sweeper_mut().is_sweeping_in_progress() {
            rt::scoped(self.platform().get_foreground_task_runner()).0.post_delayed_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique_with_args_collect_custom_space_statistics_at_last_gc_task(
                        self.as_base(),
                        custom_spaces,
                        receiver.p(),
                    ))
                    .0,
                )),
                TASK_DELAY_MS_STATIC.p().in_seconds_f(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_126_VALUE.p() }),
            );
            return;
        }
        report_custom_space_statistics(
            self.raw_heap_mut(),
            Ptr::to(&mut rt::scoped(vector::new_move(custom_spaces)).0),
            unique_ptr::new_move(receiver.p()),
        );
    }

    pub unsafe fn get_metric_recorder(&self) -> Ptr<MetricRecorderAdapter> {
        self.stats_collector.get_metric_recorder().cast()
    }

    pub unsafe fn finish_sweeping_if_running(&self) {
        self.sweeper.finish_if_running();
        if !self.isolate.is_null() && should_reduce_memory(self.current_gc_flags) {
            self.isolate.traced_handles().delete_empty_blocks();
        }
    }

    pub unsafe fn finish_atomic_sweeping_if_running(&self) {
        // Young generation GCs are optional and as such sweeping is not necessarily
        // running.
        if self.sweeper.is_sweeping_in_progress() && matches!(self.select_sweeping_type(), HeapSweepingType::Atomic) {
            self.finish_sweeping_if_running();
        }
    }

    pub unsafe fn finish_sweeping_if_out_of_work(&self) { self.sweeper.finish_if_out_of_work(); }

    pub unsafe fn create_cpp_marking_state(&self) -> unique_ptr<CppMarkingState, default_delete<CppMarkingState>> {
        if !self.tracing_initialized() {
            return unique_ptr::new();
        }
        rt::dcheck!(HeapBase::is_marking(self));
        make_unique_with_args_2::<_, Ptr<unique_ptr<MarkingStateBase, default_delete<MarkingStateBase>>>, _>(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<MarkingStateBase, default_delete<MarkingStateBase>>>(
                MarkingStateBase::new(self.as_base(), self.marker().to().get_marking_worklists()),
            ))
            .0,
        ))
    }

    pub unsafe fn create_cpp_marking_state_for_mutator_thread(
        &self,
    ) -> unique_ptr<CppMarkingState, default_delete<CppMarkingState>> {
        if !self.tracing_initialized() {
            return unique_ptr::new();
        }
        rt::dcheck!(HeapBase::is_marking(self));
        make_unique(CppMarkingState::new(self.marker().to().get_mutator_marking_state().cast()))
    }

    /// cppgc::internal::GarbageCollector interface.
    pub unsafe fn collect_garbage(&self, config: GCConfig) {
        if !self.is_gc_allowed() {
            return;
        }
        // TODO(mlippautz): Respect full config.
        let flags: GCFlag = if matches!(config.free_memory_handling, FreeMemoryHandling::ReleaseMemory) {
            GCFlag::ReduceMemoryFootprint
        } else {
            GCFlag::NoFlags
        };
        self.isolate.heap_mut().collect_all_garbage(
            GCFlags::from_flag_gc_flag(flags),
            GarbageCollectionReason::CppHeapAllocationFailure,
            NO_GC_CALLBACK_FLAGS,
            PerformHeapLimitCheck::new(true),
        );
        rt::dcheck!(
            !matches!(config.sweeping_type, HeapSweepingType::Atomic) || !self.sweeper.is_sweeping_in_progress()
        );
    }

    pub unsafe fn overridden_stack_state(&self) -> optional_2<EmbedderStackState> {
        if !self.heap.is_null() { self.heap.overridden_stack_state() } else { self.detached_override_stack_state }
    }

    pub unsafe fn set_override_stack_state(&self, state: EmbedderStackState) {
        check!(!self.detached_override_stack_state.to_bool(), c"!detached_override_stack_state_");
        check!(!self.override_stack_state_scope.to_bool(), c"!override_stack_state_scope_");
        if !self.heap.is_null() {
            self.override_stack_state_scope.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique_embedder_stack_state_scope(
                    self.heap,
                    EmbedderStackStateOrigin::ExplicitInvocation,
                    state,
                ))
                .0,
            ));
        } else {
            self.m().detached_override_stack_state = optional_2::from_value_2(state);
        }
    }

    pub unsafe fn clear_overridden_stack_state(&self) {
        if !self.heap.is_null() {
            check!(!self.detached_override_stack_state.to_bool(), c"!detached_override_stack_state_");
            check_5!(self.override_stack_state_scope, c"override_stack_state_scope_");
            self.override_stack_state_scope.reset::<(), (), (), ()>(Ptr::null());
        } else {
            check_5!(self.detached_override_stack_state, c"detached_override_stack_state_");
            check!(!self.override_stack_state_scope.to_bool(), c"!override_stack_state_scope_");
            self.detached_override_stack_state.reset();
        }
    }

    pub unsafe fn start_incremental_garbage_collection(&self, p1: GCConfig) { unimplemented!() }

    pub unsafe fn retry_allocate(&self, allocate: FunctionRef<unsafe fn(usize) -> bool>) -> bool {
        if !self.is_gc_allowed() {
            return false;
        }
        self.isolate.heap_mut().allocator().retry_custom_allocate(
            allocate,
            AllocationType::Old,
            GarbageCollectionReason::AllocationFailure,
        )
    }

    pub unsafe fn epoch(&self) -> usize { unimplemented!() }

    pub unsafe fn update_allocation_timeout(&self) -> optional_2<i32> {
        if V8_FLAGS.cppgc_random_gc_interval.to_value() == 0 {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        if !self.allocation_timeout_rng.to_bool_2() {
            self.allocation_timeout_rng.emplace::<Ptr<FlagValue<i32>>, _>(V8_FLAGS.p().fuzzer_random_seed.p());
        }
        optional_2::from_value(
            self.allocation_timeout_rng
                .arrow_mut_2()
                .next_int_with_max(V8_FLAGS.cppgc_random_gc_interval.to_value())
                .wrapping_add(1),
        )
    }

    pub unsafe fn reset_cross_heap_remembered_set(&self) {
        if !self.generational_gc_supported() {
            // DCHECK(cross_heap_remembered_set.is_empty());
            return;
        }
        rt::dcheck!(!self.isolate.is_null());
        self.cross_heap_remembered_set.reset(self.isolate);
    }

    pub unsafe fn update_gc_capabilities_from_flags_for_testing(&self) { self.update_gc_capabilities_from_flags(); }

    pub unsafe fn is_detached_gc_allowed(&self) -> bool {
        (!self.isolate.is_null() || self.in_detached_testing_mode) && HeapBase::is_gc_allowed(self)
    }

    pub unsafe fn is_gc_allowed(&self) -> bool { !self.isolate.is_null() && HeapBase::is_gc_allowed(self) }

    pub unsafe fn current_thread_is_heap_thread(&self) -> bool {
        if !self.is_detached && !self.isolate.is_null() && self.isolate.was_locker_ever_used() {
            // If v8::Locker has been used, we only check if the isolate is now locked
            // by the current thread.
            return self.isolate.thread_manager().is_locked_by_current_thread();
        }
        HeapBase::current_thread_is_heap_thread(self)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_js/cpp_heap.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
