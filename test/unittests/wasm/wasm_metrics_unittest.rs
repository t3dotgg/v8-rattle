// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-metrics-unittest.cc

use std::ptr;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, MaybeLocal};
use crate::include::v8_maybe::New;
use crate::include::v8_metrics::{
    GarbageCollectionFullCycle, GarbageCollectionFullMainThreadBatchedIncrementalMark,
    GarbageCollectionFullMainThreadBatchedIncrementalSweep, GarbageCollectionFullMainThreadIncrementalMark,
    GarbageCollectionFullMainThreadIncrementalSweep, GarbageCollectionYoungCycle, Recorder, RecorderContextId,
    WasmModuleCompiled, WasmModuleDecoded, WasmModuleInstantiated, WasmModulesPerIsolate,
};
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, IdleTask, JobHandle, JobTask, PageAllocator, Platform,
    ScopedBlockingCall, ScopedBoostablePriority, Task, TaskPriority, TaskRunner, ThreadIsolatedAllocator,
    TracingController,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    NewWithIsolateAndState, NewWithTask, UniquePtrWasmMetricsTestAsyncTestEventMetricsTest,
    UniquePtrWasmMetricsTestStreamingTestEventMetricsTest, UniquePtrWasmMetricsTestSyncTestEventMetricsTest, allocator,
    default_delete, make_shared, make_shared_with_4_args, make_unique, make_unique_with_args_move, shared_ptr,
    unique_ptr,
};
use crate::lib::queue::QueueTask;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::unordered_set::UnorderedSetMockJobHandle;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_eq, check_eq_2, check_le, check_lt_2, check_not_null, unreachable, v8_fatal};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::ThreadTicks;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_zone_buffer};
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::new_default_job_handle;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::objects::Object;
use crate::src::objects::union::JSAny;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::{CompilationResultResolver, InstantiationResultResolver, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmModuleObject};
use crate::src::wasm::wasm_opcodes::{EXPR_END, EXPR_I32_CONST};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_304_VALUE, SOURCE_LOCATION_IMPL_528_VALUE, SOURCE_LOCATION_IMPL_612_VALUE,
    SOURCE_LOCATION_IMPL_619_VALUE, SOURCE_LOCATION_IMPL_87_VALUE,
};
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_bool;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin_2;
use crate::test_::unittests::test_utils::{CountersMode, TestWithPlatform, WithIsolateMixin, WithIsolateScopeMixin};
use crate::test_::unittests::wasm::wasm_runner::WasmUninitializedTestBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform {
    pub base: Platform,
    pub default_platform: Ptr<Platform>,
    pub no_memory_reducer: FlagScope<bool>,
    pub task_runner: shared_ptr<MockPlatformMockTaskRunner>,
    pub job_handles: UnorderedSetMockJobHandle,
}

rt::derives!(MockPlatform, base: Platform);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatformMockTaskRunner {
    pub base: TaskRunner,
    pub tasks_lock: Mutex,
    /// We do not execute tasks concurrently, so we only need one list of tasks.
    pub tasks: QueueTask,
}

rt::derives!(MockPlatformMockTaskRunner, base: TaskRunner);

impl MockPlatformMockTaskRunner {
    #[inline]
    pub unsafe fn post_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        let _lock_scope = rt::scoped(MutexGuard::new(self.tasks_lock.p()));
        self.tasks.push(task.p());
    }

    #[inline]
    pub unsafe fn post_non_nestable_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.post_task(
            unique_ptr::new_move(task.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_304_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn post_delayed_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.post_task(
            unique_ptr::new_move(task.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_619_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn post_non_nestable_delayed_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.post_task(
            unique_ptr::new_move(task.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_87_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn post_idle_task_impl(
        &self,
        mut task: unique_ptr<IdleTask, default_delete<IdleTask>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        unreachable!()
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(&self) -> bool { false }

    #[inline]
    pub unsafe fn non_nestable_tasks_enabled(&self) -> bool { true }

    #[inline]
    pub unsafe fn non_nestable_delayed_tasks_enabled(&self) -> bool { true }

    #[inline]
    pub unsafe fn execute_tasks(&self) {
        rt::scoped!(QueueTask, tasks = QueueTask::new());
        loop {
            {
                let _lock_scope = rt::scoped(MutexGuard::new(self.tasks_lock.p()));
                tasks.swap(self.tasks.p());
            }
            if tasks.empty() {
                break;
            }
            while !tasks.empty() {
                rt::scoped!(unique_ptr<Task, default_delete<Task>>, task = unique_ptr::new_move(tasks.front::<64>()));
                tasks.pop::<64>();
                task.run();
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatformMockTaskRunnerVtable {
    pub idle_tasks_enabled: unsafe fn(*mut MockPlatformMockTaskRunner) -> bool,
    pub non_nestable_tasks_enabled: unsafe fn(*const MockPlatformMockTaskRunner) -> bool,
    pub non_nestable_delayed_tasks_enabled: unsafe fn(*const MockPlatformMockTaskRunner) -> bool,
    pub destroy: unsafe fn(*mut MockPlatformMockTaskRunner),
    pub delete: unsafe fn(*mut MockPlatformMockTaskRunner),
    pub post_task_impl: unsafe fn(*mut MockPlatformMockTaskRunner, usize, *const SourceLocation),
    pub post_non_nestable_task_impl: unsafe fn(*mut MockPlatformMockTaskRunner, usize, *const SourceLocation),
    pub post_delayed_task_impl: unsafe fn(*mut MockPlatformMockTaskRunner, usize, f64, *const SourceLocation),
    pub post_non_nestable_delayed_task_impl:
        unsafe fn(*mut MockPlatformMockTaskRunner, usize, f64, *const SourceLocation),
    pub post_idle_task_impl: unsafe fn(*mut MockPlatformMockTaskRunner, usize, *const SourceLocation),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatformMockJobHandle {
    pub base: JobHandle,
    pub orig_handle: unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub platform: Ptr<MockPlatform>,
}

rt::derives!(MockPlatformMockJobHandle, base: JobHandle);

impl MockPlatformMockJobHandle {
    #[inline]
    pub unsafe fn new(
        mut orig_handle: unique_ptr<JobHandle, default_delete<JobHandle>>,
        platform: Ptr<MockPlatform>,
    ) -> Self {
        let _orig_handle = rt::guard(orig_handle.p());
        let mut this = Self { base: JobHandle::new(), orig_handle: unique_ptr::new_move(orig_handle.p()), platform };
        this.vptr = Ptr::new(rt::table!(MOCK_PLATFORM_MOCK_JOB_HANDLE_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MockPlatformMockJobHandleVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MOCK_PLATFORM_MOCK_JOB_HANDLE_VTABLE));
        if !self.platform.is_null() {
            self.platform.job_handles.erase_value(Ptr::to(&mut { self.p() }));
        }
        self.orig_handle.destroy::<(), (), (), ()>();
        JobHandle::destroy(self);
    }

    #[inline]
    pub unsafe fn reset_platform(&self) { self.m().platform = Ptr::null(); }

    #[inline]
    pub unsafe fn notify_concurrency_increase(&self) { self.orig_handle.notify_concurrency_increase(); }

    #[inline]
    pub unsafe fn join(&self) { self.orig_handle.join(); }

    #[inline]
    pub unsafe fn cancel(&self) { self.orig_handle.cancel(); }

    #[inline]
    pub unsafe fn cancel_and_detach(&self) { self.orig_handle.cancel_and_detach(); }

    #[inline]
    pub unsafe fn is_valid(&self) -> bool { self.orig_handle.is_valid() }

    #[inline]
    pub unsafe fn is_active(&self) -> bool { self.orig_handle.is_active() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatformMockJobHandleVtable {
    pub destroy: unsafe fn(*mut MockPlatformMockJobHandle),
    pub delete: unsafe fn(*mut MockPlatformMockJobHandle),
    pub notify_concurrency_increase: unsafe fn(*mut MockPlatformMockJobHandle),
    pub join: unsafe fn(*mut MockPlatformMockJobHandle),
    pub cancel: unsafe fn(*mut MockPlatformMockJobHandle),
    pub cancel_and_detach: unsafe fn(*mut MockPlatformMockJobHandle),
    pub is_active: unsafe fn(*mut MockPlatformMockJobHandle) -> bool,
    pub is_valid: unsafe fn(*mut MockPlatformMockJobHandle) -> bool,
    pub update_priority_enabled: unsafe fn(*const MockPlatformMockJobHandle) -> bool,
    pub update_priority: unsafe fn(*mut MockPlatformMockJobHandle, u8),
}

impl MockPlatform {
    #[inline]
    pub unsafe fn construct(&self, default_platform: Ptr<Platform>) {
        *self.p().cast::<Platform>().m() = Platform::new();
        self.m().vptr = Ptr::new(rt::table!(MOCK_PLATFORM_VTABLE));
        self.m().default_platform = default_platform;
        self.no_memory_reducer.construct(V8_FLAGS.p().memory_reducer.p(), false);
        self.m().task_runner = make_shared::<MockPlatformMockTaskRunner>();
        self.m().job_handles = UnorderedSetMockJobHandle::new();
        check_not_null!(self.default_platform, c"(default_platform_) != nullptr");
        V8::set_platform_for_testing(self.p().cast());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        let begin = self.job_handles.begin_mut();
        let end = self.job_handles.end_mut();
        while ne_hash_const_iterator(begin, end) {
            let job_handle = *begin.deref();
            job_handle.reset_platform();
            begin.inc();
        }
        if V8::get_current_platform() == self.p().cast() {
            V8::set_platform_for_testing(self.default_platform);
        }
        self.job_handles.destroy();
        self.task_runner.destroy();
        self.no_memory_reducer.destroy();
        Platform::destroy(self);
    }

    #[inline]
    pub unsafe fn get_page_allocator(&self) -> Ptr<PageAllocator> { self.default_platform.dyn_get_page_allocator() }

    #[inline]
    pub unsafe fn on_critical_memory_pressure(&self) { self.default_platform.dyn_on_critical_memory_pressure(); }

    #[inline]
    pub unsafe fn number_of_worker_threads(&self) -> i32 { self.default_platform.number_of_worker_threads() }

    #[inline]
    pub unsafe fn create_job_impl(
        &self,
        priority: TaskPriority,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
        location: Ptr<SourceLocation>,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        let _job_task = rt::guard(job_task.p());
        rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, orig_job_handle = new_default_job_handle(self.p().cast(), priority, unique_ptr::new_move(job_task.p()), 1));
        rt::scoped!(unique_ptr<MockPlatformMockJobHandle, default_delete<MockPlatformMockJobHandle>>, job_handle = make_unique_with_args_move::<MockPlatformMockJobHandle, _, _, _>(orig_job_handle.p(), Ptr::to(&mut { self.p() })));
        self.job_handles.insert(Ptr::to(&mut job_handle.get()));
        unique_ptr::<JobHandle, default_delete<JobHandle>>::from_unique_ptr(job_handle.p())
    }

    #[inline]
    pub unsafe fn get_foreground_task_runner(&self, isolate: Ptr<Isolate>, p2: TaskPriority) -> shared_ptr<TaskRunner> {
        shared_ptr::from_shared_ptr_copy(self.task_runner)
    }

    #[inline]
    pub unsafe fn post_task_on_worker_thread_impl(
        &self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.task_runner.post_task(
            unique_ptr::new_move(task.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_612_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn post_delayed_task_on_worker_thread_impl(
        &self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.default_platform.post_delayed_task_on_worker_thread(
            priority,
            unique_ptr::new_move(task.p()),
            delay_in_seconds,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_528_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn monotonically_increasing_time(&self) -> f64 { self.default_platform.monotonically_increasing_time() }

    #[inline]
    pub unsafe fn current_clock_time_millis(&self) -> f64 { self.default_platform.current_clock_time_millis() }

    #[inline]
    pub unsafe fn idle_tasks_enabled(&self, isolate: Ptr<Isolate>) -> bool { false }

    #[inline]
    pub unsafe fn get_tracing_controller(&self) -> Ptr<TracingController> {
        self.default_platform.get_tracing_controller()
    }

    #[inline]
    pub unsafe fn get_thread_isolated_allocator(&self) -> Ptr<ThreadIsolatedAllocator> {
        self.default_platform.dyn_get_thread_isolated_allocator()
    }

    #[inline]
    pub unsafe fn execute_tasks(&self) { self.task_runner.execute_tasks(); }
}

impl MockPlatformMockTaskRunner {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<TaskRunner>().m() = TaskRunner::new();
        self.m().vptr = Ptr::new(rt::table!(MOCK_PLATFORM_MOCK_TASK_RUNNER_VTABLE));
        self.tasks_lock.construct();
        self.m().tasks = QueueTask::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.tasks.destroy::<64, 64>();
        self.tasks_lock.destroy();
        TaskRunner::destroy(self);
    }
}

pub static MOCK_PLATFORM_MOCK_TASK_RUNNER_VTABLE: rt::Const<(rt::VTable<MockPlatformMockTaskRunnerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MockPlatformMockTaskRunnerVtable {
            idle_tasks_enabled: |p0| unsafe { (*p0).idle_tasks_enabled() },
            non_nestable_tasks_enabled: |p0| unsafe { (*p0).non_nestable_tasks_enabled() },
            non_nestable_delayed_tasks_enabled: |p0| unsafe { (*p0).non_nestable_delayed_tasks_enabled() },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            post_task_impl: |p0, p1, p2| unsafe { (*p0).post_task_impl(rt::same_bytes(p1), Ptr::new(p2)) },
            post_non_nestable_task_impl: |p0, p1, p2| unsafe {
                (*p0).post_non_nestable_task_impl(rt::same_bytes(p1), Ptr::new(p2))
            },
            post_delayed_task_impl: |p0, p1, p2, p3| unsafe {
                (*p0).post_delayed_task_impl(rt::same_bytes(p1), p2, Ptr::new(p3))
            },
            post_non_nestable_delayed_task_impl: |p0, p1, p2, p3| unsafe {
                (*p0).post_non_nestable_delayed_task_impl(rt::same_bytes(p1), p2, Ptr::new(p3))
            },
            post_idle_task_impl: |p0, p1, p2| unsafe { (*p0).post_idle_task_impl(rt::same_bytes(p1), Ptr::new(p2)) },
        },
    },));

pub static MOCK_PLATFORM_MOCK_JOB_HANDLE_VTABLE: rt::Const<(rt::VTable<MockPlatformMockJobHandleVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MockPlatformMockJobHandleVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            notify_concurrency_increase: |p0| unsafe { (*p0).notify_concurrency_increase() },
            join: |p0| unsafe { (*p0).join() },
            cancel: |p0| unsafe { (*p0).cancel() },
            cancel_and_detach: |p0| unsafe { (*p0).cancel_and_detach() },
            is_active: |p0| unsafe { (*p0).is_active() },
            is_valid: |p0| unsafe { (*p0).is_valid() },
            update_priority_enabled: |p0| unsafe { Ptr::new(p0 as *mut JobHandle).update_priority_enabled() },
            update_priority: |p0, p1| unsafe {
                Ptr::new(p0 as *mut JobHandle).update_priority(TaskPriority::from_raw(p1))
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatformVtable {
    pub destroy: unsafe fn(*mut MockPlatform),
    pub delete: unsafe fn(*mut MockPlatform),
    pub get_page_allocator: unsafe fn(*mut MockPlatform) -> *mut PageAllocator,
    pub get_thread_isolated_allocator: unsafe fn(*mut MockPlatform) -> *mut ThreadIsolatedAllocator,
    pub get_zero_segment_size: unsafe fn(*mut MockPlatform) -> usize,
    pub on_critical_memory_pressure: unsafe fn(*mut MockPlatform),
    pub number_of_worker_threads: unsafe fn(*mut MockPlatform) -> i32,
    pub get_foreground_task_runner: unsafe fn(*mut MockPlatform, *mut Isolate, u8) -> shared_ptr<TaskRunner>,
    pub idle_tasks_enabled: unsafe fn(*mut MockPlatform, *mut Isolate) -> bool,
    pub create_boostable_priority_scope:
        unsafe fn(*mut MockPlatform) -> unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>,
    pub create_blocking_scope:
        unsafe fn(*mut MockPlatform, i32) -> unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>>,
    pub monotonically_increasing_time: unsafe fn(*mut MockPlatform) -> f64,
    pub current_clock_time_milliseconds: unsafe fn(*mut MockPlatform) -> isize,
    pub current_clock_time_millis: unsafe fn(*mut MockPlatform) -> f64,
    pub current_clock_time_milliseconds_high_resolution: unsafe fn(*mut MockPlatform) -> f64,
    pub get_stack_trace_printer: unsafe fn(*mut MockPlatform) -> Option<unsafe fn()>,
    pub get_tracing_controller: unsafe fn(*mut MockPlatform) -> *mut TracingController,
    pub dump_without_crashing: unsafe fn(*mut MockPlatform),
    pub get_high_allocation_throughput_observer: unsafe fn(*mut MockPlatform) -> *mut HighAllocationThroughputObserver,
    pub create_job_impl: unsafe fn(
        *mut MockPlatform,
        u8,
        usize,
        *const SourceLocation,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub post_task_on_worker_thread_impl: unsafe fn(*mut MockPlatform, u8, usize, *const SourceLocation),
    pub post_delayed_task_on_worker_thread_impl: unsafe fn(*mut MockPlatform, u8, usize, f64, *const SourceLocation),
}

pub static MOCK_PLATFORM_VTABLE: rt::Const<(rt::VTable<MockPlatformVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MockPlatformVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_page_allocator: |p0| unsafe {
            let p_ = (*p0).get_page_allocator();
            p_.raw()
        },
        get_thread_isolated_allocator: |p0| unsafe {
            let p_ = (*p0).get_thread_isolated_allocator();
            p_.raw()
        },
        get_zero_segment_size: |p0| unsafe { Ptr::new(p0 as *mut Platform).get_zero_segment_size() },
        on_critical_memory_pressure: |p0| unsafe { (*p0).on_critical_memory_pressure() },
        number_of_worker_threads: |p0| unsafe { (*p0).number_of_worker_threads() },
        get_foreground_task_runner: |p0, p1, p2| unsafe {
            (*p0).get_foreground_task_runner(Ptr::new(p1), TaskPriority::from_raw(p2))
        },
        idle_tasks_enabled: |p0, p1| unsafe { (*p0).idle_tasks_enabled(Ptr::new(p1)) },
        create_boostable_priority_scope: |p0| unsafe {
            Ptr::new(p0 as *mut Platform).create_boostable_priority_scope()
        },
        create_blocking_scope: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Platform).create_blocking_scope(BlockingType::from_raw(p1))
        },
        monotonically_increasing_time: |p0| unsafe { (*p0).monotonically_increasing_time() },
        current_clock_time_milliseconds: |p0| unsafe {
            Ptr::new(p0 as *mut Platform).current_clock_time_milliseconds()
        },
        current_clock_time_millis: |p0| unsafe { (*p0).current_clock_time_millis() },
        current_clock_time_milliseconds_high_resolution: |p0| unsafe {
            Ptr::new(p0 as *mut Platform).current_clock_time_milliseconds_high_resolution()
        },
        get_stack_trace_printer: |p0| unsafe { Ptr::new(p0 as *mut Platform).get_stack_trace_printer() },
        get_tracing_controller: |p0| unsafe {
            let p_ = (*p0).get_tracing_controller();
            p_.raw()
        },
        dump_without_crashing: |p0| unsafe { Ptr::new(p0 as *mut Platform).dump_without_crashing() },
        get_high_allocation_throughput_observer: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Platform).get_high_allocation_throughput_observer();
            p_.raw()
        },
        create_job_impl: |p0, p1, p2, p3| unsafe {
            (*p0).create_job_impl(TaskPriority::from_raw(p1), rt::same_bytes(p2), Ptr::new(p3))
        },
        post_task_on_worker_thread_impl: |p0, p1, p2, p3| unsafe {
            (*p0).post_task_on_worker_thread_impl(TaskPriority::from_raw(p1), rt::same_bytes(p2), Ptr::new(p3))
        },
        post_delayed_task_on_worker_thread_impl: |p0, p1, p2, p3, p4| unsafe {
            (*p0).post_delayed_task_on_worker_thread_impl(
                TaskPriority::from_raw(p1),
                rt::same_bytes(p2),
                p3,
                Ptr::new(p4),
            )
        },
    },
},));

rt::forward!(MockPlatformMockJobHandle as NewWithTask<unique_ptr<JobHandle, default_delete<JobHandle>>, Ptr<MockPlatform>>: new(orig_handle: unique_ptr<JobHandle, default_delete<JobHandle>>, platform: Ptr<MockPlatform>) -> Self = Self::new);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompilationStatus {
    Pending,
    Finished,
    Failed,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstantiateResolver {
    pub base: InstantiationResultResolver,
    pub isolate: Ptr<isolate::Isolate>,
    pub status: Ptr<CompilationStatus>,
    pub error_message: Ptr<string>,
}

rt::derives!(InstantiateResolver, base: InstantiationResultResolver);

impl InstantiateResolver {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<InstantiateResolverVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { InstantiationResultResolver::destroy(self); }

    #[inline]
    pub unsafe fn new(
        isolate: Ptr<isolate::Isolate>,
        status: Ptr<CompilationStatus>,
        error_message: Ptr<string>,
    ) -> Self {
        let mut this = Self { base: InstantiationResultResolver::new(), isolate, status, error_message };
        this.vptr = Ptr::new(rt::table!(INSTANTIATE_RESOLVER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn on_instantiation_succeeded(&self, instance: DirectHandle<WasmInstanceObject>) {
        *self.status.m() = CompilationStatus::Finished;
    }

    #[inline]
    pub unsafe fn on_instantiation_failed(&self, error_reason: DirectHandle<JSAny, Handle<JSAny>>) {
        *self.status.m() = CompilationStatus::Failed;
        let str_ = Object::to_string_js_any_direct_handle(self.isolate, error_reason).to_handle_checked();
        self.error_message.assign_str(rt::scoped(str_.to_c_string(Ptr::null())).0.get());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstantiateResolverVtable {
    pub on_instantiation_succeeded: unsafe fn(*mut InstantiateResolver, usize),
    pub on_instantiation_failed: unsafe fn(*mut InstantiateResolver, usize),
    pub destroy: unsafe fn(*mut InstantiateResolver),
    pub delete: unsafe fn(*mut InstantiateResolver),
}

pub static INSTANTIATE_RESOLVER_VTABLE: rt::Const<(rt::VTable<InstantiateResolverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InstantiateResolverVtable {
            on_instantiation_succeeded: |p0, p1| unsafe { (*p0).on_instantiation_succeeded(rt::same_bytes(p1)) },
            on_instantiation_failed: |p0, p1| unsafe { (*p0).on_instantiation_failed(rt::same_bytes(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileResolver {
    pub base: CompilationResultResolver,
    pub status: Ptr<CompilationStatus>,
    pub error_message: Ptr<string>,
    pub isolate: Ptr<isolate::Isolate>,
    pub native_module: Ptr<CppGCManagedPtr<NativeModule>>,
}

rt::derives!(CompileResolver, base: CompilationResultResolver);

impl CompileResolver {
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<CompileResolverVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CompilationResultResolver::destroy(self); }

    #[inline]
    pub unsafe fn new(
        status: Ptr<CompilationStatus>,
        error_message: Ptr<string>,
        isolate: Ptr<isolate::Isolate>,
        native_module: Ptr<CppGCManagedPtr<NativeModule>>,
    ) -> Self {
        let mut this = Self { base: CompilationResultResolver::new(), status, error_message, isolate, native_module };
        this.vptr = Ptr::new(rt::table!(COMPILE_RESOLVER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn on_compilation_succeeded(&self, module: DirectHandle<WasmModuleObject>) {
        if !module.is_null() {
            self.native_module.assign_move(Ptr::to(&mut rt::scoped(module.native_module()).0));
            get_wasm_engine().async_instantiate(
                self.isolate,
                unique_ptr::<InstantiationResultResolver, default_delete<InstantiationResultResolver>>::from_unique_ptr(
                    Ptr::to(
                        &mut rt::scoped(make_unique::<
                            _,
                            unique_ptr<InstantiateResolver, default_delete<InstantiateResolver>>,
                        >(InstantiateResolver::new(
                            self.isolate,
                            self.status,
                            self.error_message,
                        )))
                        .0,
                    ),
                ),
                module,
                MaybeDirectHandle::new(),
            );
        }
    }

    #[inline]
    pub unsafe fn on_compilation_failed(&self, error_reason: DirectHandle<JSAny, Handle<JSAny>>) {
        *self.status.m() = CompilationStatus::Failed;
        let str_ = Object::to_string_js_any_direct_handle(self.isolate, error_reason).to_handle_checked();
        self.error_message.assign_str(rt::scoped(str_.to_c_string(Ptr::null())).0.get());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileResolverVtable {
    pub on_compilation_succeeded: unsafe fn(*mut CompileResolver, usize),
    pub on_compilation_failed: unsafe fn(*mut CompileResolver, usize),
    pub destroy: unsafe fn(*mut CompileResolver),
    pub delete: unsafe fn(*mut CompileResolver),
}

pub static COMPILE_RESOLVER_VTABLE: rt::Const<(rt::VTable<CompileResolverVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompileResolverVtable {
        on_compilation_succeeded: |p0, p1| unsafe { (*p0).on_compilation_succeeded(rt::same_bytes(p1)) },
        on_compilation_failed: |p0, p1| unsafe { (*p0).on_compilation_failed(rt::same_bytes(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(CompileResolver as NewWithIsolateAndState<Ptr<CompilationStatus>, Ptr<string>, Ptr<isolate::Isolate>, Ptr<CppGCManagedPtr<NativeModule>>>: new(status: Ptr<CompilationStatus>, error_message: Ptr<string>, isolate: Ptr<isolate::Isolate>, native_module: Ptr<CppGCManagedPtr<NativeModule>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithMockPlatformMixin {
    pub base: WasmUninitializedTestBase,
    pub mock_platform: MockPlatform,
}

rt::derives!(WithMockPlatformMixin, base: WasmUninitializedTestBase);

impl WithMockPlatformMixin {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_MOCK_PLATFORM_MIXIN_VTABLE));
        self.mock_platform.destroy();
        WasmUninitializedTestBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        WasmUninitializedTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_MOCK_PLATFORM_MIXIN_VTABLE));
        self.mock_platform.construct(TestWithPlatform::platform(self));
    }

    #[inline]
    pub unsafe fn tear_down(&self) {
        // Restore default_platform before ~IsolateWrapper() calls
        // v8::platform::pump_message_loop.
        if V8::get_current_platform() == self.mock_platform.p().cast() {
            V8::set_platform_for_testing(TestWithPlatform::platform(self));
        }
        Test::tear_down(self);
    }

    #[inline]
    pub unsafe fn mock_platform(&self) -> Ptr<MockPlatform> { self.mock_platform.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithMockPlatformMixinVtable {
    pub destroy: unsafe fn(*mut WithMockPlatformMixin),
    pub delete: unsafe fn(*mut WithMockPlatformMixin),
    pub set_up: unsafe fn(*mut WithMockPlatformMixin),
    pub tear_down: unsafe fn(*mut WithMockPlatformMixin),
    pub test_body: unsafe fn(*mut WithMockPlatformMixin),
    pub setup: unsafe fn(*mut WithMockPlatformMixin) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_MOCK_PLATFORM_MIXIN_VTABLE: rt::Const<(rt::VTable<WithMockPlatformMixinVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithMockPlatformMixinVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { (*p0).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricsRecorder {
    pub base: Recorder,
    pub module_decoded: vector<WasmModuleDecoded, allocator<WasmModuleDecoded>>,
    pub module_compiled: vector<WasmModuleCompiled, allocator<WasmModuleCompiled>>,
    pub module_instantiated: vector<WasmModuleInstantiated, allocator<WasmModuleInstantiated>>,
}

rt::derives!(MetricsRecorder, base: Recorder);

impl MetricsRecorder {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: Recorder::new(),
            module_decoded: vector::new(),
            module_compiled: vector::new(),
            module_instantiated: vector::new(),
        };
        this.vptr = Ptr::new(rt::table!(METRICS_RECORDER_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<MetricsRecorderVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(METRICS_RECORDER_VTABLE));
        self.module_instantiated.destroy();
        self.module_compiled.destroy();
        self.module_decoded.destroy();
        Recorder::destroy(self);
    }
}

rt::forward!(MetricsRecorder as New: new() -> Self = Self::new);

impl MetricsRecorder {
    #[inline]
    pub unsafe fn add_main_thread_event(&self, event: Ptr<WasmModuleDecoded>, id: RecorderContextId) {
        check!(!id.is_empty(), c"!id.IsEmpty()");
        self.module_decoded.emplace_back_with_arg::<Ptr<WasmModuleDecoded>, _>(event);
    }

    #[inline]
    pub unsafe fn add_main_thread_event_wasm_module_compiled(
        &self,
        event: Ptr<WasmModuleCompiled>,
        id: RecorderContextId,
    ) {
        check!(!id.is_empty(), c"!id.IsEmpty()");
        self.module_compiled.emplace_back_with_arg::<Ptr<WasmModuleCompiled>, _>(event);
    }

    #[inline]
    pub unsafe fn add_main_thread_event_wasm_module_instantiated(
        &self,
        event: Ptr<WasmModuleInstantiated>,
        id: RecorderContextId,
    ) {
        check!(!id.is_empty(), c"!id.IsEmpty()");
        self.module_instantiated.emplace_back_with_arg::<Ptr<WasmModuleInstantiated>, _>(event);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricsRecorderVtable {
    pub destroy: unsafe fn(*mut MetricsRecorder),
    pub delete: unsafe fn(*mut MetricsRecorder),
    pub add_main_thread_event: unsafe fn(*mut MetricsRecorder, *const GarbageCollectionFullCycle, usize),
    pub add_main_thread_event_2:
        unsafe fn(*mut MetricsRecorder, *const GarbageCollectionFullMainThreadIncrementalMark, usize),
    pub add_main_thread_event_3:
        unsafe fn(*mut MetricsRecorder, *const GarbageCollectionFullMainThreadBatchedIncrementalMark, usize),
    pub add_main_thread_event_4:
        unsafe fn(*mut MetricsRecorder, *const GarbageCollectionFullMainThreadIncrementalSweep, usize),
    pub add_main_thread_event_5:
        unsafe fn(*mut MetricsRecorder, *const GarbageCollectionFullMainThreadBatchedIncrementalSweep, usize),
    pub add_main_thread_event_6: unsafe fn(*mut MetricsRecorder, *const GarbageCollectionYoungCycle, usize),
    pub add_main_thread_event_7: unsafe fn(*mut MetricsRecorder, *const WasmModuleDecoded, usize),
    pub add_main_thread_event_8: unsafe fn(*mut MetricsRecorder, *const WasmModuleCompiled, usize),
    pub add_main_thread_event_9: unsafe fn(*mut MetricsRecorder, *const WasmModuleInstantiated, usize),
    pub add_thread_safe_event: unsafe fn(*mut MetricsRecorder, *const WasmModulesPerIsolate),
    pub notify_isolate_disposal: unsafe fn(*mut MetricsRecorder),
}

pub static METRICS_RECORDER_VTABLE: rt::Const<(rt::VTable<MetricsRecorderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MetricsRecorderVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        add_main_thread_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Recorder).add_main_thread_event(Ptr::new(p1), rt::same_bytes(p2))
        },
        add_main_thread_event_2: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Recorder).add_main_thread_event_garbage_collection_full_main_thread_incremental_mark(
                Ptr::new(p1),
                rt::same_bytes(p2),
            )
        },
        add_main_thread_event_3: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Recorder)
                .add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_mark(
                    Ptr::new(p1),
                    rt::same_bytes(p2),
                )
        },
        add_main_thread_event_4: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Recorder).add_main_thread_event_garbage_collection_full_main_thread_incremental_sweep(
                Ptr::new(p1),
                rt::same_bytes(p2),
            )
        },
        add_main_thread_event_5: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Recorder)
                .add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_sweep(
                    Ptr::new(p1),
                    rt::same_bytes(p2),
                )
        },
        add_main_thread_event_6: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Recorder)
                .add_main_thread_event_garbage_collection_young_cycle(Ptr::new(p1), rt::same_bytes(p2))
        },
        add_main_thread_event_7: |p0, p1, p2| unsafe { (*p0).add_main_thread_event(Ptr::new(p1), rt::same_bytes(p2)) },
        add_main_thread_event_8: |p0, p1, p2| unsafe {
            (*p0).add_main_thread_event_wasm_module_compiled(Ptr::new(p1), rt::same_bytes(p2))
        },
        add_main_thread_event_9: |p0, p1, p2| unsafe {
            (*p0).add_main_thread_event_wasm_module_instantiated(Ptr::new(p1), rt::same_bytes(p2))
        },
        add_thread_safe_event: |p0, p1| unsafe { Ptr::new(p0 as *mut Recorder).add_thread_safe_event(Ptr::new(p1)) },
        notify_isolate_disposal: |p0| unsafe { Ptr::new(p0 as *mut Recorder).notify_isolate_disposal() },
    },
},));

pub unsafe fn run_compile_test_event_metrics(platform: Ptr<MockPlatform>, isolate: Ptr<isolate::Isolate>) {
    if V8_FLAGS.memory_balancer.to_value() {
        return;
    }
    rt::object!(no_wasm_dynamic_tiering = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_dynamic_tiering.p(), false));
    rt::scoped!(shared_ptr<MetricsRecorder>, recorder = make_shared::<MetricsRecorder>());
    isolate
        .cast::<Isolate>()
        .set_metrics_recorder(Ptr::to(&mut rt::scoped(<shared_ptr<Recorder>>::from_shared_ptr_copy(recorder)).0));
    ThreadTicks::is_supported();
    let sigs = rt::room!(TestSignatures);
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(zone = Zone::construct(allocator, c"RunCompile_TestEventMetrics".p()));
    let builder = zone.make_wasm_module_builder(zone);
    let f = builder.add_function(TestSignatures::i_v());
    f.builder().add_export(string_view::of(c"main"), f);
    f.emit_code(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((0i32 >> 7) & ((1 << 7) - 1)) as u8,
        EXPR_END as u8,
    ]));
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    builder.write_to(buffer.p());
    let enabled_features = WasmEnabledFeatures::from_isolate(isolate);
    let mut status = CompilationStatus::Pending;
    rt::scoped!(string, error_message = string::new());
    rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = CppGCManagedPtr::<NativeModule>::new());
    rt::local!(bytes, UniqueArray<u8>);
    {
        rt::object!(UniqueArray<u8>, t = unique_copy_of_zone_buffer(buffer.p()));
        bytes.construct_2(t);
    }
    let _bytes = rt::guard(bytes);
    {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_3, shared_ptr<CompileResolver>);
        rt::temp!(t_2, UniqueArray<u8>);
        get_wasm_engine().async_compile(
            isolate,
            enabled_features,
            {
                *t.p().m() = CompileTimeImports::new();
                t.live()
            },
            shared_ptr::from_shared_ptr::<CompileResolver>({
                *t_3.p().m() = make_shared_with_4_args::<
                    _,
                    Ptr<string>,
                    Ptr<Ptr<isolate::Isolate>>,
                    Ptr<CppGCManagedPtr<NativeModule>>,
                    _,
                    _,
                    _,
                    _,
                    CompilationStatus,
                >(status.p(), error_message.p(), isolate, native_module.p());
                t_3.live()
            }),
            {
                t_2.p().construct(bytes);
                t_2.live()
            },
            c"CompileAndInstantiateWasmModuleForTesting".p(),
        );
    }
    // Finish compilation tasks.
    while matches!(status, CompilationStatus::Pending) {
        platform.execute_tasks();
    }
    platform.execute_tasks(); // Complete pending tasks beyond compilation.
    let _cmp = matches!(status, CompilationStatus::Finished);
    rt::check!(_cmp, v8_fatal, c"CompilationStatus::kFinished == status");
    check_eq_2!(1, recorder.module_decoded.size(), c"1 == recorder->module_decoded_.size()");
    check!(recorder.module_decoded.back_mut().success, c"recorder->module_decoded_.back().success");
    check!(recorder.module_decoded.back_mut().async_, c"recorder->module_decoded_.back().async");
    let _cmp = cmp_eq_impl_bool(V8_FLAGS.wasm_test_streaming, recorder.module_decoded.back_mut().streamed);
    rt::check!(_cmp, v8_fatal, c"i::v8_flags.wasm_test_streaming == recorder->module_decoded_.back().streamed");
    check_eq!(
        buffer.size(),
        recorder.module_decoded.back_mut().module_size_in_bytes,
        c"buffer.size() == recorder->module_decoded_.back().module_size_in_bytes"
    );
    check_eq_2!(
        1,
        recorder.module_decoded.back_mut().function_count,
        c"1 == recorder->module_decoded_.back().function_count"
    );
    check_le!(
        0,
        recorder.module_decoded.back_mut().wall_clock_duration_in_us,
        c"0 <= recorder->module_decoded_.back().wall_clock_duration_in_us"
    );
    check_eq_2!(1, recorder.module_compiled.size(), c"1 == recorder->module_compiled_.size()");
    check!(recorder.module_compiled.back_mut().success, c"recorder->module_compiled_.back().success");
    check!(recorder.module_compiled.back_mut().async_, c"recorder->module_compiled_.back().async");
    let _cmp = cmp_eq_impl_bool(V8_FLAGS.wasm_test_streaming, recorder.module_compiled.back_mut().streamed);
    rt::check!(_cmp, v8_fatal, c"i::v8_flags.wasm_test_streaming == recorder->module_compiled_.back().streamed");
    check!(!recorder.module_compiled.back_mut().cached, c"!recorder->module_compiled_.back().cached");
    check!(!recorder.module_compiled.back_mut().deserialized, c"!recorder->module_compiled_.back().deserialized");
    let _cmp = cmp_eq_impl_bool(V8_FLAGS.wasm_lazy_compilation, recorder.module_compiled.back_mut().lazy);
    rt::check!(_cmp, v8_fatal, c"v8_flags.wasm_lazy_compilation == recorder->module_compiled_.back().lazy");
    check_lt_2!(
        0,
        recorder.module_compiled.back_mut().code_size_in_bytes,
        c"0 < recorder->module_compiled_.back().code_size_in_bytes"
    );
    check_eq!(
        native_module.arrow_mut().generated_code_size(),
        recorder.module_compiled.back_mut().code_size_in_bytes,
        c"native_module->generated_code_size() == recorder->module_compiled_.back().code_size_in_bytes"
    );
    check_le!(
        0,
        recorder.module_compiled.back_mut().wall_clock_duration_in_us,
        c"0 <= recorder->module_compiled_.back().wall_clock_duration_in_us"
    );
    check_eq_2!(1, recorder.module_instantiated.size(), c"1 == recorder->module_instantiated_.size()");
    check!(recorder.module_instantiated.back_mut().success, c"recorder->module_instantiated_.back().success");
    // We currently don't support true async instantiation.
    check!(!recorder.module_instantiated.back_mut().async_, c"!recorder->module_instantiated_.back().async");
    check_eq_2!(
        0,
        recorder.module_instantiated.back_mut().imported_function_count,
        c"0 == recorder->module_instantiated_.back().imported_function_count"
    );
    check_le!(
        0,
        recorder.module_instantiated.back_mut().wall_clock_duration_in_us,
        c"0 <= recorder->module_instantiated_.back().wall_clock_duration_in_us"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMetricsTestAsyncTestEventMetricsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(WasmMetricsTestAsyncTestEventMetricsTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl WasmMetricsTestAsyncTestEventMetricsTest {
    pub unsafe fn test_body(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        run_compile_test_event_metrics(self.mock_platform(), self.i_isolate());
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmMetricsTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncTestEventMetrics".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-metrics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 337)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin_2(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-metrics-unittest.cc".p(), 337), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-metrics-unittest.cc".p(), 337), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmMetricsTestAsyncTestEventMetricsTest>(TestFactoryImpl::<WasmMetricsTestAsyncTestEventMetricsTest>::new_wasm_metrics_test_async_test_event_metrics_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMetricsTestStreamingTestEventMetricsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(WasmMetricsTestStreamingTestEventMetricsTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl WasmMetricsTestStreamingTestEventMetricsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(streaming_scope = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_test_streaming.p(), true));
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        run_compile_test_event_metrics(self.mock_platform(), self.i_isolate());
    }
}

pub static WASM_METRICS_TEST_STREAMING_TEST_EVENT_METRICS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_metrics_test_streaming_test_event_metrics_test_test_info() {
    *WASM_METRICS_TEST_STREAMING_TEST_EVENT_METRICS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmMetricsTest".p(), rt::zeroed!(allocator<i8>))).0), c"StreamingTestEventMetrics".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-metrics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 337)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin_2(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-metrics-unittest.cc".p(), 337), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-metrics-unittest.cc".p(), 337), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmMetricsTestStreamingTestEventMetricsTest>(TestFactoryImpl::<WasmMetricsTestStreamingTestEventMetricsTest>::new_wasm_metrics_test_streaming_test_event_metrics_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMetricsTestSyncTestEventMetricsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(WasmMetricsTestSyncTestEventMetricsTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl WasmMetricsTestSyncTestEventMetricsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(single_threaded_scope = FlagScope::<bool>::construct(V8_FLAGS.p().single_threaded.p(), true));
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        run_compile_test_event_metrics(self.mock_platform(), self.i_isolate());
    }
}

pub static WASM_METRICS_TEST_SYNC_TEST_EVENT_METRICS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_metrics_test_sync_test_event_metrics_test_test_info() {
    *WASM_METRICS_TEST_SYNC_TEST_EVENT_METRICS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmMetricsTest".p(), rt::zeroed!(allocator<i8>))).0), c"SyncTestEventMetrics".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-metrics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 337)).0), get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin_2(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-metrics-unittest.cc".p(), 337), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-metrics-unittest.cc".p(), 337), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmMetricsTestSyncTestEventMetricsTest>(TestFactoryImpl::<WasmMetricsTestSyncTestEventMetricsTest>::new_wasm_metrics_test_sync_test_event_metrics_test())).0).release().cast())
    };
}

impl WasmMetricsTestAsyncTestEventMetricsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_METRICS_TEST_ASYNC_TEST_EVENT_METRICS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl WasmMetricsTestStreamingTestEventMetricsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_METRICS_TEST_STREAMING_TEST_EVENT_METRICS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

impl WasmMetricsTestSyncTestEventMetricsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_METRICS_TEST_SYNC_TEST_EVENT_METRICS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMetricsTestAsyncTestEventMetricsTestVtable {
    pub destroy: unsafe fn(*mut WasmMetricsTestAsyncTestEventMetricsTest),
    pub delete: unsafe fn(*mut WasmMetricsTestAsyncTestEventMetricsTest),
    pub set_up: unsafe fn(*mut WasmMetricsTestAsyncTestEventMetricsTest),
    pub tear_down: unsafe fn(*mut WasmMetricsTestAsyncTestEventMetricsTest),
    pub test_body: unsafe fn(*mut WasmMetricsTestAsyncTestEventMetricsTest),
    pub setup: unsafe fn(*mut WasmMetricsTestAsyncTestEventMetricsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_METRICS_TEST_ASYNC_TEST_EVENT_METRICS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmMetricsTestAsyncTestEventMetricsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmMetricsTestAsyncTestEventMetricsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut WithMockPlatformMixin).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMetricsTestStreamingTestEventMetricsTestVtable {
    pub destroy: unsafe fn(*mut WasmMetricsTestStreamingTestEventMetricsTest),
    pub delete: unsafe fn(*mut WasmMetricsTestStreamingTestEventMetricsTest),
    pub set_up: unsafe fn(*mut WasmMetricsTestStreamingTestEventMetricsTest),
    pub tear_down: unsafe fn(*mut WasmMetricsTestStreamingTestEventMetricsTest),
    pub test_body: unsafe fn(*mut WasmMetricsTestStreamingTestEventMetricsTest),
    pub setup: unsafe fn(*mut WasmMetricsTestStreamingTestEventMetricsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_METRICS_TEST_STREAMING_TEST_EVENT_METRICS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmMetricsTestStreamingTestEventMetricsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmMetricsTestStreamingTestEventMetricsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut WithMockPlatformMixin).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMetricsTestSyncTestEventMetricsTestVtable {
    pub destroy: unsafe fn(*mut WasmMetricsTestSyncTestEventMetricsTest),
    pub delete: unsafe fn(*mut WasmMetricsTestSyncTestEventMetricsTest),
    pub set_up: unsafe fn(*mut WasmMetricsTestSyncTestEventMetricsTest),
    pub tear_down: unsafe fn(*mut WasmMetricsTestSyncTestEventMetricsTest),
    pub test_body: unsafe fn(*mut WasmMetricsTestSyncTestEventMetricsTest),
    pub setup: unsafe fn(*mut WasmMetricsTestSyncTestEventMetricsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_METRICS_TEST_SYNC_TEST_EVENT_METRICS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmMetricsTestSyncTestEventMetricsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmMetricsTestSyncTestEventMetricsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut WithMockPlatformMixin).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
