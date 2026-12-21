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
    Ptr::new(p0 as *mut u8).sub(offset_of!(CppHeap, base_cpp_heap)).cast::<CppHeap>().destroy()
}

unsafe extern "C" fn cpp_heap_vtable_delete(p0: *mut v8_cppgc::CppHeap) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CppHeap, base_cpp_heap)).cast::<CppHeap>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(offset_of!(CppHeap, base_cpp_heap)).cast::<rt::c_void>());
}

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
        slots: v8_cppgc::CppHeapVtable { destroy: cpp_heap_vtable_destroy, delete: cpp_heap_vtable_delete },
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

pub unsafe fn cpp_heap_create_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_cppgc::CppHeap::create(Ptr::new(i0 as *mut Platform), Ptr::new(i1 as *mut CppHeapCreateParams));
    let w_r = rt::c_words::<unique_ptr<v8_cppgc::CppHeap, default_delete<v8_cppgc::CppHeap>>, 1>(r);
    w_r[0]
}

pub unsafe fn cpp_heap_get_allocation_handle_for_cxx(i0: usize) -> usize {
    let r = v8_cppgc::CppHeap::get_allocation_handle(rt::this(Ptr::new(i0 as *mut v8_cppgc::CppHeap)));
    r.raw() as usize
}

pub unsafe fn cpp_heap_get_heap_handle_for_cxx(i0: usize) -> usize {
    let r = v8_cppgc::CppHeap::get_heap_handle(rt::this(Ptr::new(i0 as *mut v8_cppgc::CppHeap)));
    r.raw() as usize
}

pub unsafe fn cpp_heap_collect_statistics_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_cppgc::CppHeap::collect_statistics(
        rt::this(Ptr::new(i1 as *mut v8_cppgc::CppHeap)),
        Ptr::new(i0 as *mut HeapStatistics),
        DetailLevel::from_raw(i2 as u8),
    );
    i0
}

pub unsafe fn cpp_heap_collect_custom_space_statistics_at_last_gc_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_cppgc::CppHeap::collect_custom_space_statistics_at_last_gc(
        rt::this(Ptr::new(i0 as *mut v8_cppgc::CppHeap)),
        Ptr::new(i1 as *mut vector<CustomSpaceIndex, allocator<CustomSpaceIndex>>),
        rt::from_c_words::<unique_ptr<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>, 1>(
            [i2],
        ),
    );
    0
}

pub unsafe fn cpp_heap_enable_detached_garbage_collections_for_testing_for_cxx(i0: usize) -> usize {
    v8_cppgc::CppHeap::enable_detached_garbage_collections_for_testing(rt::this(Ptr::new(
        i0 as *mut v8_cppgc::CppHeap,
    )));
    0
}

pub unsafe fn cpp_heap_collect_garbage_for_testing_for_cxx(i0: usize, i1: usize) -> usize {
    v8_cppgc::CppHeap::collect_garbage_for_testing(
        rt::this(Ptr::new(i0 as *mut v8_cppgc::CppHeap)),
        EmbedderStackState::from_raw(i1 as i32),
    );
    0
}

pub unsafe fn cpp_heap_collect_garbage_in_young_generation_for_testing_for_cxx(i0: usize, i1: usize) -> usize {
    v8_cppgc::CppHeap::collect_garbage_in_young_generation_for_testing(
        rt::this(Ptr::new(i0 as *mut v8_cppgc::CppHeap)),
        EmbedderStackState::from_raw(i1 as i32),
    );
    0
}

pub unsafe fn cpp_heap_set_force_incremental_sweeping_for_testing_for_cxx(i0: usize, i1: usize) -> usize {
    v8_cppgc::CppHeap::set_force_incremental_sweeping_for_testing(
        rt::this(Ptr::new(i0 as *mut v8_cppgc::CppHeap)),
        i1 as u8 != 0,
    );
    0
}

pub unsafe fn cpp_heap_finish_sweeping_for_testing_for_cxx(i0: usize) -> usize {
    v8_cppgc::CppHeap::finish_sweeping_for_testing(rt::this(Ptr::new(i0 as *mut v8_cppgc::CppHeap)));
    0
}

impl CppgcPlatformAdapter {
    #[inline]
    pub unsafe fn new(platform: Ptr<Platform>) -> Self {
        let mut this = Self {
            base: platform::Platform::new(),
            platform,
            page_allocator: if !Ptr::new(((*platform.cast::<Ptr<PlatformVtable>>()).get_page_allocator)(platform.raw()))
                .is_null()
            {
                Ptr::new(((*platform.cast::<Ptr<PlatformVtable>>()).get_page_allocator)(platform.raw()))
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
    pub unsafe fn monotonically_increasing_time(&self) -> f64 {
        ((*self.platform.cast::<Ptr<PlatformVtable>>()).monotonically_increasing_time)(self.platform.raw())
    }

    #[inline]
    pub unsafe fn get_foreground_task_runner(&self, priority: TaskPriority) -> shared_ptr<TaskRunner> {
        // If no Isolate has been set, there's no task runner to leverage for
        // foreground tasks. In detached mode the original platform handles the
        // task runner retrieval.
        if self.isolate.is_null() && !self.is_in_detached_mode {
            return shared_ptr::from_ptrrtcvoid(Ptr::null());
        }
        rt::same_bytes(((*self.platform.cast::<Ptr<PlatformVtable>>()).get_foreground_task_runner)(
            self.platform.raw(),
            self.isolate.raw(),
            priority as u8,
        ))
    }

    #[inline]
    pub unsafe fn get_tracing_controller(&self) -> Ptr<TracingController> {
        Ptr::new(((*self.platform.cast::<Ptr<PlatformVtable>>()).get_tracing_controller)(self.platform.raw()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcPlatformAdapterVtable {
    pub destroy: unsafe extern "C" fn(*mut CppgcPlatformAdapter),
    pub delete: unsafe extern "C" fn(*mut CppgcPlatformAdapter),
    pub get_page_allocator: unsafe extern "C" fn(*mut CppgcPlatformAdapter) -> *mut PageAllocator,
    pub monotonically_increasing_time: unsafe extern "C" fn(*mut CppgcPlatformAdapter) -> f64,
    pub get_foreground_task_runner: unsafe extern "C" fn(*mut CppgcPlatformAdapter) -> rt::Words<u64, u64>,
    pub get_foreground_task_runner_2: unsafe extern "C" fn(*mut CppgcPlatformAdapter, u8) -> rt::Words<u64, u64>,
    pub post_job: unsafe extern "C" fn(*mut CppgcPlatformAdapter, u8, u64) -> u64,
    pub get_tracing_controller: unsafe extern "C" fn(*mut CppgcPlatformAdapter) -> *mut TracingController,
}

unsafe extern "C" fn cppgc_platform_adapter_vtable_destroy(p0: *mut CppgcPlatformAdapter) { (*p0).destroy() }

unsafe extern "C" fn cppgc_platform_adapter_vtable_delete(p0: *mut CppgcPlatformAdapter) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn cppgc_platform_adapter_vtable_get_page_allocator(
    p0: *mut CppgcPlatformAdapter,
) -> *mut PageAllocator {
    let p_ = (*p0).get_page_allocator();
    p_.raw()
}

unsafe extern "C" fn cppgc_platform_adapter_vtable_monotonically_increasing_time(p0: *mut CppgcPlatformAdapter) -> f64 {
    (*p0).monotonically_increasing_time()
}

unsafe extern "C" fn cppgc_platform_adapter_vtable_get_foreground_task_runner(
    p0: *mut CppgcPlatformAdapter,
) -> rt::Words<u64, u64> {
    rt::same_bytes(Ptr::new(p0 as *mut platform::Platform).get_foreground_task_runner())
}

unsafe extern "C" fn cppgc_platform_adapter_vtable_get_foreground_task_runner_2(
    p0: *mut CppgcPlatformAdapter,
    p1: u8,
) -> rt::Words<u64, u64> {
    rt::same_bytes((*p0).get_foreground_task_runner(TaskPriority::from_raw(p1)))
}

unsafe extern "C" fn cppgc_platform_adapter_vtable_post_job(p0: *mut CppgcPlatformAdapter, p1: u8, p2: u64) -> u64 {
    rt::same_bytes((*p0).post_job(TaskPriority::from_raw(p1), rt::same_bytes(p2)))
}

unsafe extern "C" fn cppgc_platform_adapter_vtable_get_tracing_controller(
    p0: *mut CppgcPlatformAdapter,
) -> *mut TracingController {
    let p_ = (*p0).get_tracing_controller();
    p_.raw()
}

pub static CPPGC_PLATFORM_ADAPTER_VTABLE: rt::Const<(rt::VTable<CppgcPlatformAdapterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
    pub unsafe fn add_main_thread_event_main_thread_incremental_sweep(
        &self,
        cppgc_event: Ptr<MainThreadIncrementalSweep>,
    ) {
        // Incremental sweeping steps are never nested inside V8 sweeping steps, so
        // report to the Recorder directly.
        let recorder = self.get_isolate().metrics_recorder();
        if !recorder.has_embedder_recorder() {
            return;
        }
        self.incremental_sweep_batched_events.events.emplace_back();
        self.incremental_sweep_batched_events.events.back_mut().m().cpp_wall_clock_duration_in_us =
            cppgc_event.duration_us;
        if self.incremental_sweep_batched_events.events.size() == Self::MAX_BATCHED_EVENTS as usize {
            recorder.add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_sweep(
                self.incremental_sweep_batched_events.p(),
                self.get_context_id(),
            );
            self.incremental_sweep_batched_events.assign_move(Ptr::to(
                &mut rt::scoped(GarbageCollectionFullMainThreadBatchedIncrementalSweep { events: vector::new() }).0,
            ));
        }
    }

    pub unsafe fn flush_batched_incremental_events(&self) {
        let recorder = self.get_isolate().metrics_recorder();
        if !self.incremental_mark_batched_events.events.empty() {
            recorder.add_main_thread_event(self.incremental_mark_batched_events.p(), self.get_context_id());
            self.incremental_mark_batched_events.assign_move(Ptr::to(
                &mut rt::scoped(GarbageCollectionFullMainThreadBatchedIncrementalMark { events: vector::new() }).0,
            ));
        }
        if !self.incremental_sweep_batched_events.events.empty() {
            recorder.add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_sweep(
                self.incremental_sweep_batched_events.p(),
                self.get_context_id(),
            );
            self.incremental_sweep_batched_events.assign_move(Ptr::to(
                &mut rt::scoped(GarbageCollectionFullMainThreadBatchedIncrementalSweep { events: vector::new() }).0,
            ));
        }
    }
}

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
        let object = receiver.arrow();
        ((*object.cast::<Ptr<CustomSpaceStatisticsReceiverVtable>>()).allocated_bytes)(
            object.raw(),
            rt::same_bytes(custom_space_index),
            allocated_bytes,
        );
    }
}

impl CollectCustomSpaceStatisticsAtLastGCTask {
    #[inline]
    pub unsafe fn run(&self) {
        let sweeper = self.heap.sweeper_mut();
        if sweeper.perform_sweep_on_mutator_thread(Self::STEP_SIZE_MS, StatsCollectorScopeId::SweepInTaskForStatistics)
        {
            // Sweeping is done.
            report_custom_space_statistics(
                self.heap.raw_heap_mut(),
                Ptr::to(&mut rt::scoped(vector::new_move(self.custom_spaces.p())).0),
                unique_ptr::new_move(self.receiver.p()),
            );
        } else {
            let object = self.heap.platform();
            rt::scoped(rt::same_bytes::<_, shared_ptr<TaskRunner>>(((*object
                .cast::<Ptr<platform::PlatformVtable>>())
            .get_foreground_task_runner)(
                object.raw()
            )))
            .0
            .post_delayed_task(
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
    (*p0).destroy()
}

unsafe extern "C" fn collect_custom_space_statistics_at_last_gc_task_vtable_delete(
    p0: *mut CollectCustomSpaceStatisticsAtLastGCTask,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn collect_custom_space_statistics_at_last_gc_task_vtable_run(
    p0: *mut CollectCustomSpaceStatisticsAtLastGCTask,
) {
    (*p0).run()
}

pub static COLLECT_CUSTOM_SPACE_STATISTICS_AT_LAST_GC_TASK_VTABLE: rt::Const<(
    rt::VTable<CollectCustomSpaceStatisticsAtLastGCTaskVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CollectCustomSpaceStatisticsAtLastGCTaskVtable {
        destroy: collect_custom_space_statistics_at_last_gc_task_vtable_destroy,
        delete: collect_custom_space_statistics_at_last_gc_task_vtable_delete,
        run: collect_custom_space_statistics_at_last_gc_task_vtable_run,
    },
},));

impl CppHeap {
    pub unsafe fn collect_custom_space_statistics_at_last_gc(
        &self,
        custom_spaces: Ptr<vector<CustomSpaceIndex, allocator<CustomSpaceIndex>>>,
        mut receiver: unique_ptr<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>,
    ) {
        let _receiver = rt::guard(receiver.p());
        if self.sweeper_mut().is_sweeping_in_progress() {
            let object = self.platform();
            rt::scoped(rt::same_bytes::<_, shared_ptr<TaskRunner>>(((*object
                .cast::<Ptr<platform::PlatformVtable>>())
            .get_foreground_task_runner)(
                object.raw()
            )))
            .0
            .post_delayed_task(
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
}
