// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-metrics-unittest.cc

use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, MaybeLocal};
use crate::include::v8_maybe::{Destroy, New};
use crate::include::v8_metrics::{
    GarbageCollectionFullCycle, GarbageCollectionFullMainThreadBatchedIncrementalMark,
    GarbageCollectionFullMainThreadBatchedIncrementalSweep, GarbageCollectionFullMainThreadIncrementalMark,
    GarbageCollectionFullMainThreadIncrementalSweep, GarbageCollectionYoungCycle, Recorder, RecorderContextId,
    WasmModuleCompiled, WasmModuleDecoded, WasmModuleInstantiated, WasmModulesPerIsolate,
};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, IdleTask, JobHandle, JobTask, PageAllocator, Platform,
    ScopedBlockingCall, ScopedBoostablePriority, Task, TaskPriority, TaskRunner, ThreadIsolatedAllocator,
    TracingController,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::hash_table::{__hash_const_iterator, __hash_node, ne_hash_const_iterator};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    Construct_2, Delete, NewWithIsolateAndState, NewWithTask, UniquePtrWasmMetricsTestAsyncTestEventMetricsTest,
    UniquePtrWasmMetricsTestStreamingTestEventMetricsTest, UniquePtrWasmMetricsTestSyncTestEventMetricsTest, allocator,
    default_delete, make_shared_2, make_shared_3, make_unique, make_unique_with_args_move_3, shared_ptr, unique_ptr,
};
use crate::lib::queue::QueueTask;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::unordered_set::UnorderedSetMockJobHandle;
use crate::lib::vector::vector;
use crate::src::base::logging::{
    check, check_eq_3, check_lt_4, check_not_null, cmp_eq_impl_i32_usize, unreachable, v8_fatal,
};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::ThreadTicks;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_2};
use crate::src::builtins::copies::src::base::logging::cmp_le_impl;
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::new_default_job_handle;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String;
use crate::src::objects::union::JSAny;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::{CompilationResultResolver, InstantiationResultResolver, WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmModuleObject};
use crate::src::wasm::wasm_opcodes::{EXPR_END, EXPR_I32_CONST};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_192_VALUE, SOURCE_LOCATION_IMPL_430_VALUE, SOURCE_LOCATION_IMPL_445_VALUE,
    SOURCE_LOCATION_IMPL_560_VALUE, SOURCE_LOCATION_IMPL_567_VALUE,
};
use crate::test_::unittests::copies::src::base::logging::{cmp_eq_impl_bool, cmp_eq_impl_compilation_status};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin_2;
use crate::test_::unittests::test_utils::{CountersMode, TestWithPlatform, WithIsolateMixin, WithIsolateScopeMixin};
use crate::test_::unittests::wasm::wasm_runner::WasmUninitializedTestBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform {
    pub base: Platform,
    pub default_platform: *mut Platform,
    pub no_memory_reducer: FlagScope<bool>,
    pub task_runner: shared_ptr<MockPlatformMockTaskRunner>,
    pub job_handles: UnorderedSetMockJobHandle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatformMockTaskRunner {
    pub base: TaskRunner,
    pub tasks_lock: Mutex,
    /// We do not execute tasks concurrently, so we only need one list of tasks.
    pub tasks: QueueTask,
}

impl MockPlatformMockTaskRunner {
    #[inline]
    pub unsafe fn post_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        let _lock_scope = rt::scoped(MutexGuard::new(&raw mut (*this).tasks_lock));
        QueueTask::push(&raw mut (*this).tasks, &raw mut task);
    }

    #[inline]
    pub unsafe fn post_non_nestable_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        TaskRunner::post_task(
            this as *mut TaskRunner,
            unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_567_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn post_delayed_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        TaskRunner::post_task(
            this as *mut TaskRunner,
            unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_445_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn post_non_nestable_delayed_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        TaskRunner::post_task(
            this as *mut TaskRunner,
            unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_560_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn post_idle_task_impl(
        this: *mut Self,
        mut task: unique_ptr<IdleTask, default_delete<IdleTask>>,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        unreachable!()
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn non_nestable_tasks_enabled(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn non_nestable_delayed_tasks_enabled(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn execute_tasks(this: *mut Self) {
        rt::scoped!(QueueTask, tasks = QueueTask::new());
        loop {
            {
                let _lock_scope = rt::scoped(MutexGuard::new(&raw mut (*this).tasks_lock));
                QueueTask::swap(&raw mut tasks, &raw mut (*this).tasks);
            }
            if QueueTask::empty(&raw const tasks) {
                break;
            }
            while !QueueTask::empty(&raw const tasks) {
                rt::scoped!(unique_ptr<Task, default_delete<Task>>, task = unique_ptr::<Task, default_delete<Task>>::new_move(QueueTask::front::<64>(&raw mut tasks)));
                QueueTask::pop(&raw mut tasks);
                Task::run(task.arrow());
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
    pub platform: *mut MockPlatform,
}

impl MockPlatformMockJobHandle {
    #[inline]
    pub unsafe fn new(
        mut orig_handle: unique_ptr<JobHandle, default_delete<JobHandle>>,
        platform: *mut MockPlatform,
    ) -> Self {
        let _orig_handle = rt::guard(&raw mut orig_handle);
        let mut this = Self {
            base: JobHandle::new(),
            orig_handle: unique_ptr::<JobHandle, default_delete<JobHandle>>::new_move(&raw mut orig_handle),
            platform,
        };
        this.base.vptr = rt::table!(MOCK_PLATFORM_MOCK_JOB_HANDLE_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MockPlatformMockJobHandleVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(MOCK_PLATFORM_MOCK_JOB_HANDLE_VTABLE);
        if !(*this).platform.is_null() {
            UnorderedSetMockJobHandle::erase_k(&raw mut (*(*this).platform).job_handles, &{ this });
        }
        unique_ptr::<JobHandle, default_delete<JobHandle>>::destroy::<(), (), ()>(&raw mut (*this).orig_handle);
        JobHandle::destroy(this as *mut JobHandle);
    }

    #[inline]
    pub unsafe fn reset_platform(this: *mut Self) { (*this).platform = std::ptr::null_mut::<MockPlatform>(); }

    #[inline]
    pub unsafe fn notify_concurrency_increase(this: *mut Self) {
        JobHandle::notify_concurrency_increase((*this).orig_handle.arrow());
    }

    #[inline]
    pub unsafe fn join(this: *mut Self) { JobHandle::join((*this).orig_handle.arrow()); }

    #[inline]
    pub unsafe fn cancel(this: *mut Self) { JobHandle::cancel((*this).orig_handle.arrow()); }

    #[inline]
    pub unsafe fn cancel_and_detach(this: *mut Self) { JobHandle::cancel_and_detach((*this).orig_handle.arrow()); }

    #[inline]
    pub unsafe fn is_valid(this: *mut Self) -> bool { JobHandle::is_valid((*this).orig_handle.arrow()) }

    #[inline]
    pub unsafe fn is_active(this: *mut Self) -> bool { JobHandle::is_active((*this).orig_handle.arrow()) }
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
    pub unsafe fn construct(this: *mut Self, default_platform: *mut Platform) {
        *(this as *mut Platform) = Platform::new();
        (*this).base.vptr = rt::table!(MOCK_PLATFORM_VTABLE);
        (*this).default_platform = default_platform;
        FlagScope::<bool>::construct(
            &raw mut (*this).no_memory_reducer,
            &raw mut (*V8_FLAGS.p()).memory_reducer,
            false,
        );
        (*this).task_runner = make_shared_2::<MockPlatformMockTaskRunner>();
        (*this).job_handles = UnorderedSetMockJobHandle::new();
        check_not_null!((*this).default_platform, c"(default_platform_) != nullptr");
        V8::set_platform_for_testing(this as *mut Platform);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        let mut begin = UnorderedSetMockJobHandle::begin_mut(&raw mut (*this).job_handles);
        let end = UnorderedSetMockJobHandle::end_mut(&raw mut (*this).job_handles);
        while ne_hash_const_iterator::<*mut MockPlatformMockJobHandle, *mut MockPlatformMockJobHandle>(begin, end) {
            let job_handle = *begin.deref();
            MockPlatformMockJobHandle::reset_platform(job_handle);
            __hash_const_iterator::<*mut __hash_node<*mut MockPlatformMockJobHandle, *mut MockPlatformMockJobHandle>>::inc(&raw mut begin);
        }
        if V8::get_current_platform() == this as *mut Platform {
            V8::set_platform_for_testing((*this).default_platform);
        }
        UnorderedSetMockJobHandle::destroy(&raw mut (*this).job_handles);
        <shared_ptr<MockPlatformMockTaskRunner>>::destroy(&raw mut (*this).task_runner);
        FlagScope::<bool>::destroy(&raw mut (*this).no_memory_reducer);
        Platform::destroy(this as *mut Platform);
    }

    #[inline]
    pub unsafe fn get_page_allocator(this: *mut Self) -> *mut PageAllocator {
        Platform::dyn_get_page_allocator((*this).default_platform)
    }

    #[inline]
    pub unsafe fn on_critical_memory_pressure(this: *mut Self) {
        Platform::dyn_on_critical_memory_pressure((*this).default_platform);
    }

    #[inline]
    pub unsafe fn number_of_worker_threads(this: *mut Self) -> i32 {
        Platform::number_of_worker_threads((*this).default_platform)
    }

    #[inline]
    pub unsafe fn create_job_impl(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
        location: *const SourceLocation,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        let _job_task = rt::guard(&raw mut job_task);
        rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, orig_job_handle = new_default_job_handle(this as *mut Platform, priority, unique_ptr::<JobTask, default_delete<JobTask>>::new_move(&raw mut job_task), 1));
        rt::scoped!(unique_ptr<MockPlatformMockJobHandle, default_delete<MockPlatformMockJobHandle>>, job_handle = make_unique_with_args_move_3::<*mut unique_ptr<JobHandle, default_delete<JobHandle>>, *mut Self, MockPlatformMockJobHandle, unique_ptr<JobHandle, default_delete<JobHandle>>>(&raw mut orig_job_handle, &mut { this }));
        UnorderedSetMockJobHandle::insert(&raw mut (*this).job_handles, &mut job_handle.get());
        unique_ptr::<JobHandle, default_delete<JobHandle>>::from_unique_ptr::<
            unique_ptr<MockPlatformMockJobHandle, default_delete<MockPlatformMockJobHandle>>,
            MockPlatformMockJobHandle,
        >(&raw mut job_handle)
    }

    #[inline]
    pub unsafe fn get_foreground_task_runner(
        this: *mut Self,
        isolate: *mut Isolate,
        p2: TaskPriority,
    ) -> shared_ptr<TaskRunner> {
        <shared_ptr<TaskRunner>>::from_shared_ptr_copy::<MockPlatformMockTaskRunner>((*this).task_runner)
    }

    #[inline]
    pub unsafe fn post_task_on_worker_thread_impl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        TaskRunner::post_task(
            (*this).task_runner.arrow() as *mut TaskRunner,
            unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_430_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn post_delayed_task_on_worker_thread_impl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        Platform::post_delayed_task_on_worker_thread(
            (*this).default_platform,
            priority,
            unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task),
            delay_in_seconds,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_192_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn monotonically_increasing_time(this: *mut Self) -> f64 {
        Platform::monotonically_increasing_time((*this).default_platform)
    }

    #[inline]
    pub unsafe fn current_clock_time_millis(this: *mut Self) -> f64 {
        Platform::current_clock_time_millis((*this).default_platform)
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(this: *mut Self, isolate: *mut Isolate) -> bool { false }

    #[inline]
    pub unsafe fn get_tracing_controller(this: *mut Self) -> *mut TracingController {
        Platform::get_tracing_controller((*this).default_platform)
    }

    #[inline]
    pub unsafe fn get_thread_isolated_allocator(this: *mut Self) -> *mut ThreadIsolatedAllocator {
        Platform::dyn_get_thread_isolated_allocator((*this).default_platform)
    }

    #[inline]
    pub unsafe fn execute_tasks(this: *mut Self) {
        MockPlatformMockTaskRunner::execute_tasks((*this).task_runner.arrow());
    }
}

impl MockPlatformMockTaskRunner {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut TaskRunner) = TaskRunner::new();
        (*this).base.vptr = rt::table!(MOCK_PLATFORM_MOCK_TASK_RUNNER_VTABLE);
        Mutex::construct(&raw mut (*this).tasks_lock);
        (*this).tasks = QueueTask::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        QueueTask::destroy(&raw mut (*this).tasks);
        Mutex::destroy(&raw mut (*this).tasks_lock);
        TaskRunner::destroy(this as *mut TaskRunner);
    }
}

pub static MOCK_PLATFORM_MOCK_TASK_RUNNER_VTABLE: rt::Const<(rt::VTable<MockPlatformMockTaskRunnerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockPlatformMockTaskRunnerVtable {
            idle_tasks_enabled: MockPlatformMockTaskRunner::idle_tasks_enabled,
            non_nestable_tasks_enabled: MockPlatformMockTaskRunner::non_nestable_tasks_enabled,
            non_nestable_delayed_tasks_enabled: MockPlatformMockTaskRunner::non_nestable_delayed_tasks_enabled,
            destroy: MockPlatformMockTaskRunner::destroy,
            delete: |p0| unsafe {
                MockPlatformMockTaskRunner::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            post_task_impl: |p0, p1, p2| unsafe {
                MockPlatformMockTaskRunner::post_task_impl(p0, rt::same_bytes(p1), p2)
            },
            post_non_nestable_task_impl: |p0, p1, p2| unsafe {
                MockPlatformMockTaskRunner::post_non_nestable_task_impl(p0, rt::same_bytes(p1), p2)
            },
            post_delayed_task_impl: |p0, p1, p2, p3| unsafe {
                MockPlatformMockTaskRunner::post_delayed_task_impl(p0, rt::same_bytes(p1), p2, p3)
            },
            post_non_nestable_delayed_task_impl: |p0, p1, p2, p3| unsafe {
                MockPlatformMockTaskRunner::post_non_nestable_delayed_task_impl(p0, rt::same_bytes(p1), p2, p3)
            },
            post_idle_task_impl: |p0, p1, p2| unsafe {
                MockPlatformMockTaskRunner::post_idle_task_impl(p0, rt::same_bytes(p1), p2)
            },
        },
    },));

pub static MOCK_PLATFORM_MOCK_JOB_HANDLE_VTABLE: rt::Const<(rt::VTable<MockPlatformMockJobHandleVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockPlatformMockJobHandleVtable {
            destroy: MockPlatformMockJobHandle::destroy,
            delete: |p0| unsafe {
                MockPlatformMockJobHandle::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            notify_concurrency_increase: MockPlatformMockJobHandle::notify_concurrency_increase,
            join: MockPlatformMockJobHandle::join,
            cancel: MockPlatformMockJobHandle::cancel,
            cancel_and_detach: MockPlatformMockJobHandle::cancel_and_detach,
            is_active: MockPlatformMockJobHandle::is_active,
            is_valid: MockPlatformMockJobHandle::is_valid,
            update_priority_enabled: |p0| unsafe { JobHandle::update_priority_enabled(p0 as *const JobHandle) },
            update_priority: |p0, p1| unsafe {
                JobHandle::update_priority(p0 as *mut JobHandle, TaskPriority::from_raw(p1))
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
    type_info: std::ptr::null(),
    slots: MockPlatformVtable {
        destroy: MockPlatform::destroy,
        delete: |p0| unsafe {
            MockPlatform::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_page_allocator: MockPlatform::get_page_allocator,
        get_thread_isolated_allocator: MockPlatform::get_thread_isolated_allocator,
        get_zero_segment_size: |p0| unsafe { Platform::get_zero_segment_size(p0 as *mut Platform) },
        on_critical_memory_pressure: MockPlatform::on_critical_memory_pressure,
        number_of_worker_threads: MockPlatform::number_of_worker_threads,
        get_foreground_task_runner: |p0, p1, p2| unsafe {
            MockPlatform::get_foreground_task_runner(p0, p1, TaskPriority::from_raw(p2))
        },
        idle_tasks_enabled: MockPlatform::idle_tasks_enabled,
        create_boostable_priority_scope: |p0| unsafe { Platform::create_boostable_priority_scope(p0 as *mut Platform) },
        create_blocking_scope: |p0, p1| unsafe {
            Platform::create_blocking_scope(p0 as *mut Platform, BlockingType::from_raw(p1))
        },
        monotonically_increasing_time: MockPlatform::monotonically_increasing_time,
        current_clock_time_milliseconds: |p0| unsafe { Platform::current_clock_time_milliseconds(p0 as *mut Platform) },
        current_clock_time_millis: MockPlatform::current_clock_time_millis,
        current_clock_time_milliseconds_high_resolution: |p0| unsafe {
            Platform::current_clock_time_milliseconds_high_resolution(p0 as *mut Platform)
        },
        get_stack_trace_printer: |p0| unsafe { Platform::get_stack_trace_printer(p0 as *mut Platform) },
        get_tracing_controller: MockPlatform::get_tracing_controller,
        dump_without_crashing: |p0| unsafe { Platform::dump_without_crashing(p0 as *mut Platform) },
        get_high_allocation_throughput_observer: |p0| unsafe {
            Platform::get_high_allocation_throughput_observer(p0 as *mut Platform)
        },
        create_job_impl: |p0, p1, p2, p3| unsafe {
            MockPlatform::create_job_impl(p0, TaskPriority::from_raw(p1), rt::same_bytes(p2), p3)
        },
        post_task_on_worker_thread_impl: |p0, p1, p2, p3| unsafe {
            MockPlatform::post_task_on_worker_thread_impl(p0, TaskPriority::from_raw(p1), rt::same_bytes(p2), p3)
        },
        post_delayed_task_on_worker_thread_impl: |p0, p1, p2, p3, p4| unsafe {
            MockPlatform::post_delayed_task_on_worker_thread_impl(
                p0,
                TaskPriority::from_raw(p1),
                rt::same_bytes(p2),
                p3,
                p4,
            )
        },
    },
},));

rt::forward!(MockPlatformMockTaskRunner as Construct_2<0>: construct(this: *mut Self) = Self::construct);
rt::forward!(MockPlatformMockTaskRunner as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
rt::forward!(MockPlatformMockJobHandle as NewWithTask<unique_ptr<JobHandle, default_delete<JobHandle>>, *mut MockPlatform>: new(orig_handle: unique_ptr<JobHandle, default_delete<JobHandle>>, platform: *mut MockPlatform) -> Self = Self::new);
rt::forward!(MockPlatformMockJobHandle as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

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
    pub isolate: *mut isolate::Isolate,
    pub status: *mut CompilationStatus,
    pub error_message: *mut string,
}

impl InstantiateResolver {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const InstantiateResolverVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InstantiationResultResolver::destroy(this as *mut InstantiationResultResolver);
    }
}

rt::forward!(InstantiateResolver as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl InstantiateResolver {
    #[inline]
    pub unsafe fn new(
        isolate: *mut isolate::Isolate,
        status: *mut CompilationStatus,
        error_message: *mut string,
    ) -> Self {
        let mut this = Self { base: InstantiationResultResolver::new(), isolate, status, error_message };
        this.base.vptr = rt::table!(INSTANTIATE_RESOLVER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn on_instantiation_succeeded(this: *mut Self, instance: DirectHandle<WasmInstanceObject>) {
        *(*this).status = CompilationStatus::Finished;
    }

    #[inline]
    pub unsafe fn on_instantiation_failed(this: *mut Self, error_reason: DirectHandle<JSAny>) {
        *(*this).status = CompilationStatus::Failed;
        let str_ = Object::to_string_js_any_direct_handle((*this).isolate, error_reason).to_handle_checked();
        string::assign_str(
            (*this).error_message,
            rt::scoped(String::to_c_string(str_.arrow().arrow().arrow(), std::ptr::null_mut::<usize>())).0.get(),
        );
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
        type_info: std::ptr::null(),
        slots: InstantiateResolverVtable {
            on_instantiation_succeeded: |p0, p1| unsafe {
                InstantiateResolver::on_instantiation_succeeded(p0, rt::same_bytes(p1))
            },
            on_instantiation_failed: |p0, p1| unsafe {
                InstantiateResolver::on_instantiation_failed(p0, rt::same_bytes(p1))
            },
            destroy: InstantiateResolver::destroy,
            delete: |p0| unsafe {
                InstantiateResolver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileResolver {
    pub base: CompilationResultResolver,
    pub status: *mut CompilationStatus,
    pub error_message: *mut string,
    pub isolate: *mut isolate::Isolate,
    pub native_module: *mut CppGCManagedPtr<NativeModule>,
}

impl CompileResolver {
    #[inline(always)]
    pub unsafe fn dyn_destroy(this: *mut Self) { ((**(this as *const *const CompileResolverVtable)).destroy)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CompilationResultResolver::destroy(this as *mut CompilationResultResolver);
    }
}

rt::forward!(CompileResolver as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::dyn_destroy);

impl CompileResolver {
    #[inline]
    pub unsafe fn new(
        status: *mut CompilationStatus,
        error_message: *mut string,
        isolate: *mut isolate::Isolate,
        native_module: *mut CppGCManagedPtr<NativeModule>,
    ) -> Self {
        let mut this = Self { base: CompilationResultResolver::new(), status, error_message, isolate, native_module };
        this.base.vptr = rt::table!(COMPILE_RESOLVER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn on_compilation_succeeded(this: *mut Self, module: DirectHandle<WasmModuleObject>) {
        if !module.is_null() {
            CppGCManagedPtr::<NativeModule>::assign_move(
                (*this).native_module,
                &mut rt::scoped(WasmModuleObject::native_module(module.arrow().arrow().arrow())).0,
            );
            WasmEngine::async_instantiate(
                get_wasm_engine(),
                (*this).isolate,
                unique_ptr::<InstantiationResultResolver, default_delete<InstantiationResultResolver>>::from_unique_ptr::<
                    unique_ptr<InstantiateResolver, default_delete<InstantiateResolver>>,
                    InstantiateResolver,
                >(
                    &mut rt::scoped(make_unique::<
                        InstantiateResolver,
                        unique_ptr<InstantiateResolver, default_delete<InstantiateResolver>>,
                    >(InstantiateResolver::new(
                        (*this).isolate,
                        (*this).status,
                        (*this).error_message,
                    )))
                    .0,
                ),
                module,
                MaybeDirectHandle::<JSReceiver>::new(),
            );
        }
    }

    #[inline]
    pub unsafe fn on_compilation_failed(this: *mut Self, error_reason: DirectHandle<JSAny>) {
        *(*this).status = CompilationStatus::Failed;
        let str_ = Object::to_string_js_any_direct_handle((*this).isolate, error_reason).to_handle_checked();
        string::assign_str(
            (*this).error_message,
            rt::scoped(String::to_c_string(str_.arrow().arrow().arrow(), std::ptr::null_mut::<usize>())).0.get(),
        );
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
    type_info: std::ptr::null(),
    slots: CompileResolverVtable {
        on_compilation_succeeded: |p0, p1| unsafe { CompileResolver::on_compilation_succeeded(p0, rt::same_bytes(p1)) },
        on_compilation_failed: |p0, p1| unsafe { CompileResolver::on_compilation_failed(p0, rt::same_bytes(p1)) },
        destroy: CompileResolver::destroy,
        delete: |p0| unsafe {
            CompileResolver::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

rt::forward!(CompileResolver as NewWithIsolateAndState<*mut CompilationStatus, *mut string, *mut isolate::Isolate, *mut CppGCManagedPtr<NativeModule>>: new(status: *mut CompilationStatus, error_message: *mut string, isolate: *mut isolate::Isolate, native_module: *mut CppGCManagedPtr<NativeModule>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithMockPlatformMixin {
    pub base: WasmUninitializedTestBase,
    pub mock_platform: MockPlatform,
}

impl WithMockPlatformMixin {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WITH_MOCK_PLATFORM_MIXIN_VTABLE);
        MockPlatform::destroy(&raw mut (*this).mock_platform);
        WasmUninitializedTestBase::destroy(this as *mut WasmUninitializedTestBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmUninitializedTestBase::construct(this as *mut WasmUninitializedTestBase);
        *(this as *mut *const rt::Table) = rt::table!(WITH_MOCK_PLATFORM_MIXIN_VTABLE);
        MockPlatform::construct(
            &raw mut (*this).mock_platform,
            TestWithPlatform::platform(this as *const TestWithPlatform),
        );
    }

    #[inline]
    pub unsafe fn tear_down(this: *mut Self) {
        // Restore default_platform before ~IsolateWrapper() calls
        // v8::platform::pump_message_loop.
        if V8::get_current_platform() == &raw mut (*this).mock_platform as *mut Platform {
            V8::set_platform_for_testing(TestWithPlatform::platform(this as *const TestWithPlatform));
        }
        Test::tear_down(this as *mut Test);
    }

    #[inline]
    pub unsafe fn mock_platform(this: *mut Self) -> *mut MockPlatform { &raw mut (*this).mock_platform }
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
        type_info: std::ptr::null(),
        slots: WithMockPlatformMixinVtable {
            destroy: WithMockPlatformMixin::destroy,
            delete: |p0| unsafe {
                WithMockPlatformMixin::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: WithMockPlatformMixin::tear_down,
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl MetricsRecorder {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: Recorder::new(),
            module_decoded: vector::<WasmModuleDecoded, allocator<WasmModuleDecoded>>::new(),
            module_compiled: vector::<WasmModuleCompiled, allocator<WasmModuleCompiled>>::new(),
            module_instantiated: vector::<WasmModuleInstantiated, allocator<WasmModuleInstantiated>>::new(),
        };
        this.base.vptr = rt::table!(METRICS_RECORDER_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn dyn_destroy(this: *mut Self) { ((**(this as *const *const MetricsRecorderVtable)).destroy)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(METRICS_RECORDER_VTABLE);
        vector::<WasmModuleInstantiated, allocator<WasmModuleInstantiated>>::destroy(
            &raw mut (*this).module_instantiated,
        );
        vector::<WasmModuleCompiled, allocator<WasmModuleCompiled>>::destroy(&raw mut (*this).module_compiled);
        vector::<WasmModuleDecoded, allocator<WasmModuleDecoded>>::destroy(&raw mut (*this).module_decoded);
        Recorder::destroy(this as *mut Recorder);
    }
}

rt::forward!(MetricsRecorder as New: new() -> Self = Self::new);
rt::forward!(MetricsRecorder as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::dyn_destroy);

impl MetricsRecorder {
    #[inline]
    pub unsafe fn add_main_thread_event(this: *mut Self, event: *const WasmModuleDecoded, id: RecorderContextId) {
        check!(!id.is_empty(), c"!id.IsEmpty()");
        vector::<WasmModuleDecoded, allocator<WasmModuleDecoded>>::emplace_back_18(
            &raw mut (*this).module_decoded,
            event,
        );
    }

    #[inline]
    pub unsafe fn add_main_thread_event_wasm_module_compiled(
        this: *mut Self,
        event: *const WasmModuleCompiled,
        id: RecorderContextId,
    ) {
        check!(!id.is_empty(), c"!id.IsEmpty()");
        vector::<WasmModuleCompiled, allocator<WasmModuleCompiled>>::emplace_back_18(
            &raw mut (*this).module_compiled,
            event,
        );
    }

    #[inline]
    pub unsafe fn add_main_thread_event_wasm_module_instantiated(
        this: *mut Self,
        event: *const WasmModuleInstantiated,
        id: RecorderContextId,
    ) {
        check!(!id.is_empty(), c"!id.IsEmpty()");
        vector::<WasmModuleInstantiated, allocator<WasmModuleInstantiated>>::emplace_back_18(
            &raw mut (*this).module_instantiated,
            event,
        );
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
    type_info: std::ptr::null(),
    slots: MetricsRecorderVtable {
        destroy: MetricsRecorder::destroy,
        delete: |p0| unsafe {
            MetricsRecorder::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        add_main_thread_event: |p0, p1, p2| unsafe {
            Recorder::add_main_thread_event(p0 as *mut Recorder, p1, rt::same_bytes(p2))
        },
        add_main_thread_event_2: |p0, p1, p2| unsafe {
            Recorder::add_main_thread_event_garbage_collection_full_main_thread_incremental_mark(
                p0 as *mut Recorder,
                p1,
                rt::same_bytes(p2),
            )
        },
        add_main_thread_event_3: |p0, p1, p2| unsafe {
            Recorder::add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_mark(
                p0 as *mut Recorder,
                p1,
                rt::same_bytes(p2),
            )
        },
        add_main_thread_event_4: |p0, p1, p2| unsafe {
            Recorder::add_main_thread_event_garbage_collection_full_main_thread_incremental_sweep(
                p0 as *mut Recorder,
                p1,
                rt::same_bytes(p2),
            )
        },
        add_main_thread_event_5: |p0, p1, p2| unsafe {
            Recorder::add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_sweep(
                p0 as *mut Recorder,
                p1,
                rt::same_bytes(p2),
            )
        },
        add_main_thread_event_6: |p0, p1, p2| unsafe {
            Recorder::add_main_thread_event_garbage_collection_young_cycle(p0 as *mut Recorder, p1, rt::same_bytes(p2))
        },
        add_main_thread_event_7: |p0, p1, p2| unsafe {
            MetricsRecorder::add_main_thread_event(p0, p1, rt::same_bytes(p2))
        },
        add_main_thread_event_8: |p0, p1, p2| unsafe {
            MetricsRecorder::add_main_thread_event_wasm_module_compiled(p0, p1, rt::same_bytes(p2))
        },
        add_main_thread_event_9: |p0, p1, p2| unsafe {
            MetricsRecorder::add_main_thread_event_wasm_module_instantiated(p0, p1, rt::same_bytes(p2))
        },
        add_thread_safe_event: |p0, p1| unsafe { Recorder::add_thread_safe_event(p0 as *mut Recorder, p1) },
        notify_isolate_disposal: |p0| unsafe { Recorder::notify_isolate_disposal(p0 as *mut Recorder) },
    },
},));

pub unsafe fn run_compile_test_event_metrics(platform: *mut MockPlatform, isolate: *mut isolate::Isolate) {
    if V8_FLAGS.memory_balancer.to_bool() {
        return;
    }
    rt::object!(
        no_wasm_dynamic_tiering = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_dynamic_tiering, false)
    );
    rt::scoped!(shared_ptr<MetricsRecorder>, recorder = make_shared_2::<MetricsRecorder>());
    Isolate::set_metrics_recorder(
        isolate as *mut Isolate,
        &rt::scoped(<shared_ptr<Recorder>>::from_shared_ptr_copy::<MetricsRecorder>(recorder)).0,
    );
    ThreadTicks::is_supported();
    let sigs = rt::room!(TestSignatures);
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(zone = Zone::construct(allocator, c"RunCompile_TestEventMetrics".as_ptr()));
    let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
    let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_v());
    WasmModuleBuilder::add_export(WasmFunctionBuilder::builder(f), string_view::of(c"main"), f);
    WasmFunctionBuilder::emit_code(
        f,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            ((0i32 >> 7) & ((1 << 7) - 1)) as u8,
            EXPR_END as u8,
        ]),
    );
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    WasmModuleBuilder::write_to(builder, &raw mut buffer);
    let enabled_features = WasmEnabledFeatures::from_isolate(isolate);
    let mut status = CompilationStatus::Pending;
    rt::scoped!(string, error_message = string::new());
    rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = CppGCManagedPtr::<NativeModule>::new());
    rt::local!(bytes, UniqueArray<u8, *const u8>);
    {
        rt::temp!(t, UniqueArray<u8>);
        unique_copy_of_2::<u8, *const ZoneBuffer, ZoneBuffer>(t.p(), &raw const buffer);
        UniqueArray::<u8, *const u8>::construct_2(bytes, t.live());
    }
    let _bytes = rt::guard(bytes);
    {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_3, shared_ptr<CompileResolver>);
        rt::temp!(t_2, UniqueArray<u8, *const u8>);
        WasmEngine::async_compile(
            get_wasm_engine(),
            isolate,
            enabled_features,
            {
                *t.p() = CompileTimeImports::new();
                t.live()
            },
            <shared_ptr<CompilationResultResolver>>::from_shared_ptr::<CompileResolver>({
                *t_3.p() = make_shared_3::<
                    *mut CompilationStatus,
                    *mut string,
                    *mut isolate::Isolate,
                    *mut CppGCManagedPtr<NativeModule>,
                    CompileResolver,
                    CompilationStatus,
                    *mut string,
                    *mut *mut isolate::Isolate,
                    *mut CppGCManagedPtr<NativeModule>,
                >(&raw mut status, &raw mut error_message, isolate, &raw mut native_module);
                t_3.live()
            }),
            {
                UniqueArray::<u8, *const u8>::construct(t_2.p(), bytes);
                t_2.live()
            },
            c"CompileAndInstantiateWasmModuleForTesting".as_ptr(),
        );
    }
    // Finish compilation tasks.
    while matches!(status, CompilationStatus::Pending) {
        MockPlatform::execute_tasks(platform);
    }
    MockPlatform::execute_tasks(platform); // Complete pending tasks beyond compilation.
    let _cmp = cmp_eq_impl_compilation_status(CompilationStatus::Finished, status);
    rt::check!(_cmp, v8_fatal, c"CompilationStatus::kFinished == status");
    let _cmp = cmp_eq_impl_i32_usize(
        1,
        vector::<WasmModuleDecoded, allocator<WasmModuleDecoded>>::size(&raw const (*recorder.arrow()).module_decoded),
    );
    rt::check!(_cmp, v8_fatal, c"1 == recorder->module_decoded_.size()");
    check!(
        (*vector::<WasmModuleDecoded, allocator<WasmModuleDecoded>>::back_mut(
            &raw mut (*recorder.arrow()).module_decoded
        ))
        .success,
        c"recorder->module_decoded_.back().success"
    );
    check!(
        (*vector::<WasmModuleDecoded, allocator<WasmModuleDecoded>>::back_mut(
            &raw mut (*recorder.arrow()).module_decoded
        ))
        .async_,
        c"recorder->module_decoded_.back().async"
    );
    let _cmp = cmp_eq_impl_bool(
        V8_FLAGS.wasm_test_streaming,
        (*vector::<WasmModuleDecoded, allocator<WasmModuleDecoded>>::back_mut(
            &raw mut (*recorder.arrow()).module_decoded,
        ))
        .streamed,
    );
    rt::check!(_cmp, v8_fatal, c"i::v8_flags.wasm_test_streaming == recorder->module_decoded_.back().streamed");
    check_eq_3!(
        ZoneBuffer::size(&raw const buffer),
        (*vector::<WasmModuleDecoded, allocator<WasmModuleDecoded>>::back_mut(
            &raw mut (*recorder.arrow()).module_decoded
        ))
        .module_size_in_bytes,
        c"buffer.size() == recorder->module_decoded_.back().module_size_in_bytes"
    );
    let _cmp = cmp_eq_impl_i32_usize(
        1,
        (*vector::<WasmModuleDecoded, allocator<WasmModuleDecoded>>::back_mut(
            &raw mut (*recorder.arrow()).module_decoded,
        ))
        .function_count,
    );
    rt::check!(_cmp, v8_fatal, c"1 == recorder->module_decoded_.back().function_count");
    let _cmp = cmp_le_impl(
        0,
        (*vector::<WasmModuleDecoded, allocator<WasmModuleDecoded>>::back_mut(
            &raw mut (*recorder.arrow()).module_decoded,
        ))
        .wall_clock_duration_in_us,
    );
    rt::check!(_cmp, v8_fatal, c"0 <= recorder->module_decoded_.back().wall_clock_duration_in_us");
    let _cmp = cmp_eq_impl_i32_usize(
        1,
        vector::<WasmModuleCompiled, allocator<WasmModuleCompiled>>::size(
            &raw const (*recorder.arrow()).module_compiled,
        ),
    );
    rt::check!(_cmp, v8_fatal, c"1 == recorder->module_compiled_.size()");
    check!(
        (*vector::<WasmModuleCompiled, allocator<WasmModuleCompiled>>::back_mut(
            &raw mut (*recorder.arrow()).module_compiled
        ))
        .success,
        c"recorder->module_compiled_.back().success"
    );
    check!(
        (*vector::<WasmModuleCompiled, allocator<WasmModuleCompiled>>::back_mut(
            &raw mut (*recorder.arrow()).module_compiled
        ))
        .async_,
        c"recorder->module_compiled_.back().async"
    );
    let _cmp = cmp_eq_impl_bool(
        V8_FLAGS.wasm_test_streaming,
        (*vector::<WasmModuleCompiled, allocator<WasmModuleCompiled>>::back_mut(
            &raw mut (*recorder.arrow()).module_compiled,
        ))
        .streamed,
    );
    rt::check!(_cmp, v8_fatal, c"i::v8_flags.wasm_test_streaming == recorder->module_compiled_.back().streamed");
    check!(
        !(*vector::<WasmModuleCompiled, allocator<WasmModuleCompiled>>::back_mut(
            &raw mut (*recorder.arrow()).module_compiled
        ))
        .cached,
        c"!recorder->module_compiled_.back().cached"
    );
    check!(
        !(*vector::<WasmModuleCompiled, allocator<WasmModuleCompiled>>::back_mut(
            &raw mut (*recorder.arrow()).module_compiled
        ))
        .deserialized,
        c"!recorder->module_compiled_.back().deserialized"
    );
    let _cmp = cmp_eq_impl_bool(
        V8_FLAGS.wasm_lazy_compilation,
        (*vector::<WasmModuleCompiled, allocator<WasmModuleCompiled>>::back_mut(
            &raw mut (*recorder.arrow()).module_compiled,
        ))
        .lazy,
    );
    rt::check!(_cmp, v8_fatal, c"v8_flags.wasm_lazy_compilation == recorder->module_compiled_.back().lazy");
    check_lt_4!(
        0,
        (*vector::<WasmModuleCompiled, allocator<WasmModuleCompiled>>::back_mut(
            &raw mut (*recorder.arrow()).module_compiled
        ))
        .code_size_in_bytes,
        c"0 < recorder->module_compiled_.back().code_size_in_bytes"
    );
    check_eq_3!(
        NativeModule::generated_code_size(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module)),
        (*vector::<WasmModuleCompiled, allocator<WasmModuleCompiled>>::back_mut(
            &raw mut (*recorder.arrow()).module_compiled
        ))
        .code_size_in_bytes,
        c"native_module->generated_code_size() == recorder->module_compiled_.back().code_size_in_bytes"
    );
    let _cmp = cmp_le_impl(
        0,
        (*vector::<WasmModuleCompiled, allocator<WasmModuleCompiled>>::back_mut(
            &raw mut (*recorder.arrow()).module_compiled,
        ))
        .wall_clock_duration_in_us,
    );
    rt::check!(_cmp, v8_fatal, c"0 <= recorder->module_compiled_.back().wall_clock_duration_in_us");
    let _cmp = cmp_eq_impl_i32_usize(
        1,
        vector::<WasmModuleInstantiated, allocator<WasmModuleInstantiated>>::size(
            &raw const (*recorder.arrow()).module_instantiated,
        ),
    );
    rt::check!(_cmp, v8_fatal, c"1 == recorder->module_instantiated_.size()");
    check!(
        (*vector::<WasmModuleInstantiated, allocator<WasmModuleInstantiated>>::back_mut(
            &raw mut (*recorder.arrow()).module_instantiated
        ))
        .success,
        c"recorder->module_instantiated_.back().success"
    );
    // We currently don't support true async instantiation.
    check!(
        !(*vector::<WasmModuleInstantiated, allocator<WasmModuleInstantiated>>::back_mut(
            &raw mut (*recorder.arrow()).module_instantiated
        ))
        .async_,
        c"!recorder->module_instantiated_.back().async"
    );
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        (*vector::<WasmModuleInstantiated, allocator<WasmModuleInstantiated>>::back_mut(
            &raw mut (*recorder.arrow()).module_instantiated,
        ))
        .imported_function_count,
    );
    rt::check!(_cmp, v8_fatal, c"0 == recorder->module_instantiated_.back().imported_function_count");
    let _cmp = cmp_le_impl(
        0,
        (*vector::<WasmModuleInstantiated, allocator<WasmModuleInstantiated>>::back_mut(
            &raw mut (*recorder.arrow()).module_instantiated,
        ))
        .wall_clock_duration_in_us,
    );
    rt::check!(_cmp, v8_fatal, c"0 <= recorder->module_instantiated_.back().wall_clock_duration_in_us");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMetricsTestAsyncTestEventMetricsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl WasmMetricsTestAsyncTestEventMetricsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
            WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        >::isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
            >,
        )));
        let context = Context::make(WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::new(), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
        rt::object!(context_scope = ContextScope::construct(context));
        run_compile_test_event_metrics(WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin), WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>));
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmMetricsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncTestEventMetrics".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-metrics-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 337)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin_2(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-metrics-unittest.cc".as_ptr(), 337), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-metrics-unittest.cc".as_ptr(), 337), UniquePtrWasmMetricsTestAsyncTestEventMetricsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmMetricsTestAsyncTestEventMetricsTest>, UniquePtrWasmMetricsTestAsyncTestEventMetricsTest>(TestFactoryImpl::<WasmMetricsTestAsyncTestEventMetricsTest>::new_wasm_metrics_test_async_test_event_metrics_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMetricsTestStreamingTestEventMetricsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl WasmMetricsTestStreamingTestEventMetricsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(streaming_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_test_streaming, true));
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
            WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        >::isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
            >,
        )));
        let context = Context::make(WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::new(), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
        rt::object!(context_scope = ContextScope::construct(context));
        run_compile_test_event_metrics(WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin), WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>));
    }
}

pub static WASM_METRICS_TEST_STREAMING_TEST_EVENT_METRICS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_metrics_test_streaming_test_event_metrics_test_test_info() {
    *WASM_METRICS_TEST_STREAMING_TEST_EVENT_METRICS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmMetricsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"StreamingTestEventMetrics".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-metrics-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 337)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin_2(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-metrics-unittest.cc".as_ptr(), 337), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-metrics-unittest.cc".as_ptr(), 337), UniquePtrWasmMetricsTestStreamingTestEventMetricsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmMetricsTestStreamingTestEventMetricsTest>, UniquePtrWasmMetricsTestStreamingTestEventMetricsTest>(TestFactoryImpl::<WasmMetricsTestStreamingTestEventMetricsTest>::new_wasm_metrics_test_streaming_test_event_metrics_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMetricsTestSyncTestEventMetricsTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl WasmMetricsTestSyncTestEventMetricsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            single_threaded_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).single_threaded, true)
        );
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
            WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        >::isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
            >,
        )));
        let context = Context::make(WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::new(), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
        rt::object!(context_scope = ContextScope::construct(context));
        run_compile_test_event_metrics(WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin), WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>));
    }
}

pub static WASM_METRICS_TEST_SYNC_TEST_EVENT_METRICS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_metrics_test_sync_test_event_metrics_test_test_info() {
    *WASM_METRICS_TEST_SYNC_TEST_EVENT_METRICS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmMetricsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SyncTestEventMetrics".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-metrics-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 337)).0, get_type_id_wasm_uninitialized_test_base_with_mock_platform_mixin_2(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-metrics-unittest.cc".as_ptr(), 337), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-metrics-unittest.cc".as_ptr(), 337), UniquePtrWasmMetricsTestSyncTestEventMetricsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmMetricsTestSyncTestEventMetricsTest>, UniquePtrWasmMetricsTestSyncTestEventMetricsTest>(TestFactoryImpl::<WasmMetricsTestSyncTestEventMetricsTest>::new_wasm_metrics_test_sync_test_event_metrics_test())).0) as *mut TestFactoryBase)
    };
}

impl WasmMetricsTestAsyncTestEventMetricsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(WASM_METRICS_TEST_ASYNC_TEST_EVENT_METRICS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl WasmMetricsTestStreamingTestEventMetricsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(WASM_METRICS_TEST_STREAMING_TEST_EVENT_METRICS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

impl WasmMetricsTestSyncTestEventMetricsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(WASM_METRICS_TEST_SYNC_TEST_EVENT_METRICS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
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
    type_info: std::ptr::null(),
    slots: WasmMetricsTestAsyncTestEventMetricsTestVtable {
        destroy: WasmMetricsTestAsyncTestEventMetricsTest::destroy,
        delete: |p0| unsafe {
            WasmMetricsTestAsyncTestEventMetricsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: WasmMetricsTestAsyncTestEventMetricsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: WasmMetricsTestStreamingTestEventMetricsTestVtable {
        destroy: WasmMetricsTestStreamingTestEventMetricsTest::destroy,
        delete: |p0| unsafe {
            WasmMetricsTestStreamingTestEventMetricsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: WasmMetricsTestStreamingTestEventMetricsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: WasmMetricsTestSyncTestEventMetricsTestVtable {
        destroy: WasmMetricsTestSyncTestEventMetricsTest::destroy,
        delete: |p0| unsafe {
            WasmMetricsTestSyncTestEventMetricsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { WithMockPlatformMixin::tear_down(p0 as *mut WithMockPlatformMixin) },
        test_body: WasmMetricsTestSyncTestEventMetricsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
