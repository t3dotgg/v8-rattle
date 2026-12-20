// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/cpp-heap.cc, src/heap/cppgc-js/cpp-heap.h
// What libv8.so has in another form than src/heap/cppgc_js/cpp_heap.rs, or alone.

use super::*;
use crate::include::v8_cppgc::CustomSpaceStatisticsReceiverVtable;
use crate::include::v8_platform::PlatformVtable;

unsafe extern "C" fn cpp_heap_vtable_destroy(p0: *mut v8_cppgc::CppHeap) {
    CppHeap::destroy((p0 as *mut u8).sub(offset_of!(CppHeap, base_cpp_heap)) as *mut CppHeap)
}

unsafe extern "C" fn cpp_heap_vtable_delete(p0: *mut v8_cppgc::CppHeap) {
    CppHeap::destroy((p0 as *mut u8).sub(offset_of!(CppHeap, base_cpp_heap)) as *mut CppHeap);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(CppHeap, base_cpp_heap)) as *mut rt::c_void);
}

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
        slots: v8_cppgc::CppHeapVtable { destroy: cpp_heap_vtable_destroy, delete: cpp_heap_vtable_delete },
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

pub unsafe fn cpp_heap_create_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_cppgc::CppHeap::create(i0 as *mut Platform, i1 as *const CppHeapCreateParams);
    let w_r = rt::c_words::<unique_ptr<v8_cppgc::CppHeap, default_delete<v8_cppgc::CppHeap>>, 1>(r);
    w_r[0]
}

pub unsafe fn cpp_heap_get_allocation_handle_for_cxx(i0: usize) -> usize {
    let r = v8_cppgc::CppHeap::get_allocation_handle(i0 as *mut v8_cppgc::CppHeap);
    r as usize
}

pub unsafe fn cpp_heap_get_heap_handle_for_cxx(i0: usize) -> usize {
    let r = v8_cppgc::CppHeap::get_heap_handle(i0 as *mut v8_cppgc::CppHeap);
    r as usize
}

pub unsafe fn cpp_heap_collect_statistics_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_cppgc::CppHeap::collect_statistics(
        i0 as *mut HeapStatistics,
        i1 as *mut v8_cppgc::CppHeap,
        DetailLevel::from_raw(i2 as u8),
    );
    i0
}

pub unsafe fn cpp_heap_collect_custom_space_statistics_at_last_gc_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_cppgc::CppHeap::collect_custom_space_statistics_at_last_gc(
        i0 as *mut v8_cppgc::CppHeap,
        i1 as *mut vector<CustomSpaceIndex, allocator<CustomSpaceIndex>>,
        rt::from_c_words::<unique_ptr<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>, 1>(
            [i2],
        ),
    );
    0
}

pub unsafe fn cpp_heap_enable_detached_garbage_collections_for_testing_for_cxx(i0: usize) -> usize {
    v8_cppgc::CppHeap::enable_detached_garbage_collections_for_testing(i0 as *mut v8_cppgc::CppHeap);
    0
}

pub unsafe fn cpp_heap_collect_garbage_for_testing_for_cxx(i0: usize, i1: usize) -> usize {
    v8_cppgc::CppHeap::collect_garbage_for_testing(
        i0 as *mut v8_cppgc::CppHeap,
        EmbedderStackState::from_raw(i1 as i32),
    );
    0
}

pub unsafe fn cpp_heap_collect_garbage_in_young_generation_for_testing_for_cxx(i0: usize, i1: usize) -> usize {
    v8_cppgc::CppHeap::collect_garbage_in_young_generation_for_testing(
        i0 as *mut v8_cppgc::CppHeap,
        EmbedderStackState::from_raw(i1 as i32),
    );
    0
}

pub unsafe fn cpp_heap_set_force_incremental_sweeping_for_testing_for_cxx(i0: usize, i1: usize) -> usize {
    v8_cppgc::CppHeap::set_force_incremental_sweeping_for_testing(i0 as *mut v8_cppgc::CppHeap, i1 as u8 != 0);
    0
}

pub unsafe fn cpp_heap_finish_sweeping_for_testing_for_cxx(i0: usize) -> usize {
    v8_cppgc::CppHeap::finish_sweeping_for_testing(i0 as *mut v8_cppgc::CppHeap);
    0
}

impl CppgcPlatformAdapter {
    #[inline]
    pub unsafe fn new(platform: *mut Platform) -> Self {
        let mut this = Self {
            base: platform::Platform::new(),
            platform,
            page_allocator: if !((**(platform as *const *const PlatformVtable)).get_page_allocator)(platform).is_null()
            {
                ((**(platform as *const *const PlatformVtable)).get_page_allocator)(platform)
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
    pub unsafe fn monotonically_increasing_time(this: *mut Self) -> f64 {
        ((**((*this).platform as *const *const PlatformVtable)).monotonically_increasing_time)((*this).platform)
    }

    #[inline]
    pub unsafe fn get_foreground_task_runner(this: *mut Self, priority: TaskPriority) -> shared_ptr<TaskRunner> {
        // If no Isolate has been set, there's no task runner to leverage for
        // foreground tasks. In detached mode the original platform handles the
        // task runner retrieval.
        if (*this).isolate.is_null() && !(*this).is_in_detached_mode {
            return <shared_ptr<TaskRunner>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        ((**((*this).platform as *const *const PlatformVtable)).get_foreground_task_runner)(
            (*this).platform,
            (*this).isolate,
            priority as u8,
        )
    }

    #[inline]
    pub unsafe fn get_tracing_controller(this: *mut Self) -> *mut TracingController {
        ((**((*this).platform as *const *const PlatformVtable)).get_tracing_controller)((*this).platform)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcPlatformAdapterVtable {
    pub destroy: unsafe extern "C" fn(*mut CppgcPlatformAdapter),
    pub delete: unsafe extern "C" fn(*mut CppgcPlatformAdapter),
    pub get_page_allocator: unsafe extern "C" fn(*mut CppgcPlatformAdapter) -> *mut PageAllocator,
    pub monotonically_increasing_time: unsafe extern "C" fn(*mut CppgcPlatformAdapter) -> f64,
    pub get_foreground_task_runner: unsafe extern "C" fn(*mut CppgcPlatformAdapter) -> shared_ptr<TaskRunner>,
    pub get_foreground_task_runner_2: unsafe extern "C" fn(*mut CppgcPlatformAdapter, u8) -> shared_ptr<TaskRunner>,
    pub post_job: unsafe extern "C" fn(*mut CppgcPlatformAdapter, u8, usize) -> usize,
    pub get_tracing_controller: unsafe extern "C" fn(*mut CppgcPlatformAdapter) -> *mut TracingController,
}

unsafe extern "C" fn cppgc_platform_adapter_vtable_destroy(p0: *mut CppgcPlatformAdapter) {
    CppgcPlatformAdapter::destroy(p0)
}

unsafe extern "C" fn cppgc_platform_adapter_vtable_delete(p0: *mut CppgcPlatformAdapter) {
    CppgcPlatformAdapter::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn cppgc_platform_adapter_vtable_get_page_allocator(
    p0: *mut CppgcPlatformAdapter,
) -> *mut PageAllocator {
    CppgcPlatformAdapter::get_page_allocator(p0)
}

unsafe extern "C" fn cppgc_platform_adapter_vtable_monotonically_increasing_time(p0: *mut CppgcPlatformAdapter) -> f64 {
    CppgcPlatformAdapter::monotonically_increasing_time(p0)
}

unsafe extern "C" fn cppgc_platform_adapter_vtable_get_foreground_task_runner(
    p0: *mut CppgcPlatformAdapter,
) -> shared_ptr<TaskRunner> {
    platform::Platform::get_foreground_task_runner(p0 as *mut platform::Platform)
}

unsafe extern "C" fn cppgc_platform_adapter_vtable_get_foreground_task_runner_2(
    p0: *mut CppgcPlatformAdapter,
    p1: u8,
) -> shared_ptr<TaskRunner> {
    CppgcPlatformAdapter::get_foreground_task_runner(p0, TaskPriority::from_raw(p1))
}

unsafe extern "C" fn cppgc_platform_adapter_vtable_post_job(p0: *mut CppgcPlatformAdapter, p1: u8, p2: usize) -> usize {
    rt::same_bytes(CppgcPlatformAdapter::post_job(p0, TaskPriority::from_raw(p1), rt::same_bytes(p2)))
}

unsafe extern "C" fn cppgc_platform_adapter_vtable_get_tracing_controller(
    p0: *mut CppgcPlatformAdapter,
) -> *mut TracingController {
    CppgcPlatformAdapter::get_tracing_controller(p0)
}

pub static CPPGC_PLATFORM_ADAPTER_VTABLE: rt::Const<(rt::VTable<CppgcPlatformAdapterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CppgcPlatformAdapterVtable {
            destroy: cppgc_platform_adapter_vtable_destroy,
            delete: cppgc_platform_adapter_vtable_delete,
            get_page_allocator: cppgc_platform_adapter_vtable_get_page_allocator,
            monotonically_increasing_time: cppgc_platform_adapter_vtable_monotonically_increasing_time,
            get_foreground_task_runner: cppgc_platform_adapter_vtable_get_foreground_task_runner,
            get_foreground_task_runner_2: cppgc_platform_adapter_vtable_get_foreground_task_runner_2,
            post_job: cppgc_platform_adapter_vtable_post_job,
            get_tracing_controller: cppgc_platform_adapter_vtable_get_tracing_controller,
        },
    },));

impl MetricRecorderAdapter {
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
            Recorder::add_main_thread_event(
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
            Recorder::add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_sweep(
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

    pub unsafe fn flush_batched_incremental_events(this: *mut Self) {
        let recorder = Isolate::metrics_recorder(Self::get_isolate(this));
        if !vector::<
            GarbageCollectionFullMainThreadIncrementalMark,
            allocator<GarbageCollectionFullMainThreadIncrementalMark>,
        >::empty(&raw const (*this).incremental_mark_batched_events.events)
        {
            Recorder::add_main_thread_event(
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
            Recorder::add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_sweep(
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
}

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
        let object = receiver.arrow();
        ((**(object as *const *const CustomSpaceStatisticsReceiverVtable)).allocated_bytes)(
            object,
            rt::same_bytes(custom_space_index),
            allocated_bytes,
        );
    }
}

impl CollectCustomSpaceStatisticsAtLastGCTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>::destroy_custom_space_statistics_receiver(&raw mut (*this).receiver);
        vector::<CustomSpaceIndex, allocator<CustomSpaceIndex>>::destroy(&raw mut (*this).custom_spaces);
        Task::destroy(this as *mut Task);
    }
}

impl CollectCustomSpaceStatisticsAtLastGCTask {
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
            let object = HeapBase::platform((*this).heap);
            TaskRunner::post_delayed_task(
                rt::scoped(((**(object as *const *const platform::PlatformVtable)).get_foreground_task_runner)(object))
                    .0
                    .arrow(),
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectCustomSpaceStatisticsAtLastGCTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut CollectCustomSpaceStatisticsAtLastGCTask),
    pub delete: unsafe extern "C" fn(*mut CollectCustomSpaceStatisticsAtLastGCTask),
    pub run: unsafe extern "C" fn(*mut CollectCustomSpaceStatisticsAtLastGCTask),
}

unsafe extern "C" fn collect_custom_space_statistics_at_last_gc_task_vtable_destroy(
    p0: *mut CollectCustomSpaceStatisticsAtLastGCTask,
) {
    CollectCustomSpaceStatisticsAtLastGCTask::destroy(p0)
}

unsafe extern "C" fn collect_custom_space_statistics_at_last_gc_task_vtable_delete(
    p0: *mut CollectCustomSpaceStatisticsAtLastGCTask,
) {
    CollectCustomSpaceStatisticsAtLastGCTask::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn collect_custom_space_statistics_at_last_gc_task_vtable_run(
    p0: *mut CollectCustomSpaceStatisticsAtLastGCTask,
) {
    CollectCustomSpaceStatisticsAtLastGCTask::run(p0)
}

pub static COLLECT_CUSTOM_SPACE_STATISTICS_AT_LAST_GC_TASK_VTABLE: rt::Const<(
    rt::VTable<CollectCustomSpaceStatisticsAtLastGCTaskVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CollectCustomSpaceStatisticsAtLastGCTaskVtable {
        destroy: collect_custom_space_statistics_at_last_gc_task_vtable_destroy,
        delete: collect_custom_space_statistics_at_last_gc_task_vtable_delete,
        run: collect_custom_space_statistics_at_last_gc_task_vtable_run,
    },
},));

impl CppHeap {
    pub unsafe fn collect_custom_space_statistics_at_last_gc(
        this: *mut Self,
        custom_spaces: *mut vector<CustomSpaceIndex, allocator<CustomSpaceIndex>>,
        mut receiver: unique_ptr<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>,
    ) {
        let _receiver = rt::guard(&raw mut receiver);
        if Sweeper::is_sweeping_in_progress(HeapBase::sweeper_mut(this as *mut HeapBase)) {
            let object = HeapBase::platform(this as *mut HeapBase);
            TaskRunner::post_delayed_task(
                rt::scoped(((**(object as *const *const platform::PlatformVtable)).get_foreground_task_runner)(object))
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
}
