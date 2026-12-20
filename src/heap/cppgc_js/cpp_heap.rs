// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/cpp-heap.cc, src/heap/cppgc-js/cpp-heap.h

use crate::include::cppgc::common::{EmbedderStackState, embedder_stack_state};
use crate::include::cppgc::heap::{
    Heap_MarkingType, Heap_SweepingType, StackStartMarker, heap_marking_type, heap_stack_support, heap_sweeping_type,
};
use crate::include::cppgc::heap_consistency::{DisallowGarbageCollectionScope, NoGarbageCollectionScope};
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::heap_statistics::{HeapStatistics, HeapStatistics_DetailLevel};
use crate::include::cppgc::platform::AllocationSampler;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_callbacks::{kGCCallbackScheduleIdleGarbageCollection, kNoGCCallbackFlags};
use crate::include::v8_cppgc::{CppHeapCreateParams, CustomSpaceStatisticsReceiver_vtable};
use crate::include::v8_internal::KB;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_metrics::{
    GarbageCollectionBatchedEvents, GarbageCollectionFullMainThreadIncrementalMark,
    GarbageCollectionFullMainThreadIncrementalSweep, Recorder_ContextId,
};
use crate::include::v8_platform::{
    PageAllocator, Platform, Platform_vtable, Task, TaskPriority, TaskRunner, TracingController, task_priority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, atomic_usize};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_CppHeap_ec652, __Cr_unique_ptr_JobTask_1a2db, __Cr_unique_ptr_Task_abff1, make_unique_T_712,
    unique_ptr_7166, unique_ptr_CppMarkingState, unique_ptr_CustomSpaceStatisticsReceiver,
    unique_ptr_EmbedderStackStateScope, unique_ptr_HeapProfilerNativeMoveListener, unique_ptr_JobHandle,
    unique_ptr_MarkerBase, unique_ptr_MetricRecorder, unique_ptr_MinorGCHeapGrowing,
    unique_ptr_SweepingOnMutatorThreadObserver, unique_ptr_Visitor,
};
use crate::lib::__numeric::accumulate::accumulate_607e;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr___optional_destruct_base_48189, __Cr___optional_destruct_base_85709, __Cr_optional_15d95, __Cr_optional_695cf,
    __optional_move_base_38bf, __optional_move_base_84da, __optional_storage_base_GCCycle,
};
use crate::lib::__vector::vector::{vector_06e0, vector_2f5f, vector_CustomSpaceIndex, vector_unique_ptr_CustomSpaceBase};
use crate::lib::source_location::{
    __Cr_source_location___impl_value_0b170, __Cr_source_location___impl_value_49c40,
    __Cr_source_location___impl_value_8dfcd, source_location,
};
use crate::lib::string::basic_string;
use crate::opaque::{PerformHeapLimitCheckTag, PerformIneffectiveMarkCompactCheckTag};
use crate::src::base::flags::{Flags, base_op_and_T_T_da37f};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::common::assert_scope::{DisallowJSObjectModification, DisallowJavascriptExecution};
use crate::src::common::globals::{OLD_SPACE, allocation_type, garbage_collection_reason};
use crate::src::copies::lib::__memory::shared_ptr::{make_shared_804c, make_shared_bool_bool_0};
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_6348, make_unique_6d0b, make_unique_6ee1, make_unique_740a, make_unique_CppHeap_0,
    make_unique_CppMarkingState_9d47, make_unique_EmbedderStackStateScope_0, make_unique_MetricRecorderAdapter_0,
    make_unique_MinorGCHeapGrowing_0, make_unique_b8a0,
};
use crate::src::execution::v8threads::ThreadManager;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::base::incremental_marking_schedule::IncrementalMarkingSchedule;
use crate::src::heap::base::stack::{Stack, StackVisitor, StackVisitor_vtable};
use crate::src::heap::cppgc_internal::compactor::Compactor;
use crate::src::heap::cppgc_internal::concurrent_marker::ConcurrentMarkerBase;
use crate::src::heap::cppgc_internal::garbage_collector::{GarbageCollector, GarbageCollector_vtable};
use crate::src::heap::cppgc_internal::globals::{kMB, kPageSize};
use crate::src::heap::cppgc_internal::heap_base::{
    ClassNameAsHeapObjectNameScope, HeapBase, MoveListener, MoveListener_vtable,
};
use crate::src::heap::cppgc_internal::heap_config::{
    CollectionType, GCConfig, MarkingConfig, SweepingConfig, SweepingConfig_CompactableSpaceHandling, collection_type,
    free_memory_handling, marking_config_is_forced_gc,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::heap_space::BaseSpace;
use crate::src::heap::cppgc_internal::marker::MarkerBase;
use crate::src::heap::cppgc_internal::marking_state::{ConcurrentMarkingState, MarkingStateBase, MutatorMarkingState};
use crate::src::heap::cppgc_internal::marking_visitor::ConservativeMarkingVisitor;
use crate::src::heap::cppgc_internal::marking_worklists::MarkingWorklists;
use crate::src::heap::cppgc_internal::metric_recorder::{
    MetricRecorder, MetricRecorder_GCCycle, MetricRecorder_MainThreadIncrementalMark,
    MetricRecorder_MainThreadIncrementalSweep, metric_recorder_gc_cycle_type,
};
use crate::src::heap::cppgc_internal::object_allocator::{AllocationHandle, ObjectAllocator};
use crate::src::heap::cppgc_internal::platform::{FatalOutOfMemoryHandler, GetGlobalOOMHandler, GetGlobalPageAllocator};
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::stats_collector::{
    StatsCollector, StatsCollector_AllocationObserver, StatsCollector_AllocationObserver_vtable,
    StatsCollector_InternalScope,
};
use crate::src::heap::cppgc_internal::sweeper::{Sweeper, Sweeper_SweepingOnMutatorThreadObserver};
use crate::src::heap::cppgc_internal::unmarker::SequentialUnmarker;
use crate::src::heap::cppgc_internal::visitor::ConservativeTracingVisitor;
use crate::src::heap::cppgc_js::cpp_marking_state::CppMarkingState;
use crate::src::heap::cppgc_js::cross_heap_remembered_set::CrossHeapRememberedSet;
use crate::src::heap::cppgc_js::unified_heap_marking_state::UnifiedHeapMarkingState;
use crate::src::heap::cppgc_js::unified_heap_marking_visitor::{
    ConcurrentUnifiedHeapMarkingVisitor, MutatorUnifiedHeapMarkingVisitor,
};
use crate::src::heap::gc_tracer::GCTracer;
use crate::src::heap::heap::{EmbedderStackStateScope, GCFlag, Heap, embedder_stack_state_origin, gc_flag};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::mark_compact::MarkCompactCollector;
use crate::src::heap::marking_worklist::MarkingWorklists_Local;
use crate::src::heap::minor_mark_sweep::{
    MinorMarkSweepCollector, MinorMarkSweepCollector_MarkRootsFromTracedHandles_Lambda,
};
use crate::src::heap::traced_handles_marking_visitor::ConservativeTracedHandlesMarkingVisitor;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::logging::metrics::Recorder;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::tagged::internal_Tagged_351e1;
use crate::src::objects::union::Union_JSObject_bc8a;
use crate::src::profiler::heap_profiler::{HeapProfiler, HeapProfilerNativeMoveListener};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCHeapGrowing_vtable {
    pub AllocatedObjectSizeIncreased: unsafe fn(*mut MinorGCHeapGrowing, usize),
    pub AllocatedObjectSizeDecreased: unsafe fn(*mut MinorGCHeapGrowing, usize),
    pub ResetAllocatedObjectSize: unsafe fn(*mut MinorGCHeapGrowing, usize),
    pub AllocatedSizeIncreased: unsafe fn(*mut MinorGCHeapGrowing, usize),
    pub AllocatedSizeDecreased: unsafe fn(*mut MinorGCHeapGrowing, usize),
    pub destroy: unsafe fn(*mut MinorGCHeapGrowing),
    pub delete: unsafe fn(*mut MinorGCHeapGrowing),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCHeapGrowing {
    pub base: StatsCollector_AllocationObserver,
    pub stats_collector_: *mut StatsCollector,
    pub initial_heap_size_: usize,
    /// See ConfigureLimit().
    pub limit_for_atomic_gc_: usize,
}

pub static MinorGCHeapGrowing_VTABLE: rt::Const<(rt::VTable<MinorGCHeapGrowing_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MinorGCHeapGrowing_vtable {
            AllocatedObjectSizeIncreased: MinorGCHeapGrowing::AllocatedObjectSizeIncreased,
            AllocatedObjectSizeDecreased: MinorGCHeapGrowing::AllocatedObjectSizeDecreased,
            ResetAllocatedObjectSize: MinorGCHeapGrowing::ResetAllocatedObjectSize,
            AllocatedSizeIncreased: |p0, p1| unsafe {
                StatsCollector_AllocationObserver::AllocatedSizeIncreased(
                    p0 as *mut StatsCollector_AllocationObserver,
                    p1,
                )
            },
            AllocatedSizeDecreased: |p0, p1| unsafe {
                StatsCollector_AllocationObserver::AllocatedSizeDecreased(
                    p0 as *mut StatsCollector_AllocationObserver,
                    p1,
                )
            },
            destroy: MinorGCHeapGrowing::dtor,
            delete: |p0| unsafe {
                MinorGCHeapGrowing::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl MinorGCHeapGrowing {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, stats_collector: *mut StatsCollector) {
        *(this as *mut StatsCollector_AllocationObserver) = StatsCollector_AllocationObserver::new();
        (*this).base.vptr = &raw const MinorGCHeapGrowing_VTABLE.0.0.slots as *const rt::Table;
        (*this).stats_collector_ = stats_collector;
        (*this).initial_heap_size_ = 1 * kMB;
        (*this).limit_for_atomic_gc_ = 0;
        StatsCollector::RegisterObserver(stats_collector, this as *mut StatsCollector_AllocationObserver);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn AllocatedObjectSizeIncreased(this: *mut Self, p1: usize) {}

    #[inline]
    pub unsafe fn AllocatedObjectSizeDecreased(this: *mut Self, p1: usize) {}

    #[inline]
    pub unsafe fn ResetAllocatedObjectSize(this: *mut Self, allocated_object_size: usize) {
        Self::ConfigureLimit(this, allocated_object_size);
    }

    #[inline]
    pub unsafe fn ConfigureLimit(this: *mut Self, allocated_object_size: usize) {
        // Constant growing factor for growing the heap limit.
        // For smaller heaps, allow allocating at least LAB in each regular space
        // before triggering GC again.
        let size = allocated_object_size.max((*this).initial_heap_size_);
        (*this).limit_for_atomic_gc_ = rt::f64_to_usize(size as f64 * MinorGCHeapGrowing_ConfigureLimit_kGrowingFactor)
            .max(size.wrapping_add(MinorGCHeapGrowing_ConfigureLimit_kMinLimitIncrease));
    }
}

/// Constant growing factor for growing the heap limit.
pub const MinorGCHeapGrowing_ConfigureLimit_kGrowingFactor: f64 = 1.5;

/// For smaller heaps, allow allocating at least LAB in each regular space
/// before triggering GC again.
pub const MinorGCHeapGrowing_ConfigureLimit_kMinLimitIncrease: usize = kPageSize * RawHeap::kNumberOfRegularSpaces;

impl crate::include::v8_cppgc::CppHeap {
    pub unsafe fn Create(platform: *mut Platform, params: *const CppHeapCreateParams) -> __Cr_unique_ptr_CppHeap_ec652 {
        __Cr_unique_ptr_CppHeap_ec652::new_CppHeap_abe2(
            &mut rt::scoped(make_unique_CppHeap_0(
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

    /// *
    /// \returns the opaque handle for allocating objects using
    /// `MakeGarbageCollected()`.
    pub unsafe fn GetAllocationHandle(this: *mut Self) -> *mut AllocationHandle {
        HeapBase::object_allocator(CppHeap::From(this) as *mut HeapBase) as *mut AllocationHandle
    }

    /// *
    /// \returns the opaque heap handle which may be used to refer to this heap in
    ///  other APIs. Valid as long as the underlying `CppHeap` is alive.
    pub unsafe fn GetHeapHandle(this: *mut Self) -> *mut HeapHandle {
        &raw mut (*CppHeap::From(this)).base_HeapBase.base_HeapHandle
    }

    /// *
    /// \param detail_level specifies whether should return detailed
    ///  statistics or only brief summary statistics.
    /// \returns current CppHeap statistics regarding memory consumption
    ///  and utilization.
    pub unsafe fn CollectStatistics(
        ret: *mut HeapStatistics,
        this: *mut Self,
        detail_level: HeapStatistics_DetailLevel,
    ) {
        HeapBase::CollectStatistics(ret, CppHeap::AsBase(CppHeap::From(this)), detail_level);
    }

    /// *
    /// Collects statistics for the given spaces and reports them to the receiver.
    ///
    /// \param custom_spaces a collection of custom space indices.
    /// \param receiver an object that gets the results.
    pub unsafe fn CollectCustomSpaceStatisticsAtLastGC(
        this: *mut Self,
        custom_spaces: *mut vector_CustomSpaceIndex,
        mut receiver: unique_ptr_CustomSpaceStatisticsReceiver,
    ) {
        let _receiver = rt::guard(&raw mut receiver);
        CppHeap::CollectCustomSpaceStatisticsAtLastGC(
            CppHeap::From(this),
            &mut rt::scoped(vector_CustomSpaceIndex::__Cr_new_T_8c437(custom_spaces)).0,
            unique_ptr_CustomSpaceStatisticsReceiver::new(&raw mut receiver),
        );
    }

    /// *
    /// Enables a detached mode that allows testing garbage collection using
    /// `cppgc::testing` APIs. Once used, the heap cannot be attached to an
    /// `Isolate` anymore.
    pub unsafe fn EnableDetachedGarbageCollectionsForTesting(this: *mut Self) {
        CppHeap::EnableDetachedGarbageCollectionsForTesting(CppHeap::From(this));
    }

    /// *
    /// Performs a stop-the-world garbage collection for testing purposes.
    ///
    /// \param stack_state The stack state to assume for the garbage collection.
    pub unsafe fn CollectGarbageForTesting(this: *mut Self, stack_state: EmbedderStackState) {
        CppHeap::CollectGarbageForTesting(CppHeap::From(this), collection_type::kMajor, stack_state);
    }

    /// *
    /// Performs a stop-the-world minor garbage collection for testing purposes.
    ///
    /// \param stack_state The stack state to assume for the garbage collection.
    pub unsafe fn CollectGarbageInYoungGenerationForTesting(this: *mut Self, stack_state: EmbedderStackState) {
        CppHeap::CollectGarbageForTesting(CppHeap::From(this), collection_type::kMinor, stack_state);
    }

    /// *
    /// Controls whether forced garbage collections sweep atomically.
    ///
    /// A forced garbage collection (including
    /// `Isolate::RequestGarbageCollectionForTesting()`) normally sweeps
    /// atomically, so finalizers have already run by the time the collection
    /// returns. When this is enabled, forced collections instead sweep according
    /// to the heap's sweeping support, leaving finalization deferred as it would
    /// be in a natural garbage collection. This lets a test observe an object in
    /// the window between being discovered unreachable and being finalized.
    ///
    /// Note that sweeping may then be concurrent; pass `--single-threaded-gc` for
    /// sweeping that only makes progress on the main thread, and use
    /// `FinishSweepingForTesting()` to close the window deterministically.
    pub unsafe fn SetForceIncrementalSweepingForTesting(this: *mut Self, value: bool) {
        CppHeap::SetForceIncrementalSweepingForTesting(CppHeap::From(this), value);
    }

    /// *
    /// Finishes any in-progress sweeping, running the finalizers it discovers.
    pub unsafe fn FinishSweepingForTesting(this: *mut Self) { CppHeap::FinishSweepingIfRunning(CppHeap::From(this)); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcPlatformAdapter {
    pub base: crate::include::cppgc::platform::Platform,
    pub platform_: *mut Platform,
    pub page_allocator_: *mut PageAllocator,
    pub isolate_: *mut Isolate,
    pub is_in_detached_mode_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcPlatformAdapter_vtable {
    pub destroy: unsafe fn(*mut CppgcPlatformAdapter),
    pub delete: unsafe fn(*mut CppgcPlatformAdapter),
    pub GetPageAllocator: unsafe fn(*mut CppgcPlatformAdapter) -> *mut PageAllocator,
    pub MonotonicallyIncreasingTime: unsafe fn(*mut CppgcPlatformAdapter) -> f64,
    pub GetForegroundTaskRunner: unsafe fn(*mut CppgcPlatformAdapter) -> shared_ptr<TaskRunner>,
    pub GetForegroundTaskRunner_2: unsafe fn(*mut CppgcPlatformAdapter, TaskPriority) -> shared_ptr<TaskRunner>,
    pub PostJob: unsafe fn(*mut CppgcPlatformAdapter, TaskPriority, usize) -> unique_ptr_JobHandle,
    pub GetTracingController: unsafe fn(*mut CppgcPlatformAdapter) -> *mut TracingController,
}

pub static CppgcPlatformAdapter_VTABLE: rt::Const<(rt::VTable<CppgcPlatformAdapter_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CppgcPlatformAdapter_vtable {
            destroy: CppgcPlatformAdapter::dtor,
            delete: |p0| unsafe {
                CppgcPlatformAdapter::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetPageAllocator: CppgcPlatformAdapter::GetPageAllocator,
            MonotonicallyIncreasingTime: CppgcPlatformAdapter::MonotonicallyIncreasingTime,
            GetForegroundTaskRunner: |p0| unsafe {
                crate::include::cppgc::platform::Platform::GetForegroundTaskRunner(
                    p0 as *mut crate::include::cppgc::platform::Platform,
                )
            },
            GetForegroundTaskRunner_2: CppgcPlatformAdapter::GetForegroundTaskRunner,
            PostJob: |p0, p1, p2| unsafe { CppgcPlatformAdapter::PostJob(p0, p1, rt::same_bytes(p2)) },
            GetTracingController: CppgcPlatformAdapter::GetTracingController,
        },
    },));

impl CppgcPlatformAdapter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        crate::include::cppgc::platform::Platform::dtor(this as *mut crate::include::cppgc::platform::Platform);
    }

    #[inline]
    pub unsafe fn new(platform: *mut Platform) -> Self {
        let mut this = Self {
            base: crate::include::cppgc::platform::Platform::new(),
            platform_: platform,
            page_allocator_: if !((**(platform as *const *const Platform_vtable)).GetPageAllocator)(platform).is_null()
            {
                ((**(platform as *const *const Platform_vtable)).GetPageAllocator)(platform)
            } else {
                GetGlobalPageAllocator()
            },
            isolate_: std::ptr::null_mut::<Isolate>(),
            is_in_detached_mode_: false,
        };
        this.base.vptr = &raw const CppgcPlatformAdapter_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetPageAllocator(this: *mut Self) -> *mut PageAllocator { (*this).page_allocator_ }

    #[inline]
    pub unsafe fn MonotonicallyIncreasingTime(this: *mut Self) -> f64 {
        ((**((*this).platform_ as *const *const Platform_vtable)).MonotonicallyIncreasingTime)((*this).platform_)
    }

    #[inline]
    pub unsafe fn GetForegroundTaskRunner(this: *mut Self, priority: TaskPriority) -> shared_ptr<TaskRunner> {
        // If no Isolate has been set, there's no task runner to leverage for
        // foreground tasks. In detached mode the original platform handles the
        // task runner retrieval.
        if (*this).isolate_.is_null() && !(*this).is_in_detached_mode_ {
            return <shared_ptr<TaskRunner>>::__Cr_new_mutrtcvoid_870db(std::ptr::null_mut::<rt::c_void>());
        }
        ((**((*this).platform_ as *const *const Platform_vtable)).GetForegroundTaskRunner)(
            (*this).platform_,
            (*this).isolate_,
            priority,
        )
    }

    #[inline]
    pub unsafe fn PostJob(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: __Cr_unique_ptr_JobTask_1a2db,
    ) -> unique_ptr_JobHandle {
        let _job_task = rt::guard(&raw mut job_task);
        Platform::PostJob(
            (*this).platform_,
            priority,
            __Cr_unique_ptr_JobTask_1a2db::new(&raw mut job_task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8dfcd.p() }),
        )
    }

    #[inline]
    pub unsafe fn GetTracingController(this: *mut Self) -> *mut TracingController {
        ((**((*this).platform_ as *const *const Platform_vtable)).GetTracingController)((*this).platform_)
    }

    #[inline]
    pub unsafe fn SetIsolate(this: *mut Self, isolate: *mut Isolate) { (*this).isolate_ = isolate; }

    #[inline]
    pub unsafe fn EnableDetachedModeForTesting(this: *mut Self) { (*this).is_in_detached_mode_ = true; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapConcurrentMarker {
    pub base: ConcurrentMarkerBase,
    pub v8_heap_: *mut Heap,
    pub collection_type_: CollectionType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapConcurrentMarker_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapConcurrentMarker),
    pub delete: unsafe fn(*mut UnifiedHeapConcurrentMarker),
    pub CreateConcurrentMarkingVisitor:
        unsafe fn(*const UnifiedHeapConcurrentMarker, *mut ConcurrentMarkingState) -> unique_ptr_Visitor,
}

pub static UnifiedHeapConcurrentMarker_VTABLE: rt::Const<(rt::VTable<UnifiedHeapConcurrentMarker_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnifiedHeapConcurrentMarker_vtable {
            destroy: UnifiedHeapConcurrentMarker::dtor,
            delete: |p0| unsafe {
                UnifiedHeapConcurrentMarker::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateConcurrentMarkingVisitor: UnifiedHeapConcurrentMarker::CreateConcurrentMarkingVisitor,
        },
    },));

impl UnifiedHeapConcurrentMarker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConcurrentMarkerBase::dtor(this as *mut ConcurrentMarkerBase); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut HeapBase,
        v8_heap: *mut Heap,
        marking_worklists: *mut MarkingWorklists,
        incremental_marking_schedule: *mut IncrementalMarkingSchedule,
        platform: *mut crate::include::cppgc::platform::Platform,
        unified_heap_marking_state: *mut UnifiedHeapMarkingState,
        collection_type: CollectionType,
    ) {
        ConcurrentMarkerBase::ctor(
            this as *mut ConcurrentMarkerBase,
            heap,
            marking_worklists,
            incremental_marking_schedule,
            platform,
        );
        (*this).base.vptr = &raw const UnifiedHeapConcurrentMarker_VTABLE.0.0.slots as *const rt::Table;
        (*this).v8_heap_ = v8_heap;
        (*this).collection_type_ = collection_type;
    }

    pub unsafe fn CreateConcurrentMarkingVisitor(
        this: *const Self,
        marking_state: *mut ConcurrentMarkingState,
    ) -> unique_ptr_Visitor {
        unique_ptr_Visitor::__Cr_new_T_192_5224d::<ConcurrentUnifiedHeapMarkingVisitor>(
            &mut rt::scoped(make_unique_6348(
                ConcurrentMarkerBase::heap(this as *const ConcurrentMarkerBase),
                (*this).v8_heap_,
                marking_state,
                (*this).collection_type_,
            ))
            .0,
        )
    }
}

pub unsafe fn FatalOutOfMemoryHandlerImpl_plain(p0: *const basic_string<i8>, p1: usize, p2: *mut HeapBase) {
    FatalOutOfMemoryHandlerImpl(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn FatalOutOfMemoryHandlerImpl(reason: *const basic_string<i8>, p2: SourceLocation, heap: *mut HeapBase) {
    let cpp_heap = heap as *mut CppHeap;
    let isolate = CppHeap::isolate(cpp_heap);
    if (*v8_flags.p()).heap_snapshot_on_oom.to_bool()
        && !crate::src::execution::isolate::Isolate::has_active_deserializer(isolate)
    {
        rt::local!(names_scope, ClassNameAsHeapObjectNameScope);
        ClassNameAsHeapObjectNameScope::ctor(names_scope, CppHeap::AsBase(cpp_heap));
        let _names_scope = rt::guard(names_scope);
        HeapProfiler::WriteSnapshotToDiskAfterGC(
            Heap::heap_profiler(crate::src::execution::isolate::Isolate::heap(isolate)),
            HeapProfiler::GetDefaultHeapSnapshotOptionsForTestingUsage(),
        );
    }
    V8::FatalProcessOutOfMemory(isolate, <basic_string<i8>>::__Cr_c_str_const_e0295(reason), V8_kNoOOMDetails.p())
}

pub unsafe fn GlobalFatalOutOfMemoryHandlerImpl_plain(p0: *const basic_string<i8>, p1: usize, p2: *mut HeapBase) {
    GlobalFatalOutOfMemoryHandlerImpl(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn GlobalFatalOutOfMemoryHandlerImpl(
    reason: *const basic_string<i8>,
    p2: SourceLocation,
    heap: *mut HeapBase,
) {
    V8::FatalProcessOutOfMemory(
        std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        <basic_string<i8>>::__Cr_c_str_const_e0295(reason),
        V8_kNoOOMDetails.p(),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapConservativeMarkingVisitor {
    pub base: ConservativeMarkingVisitor,
    pub marking_visitor_: unique_ptr_7166,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapConservativeMarkingVisitor_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapConservativeMarkingVisitor),
    pub delete: unsafe fn(*mut UnifiedHeapConservativeMarkingVisitor),
    pub TraceConservativelyIfNeeded: unsafe fn(*mut UnifiedHeapConservativeMarkingVisitor, *const rt::c_void),
    pub VisitFullyConstructedConservatively:
        unsafe fn(*mut UnifiedHeapConservativeMarkingVisitor, *mut HeapObjectHeader),
    pub VisitInConstructionConservatively: unsafe fn(
        *mut UnifiedHeapConservativeMarkingVisitor,
        *mut HeapObjectHeader,
        Option<unsafe fn(*mut ConservativeTracingVisitor, *const HeapObjectHeader)>,
    ),
    pub VisitPointer: unsafe fn(*mut UnifiedHeapConservativeMarkingVisitor, *const rt::c_void),
}

pub static UnifiedHeapConservativeMarkingVisitor_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapConservativeMarkingVisitor_vtable>,
    rt::VTable<StackVisitor_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnifiedHeapConservativeMarkingVisitor_vtable {
            destroy: UnifiedHeapConservativeMarkingVisitor::dtor,
            delete: |p0| unsafe {
                UnifiedHeapConservativeMarkingVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TraceConservativelyIfNeeded: UnifiedHeapConservativeMarkingVisitor::TraceConservativelyIfNeeded,
            VisitFullyConstructedConservatively: |p0, p1| unsafe {
                ConservativeMarkingVisitor::VisitFullyConstructedConservatively(
                    p0 as *mut ConservativeMarkingVisitor,
                    p1,
                )
            },
            VisitInConstructionConservatively: |p0, p1, p2| unsafe {
                ConservativeMarkingVisitor::VisitInConstructionConservatively(
                    p0 as *mut ConservativeMarkingVisitor,
                    p1,
                    p2,
                )
            },
            VisitPointer: |p0, p1| unsafe {
                ConservativeMarkingVisitor::VisitPointer(p0 as *mut ConservativeMarkingVisitor, p1)
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(UnifiedHeapConservativeMarkingVisitor, base.base_StackVisitor) as isize),
        type_info: std::ptr::null(),
        slots: StackVisitor_vtable {
            destroy: |p0| unsafe {
                UnifiedHeapConservativeMarkingVisitor::dtor(
                    (p0 as *mut u8).sub(offset_of!(UnifiedHeapConservativeMarkingVisitor, base.base_StackVisitor))
                        as *mut UnifiedHeapConservativeMarkingVisitor,
                )
            },
            delete: |p0| unsafe {
                UnifiedHeapConservativeMarkingVisitor::dtor(
                    (p0 as *mut u8).sub(offset_of!(UnifiedHeapConservativeMarkingVisitor, base.base_StackVisitor))
                        as *mut UnifiedHeapConservativeMarkingVisitor,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(UnifiedHeapConservativeMarkingVisitor, base.base_StackVisitor))
                        as *mut rt::c_void,
                );
            },
            VisitPointer: |p0, p1| unsafe {
                ConservativeMarkingVisitor::VisitPointer(
                    (p0 as *mut u8).sub(offset_of!(ConservativeMarkingVisitor, base_StackVisitor))
                        as *mut ConservativeMarkingVisitor,
                    p1,
                )
            },
        },
    },
));

impl UnifiedHeapConservativeMarkingVisitor {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut HeapBase,
        mutator_marking_state: *mut MutatorMarkingState,
        visitor: *mut Visitor,
    ) {
        ConservativeMarkingVisitor::ctor(this as *mut ConservativeMarkingVisitor, heap, mutator_marking_state, visitor);
        (*this).base.base_ConservativeTracingVisitor.vptr =
            &raw const UnifiedHeapConservativeMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_StackVisitor.vptr =
            &raw const UnifiedHeapConservativeMarkingVisitor_VTABLE.0.1.slots as *const rt::Table;
        (*this).marking_visitor_ = unique_ptr_7166::new_157();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_7166::__Cr_dtor_f9610(&raw mut (*this).marking_visitor_);
        ConservativeMarkingVisitor::dtor(this as *mut ConservativeMarkingVisitor);
    }

    #[inline]
    pub unsafe fn SetConservativeTracedHandlesMarkingVisitor(
        this: *mut Self,
        mut global_handle_marking_visitor: unique_ptr_7166,
    ) {
        let _global_handle_marking_visitor = rt::guard(&raw mut global_handle_marking_visitor);
        unique_ptr_7166::op_assign_unique_ptr_7166_ref(
            &raw mut (*this).marking_visitor_,
            &raw mut global_handle_marking_visitor,
        );
    }

    #[inline]
    pub unsafe fn TraceConservativelyIfNeeded(this: *mut Self, address: *const rt::c_void) {
        ConservativeTracingVisitor::TraceConservativelyIfNeeded(this as *mut ConservativeTracingVisitor, address);
        if (*this).marking_visitor_.to_bool() {
            ConservativeTracedHandlesMarkingVisitor::VisitPointer((*this).marking_visitor_.op_arrow(), address);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapMarker {
    pub base: MarkerBase,
    pub mutator_unified_heap_marking_state_: UnifiedHeapMarkingState,
    pub marking_visitor_: MutatorUnifiedHeapMarkingVisitor,
    pub conservative_marking_visitor_: UnifiedHeapConservativeMarkingVisitor,
    pub schedule_: shared_ptr<IncrementalMarkingSchedule>,
    pub concurrent_marker_: UnifiedHeapConcurrentMarker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapMarker_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapMarker),
    pub delete: unsafe fn(*mut UnifiedHeapMarker),
    pub visitor: unsafe fn(*mut UnifiedHeapMarker) -> *mut Visitor,
    pub conservative_visitor: unsafe fn(*mut UnifiedHeapMarker) -> *mut UnifiedHeapConservativeMarkingVisitor,
    pub stack_visitor: unsafe fn(*mut UnifiedHeapMarker) -> *mut StackVisitor,
    pub concurrent_marker: unsafe fn(*mut UnifiedHeapMarker) -> *mut ConcurrentMarkerBase,
    pub schedule: unsafe fn(*mut UnifiedHeapMarker) -> *mut IncrementalMarkingSchedule,
    pub ScheduleIncrementalMarkingTask: unsafe fn(*mut UnifiedHeapMarker),
    pub AdvanceMarkingOnAllocationImpl: unsafe fn(*mut UnifiedHeapMarker),
}

pub static UnifiedHeapMarker_VTABLE: rt::Const<(rt::VTable<UnifiedHeapMarker_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnifiedHeapMarker_vtable {
            destroy: UnifiedHeapMarker::dtor,
            delete: |p0| unsafe {
                UnifiedHeapMarker::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visitor: UnifiedHeapMarker::visitor,
            conservative_visitor: UnifiedHeapMarker::conservative_visitor,
            stack_visitor: UnifiedHeapMarker::stack_visitor,
            concurrent_marker: UnifiedHeapMarker::concurrent_marker,
            schedule: UnifiedHeapMarker::schedule,
            ScheduleIncrementalMarkingTask: UnifiedHeapMarker::ScheduleIncrementalMarkingTask,
            AdvanceMarkingOnAllocationImpl: UnifiedHeapMarker::AdvanceMarkingOnAllocationImpl,
        },
    },));

impl UnifiedHeapMarker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        UnifiedHeapConcurrentMarker::dtor(&raw mut (*this).concurrent_marker_);
        <shared_ptr<IncrementalMarkingSchedule>>::dtor(&raw mut (*this).schedule_);
        UnifiedHeapConservativeMarkingVisitor::dtor(&raw mut (*this).conservative_marking_visitor_);
        MutatorUnifiedHeapMarkingVisitor::dtor(&raw mut (*this).marking_visitor_);
        MarkerBase::dtor(this as *mut MarkerBase);
    }

    #[inline]
    pub unsafe fn GetMarkingWorklists(this: *mut Self) -> *mut MarkingWorklists {
        &raw mut (*this).base.marking_worklists_
    }

    #[inline]
    pub unsafe fn GetMutatorMarkingState(this: *mut Self) -> *mut MutatorMarkingState {
        (*this).marking_visitor_.base.marking_state_ as *mut MutatorMarkingState
    }

    #[inline]
    pub unsafe fn GetMutatorUnifiedHeapMarkingState(this: *mut Self) -> *mut UnifiedHeapMarkingState {
        &raw mut (*this).mutator_unified_heap_marking_state_
    }

    #[inline]
    pub unsafe fn conservative_visitor(this: *mut Self) -> *mut UnifiedHeapConservativeMarkingVisitor {
        &raw mut (*this).conservative_marking_visitor_
    }

    #[inline]
    pub unsafe fn ScheduleIncrementalMarkingTask(this: *mut Self) {
        if (*v8_flags.p()).incremental_marking_unified_schedule.to_bool() {
            // Not using stand-alone task from CppHeap.
            return;
        }
        MarkerBase::ScheduleIncrementalMarkingTask(this as *mut MarkerBase);
    }

    #[inline]
    pub unsafe fn AdvanceMarkingOnAllocationImpl(this: *mut Self) {
        if (*v8_flags.p()).incremental_marking_unified_schedule.to_bool() {
            IncrementalMarking::AdvanceOnAllocation(Heap::incremental_marking(UnifiedHeapMarkingState::heap(
                &raw const (*this).mutator_unified_heap_marking_state_,
            )));
            return;
        }
        MarkerBase::AdvanceMarkingOnAllocationImpl(this as *mut MarkerBase);
    }

    #[inline]
    pub unsafe fn AdvanceMarkingOnStep(
        this: *mut Self,
        max_duration: TimeDelta,
        mut marked_bytes_limit: __Cr_optional_15d95<usize>,
        stack_state: EmbedderStackState,
    ) -> bool {
        // This is similar to MarkerBase::IncrementalMarkingStep() with the
        // difference that we accept a duration instead of using the default
        // duration and that the bytes limit is
        if stack_state == embedder_stack_state::kNoHeapPointers {
            MutatorMarkingState::FlushNotFullyConstructedObjects(&raw mut (*this).base.mutator_marking_state_);
        }
        if !marked_bytes_limit.base.base.base.base.base.__Cr_has_value_const_bef97() {
            __Cr_optional_15d95::<usize>::__Cr_emplace_T_467_7cb11(
                &raw mut marked_bytes_limit,
                &mut IncrementalMarkingSchedule::GetNextIncrementalStepDuration(
                    Self::schedule(this),
                    StatsCollector::allocated_object_size(HeapBase::stats_collector(MarkerBase::heap(
                        this as *mut MarkerBase,
                    ))),
                ),
            );
        }
        MarkerBase::AdvanceMarkingWithLimits(
            this as *mut MarkerBase,
            max_duration,
            *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut marked_bytes_limit),
        )
    }

    #[inline]
    pub unsafe fn visitor(this: *mut Self) -> *mut Visitor { &raw mut (*this).marking_visitor_.base.base.base }

    #[inline]
    pub unsafe fn stack_visitor(this: *mut Self) -> *mut StackVisitor {
        &raw mut (*this).conservative_marking_visitor_.base.base_StackVisitor
    }

    #[inline]
    pub unsafe fn concurrent_marker(this: *mut Self) -> *mut ConcurrentMarkerBase {
        &raw mut (*this).concurrent_marker_.base
    }

    #[inline]
    pub unsafe fn schedule(this: *mut Self) -> *mut IncrementalMarkingSchedule { (*this).schedule_.get() }

    pub unsafe fn ctor(
        this: *mut Self,
        v8_heap: *mut Heap,
        heap: *mut HeapBase,
        mut incremental_schedule: shared_ptr<IncrementalMarkingSchedule>,
        platform: *mut crate::include::cppgc::platform::Platform,
        config: MarkingConfig,
    ) {
        let _incremental_schedule = rt::guard(&raw mut incremental_schedule);
        MarkerBase::ctor(this as *mut MarkerBase, heap, platform, config);
        (*this).base.vptr = &raw const UnifiedHeapMarker_VTABLE.0.0.slots as *const rt::Table;
        UnifiedHeapMarkingState::ctor(
            &raw mut (*this).mutator_unified_heap_marking_state_,
            v8_heap,
            std::ptr::null_mut::<MarkingWorklists_Local>(),
            config.collection_type,
        );
        MutatorUnifiedHeapMarkingVisitor::ctor(
            &raw mut (*this).marking_visitor_,
            heap,
            &raw mut (*this).base.mutator_marking_state_,
            &raw mut (*this).mutator_unified_heap_marking_state_,
        );
        UnifiedHeapConservativeMarkingVisitor::ctor(
            &raw mut (*this).conservative_marking_visitor_,
            heap,
            &raw mut (*this).base.mutator_marking_state_,
            &raw mut (*this).marking_visitor_.base.base.base,
        );
        (*this).schedule_ = <shared_ptr<IncrementalMarkingSchedule>>::__Cr_new_T_8c1f9(&raw mut incremental_schedule);
        UnifiedHeapConcurrentMarker::ctor(
            &raw mut (*this).concurrent_marker_,
            (*this).base.heap_,
            v8_heap,
            &raw mut (*this).base.marking_worklists_,
            Self::schedule(this),
            (*this).base.platform_,
            &raw mut (*this).mutator_unified_heap_marking_state_,
            config.collection_type,
        );
    }
}

impl CppHeap_MetricRecorderAdapter {
    pub unsafe fn AddMainThreadEvent(this: *mut Self, cppgc_event: *const MetricRecorder_GCCycle) {
        let tracer = Heap::tracer(crate::src::execution::isolate::Isolate::heap(Self::GetIsolate(this)));
        if (*cppgc_event).type_ == metric_recorder_gc_cycle_type::kMinor {
            __Cr_optional_15d95::<MetricRecorder_GCCycle>::op_assign_GCCycle_ref_0(
                &raw mut (*this).last_young_gc_event_,
                cppgc_event,
            );
            GCTracer::NotifyYoungCppGCCompleted(tracer);
        } else {
            __Cr_optional_15d95::<MetricRecorder_GCCycle>::op_assign_GCCycle_ref_0(
                &raw mut (*this).last_full_gc_event_,
                cppgc_event,
            );
            GCTracer::NotifyFullCppGCCompleted(tracer);
        }
    }

    pub unsafe fn AddMainThreadEvent_MainThreadIncrementalMark_ref(
        this: *mut Self,
        cppgc_event: *const MetricRecorder_MainThreadIncrementalMark,
    ) {
        // Incremental marking steps might be nested in V8 marking steps. In such
        // cases, stash the relevant values and delegate to V8 to report them. For
        // non-nested steps, report to the Recorder directly.
        if (*(*this).cpp_heap_).is_in_v8_marking_step_ {
            __Cr_optional_15d95::<MetricRecorder_MainThreadIncrementalMark>::__Cr_op_assign_T_444_1bbeb(
                &raw mut (*this).last_incremental_mark_event_,
                *cppgc_event,
            );
            return;
        }
        // This is a standalone incremental marking step.
        let recorder = crate::src::execution::isolate::Isolate::metrics_recorder(Self::GetIsolate(this));
        if !Recorder::HasEmbedderRecorder((*recorder).op_arrow()) {
            return;
        }
        vector_06e0::__Cr_emplace_back_1091_88b51(&raw mut (*this).incremental_mark_batched_events_.events);
        (*vector_06e0::back(&raw mut (*this).incremental_mark_batched_events_.events)).cpp_wall_clock_duration_in_us =
            (*cppgc_event).duration_us;
        if vector_06e0::size(&raw const (*this).incremental_mark_batched_events_.events)
            == Self::kMaxBatchedEvents as usize
        {
            Recorder::AddMainThreadEvent_4cdc(
                (*recorder).op_arrow(),
                &raw const (*this).incremental_mark_batched_events_,
                Self::GetContextId(this),
            );
            GarbageCollectionBatchedEvents::<GarbageCollectionFullMainThreadIncrementalMark>::op_assign(
                &raw mut (*this).incremental_mark_batched_events_,
                &mut rt::scoped(GarbageCollectionBatchedEvents::<GarbageCollectionFullMainThreadIncrementalMark> {
                    events: vector_06e0::new(),
                })
                .0,
            );
        }
    }

    pub unsafe fn AddMainThreadEvent_MainThreadIncrementalSweep_ref(
        this: *mut Self,
        cppgc_event: *const MetricRecorder_MainThreadIncrementalSweep,
    ) {
        // Incremental sweeping steps are never nested inside V8 sweeping steps, so
        // report to the Recorder directly.
        let recorder = crate::src::execution::isolate::Isolate::metrics_recorder(Self::GetIsolate(this));
        if !Recorder::HasEmbedderRecorder((*recorder).op_arrow()) {
            return;
        }
        vector_2f5f::__Cr_emplace_back_1091_7d6bd(&raw mut (*this).incremental_sweep_batched_events_.events);
        (*vector_2f5f::back(&raw mut (*this).incremental_sweep_batched_events_.events)).cpp_wall_clock_duration_in_us =
            (*cppgc_event).duration_us;
        if vector_2f5f::size(&raw const (*this).incremental_sweep_batched_events_.events)
            == Self::kMaxBatchedEvents as usize
        {
            Recorder::AddMainThreadEvent_fa42(
                (*recorder).op_arrow(),
                &raw const (*this).incremental_sweep_batched_events_,
                Self::GetContextId(this),
            );
            GarbageCollectionBatchedEvents::<GarbageCollectionFullMainThreadIncrementalSweep>::op_assign(
                &raw mut (*this).incremental_sweep_batched_events_,
                &mut rt::scoped(GarbageCollectionBatchedEvents::<GarbageCollectionFullMainThreadIncrementalSweep> {
                    events: vector_2f5f::new(),
                })
                .0,
            );
        }
    }

    pub unsafe fn FlushBatchedIncrementalEvents(this: *mut Self) {
        let recorder = crate::src::execution::isolate::Isolate::metrics_recorder(Self::GetIsolate(this));
        if !vector_06e0::empty(&raw const (*this).incremental_mark_batched_events_.events) {
            Recorder::AddMainThreadEvent_4cdc(
                (*recorder).op_arrow(),
                &raw const (*this).incremental_mark_batched_events_,
                Self::GetContextId(this),
            );
            GarbageCollectionBatchedEvents::<GarbageCollectionFullMainThreadIncrementalMark>::op_assign(
                &raw mut (*this).incremental_mark_batched_events_,
                &mut rt::scoped(GarbageCollectionBatchedEvents::<GarbageCollectionFullMainThreadIncrementalMark> {
                    events: vector_06e0::new(),
                })
                .0,
            );
        }
        if !vector_2f5f::empty(&raw const (*this).incremental_sweep_batched_events_.events) {
            Recorder::AddMainThreadEvent_fa42(
                (*recorder).op_arrow(),
                &raw const (*this).incremental_sweep_batched_events_,
                Self::GetContextId(this),
            );
            GarbageCollectionBatchedEvents::<GarbageCollectionFullMainThreadIncrementalSweep>::op_assign(
                &raw mut (*this).incremental_sweep_batched_events_,
                &mut rt::scoped(GarbageCollectionBatchedEvents::<GarbageCollectionFullMainThreadIncrementalSweep> {
                    events: vector_2f5f::new(),
                })
                .0,
            );
        }
    }

    /// The following methods are only used for reporting nested cpp events
    /// through V8. Standalone events are reported directly.
    pub unsafe fn FullGCMetricsReportPending(this: *const Self) -> bool {
        __optional_storage_base_GCCycle::__Cr_has_value_const_8f61d(
            &raw const (*this).last_full_gc_event_.base.base.base.base.base,
        )
    }

    pub unsafe fn YoungGCMetricsReportPending(this: *const Self) -> bool {
        __optional_storage_base_GCCycle::__Cr_has_value_const_8f61d(
            &raw const (*this).last_young_gc_event_.base.base.base.base.base,
        )
    }

    pub unsafe fn ExtractLastFullGcEvent(this: *mut Self) -> __Cr_optional_15d95<MetricRecorder_GCCycle> {
        let res = (*this).last_full_gc_event_;
        __Cr___optional_destruct_base_48189::<MetricRecorder_GCCycle>::reset(
            &raw mut (*this).last_full_gc_event_.base.base.base.base.base.base,
        );
        res
    }

    pub unsafe fn ExtractLastYoungGcEvent(this: *mut Self) -> __Cr_optional_15d95<MetricRecorder_GCCycle> {
        let res = (*this).last_young_gc_event_;
        __Cr___optional_destruct_base_48189::<MetricRecorder_GCCycle>::reset(
            &raw mut (*this).last_young_gc_event_.base.base.base.base.base.base,
        );
        res
    }

    pub unsafe fn ExtractLastIncrementalMarkEvent(
        this: *mut Self,
    ) -> __Cr_optional_15d95<MetricRecorder_MainThreadIncrementalMark> {
        let res = (*this).last_incremental_mark_event_;
        __Cr___optional_destruct_base_48189::<MetricRecorder_MainThreadIncrementalMark>::reset(
            &raw mut (*this).last_incremental_mark_event_.base.base.base.base.base.base,
        );
        res
    }

    pub unsafe fn ClearCachedEvents(this: *mut Self) {
        vector_06e0::__Cr_clear_b473f(&raw mut (*this).incremental_mark_batched_events_.events);
        vector_2f5f::__Cr_clear_b473f(&raw mut (*this).incremental_sweep_batched_events_.events);
        __Cr___optional_destruct_base_48189::<MetricRecorder_MainThreadIncrementalMark>::reset(
            &raw mut (*this).last_incremental_mark_event_.base.base.base.base.base.base,
        );
        __Cr___optional_destruct_base_48189::<MetricRecorder_GCCycle>::reset(
            &raw mut (*this).last_full_gc_event_.base.base.base.base.base.base,
        );
    }

    pub unsafe fn ClearCachedYoungEvents(this: *mut Self) {
        __Cr___optional_destruct_base_48189::<MetricRecorder_GCCycle>::reset(
            &raw mut (*this).last_young_gc_event_.base.base.base.base.base.base,
        );
    }

    pub unsafe fn GetIsolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        CppHeap::isolate((*this).cpp_heap_)
    }

    pub unsafe fn GetContextId(this: *const Self) -> Recorder_ContextId {
        if crate::src::execution::isolate::Isolate::context(Self::GetIsolate(this)).base.is_null() {
            return Recorder_ContextId::Empty();
        }
        let _scope = rt::scoped(HandleScope::new(Self::GetIsolate(this)));
        crate::src::execution::isolate::Isolate::GetOrRegisterRecorderContextId(
            Self::GetIsolate(this),
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(
                crate::src::execution::isolate::Isolate::native_context(Self::GetIsolate(this)),
            ),
        )
    }
}

impl CppHeap {
    pub unsafe fn InitializeOncePerProcess() {
        FatalOutOfMemoryHandler::SetCustomHandler(GetGlobalOOMHandler(), Some(GlobalFatalOutOfMemoryHandlerImpl_plain));
    }

    pub unsafe fn ctor(
        this: *mut Self,
        platform: *mut Platform,
        custom_spaces: *const vector_unique_ptr_CustomSpaceBase,
        marking_support: Heap_MarkingType,
        sweeping_support: Heap_SweepingType,
        stack_start_marker: __Cr_optional_15d95<StackStartMarker>,
        allocation_sampler: *mut AllocationSampler,
    ) {
        (*this).base_HeapBase.base_MoveListener.vptr = &raw const CppHeap_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_CppHeap.vptr = &raw const CppHeap_VTABLE.0.1.slots as *const rt::Table;
        (*this).base_AllocationObserver.vptr = &raw const CppHeap_VTABLE.0.2.slots as *const rt::Table;
        (*this).base_GarbageCollector.vptr = &raw const CppHeap_VTABLE.0.3.slots as *const rt::Table;
        HeapBase::ctor(
            this as *mut HeapBase,
            <shared_ptr<crate::include::cppgc::platform::Platform>>::__Cr_new_T_418_2498b::<CppgcPlatformAdapter>(
                &mut rt::scoped(make_shared_804c(platform)).0,
            ),
            custom_spaces,
            heap_stack_support::kSupportsConservativeStackScan,
            marking_support,
            sweeping_support,
            &raw mut (*this).base_GarbageCollector,
            stack_start_marker,
            allocation_sampler,
        );
        (*this).base_CppHeap = crate::include::v8_cppgc::CppHeap::new();
        (*this).base_AllocationObserver = StatsCollector_AllocationObserver::new();
        (*this).base_GarbageCollector = GarbageCollector::new();
        (*this).base_HeapBase.base_MoveListener.vptr = &raw const CppHeap_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_CppHeap.vptr = &raw const CppHeap_VTABLE.0.1.slots as *const rt::Table;
        (*this).base_AllocationObserver.vptr = &raw const CppHeap_VTABLE.0.2.slots as *const rt::Table;
        (*this).base_GarbageCollector.vptr = &raw const CppHeap_VTABLE.0.3.slots as *const rt::Table;
        (*this).isolate_ = std::ptr::null_mut::<crate::src::execution::isolate::Isolate>();
        (*this).heap_ = std::ptr::null_mut::<Heap>();
        (*this).isolate_alive_token_ = <shared_ptr<bool>>::__Cr_new_2f63b();
        (*this).marking_done_ = true;
        (*this).collection_type_ = __Cr_optional_15d95::<u8>::__Cr_new_7944d();
        (*this).current_gc_flags_ = <Flags<u8>>::base_new_c7c33();
        (*this).minor_gc_heap_growing_ =
            make_unique_MinorGCHeapGrowing_0(HeapBase::stats_collector(this as *mut HeapBase));
        (*this).cross_heap_remembered_set_ = CrossHeapRememberedSet::new(this as *mut HeapBase);
        (*this).sweeping_on_mutator_thread_observer_ = unique_ptr_SweepingOnMutatorThreadObserver::new_157();
        (*this).buffered_allocated_bytes_ = 0;
        (*this).in_detached_testing_mode_ = false;
        (*this).force_incremental_marking_for_testing_ = false;
        (*this).force_incremental_sweeping_for_testing_ = false;
        (*this).is_in_v8_marking_step_ = false;
        (*this).used_size_ = atomic_usize::__Cr_new_T_c444d(0);
        (*this).allocated_size_ = 0;
        (*this).allocated_size_limit_for_check_ = 0;
        (*this).detached_override_stack_state_ = __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        (*this).override_stack_state_scope_ = unique_ptr_EmbedderStackStateScope::new_157();
        (*this).allocation_timeout_rng_ = __Cr_optional_15d95::<RandomNumberGenerator>::__Cr_new_0c043();
        (*this).is_detached_ = true;
        // Enter no GC scope. `AttachIsolate()` removes this and allows triggering
        // garbage collections.
        (*this).base_HeapBase.no_gc_scope_ = (*this).base_HeapBase.no_gc_scope_.wrapping_add(1);
        StatsCollector::RegisterObserver(
            HeapBase::stats_collector(this as *mut HeapBase),
            &raw mut (*this).base_AllocationObserver,
        );
        ObjectAllocator::UpdateAllocationTimeout(HeapBase::object_allocator(this as *mut HeapBase));
    }

    pub unsafe fn dtor(this: *mut Self) {
        // Must not be attached to a heap when invoking termination GCs.
        rt::check!((*this).isolate_.is_null(), V8_Fatal, c"!isolate_");
        // Gracefully terminate the C++ heap invoking destructors.
        HeapBase::Terminate(this as *mut HeapBase);
        unique_ptr_EmbedderStackStateScope::__Cr_dtor_2361f(&raw mut (*this).override_stack_state_scope_);
        unique_ptr_SweepingOnMutatorThreadObserver::__Cr_dtor_1bf4b(
            &raw mut (*this).sweeping_on_mutator_thread_observer_,
        );
        CrossHeapRememberedSet::dtor(&raw mut (*this).cross_heap_remembered_set_);
        unique_ptr_MinorGCHeapGrowing::__Cr_dtor_283da(&raw mut (*this).minor_gc_heap_growing_);
        <shared_ptr<bool>>::dtor(&raw mut (*this).isolate_alive_token_);
        crate::include::v8_cppgc::CppHeap::dtor(&raw mut (*this).base_CppHeap);
        HeapBase::dtor(this as *mut HeapBase);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepingOnMutatorThreadForGlobalHandlesScope {
    pub isolate_: *mut crate::src::execution::isolate::Isolate,
    /// Mutator-thread sweeping runs CppHeap pre-finalizers and C++ destructors
    /// (both during the atomic pause and outside it via incremental sweep tasks or
    /// lazy sweeping on Oilpan allocation). Disallow JS execution and JSObject
    /// modification during these embedder finalizers.
    pub no_js_: DisallowJavascriptExecution,
    pub no_js_object_modification_: DisallowJSObjectModification,
}

impl SweepingOnMutatorThreadForGlobalHandlesScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut crate::src::execution::isolate::Isolate) {
        (*this).isolate_ = isolate;
        DisallowJavascriptExecution::ctor_Isolate_ptr(&raw mut (*this).no_js_, isolate);
        DisallowJSObjectModification::ctor_Isolate_ptr(&raw mut (*this).no_js_object_modification_, isolate);
        TracedHandles::SetIsSweepingOnMutatorThread(
            crate::src::execution::isolate::Isolate::traced_handles((*this).isolate_),
            true,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TracedHandles::SetIsSweepingOnMutatorThread(
            crate::src::execution::isolate::Isolate::traced_handles((*this).isolate_),
            false,
        );
        DisallowJSObjectModification::dtor(&raw mut (*this).no_js_object_modification_);
        DisallowJavascriptExecution::dtor(&raw mut (*this).no_js_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakProcessingForGlobalHandlesScope {
    pub traced_handles_: *mut TracedHandles,
}

impl WeakProcessingForGlobalHandlesScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, traced_handles: *mut TracedHandles) {
        (*this).traced_handles_ = traced_handles;
        TracedHandles::SetIsProcessingWeakness((*this).traced_handles_, true);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TracedHandles::SetIsProcessingWeakness((*this).traced_handles_, false); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepingOnMutatorThreadForGlobalHandlesObserver {
    pub base: Sweeper_SweepingOnMutatorThreadObserver,
    pub isolate_: *mut crate::src::execution::isolate::Isolate,
    pub scope_: __Cr_optional_695cf<SweepingOnMutatorThreadForGlobalHandlesScope, __optional_move_base_84da>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepingOnMutatorThreadForGlobalHandlesObserver_vtable {
    pub destroy: unsafe fn(*mut SweepingOnMutatorThreadForGlobalHandlesObserver),
    pub delete: unsafe fn(*mut SweepingOnMutatorThreadForGlobalHandlesObserver),
    pub Start: unsafe fn(*mut SweepingOnMutatorThreadForGlobalHandlesObserver),
    pub End: unsafe fn(*mut SweepingOnMutatorThreadForGlobalHandlesObserver),
}

pub static SweepingOnMutatorThreadForGlobalHandlesObserver_VTABLE: rt::Const<(
    rt::VTable<SweepingOnMutatorThreadForGlobalHandlesObserver_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweepingOnMutatorThreadForGlobalHandlesObserver_vtable {
        destroy: SweepingOnMutatorThreadForGlobalHandlesObserver::dtor,
        delete: |p0| unsafe {
            SweepingOnMutatorThreadForGlobalHandlesObserver::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Start: SweepingOnMutatorThreadForGlobalHandlesObserver::Start,
        End: SweepingOnMutatorThreadForGlobalHandlesObserver::End,
    },
},));

impl SweepingOnMutatorThreadForGlobalHandlesObserver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_695cf::<SweepingOnMutatorThreadForGlobalHandlesScope, __optional_move_base_84da>::__Cr_dtor_66d67(
            &raw mut (*this).scope_,
        );
        Sweeper_SweepingOnMutatorThreadObserver::dtor(this as *mut Sweeper_SweepingOnMutatorThreadObserver);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, cpp_heap: *mut CppHeap, isolate: *mut crate::src::execution::isolate::Isolate) {
        Sweeper_SweepingOnMutatorThreadObserver::ctor(
            this as *mut Sweeper_SweepingOnMutatorThreadObserver,
            HeapBase::sweeper(cpp_heap as *mut HeapBase),
        );
        (*this).base.vptr =
            &raw const SweepingOnMutatorThreadForGlobalHandlesObserver_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).scope_ = __Cr_optional_695cf::<SweepingOnMutatorThreadForGlobalHandlesScope, __optional_move_base_84da>::__Cr_new_5e35f();
    }

    #[inline]
    pub unsafe fn Start(this: *mut Self) {
        __Cr_optional_695cf::<SweepingOnMutatorThreadForGlobalHandlesScope, __optional_move_base_84da>::emplace_Isolate_ref_0(&raw mut (*this).scope_, (*this).isolate_);
    }

    #[inline]
    pub unsafe fn End(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<SweepingOnMutatorThreadForGlobalHandlesScope>::__Cr_reset_f323b(
            &raw mut (*this).scope_.base.base.base.base.base.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveListenerImpl {
    pub base_HeapProfilerNativeMoveListener: HeapProfilerNativeMoveListener,
    pub base_MoveListener: MoveListener,
    pub heap_: *mut CppHeap,
    pub active_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveListenerImpl_vtable {
    pub destroy: unsafe fn(*mut MoveListenerImpl),
    pub delete: unsafe fn(*mut MoveListenerImpl),
    pub StartListening: unsafe fn(*mut MoveListenerImpl),
    pub StopListening: unsafe fn(*mut MoveListenerImpl),
    pub OnMove: unsafe fn(*mut MoveListenerImpl, *mut u8, *mut u8, usize),
}

pub static MoveListenerImpl_VTABLE: rt::Const<(rt::VTable<MoveListenerImpl_vtable>, rt::VTable<MoveListener_vtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: MoveListenerImpl_vtable {
                destroy: MoveListenerImpl::dtor,
                delete: |p0| unsafe {
                    MoveListenerImpl::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                StartListening: MoveListenerImpl::StartListening,
                StopListening: MoveListenerImpl::StopListening,
                OnMove: MoveListenerImpl::OnMove,
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(MoveListenerImpl, base_MoveListener) as isize),
            type_info: std::ptr::null(),
            slots: MoveListener_vtable {
                OnMove: |p0, p1, p2, p3| unsafe {
                    MoveListenerImpl::OnMove(
                        (p0 as *mut u8).sub(offset_of!(MoveListenerImpl, base_MoveListener)) as *mut MoveListenerImpl,
                        p1,
                        p2,
                        p3,
                    )
                },
            },
        },
    ));

impl MoveListenerImpl {
    #[inline]
    pub unsafe fn new(profiler: *mut HeapProfiler, heap: *mut CppHeap) -> Self {
        let mut this = Self {
            base_HeapProfilerNativeMoveListener: HeapProfilerNativeMoveListener::new(profiler),
            base_MoveListener: MoveListener::new(),
            heap_: heap,
            active_: false,
        };
        this.base_HeapProfilerNativeMoveListener.vptr =
            &raw const MoveListenerImpl_VTABLE.0.0.slots as *const rt::Table;
        this.base_MoveListener.vptr = &raw const MoveListenerImpl_VTABLE.0.1.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).active_ {
            HeapBase::UnregisterMoveListener((*this).heap_ as *mut HeapBase, &raw mut (*this).base_MoveListener);
        }
        HeapProfilerNativeMoveListener::dtor(this as *mut HeapProfilerNativeMoveListener);
    }

    /// HeapProfilerNativeMoveListener implementation:
    #[inline]
    pub unsafe fn StartListening(this: *mut Self) {
        if (*this).active_ {
            return;
        }
        (*this).active_ = true;
        HeapBase::RegisterMoveListener((*this).heap_ as *mut HeapBase, &raw mut (*this).base_MoveListener);
    }

    #[inline]
    pub unsafe fn StopListening(this: *mut Self) {
        if !(*this).active_ {
            return;
        }
        (*this).active_ = false;
        HeapBase::UnregisterMoveListener((*this).heap_ as *mut HeapBase, &raw mut (*this).base_MoveListener);
    }

    /// cppgc::internal::MoveListener implementation:
    #[inline]
    pub unsafe fn OnMove(this: *mut Self, from: *mut u8, to: *mut u8, size_including_header: usize) {
        HeapProfilerNativeMoveListener::ObjectMoveEvent(
            this as *mut HeapProfilerNativeMoveListener,
            from as usize,
            to as usize,
            size_including_header as i32,
        );
    }
}

impl CppHeap {
    pub unsafe fn AttachIsolate(this: *mut Self, isolate: *mut crate::src::execution::isolate::Isolate) {
        // Since a new isolate is attached, we are also allowed to detach it again.
        (*this).is_detached_ = false;
        rt::check!(!(*this).in_detached_testing_mode_, V8_Fatal, c"!in_detached_testing_mode_");
        rt::check!((*this).isolate_.is_null(), V8_Fatal, c"(isolate_) == nullptr");
        (*this).isolate_ = isolate;
        (*this).heap_ = crate::src::execution::isolate::Isolate::heap(isolate);
        <shared_ptr<bool>>::__Cr_op_assign_T_9eac1(
            &raw mut (*this).isolate_alive_token_,
            &mut rt::scoped(make_shared_bool_bool_0(true)).0,
        );
        Stack::SetScanSimulatorCallback(
            (*this).base_HeapBase.stack_.op_arrow(),
            Some(crate::src::execution::isolate::Isolate::IterateRegistersAndStackOfSimulator),
        );
        CppgcPlatformAdapter::SetIsolate(
            HeapBase::platform(this as *mut HeapBase) as *mut CppgcPlatformAdapter,
            (*this).isolate_ as *mut Isolate,
        );
        let heap_profiler = Heap::heap_profiler(Self::heap(this));
        if !heap_profiler.is_null() {
            HeapProfiler::set_native_move_listener(
                heap_profiler,
                unique_ptr_HeapProfilerNativeMoveListener::__Cr_new_T_192_5224d::<MoveListenerImpl>(
                    &mut rt::scoped(make_unique_T_712::<MoveListenerImpl>(MoveListenerImpl::new(heap_profiler, this)))
                        .0,
                ),
            );
        }
        HeapBase::SetMetricRecorder(
            this as *mut HeapBase,
            unique_ptr_MetricRecorder::__Cr_new_T_192_5224d::<CppHeap_MetricRecorderAdapter>(
                &mut rt::scoped(make_unique_MetricRecorderAdapter_0(this)).0,
            ),
        );
        FatalOutOfMemoryHandler::SetCustomHandler(
            HeapBase::oom_handler(this as *mut HeapBase),
            Some(FatalOutOfMemoryHandlerImpl_plain),
        );
        Self::UpdateGCCapabilitiesFromFlags(this);
        unique_ptr_SweepingOnMutatorThreadObserver::op_assign_68a1(
            &raw mut (*this).sweeping_on_mutator_thread_observer_,
            &mut rt::scoped(make_unique_b8a0(this, (*this).isolate_)).0,
        );
        (*this).base_HeapBase.no_gc_scope_ = (*this).base_HeapBase.no_gc_scope_.wrapping_sub(1);
        // Propagate overridden stack state to the attached heap, if necessary.
        // TODO(b/326503098): This should not be required, to be removed when the
        // issue is resolved.
        rt::check!(!(*this).override_stack_state_scope_.to_bool(), V8_Fatal, c"!override_stack_state_scope_");
        if (*this).detached_override_stack_state_.__Cr_to_bool_const_b2e93() {
            unique_ptr_EmbedderStackStateScope::op_assign_unique_ptr_EmbedderStackStateScope_ref(
                &raw mut (*this).override_stack_state_scope_,
                &mut rt::scoped(make_unique_EmbedderStackStateScope_0(
                    (*this).heap_,
                    embedder_stack_state_origin::kExplicitInvocation,
                    *__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut (*this).detached_override_stack_state_),
                ))
                .0,
            );
            __Cr___optional_destruct_base_48189::<i32>::reset(
                &raw mut (*this).detached_override_stack_state_.base.base.base.base.base.base,
            );
        }
    }

    pub unsafe fn StartDetachingIsolate(this: *mut Self) {
        (*this).is_detached_ = true;
        // TODO(chromium:1056170): Investigate whether this can be enforced with a
        // CHECK across all relevant embedders and setups.
        if (*this).isolate_.is_null() {
            return;
        }
        // Store the last thread that owned the isolate, as it is the thread CppHeap
        // should also get terminated with.
        (*this).base_HeapBase.heap_thread_id_ = OS::GetCurrentThreadId();
        // Finish any ongoing garbage collection.
        if IncrementalMarking::IsMarking(Heap::incremental_marking(crate::src::execution::isolate::Isolate::heap(
            (*this).isolate_,
        ))) {
            Heap::FinalizeIncrementalMarkingAtomically(
                crate::src::execution::isolate::Isolate::heap((*this).isolate_),
                garbage_collection_reason::kExternalFinalize,
            );
        }
        Sweeper::FinishIfRunning(&raw mut (*this).base_HeapBase.sweeper_);
    }

    pub unsafe fn DetachIsolate(this: *mut Self) {
        unique_ptr_SweepingOnMutatorThreadObserver::reset_SweepingOnMutatorThreadObserver_ptr(
            &raw mut (*this).sweeping_on_mutator_thread_observer_,
            std::ptr::null_mut::<Sweeper_SweepingOnMutatorThreadObserver>(),
        );
        let heap_profiler = Heap::heap_profiler(Self::heap(this));
        if !heap_profiler.is_null() {
            HeapProfiler::set_native_move_listener(
                heap_profiler,
                unique_ptr_HeapProfilerNativeMoveListener::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
        HeapBase::SetMetricRecorder(
            this as *mut HeapBase,
            unique_ptr_MetricRecorder::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
        // Propagate overridden stack state from the attached heap, if necessary.
        // TODO(b/326503098): This should not be required, to be removed when the
        // issue is resolved.
        rt::check!(
            !(*this).detached_override_stack_state_.__Cr_to_bool_const_b2e93(),
            V8_Fatal,
            c"!detached_override_stack_state_"
        );
        if (*this).override_stack_state_scope_.to_bool() {
            (*this).detached_override_stack_state_ = Heap::overridden_stack_state((*this).heap_);
            unique_ptr_EmbedderStackStateScope::reset_EmbedderStackStateScope_ptr(
                &raw mut (*this).override_stack_state_scope_,
                std::ptr::null_mut::<EmbedderStackStateScope>(),
            );
        }
        (*this).isolate_ = std::ptr::null_mut::<crate::src::execution::isolate::Isolate>();
        (*this).heap_ = std::ptr::null_mut::<Heap>();
        // Any future garbage collections will ignore the V8->C++ references.
        FatalOutOfMemoryHandler::SetCustomHandler(HeapBase::oom_handler(this as *mut HeapBase), None);
        // Enter no GC scope.
        (*this).base_HeapBase.no_gc_scope_ = (*this).base_HeapBase.no_gc_scope_.wrapping_add(1);
    }

    pub unsafe fn stack(this: *mut Self) -> *mut Stack {
        if !(*this).isolate_.is_null() {
            Heap::stack(crate::src::execution::isolate::Isolate::heap((*this).isolate_))
        } else {
            HeapBase::stack(this as *mut HeapBase)
        }
    }
}

pub unsafe fn IsMemoryReducingGC(flags: Flags<u8>) -> bool {
    base_op_and_T_T_da37f(flags, CppHeap::kReduceMemory).base_to_u8_const_a53a3() != 0
}

pub unsafe fn IsForceGC(flags: Flags<u8>) -> bool {
    base_op_and_T_T_da37f(flags, CppHeap::kForced).base_to_u8_const_a53a3() != 0
}

pub unsafe fn ShouldReduceMemory(flags: Flags<u8>) -> bool { IsMemoryReducingGC(flags) || IsForceGC(flags) }

pub const kIncrementalMarkingCheckInterval: usize = (128 * KB) as usize;

impl CppHeap {
    pub unsafe fn SelectMarkingType(this: *const Self) -> Heap_MarkingType {
        // For now, force atomic marking for minor collections.
        if *__Cr_optional_15d95::<u8>::__Cr_op_deref_const_d5249(&raw const (*this).collection_type_)
            == collection_type::kMinor
        {
            return heap_marking_type::kAtomic;
        }
        if IsForceGC((*this).current_gc_flags_) && !(*this).force_incremental_marking_for_testing_ {
            return heap_marking_type::kAtomic;
        }
        let marking_type = HeapBase::marking_support(this as *const HeapBase);
        // CollectionType is major at this point. Check the surrounding
        // MarkCompactCollector for whether we should rely on background threads in
        // this GC cycle.
        if marking_type == heap_marking_type::kIncrementalAndConcurrent
            && !(*this).heap_.is_null()
            && !MarkCompactCollector::UseBackgroundThreadsInCycle(Heap::mark_compact_collector((*this).heap_))
        {
            return heap_marking_type::kIncremental;
        }
        HeapBase::marking_support(this as *const HeapBase)
    }

    pub unsafe fn SelectSweepingType(this: *const Self) -> Heap_SweepingType {
        // A forced GC normally sweeps atomically, which runs finalizers before the
        // collection returns. Tests that need to observe an object after it has been
        // found unreachable but before it is finalized opt out via
        // SetForceIncrementalSweepingForTesting(), which leaves sweeping deferred as
        // it would be in a natural GC.
        if IsForceGC((*this).current_gc_flags_) && !(*this).force_incremental_sweeping_for_testing_ {
            return heap_sweeping_type::kAtomic;
        }
        HeapBase::sweeping_support(this as *const HeapBase)
    }

    pub unsafe fn UpdateGCCapabilitiesFromFlags(this: *mut Self) {
        // Runtime flags may only reduce what the embedder requested via
        // CppHeapCreateParams; they must never grant more. The std::min calls below
        // do that directly. The marking else-branch does it by assigning kAtomic,
        // which is the least capable value. All of this depends on the enumerators
        // being ordered from least to most capable; reordering them would silently
        // grant more than was requested.
        const { assert!(heap_marking_type::kAtomic < heap_marking_type::kIncremental) };
        const { assert!(heap_marking_type::kIncremental < heap_marking_type::kIncrementalAndConcurrent) };
        const { assert!(heap_sweeping_type::kAtomic < heap_sweeping_type::kIncremental) };
        const { assert!(heap_sweeping_type::kIncremental < heap_sweeping_type::kIncrementalAndConcurrent) };
        rt::check!(
            !(*v8_flags.p()).cppheap_concurrent_marking.to_bool()
                || (*v8_flags.p()).cppheap_incremental_marking.to_bool(),
            V8_Fatal,
            c"v8_flags.cppheap_concurrent_marking implies v8_flags.cppheap_incremental_marking"
        );
        if (*v8_flags.p()).cppheap_concurrent_marking.to_bool() {
            (*this).base_HeapBase.marking_support_ =
                (*this).base_HeapBase.marking_support_.min(heap_marking_type::kIncrementalAndConcurrent);
        } else if (*v8_flags.p()).cppheap_incremental_marking.to_bool() {
            (*this).base_HeapBase.marking_support_ =
                (*this).base_HeapBase.marking_support_.min(heap_marking_type::kIncremental);
        } else {
            (*this).base_HeapBase.marking_support_ = heap_marking_type::kAtomic;
        }
        // Assigning unconditionally here would raise an embedder-requested kAtomic
        // back up, silently ignoring CppHeapCreateParams::sweeping_support.
        (*this).base_HeapBase.sweeping_support_ =
            (*this).base_HeapBase.sweeping_support_.min(if (*v8_flags.p()).single_threaded_gc.to_bool() {
                heap_sweeping_type::kIncremental
            } else {
                heap_sweeping_type::kIncrementalAndConcurrent
            });
    }

    pub unsafe fn InitializeMarking(
        this: *mut Self,
        collection_type: CollectionType,
        mut schedule: shared_ptr<IncrementalMarkingSchedule>,
        mut gc_flags: Flags<u8>,
    ) {
        let _schedule = rt::guard(&raw mut schedule);
        if collection_type == collection_type::kMinor {
            if !HeapBase::generational_gc_supported(this as *const HeapBase) {
                return;
            }
            // Notify GC tracer that CppGC started young GC cycle.
            GCTracer::NotifyYoungCppGCRunning(Heap::tracer(crate::src::execution::isolate::Isolate::heap(
                (*this).isolate_,
            )));
        }
        (*this).collection_type_ = __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(collection_type);
        rt::check!(
            !Sweeper::IsSweepingInProgress(&raw const (*this).base_HeapBase.sweeper_),
            V8_Fatal,
            c"!sweeper_.IsSweepingInProgress()"
        );
        // Check that previous cycle metrics for the same collection type have been
        // reported.
        if !Self::GetMetricRecorder(this).is_null() {}
        if HeapBase::generational_gc_supported(this as *const HeapBase)
            && *__Cr_optional_15d95::<u8>::__Cr_op_deref_67575(&raw mut (*this).collection_type_)
                == collection_type::kMajor
        {
            StatsCollector::NotifyUnmarkingStarted(
                HeapBase::stats_collector(this as *mut HeapBase),
                *__Cr_optional_15d95::<u8>::__Cr_op_deref_67575(&raw mut (*this).collection_type_),
            );
            let _stats_scope = rt::scoped(StatsCollector_InternalScope::<0, 0>::new(
                HeapBase::stats_collector(this as *mut HeapBase),
                StatsCollector::kUnmark,
            ));
            rt::local!(unmarker, SequentialUnmarker);
            SequentialUnmarker::ctor(unmarker, HeapBase::raw_heap(this as *mut HeapBase));
        }
        if gc_flags.base_op_eq_T_const_847c7(Self::kNoFlags) {
            if Heap::is_current_gc_forced(Self::heap(this)) {
                <Flags<u8>>::base_op_or_assign_T_c7051(&raw mut gc_flags, Self::kForced);
            }
            if Heap::ShouldReduceMemory(Self::heap(this)) {
                <Flags<u8>>::base_op_or_assign_T_c7051(&raw mut gc_flags, Self::kReduceMemory);
            }
        }
        (*this).current_gc_flags_ = gc_flags;
        let marking_config = MarkingConfig {
            collection_type: *__Cr_optional_15d95::<u8>::__Cr_op_deref_67575(&raw mut (*this).collection_type_),
            stack_state: embedder_stack_state::kNoHeapPointers,
            marking_type: Self::SelectMarkingType(this),
            is_forced_gc: if IsForceGC((*this).current_gc_flags_) {
                marking_config_is_forced_gc::kForced
            } else {
                marking_config_is_forced_gc::kNotForced
            },
        };
        if ShouldReduceMemory((*this).current_gc_flags_) {
            // Only enable compaction when in a memory reduction garbage collection as
            // it may significantly increase the final garbage collection pause.
            Compactor::InitializeIfShouldCompact(
                &raw mut (*this).base_HeapBase.compactor_,
                marking_config.marking_type,
                marking_config.stack_state,
            );
        }
        if !schedule.__Cr_to_bool_const_8afed() {
            <shared_ptr<IncrementalMarkingSchedule>>::op_assign_24fa(
                &raw mut schedule,
                &mut rt::scoped(IncrementalMarkingSchedule::Create((*v8_flags.p()).predictable.to_bool())).0,
            );
        }
        unique_ptr_MarkerBase::__Cr_op_assign_T_213_8bd7d::<UnifiedHeapMarker>(
            &raw mut (*this).base_HeapBase.marker_,
            &mut rt::scoped(make_unique_740a(
                if !(*this).isolate_.is_null() {
                    crate::src::execution::isolate::Isolate::heap(Self::isolate(this))
                } else {
                    std::ptr::null_mut::<Heap>()
                },
                Self::AsBase(this),
                schedule,
                &mut (*this).base_HeapBase.platform_.get(),
                &raw const marking_config,
            ))
            .0,
        );
    }
}

pub unsafe fn GetV8MarkingWorklists(
    isolate: *mut crate::src::execution::isolate::Isolate,
    collection_type: CollectionType,
) -> *mut MarkingWorklists_Local {
    let heap = crate::src::execution::isolate::Isolate::heap(isolate);
    if collection_type == collection_type::kMajor {
        MarkCompactCollector::local_marking_worklists(Heap::mark_compact_collector(heap))
    } else {
        MinorMarkSweepCollector::local_marking_worklists(Heap::minor_mark_sweep_collector(heap))
    }
}

impl CppHeap {
    pub unsafe fn StartMarking(this: *mut Self) {
        rt::check!((*this).marking_done_, V8_Fatal, c"marking_done_");
        if !Self::TracingInitialized(this) {
            return;
        }
        if !(*this).isolate_.is_null() {
            // Reuse the same local worklist for the mutator marking state which results
            // in directly processing the objects by the JS logic. Also avoids
            // publishing local objects.
            UnifiedHeapMarkingState::Update(
                UnifiedHeapMarker::GetMutatorUnifiedHeapMarkingState(MarkerBase::To_UnifiedHeapMarker(
                    (*this).base_HeapBase.marker_.op_arrow(),
                )),
                GetV8MarkingWorklists(
                    (*this).isolate_,
                    *__Cr_optional_15d95::<u8>::__Cr_op_deref_67575(&raw mut (*this).collection_type_),
                ),
            );
        }
        MarkerBase::StartMarking((*this).base_HeapBase.marker_.op_arrow());
        (*this).marking_done_ = false;
    }

    pub unsafe fn last_bytes_marked(this: *const Self) -> usize {
        if Self::TracingInitialized(this) {
            MarkerBase::last_bytes_marked((*this).base_HeapBase.marker_.op_arrow())
        } else {
            0
        }
    }

    pub unsafe fn AdvanceMarking(
        this: *mut Self,
        max_duration: TimeDelta,
        marked_bytes_limit: __Cr_optional_15d95<usize>,
        stack_state: EmbedderStackState,
    ) -> bool {
        if !Self::TracingInitialized(this) {
            return true;
        }
        (*this).is_in_v8_marking_step_ = true;
        let _stats_scope = rt::scoped(StatsCollector_InternalScope::<0, 0>::new(
            HeapBase::stats_collector(this as *mut HeapBase),
            if (*this).base_HeapBase.in_atomic_pause_ {
                StatsCollector::kAtomicMark
            } else {
                StatsCollector::kIncrementalMark
            },
        ));
        if (*this).base_HeapBase.in_atomic_pause_ {
            MarkerBase::NotifyConcurrentMarkingOfWorkIfNeeded(
                (*this).base_HeapBase.marker_.op_arrow(),
                task_priority::kUserBlocking,
            );
        }
        (*this).marking_done_ = UnifiedHeapMarker::AdvanceMarkingOnStep(
            MarkerBase::To_UnifiedHeapMarker((*this).base_HeapBase.marker_.op_arrow()),
            max_duration,
            marked_bytes_limit,
            stack_state,
        );
        (*this).is_in_v8_marking_step_ = false;
        (*this).marking_done_
    }

    pub unsafe fn IsMarkingDone(this: *const Self) -> bool { !Self::TracingInitialized(this) || (*this).marking_done_ }

    pub unsafe fn ShouldFinalizeIncrementalMarking(this: *const Self) -> bool {
        !HeapBase::incremental_marking_supported(this as *const HeapBase) || Self::IsMarkingDone(this)
    }

    pub unsafe fn EnterProcessGlobalAtomicPause(this: *mut Self) {
        if !Self::TracingInitialized(this) {
            return;
        }
        MarkerBase::EnterProcessGlobalAtomicPause(MarkerBase::To_UnifiedHeapMarker(
            (*this).base_HeapBase.marker_.op_arrow(),
        ) as *mut MarkerBase);
    }

    pub unsafe fn EnterFinalPause(this: *mut Self, stack_state: EmbedderStackState) {
        rt::check!(!HeapBase::IsGCForbidden(this as *const HeapBase), V8_Fatal, c"!IsGCForbidden()");
        // Enter atomic pause even if tracing is not initialized. This is needed to
        // make sure that we always enable young generation from the atomic pause.
        (*this).base_HeapBase.in_atomic_pause_ = true;
        if !Self::TracingInitialized(this) {
            return;
        }
        let marker = MarkerBase::To_UnifiedHeapMarker((*this).base_HeapBase.marker_.op_arrow());
        // Scan global handles conservatively in case we are attached to an Isolate.
        // TODO(1029379): Support global handle marking visitors with minor GC.
        if !(*this).isolate_.is_null() {
            let heap = crate::src::execution::isolate::Isolate::heap(Self::isolate(this));
            UnifiedHeapConservativeMarkingVisitor::SetConservativeTracedHandlesMarkingVisitor(
                UnifiedHeapMarker::conservative_visitor(marker),
                make_unique_6d0b(
                    heap,
                    GetV8MarkingWorklists(
                        (*this).isolate_,
                        *__Cr_optional_15d95::<u8>::__Cr_op_deref_67575(&raw mut (*this).collection_type_),
                    ),
                    *__Cr_optional_15d95::<u8>::__Cr_op_deref_67575(&raw mut (*this).collection_type_),
                ),
            );
        }
        MarkerBase::EnterAtomicPause(marker as *mut MarkerBase, stack_state);
        Compactor::CancelIfShouldNotCompact(
            &raw mut (*this).base_HeapBase.compactor_,
            heap_marking_type::kAtomic,
            stack_state,
        );
    }

    pub unsafe fn FinishConcurrentMarkingIfNeeded(this: *mut Self) -> bool {
        if !Self::TracingInitialized(this) {
            return true;
        }
        MarkerBase::JoinConcurrentMarkingIfNeeded((*this).base_HeapBase.marker_.op_arrow())
    }

    /// This method is used to re-enable concurrent marking when the isolate is
    /// moved into the foreground. This method expects that concurrent marking was
    /// not started initially because the isolate was in the background but is
    /// still generally supported.
    pub unsafe fn ReEnableConcurrentMarking(this: *mut Self) {
        rt::check!(!(*this).base_HeapBase.in_atomic_pause_, V8_Fatal, c"!in_atomic_pause_");
        MarkerBase::ReEnableConcurrentMarking((*this).base_HeapBase.marker_.op_arrow());
    }

    pub unsafe fn WriteBarrier(this: *mut Self, object: *mut rt::c_void) {
        let header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object);
        MarkerBase::WriteBarrierForObject::<0>((*this).base_HeapBase.marker_.op_arrow(), header);
    }
}

pub unsafe fn RecordEmbedderMarkingSpeed(tracer: *mut GCTracer, marking_time: TimeDelta, marked_bytes: usize) {
    GCTracer::RecordEmbedderMarkingSpeed(tracer, marked_bytes, marking_time);
}

impl CppHeap {
    pub unsafe fn ProcessCrossThreadWeakness(this: *mut Self) {
        rt::check!((*this).base_HeapBase.in_atomic_pause_, V8_Fatal, c"in_atomic_pause_");
        rt::check!((*this).marking_done_, V8_Fatal, c"marking_done_");
        if !Self::TracingInitialized(this) {
            return;
        }
        MarkerBase::ProcessCrossThreadWeaknessIfNeeded((*this).base_HeapBase.marker_.op_arrow());
    }

    pub unsafe fn FinishMarkingAndProcessWeakness(this: *mut Self) {
        rt::check!((*this).base_HeapBase.in_atomic_pause_, V8_Fatal, c"in_atomic_pause_");
        rt::check!((*this).marking_done_, V8_Fatal, c"marking_done_");
        // Check if the young generation was enabled via flag. We must enable young
        // generation before calling the custom weak callbacks to make sure that the
        // callbacks for old objects are registered in the remembered set.
        if (*v8_flags.p()).cppgc_young_generation.to_bool() {
            HeapBase::EnableGenerationalGC(this as *mut HeapBase);
        }
        if !Self::TracingInitialized(this) {
            (*this).base_HeapBase.in_atomic_pause_ = false;
            return;
        }
        {
            rt::local!(disallow_gc_scope, DisallowGarbageCollectionScope);
            DisallowGarbageCollectionScope::ctor(disallow_gc_scope, &raw mut (*this).base_HeapBase.base_HeapHandle);
            let _disallow_gc_scope = rt::guard(disallow_gc_scope);
            let mut global_handles_scope =
                __Cr_optional_695cf::<WeakProcessingForGlobalHandlesScope, __optional_move_base_38bf>::__Cr_new_5e35f();
            let _global_handles_scope = rt::guard(&raw mut global_handles_scope);
            if !(*this).isolate_.is_null() {
                __Cr_optional_695cf::<WeakProcessingForGlobalHandlesScope, __optional_move_base_38bf>::emplace_TracedHandles_ref_0(&raw mut global_handles_scope, crate::src::execution::isolate::Isolate::traced_handles((*this).isolate_));
            }
            MarkerBase::LeaveAtomicPause((*this).base_HeapBase.marker_.op_arrow());
        }
        unique_ptr_MarkerBase::reset_MarkerBase_ptr(
            &raw mut (*this).base_HeapBase.marker_,
            std::ptr::null_mut::<MarkerBase>(),
        );
        if !(*this).isolate_.is_null() {
            // The size is used for recomputing the global heap limit.
            atomic_usize::op_assign(
                &raw mut (*this).used_size_,
                StatsCollector::marked_bytes((*this).base_HeapBase.stats_collector_.op_arrow()),
            );
            // Force a check next time increased memory is reported. This allows for
            // setting limits close to actual heap sizes.
            (*this).allocated_size_limit_for_check_ = 0;
            RecordEmbedderMarkingSpeed(
                Heap::tracer(crate::src::execution::isolate::Isolate::heap((*this).isolate_)),
                StatsCollector::marking_time((*this).base_HeapBase.stats_collector_.op_arrow()),
                <__Cr___atomic_base_65f19<usize>>::to_usize(&raw const (*this).used_size_.base.base),
            );
        }
    }

    pub unsafe fn CompactAndSweep(this: *mut Self) {
        if !Self::TracingInitialized(this) {
            return;
        }
        // The allocated bytes counter in v8 was reset to the current marked bytes, so
        // any pending allocated bytes updates should be discarded.
        (*this).buffered_allocated_bytes_ = 0;
        let bytes_allocated_in_prefinalizers: usize = {
            // Pre-finalizers may reset `TracedReference`s of objects that are about to
            // be destroyed, either directly or through some method they invoke. Traced
            // nodes of dead references have already been reclaimed in
            // `TracedHandles::ResetDeadNodes()` in the atomic pause, so freeing them
            // eagerly here would free the same node twice, corrupting the free list.
            // Running pre-finalizers as sweeping on the mutator thread makes
            // `TracedHandles::Destroy()` skip reclamation; still-in-use nodes are
            // reclaimed in the next GC cycle instead.
            let mut global_handles_scope = __Cr_optional_695cf::<
                SweepingOnMutatorThreadForGlobalHandlesScope,
                __optional_move_base_84da,
            >::__Cr_new_5e35f();
            let _global_handles_scope = rt::guard(&raw mut global_handles_scope);
            if !(*this).isolate_.is_null() {
                __Cr_optional_695cf::<SweepingOnMutatorThreadForGlobalHandlesScope, __optional_move_base_84da>::emplace_Isolate_ref_0(&raw mut global_handles_scope, (*this).isolate_);
            }
            HeapBase::ExecutePreFinalizers(this as *mut HeapBase)
        };
        HeapBase::ResetRememberedSet(this as *mut HeapBase);
        // We can reset the remembered set on each GC because surviving Oilpan objects
        // are immediately considered old.
        Self::ResetCrossHeapRememberedSet(this);
        HeapBase::FilterSampledObjects(this as *mut HeapBase);
        {
            rt::local!(no_gc, NoGarbageCollectionScope);
            NoGarbageCollectionScope::ctor(no_gc, &raw mut (*this).base_HeapBase.base_HeapHandle);
            let _no_gc = rt::guard(no_gc);
            let compactable_space_handling: SweepingConfig_CompactableSpaceHandling = {
                let mut global_handles_scope = __Cr_optional_695cf::<
                    SweepingOnMutatorThreadForGlobalHandlesScope,
                    __optional_move_base_84da,
                >::__Cr_new_5e35f();
                let _global_handles_scope_2 = rt::guard(&raw mut global_handles_scope);
                if !(*this).isolate_.is_null() {
                    __Cr_optional_695cf::<SweepingOnMutatorThreadForGlobalHandlesScope, __optional_move_base_84da>::emplace_Isolate_ref_0(&raw mut global_handles_scope, (*this).isolate_);
                }
                Compactor::CompactSpacesIfEnabled(&raw mut (*this).base_HeapBase.compactor_)
            };
            let sweeping_config = SweepingConfig {
                sweeping_type: Self::SelectSweepingType(this),
                compactable_space_handling,
                free_memory_handling: if ShouldReduceMemory((*this).current_gc_flags_) {
                    free_memory_handling::kReleaseMemory
                } else {
                    free_memory_handling::kRetainMemory
                },
            };
            Sweeper::Start(HeapBase::sweeper(this as *mut HeapBase), sweeping_config);
        }
        (*this).base_HeapBase.in_atomic_pause_ = false;
        __Cr___optional_destruct_base_48189::<u8>::reset(
            &raw mut (*this).collection_type_.base.base.base.base.base.base,
        );
    }

    /// StatsCollector::AllocationObserver interface.
    pub unsafe fn AllocatedObjectSizeIncreased(this: *mut Self, bytes: usize) {
        (*this).buffered_allocated_bytes_ = (*this).buffered_allocated_bytes_.wrapping_add(bytes as isize);
        Self::ReportBufferedAllocationSizeIfPossible(this);
    }

    pub unsafe fn AllocatedObjectSizeDecreased(this: *mut Self, bytes: usize) {
        (*this).buffered_allocated_bytes_ = (*this).buffered_allocated_bytes_.wrapping_sub(bytes as isize);
        Self::ReportBufferedAllocationSizeIfPossible(this);
    }

    pub unsafe fn ReportBufferedAllocationSizeIfPossible(this: *mut Self) {
        // Reporting memory to V8 may trigger GC.
        if !Self::IsGCAllowed(this) {
            return;
        }
        // We are in attached state.
        // The calls below may trigger full GCs that are synchronous and also execute
        // epilogue callbacks. Since such callbacks may allocate, the counter must
        // already be zeroed by that time.
        let bytes_to_report = (*this).buffered_allocated_bytes_;
        (*this).buffered_allocated_bytes_ = 0;
        if bytes_to_report < 0 {
            __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
                &raw mut (*this).used_size_.base,
                bytes_to_report.wrapping_neg() as usize,
                memory_order_relaxed,
            );
        } else {
            __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
                &raw mut (*this).used_size_.base,
                bytes_to_report as usize,
                memory_order_relaxed,
            );
            (*this).allocated_size_ = (*this).allocated_size_.wrapping_add(bytes_to_report as usize);
            let heap = crate::src::execution::isolate::Isolate::heap((*this).isolate_);
            if (*this).allocated_size_ > (*this).allocated_size_limit_for_check_ {
                if (*v8_flags.p()).incremental_marking.to_bool() {
                    Heap::StartIncrementalMarkingIfAllocationLimitIsReached(
                        heap,
                        Heap::main_thread_local_heap(heap),
                        Heap::GCFlagsForIncrementalMarking(heap),
                        kGCCallbackScheduleIdleGarbageCollection,
                    );
                    if IncrementalMarking::IsMajorMarking(Heap::incremental_marking(heap)) {
                        if Heap::AllocationLimitOvershotByLargeMargin(heap) {
                            Heap::FinalizeIncrementalMarkingAtomically(
                                heap,
                                garbage_collection_reason::kExternalFinalize,
                            );
                        } else {
                            IncrementalMarking::AdvanceOnAllocation(Heap::incremental_marking(heap));
                        }
                    }
                } else if Heap::deserialization_complete(heap) {
                    if Heap::GlobalSpaceAvailable(heap) == 0 || Heap::OldGenerationSpaceAvailable(heap) == 0 {
                        Heap::CollectGarbage(
                            heap,
                            OLD_SPACE,
                            if Heap::OldGenerationSpaceAvailable(heap) == 0 {
                                garbage_collection_reason::kAllocationLimit
                            } else {
                                garbage_collection_reason::kGlobalAllocationLimit
                            },
                            kNoGCCallbackFlags,
                            StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
                            StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(true),
                        );
                    }
                }
                (*this).allocated_size_limit_for_check_ =
                    (*this).allocated_size_.wrapping_add(kIncrementalMarkingCheckInterval);
            }
        }
    }

    pub unsafe fn CollectGarbageForTesting(
        this: *mut Self,
        collection_type: CollectionType,
        stack_state: EmbedderStackState,
    ) {
        if !Self::IsDetachedGCAllowed(this) {
            return;
        }
        // Finish sweeping in case it is still running.
        Sweeper::FinishIfRunning(HeapBase::sweeper(this as *mut HeapBase));
        if !(*this).isolate_.is_null() {
            Isolate::RequestGarbageCollectionForTesting_EmbedderStackState(
                (*this).isolate_ as *mut Isolate,
                Isolate::kFullGarbageCollection,
                stack_state,
            );
            return;
        }
        Stack::base_SetMarkerIfNeededAndCallback_Lambda_Lambda_78_bdb6a(
            Self::stack(this),
            CppHeap_CollectGarbageForTesting_Lambda { this_: this, collection_type, stack_state },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeap_CollectGarbageForTesting_Lambda {
    pub this_: *mut CppHeap,
    pub collection_type: CollectionType,
    pub stack_state: EmbedderStackState,
}

impl CppHeap_CollectGarbageForTesting_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // Perform an atomic GC, with starting incremental/concurrent marking and
        // immediately finalizing the garbage collection.
        if !HeapBase::IsMarking((*this).this_ as *const HeapBase) {
            CppHeap::InitializeMarking(
                (*this).this_,
                (*this).collection_type,
                <shared_ptr<IncrementalMarkingSchedule>>::__Cr_new_mutrtcvoid_870db(std::ptr::null_mut::<rt::c_void>()),
                <Flags<u8>>::base_new_T_a7beb(CppHeap::kForced),
            );
            CppHeap::StartMarking((*this).this_);
        }
        CppHeap::EnterFinalPause((*this).this_, (*this).stack_state);
        CppHeap::EnterProcessGlobalAtomicPause((*this).this_);
        rt::check!(
            CppHeap::AdvanceMarking(
                (*this).this_,
                TimeDelta::Max(),
                __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(usize::MAX),
                embedder_stack_state::kMayContainHeapPointers
            ),
            V8_Fatal,
            c"AdvanceMarking(v8::base::TimeDelta::Max(), SIZE_MAX, StackState::kMayContainHeapPointers)"
        );
        if CppHeap::FinishConcurrentMarkingIfNeeded((*this).this_) {
            rt::check!(
                CppHeap::AdvanceMarking(
                    (*this).this_,
                    TimeDelta::Max(),
                    __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(usize::MAX),
                    embedder_stack_state::kMayContainHeapPointers
                ),
                V8_Fatal,
                c"AdvanceMarking(v8::base::TimeDelta::Max(), SIZE_MAX, StackState::kMayContainHeapPointers)"
            );
        }
        CppHeap::FinishMarkingAndProcessWeakness((*this).this_);
        CppHeap::CompactAndSweep((*this).this_);
        CppHeap::FinishAtomicSweepingIfRunning((*this).this_);
    }
}

impl CppHeap {
    /// Testing-only APIs.
    pub unsafe fn EnableDetachedGarbageCollectionsForTesting(this: *mut Self) {
        rt::check!(!(*this).in_detached_testing_mode_, V8_Fatal, c"!in_detached_testing_mode_");
        rt::check!((*this).isolate_.is_null(), V8_Fatal, c"(isolate_) == nullptr");
        (*this).base_HeapBase.no_gc_scope_ = (*this).base_HeapBase.no_gc_scope_.wrapping_sub(1);
        (*this).in_detached_testing_mode_ = true;
        CppgcPlatformAdapter::EnableDetachedModeForTesting(
            HeapBase::platform(this as *mut HeapBase) as *mut CppgcPlatformAdapter
        );
    }

    pub unsafe fn StartIncrementalGarbageCollectionForTesting(this: *mut Self) {
        if HeapBase::IsMarking(this as *const HeapBase) {
            return;
        }
        (*this).force_incremental_marking_for_testing_ = true;
        Self::InitializeMarking(
            this,
            collection_type::kMajor,
            <shared_ptr<IncrementalMarkingSchedule>>::__Cr_new_mutrtcvoid_870db(std::ptr::null_mut::<rt::c_void>()),
            <Flags<u8>>::base_new_T_a7beb(Self::kForced),
        );
        Self::StartMarking(this);
        (*this).force_incremental_marking_for_testing_ = false;
    }

    pub unsafe fn FinalizeIncrementalGarbageCollectionForTesting(this: *mut Self, stack_state: EmbedderStackState) {
        if HeapBase::IsMarking(this as *const HeapBase) {
            Self::CollectGarbageForTesting(this, collection_type::kMajor, stack_state);
        }
        Sweeper::FinishIfRunning(&raw mut (*this).base_HeapBase.sweeper_);
    }
}

pub unsafe fn ReportCustomSpaceStatistics(
    raw_heap: *mut RawHeap,
    custom_spaces: *mut vector_CustomSpaceIndex,
    mut receiver: unique_ptr_CustomSpaceStatisticsReceiver,
) {
    let _receiver = rt::guard(&raw mut receiver);
    for custom_space_index in
        rt::values(vector_CustomSpaceIndex::begin(custom_spaces).__i_, vector_CustomSpaceIndex::end(custom_spaces).__i_)
    {
        let space = RawHeap::CustomSpace(raw_heap, custom_space_index) as *const BaseSpace;
        let allocated_bytes = accumulate_607e(
            BaseSpace::begin_const(space),
            BaseSpace::end_const(space),
            0,
            ReportCustomSpaceStatistics_Lambda { _empty: 0 },
        ) as usize;
        let this_1 = receiver.op_arrow();
        ((**(this_1 as *const *const CustomSpaceStatisticsReceiver_vtable)).AllocatedBytes)(
            this_1,
            rt::same_bytes(custom_space_index),
            allocated_bytes,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReportCustomSpaceStatistics_Lambda {
    pub _empty: u8,
}

impl ReportCustomSpaceStatistics_Lambda {
    #[inline]
    pub unsafe fn call_BasePage(this: *const Self, sum: usize, page: *mut BasePage) -> usize {
        sum.wrapping_add(BasePage::AllocatedBytesAtLastGC(page))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectCustomSpaceStatisticsAtLastGCTask {
    pub base: Task,
    pub heap_: *mut HeapBase,
    pub custom_spaces_: vector_CustomSpaceIndex,
    pub receiver_: unique_ptr_CustomSpaceStatisticsReceiver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectCustomSpaceStatisticsAtLastGCTask_vtable {
    pub destroy: unsafe fn(*mut CollectCustomSpaceStatisticsAtLastGCTask),
    pub delete: unsafe fn(*mut CollectCustomSpaceStatisticsAtLastGCTask),
    pub Run: unsafe fn(*mut CollectCustomSpaceStatisticsAtLastGCTask),
}

pub static CollectCustomSpaceStatisticsAtLastGCTask_VTABLE: rt::Const<(
    rt::VTable<CollectCustomSpaceStatisticsAtLastGCTask_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CollectCustomSpaceStatisticsAtLastGCTask_vtable {
        destroy: CollectCustomSpaceStatisticsAtLastGCTask::dtor,
        delete: |p0| unsafe {
            CollectCustomSpaceStatisticsAtLastGCTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: CollectCustomSpaceStatisticsAtLastGCTask::Run,
    },
},));

impl CollectCustomSpaceStatisticsAtLastGCTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_CustomSpaceStatisticsReceiver::__Cr_dtor_3b2b0(&raw mut (*this).receiver_);
        vector_CustomSpaceIndex::__Cr_dtor_6810b(&raw mut (*this).custom_spaces_);
        Task::dtor(this as *mut Task);
    }

    pub const kTaskDelayMs: TimeDelta = TimeDelta { delta_: 10000 };
}

pub static CollectCustomSpaceStatisticsAtLastGCTask_kTaskDelayMs_: rt::Const<TimeDelta> =
    rt::Const::new(CollectCustomSpaceStatisticsAtLastGCTask::kTaskDelayMs);

impl CollectCustomSpaceStatisticsAtLastGCTask {
    #[inline]
    pub unsafe fn new(
        heap: *mut HeapBase,
        custom_spaces: *mut vector_CustomSpaceIndex,
        mut receiver: unique_ptr_CustomSpaceStatisticsReceiver,
    ) -> Self {
        let _receiver = rt::guard(&raw mut receiver);
        let mut this = Self {
            base: Task::new(),
            heap_: heap,
            custom_spaces_: vector_CustomSpaceIndex::__Cr_new_T_8c437(custom_spaces),
            receiver_: unique_ptr_CustomSpaceStatisticsReceiver::new(&raw mut receiver),
        };
        this.base.vptr = &raw const CollectCustomSpaceStatisticsAtLastGCTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let sweeper = HeapBase::sweeper((*this).heap_);
        if Sweeper::PerformSweepOnMutatorThread(sweeper, Self::kStepSizeMs, StatsCollector::kSweepInTaskForStatistics) {
            // Sweeping is done.
            ReportCustomSpaceStatistics(
                HeapBase::raw_heap((*this).heap_),
                &mut rt::scoped(vector_CustomSpaceIndex::__Cr_new_T_8c437(&raw mut (*this).custom_spaces_)).0,
                unique_ptr_CustomSpaceStatisticsReceiver::new(&raw mut (*this).receiver_),
            );
        } else {
            let this_1 = HeapBase::platform((*this).heap_);
            TaskRunner::PostDelayedTask(
                rt::scoped(crate::include::cppgc::platform::Platform::GetForegroundTaskRunner(this_1)).0.op_arrow(),
                __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<Self>(
                    &mut rt::scoped(make_unique_6ee1(
                        (*this).heap_,
                        &raw mut (*this).custom_spaces_,
                        &raw mut (*this).receiver_,
                    ))
                    .0,
                ),
                TimeDelta::InSecondsF(CollectCustomSpaceStatisticsAtLastGCTask_kTaskDelayMs_.p()),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0b170.p() }),
            );
        }
    }

    pub const kStepSizeMs: TimeDelta = TimeDelta { delta_: 5000 };
}

impl CppHeap {
    pub unsafe fn CollectCustomSpaceStatisticsAtLastGC(
        this: *mut Self,
        custom_spaces: *mut vector_CustomSpaceIndex,
        mut receiver: unique_ptr_CustomSpaceStatisticsReceiver,
    ) {
        let _receiver = rt::guard(&raw mut receiver);
        if Sweeper::IsSweepingInProgress(HeapBase::sweeper(this as *mut HeapBase)) {
            let this_1 = HeapBase::platform(this as *mut HeapBase);
            TaskRunner::PostDelayedTask(
                rt::scoped(crate::include::cppgc::platform::Platform::GetForegroundTaskRunner(this_1)).0.op_arrow(),
                __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<CollectCustomSpaceStatisticsAtLastGCTask>(
                    &mut rt::scoped(make_unique_6ee1(Self::AsBase(this), custom_spaces, &raw mut receiver)).0,
                ),
                TimeDelta::InSecondsF(CollectCustomSpaceStatisticsAtLastGCTask_kTaskDelayMs_.p()),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_49c40.p() }),
            );
            return;
        }
        ReportCustomSpaceStatistics(
            HeapBase::raw_heap(this as *mut HeapBase),
            &mut rt::scoped(vector_CustomSpaceIndex::__Cr_new_T_8c437(custom_spaces)).0,
            unique_ptr_CustomSpaceStatisticsReceiver::new(&raw mut receiver),
        );
    }

    pub unsafe fn GetMetricRecorder(this: *const Self) -> *mut CppHeap_MetricRecorderAdapter {
        StatsCollector::GetMetricRecorder((*this).base_HeapBase.stats_collector_.op_arrow())
            as *mut CppHeap_MetricRecorderAdapter
    }

    pub unsafe fn FinishSweepingIfRunning(this: *mut Self) {
        Sweeper::FinishIfRunning(&raw mut (*this).base_HeapBase.sweeper_);
        if !(*this).isolate_.is_null() && ShouldReduceMemory((*this).current_gc_flags_) {
            TracedHandles::DeleteEmptyBlocks(crate::src::execution::isolate::Isolate::traced_handles((*this).isolate_));
        }
    }

    pub unsafe fn FinishAtomicSweepingIfRunning(this: *mut Self) {
        // Young generation GCs are optional and as such sweeping is not necessarily
        // running.
        if Sweeper::IsSweepingInProgress(&raw const (*this).base_HeapBase.sweeper_)
            && Self::SelectSweepingType(this) == heap_sweeping_type::kAtomic
        {
            Self::FinishSweepingIfRunning(this);
        }
    }

    pub unsafe fn FinishSweepingIfOutOfWork(this: *mut Self) {
        Sweeper::FinishIfOutOfWork(&raw mut (*this).base_HeapBase.sweeper_);
    }

    pub unsafe fn CreateCppMarkingState(this: *mut Self) -> unique_ptr_CppMarkingState {
        if !Self::TracingInitialized(this) {
            return unique_ptr_CppMarkingState::new_157();
        }
        make_unique_CppMarkingState_9d47(
            &mut rt::scoped(make_unique_T_712::<MarkingStateBase>(MarkingStateBase::new(
                Self::AsBase(this),
                UnifiedHeapMarker::GetMarkingWorklists(MarkerBase::To_UnifiedHeapMarker(HeapBase::marker(
                    this as *const HeapBase,
                ))),
            )))
            .0,
        )
    }

    pub unsafe fn CreateCppMarkingStateForMutatorThread(this: *mut Self) -> unique_ptr_CppMarkingState {
        if !Self::TracingInitialized(this) {
            return unique_ptr_CppMarkingState::new_157();
        }
        make_unique_T_712::<CppMarkingState>(CppMarkingState::new(UnifiedHeapMarker::GetMutatorMarkingState(
            MarkerBase::To_UnifiedHeapMarker(HeapBase::marker(this as *const HeapBase)),
        ) as *mut MarkingStateBase))
    }

    /// cppgc::internal::GarbageCollector interface.
    pub unsafe fn CollectGarbage(this: *mut Self, config: GCConfig) {
        if !Self::IsGCAllowed(this) {
            return;
        }
        // TODO(mlippautz): Respect full config.
        let flags: GCFlag = if config.free_memory_handling == free_memory_handling::kReleaseMemory {
            gc_flag::kReduceMemoryFootprint
        } else {
            gc_flag::kNoFlags
        };
        Heap::CollectAllGarbage(
            crate::src::execution::isolate::Isolate::heap((*this).isolate_),
            <Flags<u8>>::base_new_T_a7beb(flags),
            garbage_collection_reason::kCppHeapAllocationFailure,
            kNoGCCallbackFlags,
            StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
        );
    }

    pub unsafe fn overridden_stack_state(this: *const Self) -> __Cr_optional_15d95<i32> {
        if !(*this).heap_.is_null() {
            Heap::overridden_stack_state((*this).heap_)
        } else {
            (*this).detached_override_stack_state_
        }
    }

    pub unsafe fn set_override_stack_state(this: *mut Self, state: EmbedderStackState) {
        rt::check!(
            !(*this).detached_override_stack_state_.__Cr_to_bool_const_b2e93(),
            V8_Fatal,
            c"!detached_override_stack_state_"
        );
        rt::check!(!(*this).override_stack_state_scope_.to_bool(), V8_Fatal, c"!override_stack_state_scope_");
        if !(*this).heap_.is_null() {
            unique_ptr_EmbedderStackStateScope::op_assign_unique_ptr_EmbedderStackStateScope_ref(
                &raw mut (*this).override_stack_state_scope_,
                &mut rt::scoped(make_unique_EmbedderStackStateScope_0(
                    (*this).heap_,
                    embedder_stack_state_origin::kExplicitInvocation,
                    state,
                ))
                .0,
            );
        } else {
            (*this).detached_override_stack_state_ = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(state);
        }
    }

    pub unsafe fn clear_overridden_stack_state(this: *mut Self) {
        if !(*this).heap_.is_null() {
            rt::check!(
                !(*this).detached_override_stack_state_.__Cr_to_bool_const_b2e93(),
                V8_Fatal,
                c"!detached_override_stack_state_"
            );
            rt::check!((*this).override_stack_state_scope_.to_bool(), V8_Fatal, c"override_stack_state_scope_");
            unique_ptr_EmbedderStackStateScope::reset_EmbedderStackStateScope_ptr(
                &raw mut (*this).override_stack_state_scope_,
                std::ptr::null_mut::<EmbedderStackStateScope>(),
            );
        } else {
            rt::check!(
                (*this).detached_override_stack_state_.__Cr_to_bool_const_b2e93(),
                V8_Fatal,
                c"detached_override_stack_state_"
            );
            rt::check!(!(*this).override_stack_state_scope_.to_bool(), V8_Fatal, c"!override_stack_state_scope_");
            __Cr___optional_destruct_base_48189::<i32>::reset(
                &raw mut (*this).detached_override_stack_state_.base.base.base.base.base.base,
            );
        }
    }

    pub unsafe fn StartIncrementalGarbageCollection(this: *mut Self, p1: GCConfig) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn RetryAllocate(this: *mut Self, allocate: FunctionRef<unsafe fn(usize) -> bool>) -> bool {
        if !Self::IsGCAllowed(this) {
            return false;
        }
        HeapAllocator::RetryCustomAllocate(
            Heap::allocator(crate::src::execution::isolate::Isolate::heap((*this).isolate_)),
            allocate,
            allocation_type::kOld,
            garbage_collection_reason::kAllocationFailure,
        )
    }

    pub unsafe fn epoch(this: *const Self) -> usize { FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!()) }

    pub unsafe fn UpdateAllocationTimeout(this: *mut Self) -> __Cr_optional_15d95<i32> {
        if (*v8_flags.p()).cppgc_random_gc_interval.to_i32() == 0 {
            return __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt);
        }
        if !__Cr_optional_15d95::<RandomNumberGenerator>::__Cr_to_bool_const_7821f(
            &raw const (*this).allocation_timeout_rng_,
        ) {
            __Cr_optional_15d95::<RandomNumberGenerator>::emplace_FlagValue_i32_ref_0(
                &raw mut (*this).allocation_timeout_rng_,
                &raw mut (*v8_flags.p()).fuzzer_random_seed,
            );
        }
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
            RandomNumberGenerator::NextInt_i32(
                __Cr_optional_15d95::<RandomNumberGenerator>::__Cr_op_arrow_35013(
                    &raw mut (*this).allocation_timeout_rng_,
                ),
                (*v8_flags.p()).cppgc_random_gc_interval.to_i32(),
            )
            .wrapping_add(1),
        )
    }

    pub unsafe fn ResetCrossHeapRememberedSet(this: *mut Self) {
        if !HeapBase::generational_gc_supported(this as *const HeapBase) {
            return;
        }
        CrossHeapRememberedSet::Reset(&raw mut (*this).cross_heap_remembered_set_, (*this).isolate_);
    }

    pub unsafe fn UpdateGCCapabilitiesFromFlagsForTesting(this: *mut Self) {
        Self::UpdateGCCapabilitiesFromFlags(this);
    }

    pub unsafe fn IsDetachedGCAllowed(this: *const Self) -> bool {
        (!(*this).isolate_.is_null() || (*this).in_detached_testing_mode_)
            && HeapBase::IsGCAllowed(this as *const HeapBase)
    }

    pub unsafe fn IsGCAllowed(this: *const Self) -> bool {
        !(*this).isolate_.is_null() && HeapBase::IsGCAllowed(this as *const HeapBase)
    }

    pub unsafe fn CurrentThreadIsHeapThread(this: *const Self) -> bool {
        if !(*this).is_detached_
            && !(*this).isolate_.is_null()
            && crate::src::execution::isolate::Isolate::was_locker_ever_used((*this).isolate_)
        {
            // If v8::Locker has been used, we only check if the isolate is now locked
            // by the current thread.
            return ThreadManager::IsLockedByCurrentThread(crate::src::execution::isolate::Isolate::thread_manager(
                (*this).isolate_,
            ));
        }
        HeapBase::CurrentThreadIsHeapThread(this as *const HeapBase)
    }
}

/// A C++ heap implementation used with V8 to implement unified heap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeap_vtable {
    pub OnMove: unsafe fn(*mut CppHeap, *mut u8, *mut u8, usize),
    pub destroy: unsafe fn(*mut CppHeap),
    pub delete: unsafe fn(*mut CppHeap),
    pub stack: unsafe fn(*mut CppHeap) -> *mut Stack,
    pub set_override_stack_state: unsafe fn(*mut CppHeap, EmbedderStackState),
    pub clear_overridden_stack_state: unsafe fn(*mut CppHeap),
    pub IsGCForbidden: unsafe fn(*const CppHeap) -> bool,
    pub StartIncrementalGarbageCollectionForTesting: unsafe fn(*mut CppHeap),
    pub FinalizeIncrementalGarbageCollectionForTesting: unsafe fn(*mut CppHeap, EmbedderStackState),
    pub CurrentThreadIsHeapThread: unsafe fn(*const CppHeap) -> bool,
    pub FinalizeIncrementalGarbageCollectionIfNeeded: unsafe fn(*mut CppHeap, EmbedderStackState),
    pub IsGCAllowed: unsafe fn(*const CppHeap) -> bool,
    pub AllocatedObjectSizeIncreased: unsafe fn(*mut CppHeap, usize),
    pub AllocatedObjectSizeDecreased: unsafe fn(*mut CppHeap, usize),
    pub ResetAllocatedObjectSize: unsafe fn(*mut CppHeap, usize),
    pub CollectGarbage: unsafe fn(*mut CppHeap, GCConfig),
    pub overridden_stack_state: unsafe fn(*const CppHeap) -> __Cr_optional_15d95<i32>,
    pub StartIncrementalGarbageCollection: unsafe fn(*mut CppHeap, GCConfig),
    pub RetryAllocate: unsafe fn(*mut CppHeap, FunctionRef<unsafe fn(usize) -> bool>) -> bool,
    pub epoch: unsafe fn(*const CppHeap) -> usize,
    pub UpdateAllocationTimeout: unsafe fn(*mut CppHeap) -> __Cr_optional_15d95<i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeap {
    pub base_HeapBase: HeapBase,
    pub base_CppHeap: crate::include::v8_cppgc::CppHeap,
    pub base_AllocationObserver: StatsCollector_AllocationObserver,
    pub base_GarbageCollector: GarbageCollector,
    pub isolate_: *mut crate::src::execution::isolate::Isolate,
    pub heap_: *mut Heap,
    /// Token to indicate that the isolate is alive. The token is only reset to
    /// false when the CppHeap gets released from the isolate. Otherwise, the
    /// CppHeap dies together with the isolate, and therefore the token never has
    /// to be set to false.
    pub isolate_alive_token_: shared_ptr<bool>,
    pub marking_done_: bool,
    /// |collection_type_| is initialized when marking is in progress.
    pub collection_type_: __Cr_optional_15d95<u8>,
    pub current_gc_flags_: Flags<u8>,
    pub minor_gc_heap_growing_: unique_ptr_MinorGCHeapGrowing,
    pub cross_heap_remembered_set_: CrossHeapRememberedSet,
    pub sweeping_on_mutator_thread_observer_: unique_ptr_SweepingOnMutatorThreadObserver,
    /// Buffered allocated bytes. Reporting allocated bytes to V8 can trigger a GC
    /// atomic pause. Allocated bytes are buffer in case this is temporarily
    /// prohibited.
    pub buffered_allocated_bytes_: isize,
    pub in_detached_testing_mode_: bool,
    pub force_incremental_marking_for_testing_: bool,
    pub force_incremental_sweeping_for_testing_: bool,
    pub is_in_v8_marking_step_: bool,
    /// Used size of objects. Reported to V8's regular heap growing strategy.
    pub used_size_: atomic_usize,
    /// Total bytes allocated. Monotonically increasing value. Used to
    /// approximate allocation rate.
    pub allocated_size_: usize,
    /// Limit for |allocated_size| in bytes to avoid checking for starting a GC
    /// on each increment.
    pub allocated_size_limit_for_check_: usize,
    pub detached_override_stack_state_: __Cr_optional_15d95<i32>,
    pub override_stack_state_scope_: unique_ptr_EmbedderStackStateScope,
    /// Use standalone RNG to avoid initialization order dependency.
    pub allocation_timeout_rng_: __Cr_optional_15d95<RandomNumberGenerator>,
    pub is_detached_: bool,
}

pub static CppHeap_VTABLE: rt::Const<(
    rt::VTable<CppHeap_vtable>,
    rt::VTable<crate::include::v8_cppgc::CppHeap_vtable>,
    rt::VTable<StatsCollector_AllocationObserver_vtable>,
    rt::VTable<GarbageCollector_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CppHeap_vtable {
            OnMove: |p0, p1, p2, p3| unsafe { HeapBase::OnMove(p0 as *mut HeapBase, p1, p2, p3) },
            destroy: CppHeap::dtor,
            delete: |p0| unsafe {
                CppHeap::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            stack: CppHeap::stack,
            set_override_stack_state: CppHeap::set_override_stack_state,
            clear_overridden_stack_state: CppHeap::clear_overridden_stack_state,
            IsGCForbidden: |p0| unsafe { HeapBase::IsGCForbidden(p0 as *const HeapBase) },
            StartIncrementalGarbageCollectionForTesting: CppHeap::StartIncrementalGarbageCollectionForTesting,
            FinalizeIncrementalGarbageCollectionForTesting: CppHeap::FinalizeIncrementalGarbageCollectionForTesting,
            CurrentThreadIsHeapThread: CppHeap::CurrentThreadIsHeapThread,
            FinalizeIncrementalGarbageCollectionIfNeeded: CppHeap::FinalizeIncrementalGarbageCollectionIfNeeded,
            IsGCAllowed: CppHeap::IsGCAllowed,
            AllocatedObjectSizeIncreased: CppHeap::AllocatedObjectSizeIncreased,
            AllocatedObjectSizeDecreased: CppHeap::AllocatedObjectSizeDecreased,
            ResetAllocatedObjectSize: CppHeap::ResetAllocatedObjectSize,
            CollectGarbage: CppHeap::CollectGarbage,
            overridden_stack_state: CppHeap::overridden_stack_state,
            StartIncrementalGarbageCollection: CppHeap::StartIncrementalGarbageCollection,
            RetryAllocate: CppHeap::RetryAllocate,
            epoch: CppHeap::epoch,
            UpdateAllocationTimeout: CppHeap::UpdateAllocationTimeout,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(CppHeap, base_CppHeap) as isize),
        type_info: std::ptr::null(),
        slots: crate::include::v8_cppgc::CppHeap_vtable {
            destroy: |p0| unsafe {
                CppHeap::dtor((p0 as *mut u8).sub(offset_of!(CppHeap, base_CppHeap)) as *mut CppHeap)
            },
            delete: |p0| unsafe {
                CppHeap::dtor((p0 as *mut u8).sub(offset_of!(CppHeap, base_CppHeap)) as *mut CppHeap);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(CppHeap, base_CppHeap)) as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(CppHeap, base_AllocationObserver) as isize),
        type_info: std::ptr::null(),
        slots: StatsCollector_AllocationObserver_vtable {
            AllocatedObjectSizeIncreased: |p0, p1| unsafe {
                CppHeap::AllocatedObjectSizeIncreased(
                    (p0 as *mut u8).sub(offset_of!(CppHeap, base_AllocationObserver)) as *mut CppHeap,
                    p1,
                )
            },
            AllocatedObjectSizeDecreased: |p0, p1| unsafe {
                CppHeap::AllocatedObjectSizeDecreased(
                    (p0 as *mut u8).sub(offset_of!(CppHeap, base_AllocationObserver)) as *mut CppHeap,
                    p1,
                )
            },
            ResetAllocatedObjectSize: |p0, p1| unsafe {
                CppHeap::ResetAllocatedObjectSize(
                    (p0 as *mut u8).sub(offset_of!(CppHeap, base_AllocationObserver)) as *mut CppHeap,
                    p1,
                )
            },
            AllocatedSizeIncreased: |p0, p1| unsafe {
                StatsCollector_AllocationObserver::AllocatedSizeIncreased(p0, p1)
            },
            AllocatedSizeDecreased: |p0, p1| unsafe {
                StatsCollector_AllocationObserver::AllocatedSizeDecreased(p0, p1)
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(CppHeap, base_GarbageCollector) as isize),
        type_info: std::ptr::null(),
        slots: GarbageCollector_vtable {
            CollectGarbage: |p0, p1| unsafe {
                CppHeap::CollectGarbage(
                    (p0 as *mut u8).sub(offset_of!(CppHeap, base_GarbageCollector)) as *mut CppHeap,
                    p1,
                )
            },
            StartIncrementalGarbageCollection: |p0, p1| unsafe {
                CppHeap::StartIncrementalGarbageCollection(
                    (p0 as *mut u8).sub(offset_of!(CppHeap, base_GarbageCollector)) as *mut CppHeap,
                    p1,
                )
            },
            RetryAllocate: |p0, p1| unsafe {
                CppHeap::RetryAllocate(
                    (p0 as *mut u8).sub(offset_of!(CppHeap, base_GarbageCollector)) as *mut CppHeap,
                    p1,
                )
            },
            epoch: |p0| unsafe {
                CppHeap::epoch((p0 as *const u8).sub(offset_of!(CppHeap, base_GarbageCollector)) as *const CppHeap)
            },
            overridden_stack_state: |p0| unsafe {
                CppHeap::overridden_stack_state(
                    (p0 as *const u8).sub(offset_of!(CppHeap, base_GarbageCollector)) as *const CppHeap
                )
            },
            set_override_stack_state: |p0, p1| unsafe {
                CppHeap::set_override_stack_state(
                    (p0 as *mut u8).sub(offset_of!(CppHeap, base_GarbageCollector)) as *mut CppHeap,
                    p1,
                )
            },
            clear_overridden_stack_state: |p0| unsafe {
                CppHeap::clear_overridden_stack_state(
                    (p0 as *mut u8).sub(offset_of!(CppHeap, base_GarbageCollector)) as *mut CppHeap
                )
            },
            UpdateAllocationTimeout: |p0| unsafe {
                CppHeap::UpdateAllocationTimeout(
                    (p0 as *mut u8).sub(offset_of!(CppHeap, base_GarbageCollector)) as *mut CppHeap
                )
            },
        },
    },
));

pub type CppHeap_GarbageCollectionFlagValues = u8;
impl CppHeap {
    pub const kNoFlags: CppHeap_GarbageCollectionFlagValues = 0;
    pub const kReduceMemory: CppHeap_GarbageCollectionFlagValues = 1 << 1;
    pub const kForced: CppHeap_GarbageCollectionFlagValues = 1 << 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeap_MetricRecorderAdapter {
    pub base: MetricRecorder,
    pub cpp_heap_: *mut CppHeap,
    pub incremental_mark_batched_events_:
        GarbageCollectionBatchedEvents<GarbageCollectionFullMainThreadIncrementalMark>,
    pub incremental_sweep_batched_events_:
        GarbageCollectionBatchedEvents<GarbageCollectionFullMainThreadIncrementalSweep>,
    pub last_full_gc_event_: __Cr_optional_15d95<MetricRecorder_GCCycle>,
    pub last_young_gc_event_: __Cr_optional_15d95<MetricRecorder_GCCycle>,
    pub last_incremental_mark_event_: __Cr_optional_15d95<MetricRecorder_MainThreadIncrementalMark>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeap_MetricRecorderAdapter_vtable {
    pub destroy: unsafe fn(*mut CppHeap_MetricRecorderAdapter),
    pub delete: unsafe fn(*mut CppHeap_MetricRecorderAdapter),
    pub AddMainThreadEvent: unsafe fn(*mut CppHeap_MetricRecorderAdapter, *const MetricRecorder_GCCycle),
    pub AddMainThreadEvent_2:
        unsafe fn(*mut CppHeap_MetricRecorderAdapter, *const MetricRecorder_MainThreadIncrementalMark),
    pub AddMainThreadEvent_3:
        unsafe fn(*mut CppHeap_MetricRecorderAdapter, *const MetricRecorder_MainThreadIncrementalSweep),
}

pub static CppHeap_MetricRecorderAdapter_VTABLE: rt::Const<(rt::VTable<CppHeap_MetricRecorderAdapter_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CppHeap_MetricRecorderAdapter_vtable {
            destroy: CppHeap_MetricRecorderAdapter::dtor,
            delete: |p0| unsafe {
                CppHeap_MetricRecorderAdapter::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            AddMainThreadEvent: CppHeap_MetricRecorderAdapter::AddMainThreadEvent,
            AddMainThreadEvent_2: CppHeap_MetricRecorderAdapter::AddMainThreadEvent_MainThreadIncrementalMark_ref,
            AddMainThreadEvent_3: CppHeap_MetricRecorderAdapter::AddMainThreadEvent_MainThreadIncrementalSweep_ref,
        },
    },));

impl CppHeap_MetricRecorderAdapter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        GarbageCollectionBatchedEvents::<GarbageCollectionFullMainThreadIncrementalSweep>::dtor(
            &raw mut (*this).incremental_sweep_batched_events_,
        );
        GarbageCollectionBatchedEvents::<GarbageCollectionFullMainThreadIncrementalMark>::dtor(
            &raw mut (*this).incremental_mark_batched_events_,
        );
        MetricRecorder::dtor(this as *mut MetricRecorder);
    }

    pub const kMaxBatchedEvents: i32 = 16;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, cpp_heap: *mut CppHeap) {
        *(this as *mut MetricRecorder) = MetricRecorder::new();
        (*this).base.vptr = &raw const CppHeap_MetricRecorderAdapter_VTABLE.0.0.slots as *const rt::Table;
        (*this).cpp_heap_ = cpp_heap;
        (*this).incremental_mark_batched_events_ =
            GarbageCollectionBatchedEvents::<GarbageCollectionFullMainThreadIncrementalMark>::new();
        (*this).incremental_sweep_batched_events_ =
            GarbageCollectionBatchedEvents::<GarbageCollectionFullMainThreadIncrementalSweep>::new();
        __Cr_optional_15d95::<MetricRecorder_GCCycle>::ctor(&raw mut (*this).last_full_gc_event_);
        __Cr_optional_15d95::<MetricRecorder_GCCycle>::ctor(&raw mut (*this).last_young_gc_event_);
        (*this).last_incremental_mark_event_ =
            __Cr_optional_15d95::<MetricRecorder_MainThreadIncrementalMark>::__Cr_new_0c043();
    }
}

impl CppHeap {
    #[inline]
    pub unsafe fn From(heap: *mut crate::include::v8_cppgc::CppHeap) -> *mut Self {
        if heap.is_null() {
            std::ptr::null_mut::<Self>()
        } else {
            (heap as *mut u8).sub(offset_of!(Self, base_CppHeap)) as *mut Self
        }
    }

    #[inline]
    pub unsafe fn AsBase(this: *mut Self) -> *mut HeapBase { this as *mut HeapBase }

    #[inline]
    pub unsafe fn ResetAllocatedObjectSize(this: *mut Self, p1: usize) {}

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn isolate_alive_token(this: *const Self) -> shared_ptr<bool> {
        <shared_ptr<bool>>::__Cr_new_T_d58d3((*this).isolate_alive_token_)
    }

    #[inline]
    pub unsafe fn invalidate_isolate_alive_token(this: *mut Self) {
        *(*this).isolate_alive_token_.op_deref() = false;
        <shared_ptr<bool>>::reset(&raw mut (*this).isolate_alive_token_);
    }

    #[inline]
    pub unsafe fn used_size(this: *const Self) -> usize {
        <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).used_size_.base.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn allocated_size(this: *const Self) -> usize { (*this).allocated_size_ }

    /// Only meaningful for a heap attached to an isolate: CompactAndSweep()
    /// requires atomic sweeping when there is no isolate.
    #[inline]
    pub unsafe fn SetForceIncrementalSweepingForTesting(this: *mut Self, value: bool) {
        (*this).force_incremental_sweeping_for_testing_ = value;
    }

    #[inline]
    pub unsafe fn FinalizeIncrementalGarbageCollectionIfNeeded(this: *mut Self, p1: EmbedderStackState) {
        // For unified heap, CppHeap shouldn't finalize independently (i.e.
        // finalization is not needed). We only mark marking has done so that V8
        // can observe that Oilpan is finished.
        (*this).marking_done_ = true;
    }

    #[inline]
    pub unsafe fn TracingInitialized(this: *const Self) -> bool {
        (*this).collection_type_.base.base.base.base.base.__Cr_has_value_const_bef97()
    }

    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap { (*this).heap_ }

    #[inline(always)]
    pub unsafe fn RememberCrossHeapReferenceIfNeeded(
        this: *mut Self,
        host_obj: internal_Tagged_351e1<Union_JSObject_bc8a>,
        value: *mut rt::c_void,
    ) {
        if !HeapBase::generational_gc_supported(this as *const HeapBase) {
            return;
        }
        CrossHeapRememberedSet::RememberReferenceIfNeeded(
            &raw mut (*this).cross_heap_remembered_set_,
            (*this).isolate_,
            host_obj,
            value,
        );
    }

    #[inline]
    pub unsafe fn VisitCrossHeapRememberedSetIfNeeded_Lambda(
        this: *mut Self,
        f: MinorMarkSweepCollector_MarkRootsFromTracedHandles_Lambda,
    ) {
        if !HeapBase::generational_gc_supported(this as *const HeapBase) {
            return;
        }
        CrossHeapRememberedSet::Visit_Lambda(&raw mut (*this).cross_heap_remembered_set_, (*this).isolate_, f);
    }
}
